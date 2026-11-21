//! The repository-wide write lock, acquired behind the bootstrap lock on every
//! file-backed repository-state mutation session.
//!
//! The repository lock lives next to the data it guards at
//! `.jit/.repo-write.lock`. Its bootstrap predecessor locks the data root's
//! parent directory itself, so it is available when `.jit/` does not yet exist
//! and leaves no file outside the data root. Neither requires git
//! (`@/charter/D-4`). A
//! [`RepositoryStateStore`](crate::storage::RepositoryStateStore) session holds
//! this chain across recovery, capture, its pre-commit check, and the
//! application of its redo record. A concurrent publisher therefore observes the
//! session's start or its end, never a midpoint.
//!
//! # Reentrancy
//!
//! A retained startup session can reenter the same storage boundary. `flock(2)`
//! is per-open-file-description, so a second
//! exclusive acquisition from the same process on a fresh descriptor would block
//! forever. The lock therefore tracks its owning thread and nests: the outermost
//! acquisition takes the file lock, inner ones bump a depth counter, and the file
//! lock drops when the outermost guard drops. Threads of the same process
//! serialize on the in-process state before ever reaching the file lock; separate
//! processes (and separate [`RepoWriteLock`] instances over one root) serialize on
//! the file lock itself.
//!
//! # Lock order
//!
//! `bootstrap` → `repo-write` → `.events.lock`. Typed readers may independently
//! take shared index, issue, gate, or event locks; no reader acquires the outer
//! mutation chain, so no cycle exists.

use super::errors::RepositoryNotFoundError;
use super::lock::{FileLocker, LockFileReplaced, LockGuard, LockMode, LockTimeout};
use crate::deadline::Deadline;
use crate::domain::relative_path::{normalize_lexical, EscapePolicy, RelativeInput};
use crate::repository_state::RepositoryLayoutError;
use crate::repository_state::REPO_WRITE_LOCK_FILE;
use anyhow::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, Weak};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

/// Process-wide registry of directory locks keyed by canonical path.
///
/// Two distinct [`RepoWriteLock`] instances over one directory serialize on the
/// OS lock and never nest, so a retained holder cannot reenter through a second
/// instance. Sharing one reentrant instance per path lets independent storage
/// backends that name the same directory — for example sessions with different
/// data roots under one worktree, all guarding that worktree's bootstrap
/// namespace — reenter and serialize in-process rather than deadlock.
fn shared_lock_registry() -> &'static Mutex<HashMap<PathBuf, Weak<RepoWriteLock>>> {
    static REGISTRY: OnceLock<Mutex<HashMap<PathBuf, Weak<RepoWriteLock>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Lexically normalize a lock path to a stable registry key, so the same physical
/// directory resolves to one entry regardless of `.`/`..` or relative spelling.
fn canonical_lock_key(base: &Path, path: &Path) -> Result<PathBuf, RepositoryLayoutError> {
    let relative = if base.is_absolute() {
        RelativeInput::From(base)
    } else {
        RelativeInput::Reject
    };
    normalize_lexical(path, relative, EscapePolicy::Clamp)
        .map_err(|error| RepositoryLayoutError::from_lexical(error, path))
}

/// What a file-backed [`RepoWriteLock`] holds its OS lock on.
#[derive(Debug)]
enum LockTarget {
    /// A lock file, created on first acquisition inside its existing directory.
    File(PathBuf),
    /// An existing directory, locked in place.
    Directory(PathBuf),
}

impl LockTarget {
    fn path(&self) -> &Path {
        match self {
            Self::File(path) | Self::Directory(path) => path,
        }
    }

    /// The directory that must already exist for acquisition.
    fn directory(&self) -> Option<&Path> {
        match self {
            Self::File(path) => path.parent(),
            Self::Directory(path) => Some(path),
        }
    }

    fn lock(&self, locker: &FileLocker) -> Result<LockGuard> {
        match self {
            Self::File(path) => locker.lock_exclusive(path),
            Self::Directory(path) => locker.lock_directory(path, LockMode::Exclusive),
        }
    }
}

/// Who currently holds the lock, how deep, and the file lock they hold.
#[derive(Debug, Default)]
struct LockState {
    /// The thread inside the outermost acquisition, if any.
    owner: Option<ThreadId>,
    /// Nesting depth of `owner`'s acquisitions; `0` exactly when `owner` is `None`.
    depth: usize,
    /// The cross-process file lock, held for the whole outermost acquisition.
    /// `None` for a process-local lock (a storage backend with no files).
    file_guard: Option<LockGuard>,
}

impl LockState {
    /// Whether the held file lock is on the file now at its lock path; `true`
    /// with no file lock, which has no file to be replaced.
    fn is_current(&self) -> Result<bool> {
        self.file_guard
            .as_ref()
            .map_or(Ok(true), LockGuard::is_current)
    }
}

/// A reentrant, repository-wide write lock shared by every mutating path of one
/// storage backend.
///
/// Always held behind an [`Arc`]: cloning a storage backend must share the lock,
/// otherwise two clones in one thread would deadlock against each other's file
/// lock. Construct with [`RepoWriteLock::for_storage_root`] (file-backed,
/// cross-process) or [`RepoWriteLock::in_process`] (thread-only, for backends
/// with no on-disk state).
#[derive(Debug)]
pub struct RepoWriteLock {
    /// Lock target and its acquisition timeout; `None` for a process-local lock.
    backing: Option<(LockTarget, FileLocker)>,
    /// Lock that must be acquired before this one. File-backed repository locks
    /// use the bootstrap lock as their predecessor, fixing the cross-process
    /// order at bootstrap → repository → finer storage locks.
    predecessor: Option<Arc<RepoWriteLock>>,
    /// Bound on the in-process wait for another thread to release, matching the
    /// file lock's cross-process timeout. Set exactly when `backing` is, so an
    /// expired in-process wait names the same lock file the cross-process wait
    /// would have. `None` for a process-local lock, whose single-lock exclusion
    /// cannot form the crossed-order in-process cycle that makes a bounded wait
    /// necessary. See [`RepoWriteLock::acquire`].
    owner_wait_timeout: Option<Duration>,
    state: Mutex<LockState>,
    /// Signalled when the outermost guard drops and `owner` becomes `None`.
    released: Condvar,
}

impl RepoWriteLock {
    /// A file-backed lock at `<storage_root>/.repo-write.lock`, serializing
    /// writers across processes as well as threads.
    ///
    /// `timeout` bounds how long an acquisition waits for the file lock. The lock
    /// file is created on first acquisition, not here; the storage root never is.
    pub fn for_storage_root<P: AsRef<Path>>(storage_root: P, timeout: Duration) -> Arc<Self> {
        Self::for_storage_root_after(storage_root, timeout, None)
    }

    /// A file-backed lock acquired after `predecessor`.
    ///
    /// The returned guard retains the predecessor guard for its whole lifetime,
    /// so callers cannot accidentally release the outer lock while the
    /// repository lock remains held.
    pub fn for_storage_root_after<P: AsRef<Path>>(
        storage_root: P,
        timeout: Duration,
        predecessor: Option<Arc<RepoWriteLock>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            backing: Some((
                LockTarget::File(storage_root.as_ref().join(REPO_WRITE_LOCK_FILE)),
                FileLocker::new(timeout),
            )),
            predecessor,
            owner_wait_timeout: Some(timeout),
            state: Mutex::new(LockState::default()),
            released: Condvar::new(),
        })
    }

    /// A lock on the existing directory at `path`, opened read-only.
    ///
    /// Used for the bootstrap lock on a data root's parent, which remains
    /// available even when recovery restores the absence of `.jit/`, and which
    /// creates nothing there.
    pub fn for_directory<P: AsRef<Path>>(path: P, timeout: Duration) -> Arc<Self> {
        Arc::new(Self {
            backing: Some((
                LockTarget::Directory(path.as_ref().to_path_buf()),
                FileLocker::new(timeout),
            )),
            predecessor: None,
            owner_wait_timeout: Some(timeout),
            state: Mutex::new(LockState::default()),
            released: Condvar::new(),
        })
    }

    /// A [`Self::for_directory`] lock on the absolute directory `dir`, shared
    /// process-wide by canonical path.
    ///
    /// All callers naming the same directory reuse one reentrant instance, so a
    /// retained holder reenters it and independent backends serialize in-process
    /// instead of contending on — and deadlocking against — the same OS lock
    /// through separate instances.
    pub fn shared_for_directory(
        dir: &Path,
        timeout: Duration,
    ) -> Result<Arc<Self>, RepositoryLayoutError> {
        let key = canonical_lock_key(dir, Path::new("."))?;
        let mut registry = shared_lock_registry()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(existing) = registry.get(&key).and_then(Weak::upgrade) {
            return Ok(existing);
        }
        let lock = Self::for_directory(&key, timeout);
        registry.insert(key, Arc::downgrade(&lock));
        Ok(lock)
    }

    /// A process-local lock, serializing only the threads sharing this instance.
    ///
    /// For backends whose state lives in memory: there is no file to guard and no
    /// other process to guard it against, but apply-style sequences must still
    /// exclude concurrent writers within the process.
    pub fn in_process() -> Arc<Self> {
        Arc::new(Self {
            backing: None,
            predecessor: None,
            owner_wait_timeout: None,
            state: Mutex::new(LockState::default()),
            released: Condvar::new(),
        })
    }

    /// Path of the lock file or directory, or `None` for a process-local lock.
    pub fn path(&self) -> Option<&Path> {
        self.backing.as_ref().map(|(target, _)| target.path())
    }

    /// Acquire the lock, blocking until it is free, and hold it until the returned
    /// guard drops.
    ///
    /// Reentrant: a thread already inside an acquisition takes the lock again
    /// without retaking the file lock, so retained session control paths can
    /// reenter without self-deadlocking. A reentry first checks that the held
    /// file lock is still on the file at the lock path.
    ///
    /// # Errors
    ///
    /// Returns a [`RepositoryNotFoundError`] when the lock file's directory, or
    /// the locked directory, is absent, and a [`LockTimeout`] when the configured wait expires with the lock still
    /// held — by another thread of this process or by another process alike.
    /// That is the caller reporting itself still queued rather than the lock
    /// refusing it, so callers that must tell the two apart match it with
    /// [`is_lock_timeout`](super::lock::is_lock_timeout) and may wait again.
    /// The OS lock is held on the file or directory at the lock path when
    /// acquisition returns, or acquisition, outermost or reentrant, fails with
    /// [`LockFileReplaced`].
    pub fn acquire(self: &Arc<Self>) -> Result<RepoWriteGuard> {
        let predecessor_guard = self
            .predecessor
            .as_ref()
            .map(|predecessor| predecessor.acquire())
            .transpose()?
            .map(Box::new);
        let me = std::thread::current().id();
        let mut state = self.lock_state();

        if state.owner == Some(me) {
            if !state.is_current()? {
                return Err(LockFileReplaced {
                    path: self.path().map(Path::to_path_buf).unwrap_or_default(),
                }
                .into());
            }
            state.depth += 1;
            drop(state);
            return Ok(RepoWriteGuard {
                lock: Arc::clone(self),
                predecessor_guard,
            });
        }

        // Another thread of this process owns the lock: wait for it to release
        // rather than contending on the file lock, so ownership stays single. The
        // wait is bounded by the same timeout the file lock uses, so a crossed
        // acquisition order between two in-process sessions (e.g. the embedded
        // server holding two layouts whose worktree and data-parent locks invert)
        // fails with a timeout instead of hanging on an untimed condvar.
        // `owner_wait_timeout` and `backing` are set together, so the expired
        // wait reports the lock file a caller queued on either side would name.
        if let Some(((target, _), timeout)) = self.backing.as_ref().zip(self.owner_wait_timeout) {
            let expired = || LockTimeout {
                mode: LockMode::Exclusive,
                path: target.path().to_path_buf(),
                waited: timeout,
            };
            let deadline = Deadline::after(Instant::now(), timeout);
            while state.owner.is_some() {
                let Some(remaining) = deadline.remaining(Instant::now()) else {
                    state = self.wait_for_release(state);
                    continue;
                };
                if remaining.is_zero() {
                    return Err(expired().into());
                }
                let (next, result) = self
                    .released
                    .wait_timeout(state, remaining)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state = next;
                if result.timed_out() && state.owner.is_some() {
                    return Err(expired().into());
                }
            }
        } else {
            while state.owner.is_some() {
                state = self.wait_for_release(state);
            }
        }

        // Nobody owns the lock, so nobody will call `release` while we hold the
        // state mutex across the (possibly blocking) file-lock acquisition.
        if let Some((target, locker)) = &self.backing {
            // The lock never creates its directory: an absent data root is
            // created only by initialization's publisher.
            if let Some(directory) = target.directory().filter(|directory| !directory.is_dir()) {
                return Err(RepositoryNotFoundError::new(directory.display().to_string()).into());
            }
            state.file_guard = Some(target.lock(locker)?);
        }
        state.owner = Some(me);
        state.depth = 1;
        drop(state);

        Ok(RepoWriteGuard {
            lock: Arc::clone(self),
            predecessor_guard,
        })
    }

    /// Drop one nesting level, releasing the file lock at depth zero.
    fn release(&self) {
        let mut state = self.lock_state();
        state.depth = state.depth.saturating_sub(1);
        if state.depth == 0 {
            state.owner = None;
            state.file_guard = None; // drops the flock
            drop(state);
            self.released.notify_all();
        }
    }

    /// Wait, without a deadline, for the next release signal.
    fn wait_for_release<'a>(&self, state: MutexGuard<'a, LockState>) -> MutexGuard<'a, LockState> {
        self.released
            .wait(state)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The state mutex, recovering from a panic in a lock holder: the guard is
    /// released on unwind either way, and refusing to lock afterwards would wedge
    /// every writer in the process.
    fn lock_state(&self) -> MutexGuard<'_, LockState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// RAII guard for one acquisition of a [`RepoWriteLock`].
///
/// The lock is released when the outermost guard drops, including on unwind.
#[derive(Debug)]
#[must_use = "the repository write lock is released as soon as the guard drops"]
pub struct RepoWriteGuard {
    lock: Arc<RepoWriteLock>,
    predecessor_guard: Option<Box<RepoWriteGuard>>,
}

impl RepoWriteGuard {
    /// Whether this guard's file lock, and each predecessor's, is on the file
    /// now at its lock path (see [`LockGuard::is_current`]); a process-local
    /// lock holds no file and counts as current.
    ///
    /// # Errors
    ///
    /// Fails when a lock path cannot be reopened for a reason other than
    /// being absent.
    pub fn is_current(&self) -> Result<bool> {
        Ok(self.lock.lock_state().is_current()?
            && self
                .predecessor_guard
                .as_ref()
                .map_or(Ok(true), |predecessor| predecessor.is_current())?)
    }
}

impl Drop for RepoWriteGuard {
    fn drop(&mut self) {
        self.lock.release();
        // The predecessor guard is a field, so Rust drops it after this method
        // returns: repository first, bootstrap second.
        let _ = &self.predecessor_guard;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::contention_probe::{admitted_when_reached, Contenders};
    use crate::storage::lock::is_lock_timeout;
    use crate::storage::RepositoryNotFoundError;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tempfile::TempDir;

    #[test]
    fn test_nested_acquisition_on_one_thread_does_not_deadlock() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(200));

        let outer = lock.acquire().unwrap();
        let inner = lock.acquire().unwrap();
        let innermost = lock.acquire().unwrap();
        drop(innermost);
        drop(inner);
        drop(outer);

        // Fully released: a fresh instance over the same root can take it.
        let other = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(200));
        let _guard = other.acquire().unwrap();
    }

    #[test]
    fn test_file_lock_is_held_until_the_outermost_guard_drops() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(100));
        let other = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(100));

        let outer = lock.acquire().unwrap();
        let inner = lock.acquire().unwrap();
        drop(inner);

        // Inner release must NOT free the file lock for a separate instance.
        assert!(
            other.acquire().is_err(),
            "the file lock must survive an inner guard drop"
        );

        drop(outer);
        assert!(other.acquire().is_ok(), "outermost drop releases the lock");
    }

    #[test]
    fn test_second_thread_waits_for_the_holder() {
        let temp = TempDir::new().unwrap();
        // Shorter than the holder's critical section, so a contender that meets
        // the lock held is refused it and says so, rather than queueing silently.
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(1));

        let contenders = Contenders::new();
        let holder_released = Arc::new(AtomicBool::new(false));

        let guard = lock.acquire().unwrap();

        let waiter = {
            let lock = Arc::clone(&lock);
            let contenders = Arc::clone(&contenders);
            let holder_released = Arc::clone(&holder_released);
            std::thread::spawn(move || {
                // An expired wait says this thread was still queued, so it asks
                // again; the entry it eventually makes is the lock's answer.
                let _entered = admitted_when_reached(
                    &contenders,
                    "the repository write lock",
                    || lock.acquire(),
                    is_lock_timeout,
                )
                .unwrap();
                assert!(
                    holder_released.load(Ordering::SeqCst),
                    "a second thread must not enter while the lock is held"
                );
            })
        };

        // The contender has met the lock held, so the entry it makes next is one
        // the lock granted after the release below rather than one it raced.
        contenders.await_refusals(1);
        holder_released.store(true, Ordering::SeqCst);
        drop(guard);

        waiter.join().unwrap();
    }

    /// The waiter's contention is established, not timed: it sleeps only in
    /// the owner wait, so the holder releases once `/proc` reports it asleep.
    #[cfg(target_os = "linux")]
    #[test]
    fn test_acquire_unrepresentable_timeout_waits_for_the_holder_without_a_deadline() {
        use crate::storage::contention_probe::ProgressWatch;

        let temp = TempDir::new().unwrap();
        let lock =
            RepoWriteLock::for_storage_root(temp.path(), Duration::from_secs(i64::MAX as u64));
        let guard = lock.acquire().unwrap();

        let (tid_sender, tid) = std::sync::mpsc::channel();
        let waiter = {
            let lock = Arc::clone(&lock);
            std::thread::spawn(move || {
                tid_sender.send(nix::unistd::gettid()).unwrap();
                lock.acquire().map(drop)
            })
        };
        let tid = tid.recv().unwrap();
        let is_sleeping = || {
            std::fs::read_to_string(format!("/proc/self/task/{tid}/stat"))
                .ok()
                .and_then(|stat| Some(stat.rsplit_once(')')?.1.trim_start().starts_with('S')))
                .unwrap_or(false)
        };
        let mut watch = ProgressWatch::new();
        while !waiter.is_finished() && !is_sleeping() {
            watch.observe(false, |still| {
                format!("the waiter never queued in {still:?}")
            });
            std::thread::sleep(Duration::from_millis(1));
        }
        drop(guard);

        assert!(
            waiter
                .join()
                .expect("an unrepresentable timeout must not panic the waiter")
                .is_ok(),
            "a waiter without a deadline is admitted once the holder releases"
        );
    }

    #[test]
    fn test_in_process_lock_needs_no_files() {
        let lock = RepoWriteLock::in_process();
        assert!(lock.path().is_none());
        let outer = lock.acquire().unwrap();
        let inner = lock.acquire().unwrap();
        drop(inner);
        drop(outer);
        let _again = lock.acquire().unwrap();
    }

    #[test]
    fn test_acquire_over_absent_lock_directory_refuses_without_creating_it() {
        let temp = TempDir::new().unwrap();
        let data_root = temp.path().join(".jit");
        let locks = [
            RepoWriteLock::for_storage_root(&data_root, Duration::from_millis(100)),
            RepoWriteLock::for_directory(&data_root, Duration::from_millis(100)),
        ];

        for lock in locks {
            let error = lock.acquire().unwrap_err();
            assert!(
                error.downcast_ref::<RepositoryNotFoundError>().is_some(),
                "{error:#}"
            );
            assert!(!data_root.exists(), "acquisition created the data root");
        }
    }

    #[test]
    fn test_predecessor_is_held_until_dependent_guard_drops() {
        let temp = TempDir::new().unwrap();
        std::fs::create_dir(temp.path().join(".jit")).unwrap();
        let predecessor = RepoWriteLock::for_directory(temp.path(), Duration::from_millis(100));
        let dependent = RepoWriteLock::for_storage_root_after(
            temp.path().join(".jit"),
            Duration::from_millis(100),
            Some(Arc::clone(&predecessor)),
        );
        let competing_predecessor =
            RepoWriteLock::for_directory(temp.path(), Duration::from_millis(100));

        let guard = dependent.acquire().unwrap();
        let competing_repository =
            RepoWriteLock::for_storage_root(temp.path().join(".jit"), Duration::from_millis(100));
        assert!(
            competing_repository.acquire().is_err(),
            "dependent guard must hold its repository lock"
        );
        assert!(
            competing_predecessor.acquire().is_err(),
            "dependent guard must retain its predecessor"
        );
        drop(guard);
        assert!(competing_predecessor.acquire().is_ok());
    }

    #[test]
    fn test_crossed_in_process_acquisition_times_out_instead_of_hanging() {
        use std::sync::Barrier;

        let temp = TempDir::new().unwrap();
        let short = Duration::from_millis(200);
        // Two shared directory locks; the same instances are reused per path, so
        // two threads acquiring them in opposite order form an in-process AB-BA
        // cycle that an untimed owner-wait would hang on forever.
        let [dir_a, dir_b] = ["a", "b"].map(|name| temp.path().join(name));
        for dir in [&dir_a, &dir_b] {
            std::fs::create_dir(dir).unwrap();
        }
        let lock_a = RepoWriteLock::shared_for_directory(&dir_a, short).unwrap();
        let lock_b = RepoWriteLock::shared_for_directory(&dir_b, short).unwrap();
        let both_held = Arc::new(Barrier::new(2));

        let worker = {
            let a = Arc::clone(&lock_a);
            let b = Arc::clone(&lock_b);
            let both_held = Arc::clone(&both_held);
            std::thread::spawn(move || {
                let _held = a.acquire().unwrap();
                both_held.wait();
                b.acquire().is_err()
            })
        };

        let _held = lock_b.acquire().unwrap();
        both_held.wait();
        let main_timed_out = lock_a.acquire().is_err();
        let worker_timed_out = worker.join().unwrap();

        assert!(
            main_timed_out || worker_timed_out,
            "crossed in-process acquisition must fail with a timeout rather than hang"
        );
    }

    #[test]
    fn test_lock_released_when_holder_panics() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(500));

        let panicking = {
            let lock = Arc::clone(&lock);
            std::thread::spawn(move || {
                let _guard = lock.acquire().unwrap();
                panic!("holder panics with the guard alive");
            })
        };
        assert!(panicking.join().is_err());

        // Unwinding dropped the guard; the lock is usable again.
        let _guard = lock.acquire().unwrap();
    }

    /// The repository lock acquires through [`FileLocker`]'s identity check:
    /// a lock-file entry replaced before locking leaves the guard on the file
    /// now at the path.
    #[test]
    fn test_acquire_holds_the_current_lock_file_when_the_entry_is_replaced_before_locking() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(1));
        let lock_path = lock.path().unwrap().to_path_buf();
        let mut replaced = false;
        let hook = {
            let lock_path = lock_path.clone();
            move || {
                if !std::mem::replace(&mut replaced, true) {
                    std::fs::rename(&lock_path, lock_path.with_extension("displaced")).unwrap();
                    std::fs::write(&lock_path, b"").unwrap();
                }
            }
        };

        let _guard = crate::storage::lock::with_open_hook(hook, || lock.acquire()).unwrap();

        let other = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(1));
        assert!(
            other
                .acquire()
                .err()
                .is_some_and(|error| is_lock_timeout(&error)),
            "the file now at the lock path is held"
        );
    }

    /// Replace `lock`'s file with a new one at the same path, keeping the old.
    fn replace_lock_file(lock: &RepoWriteLock) {
        let path = lock.path().unwrap();
        std::fs::rename(path, path.with_extension("displaced")).unwrap();
        std::fs::write(path, b"").unwrap();
    }

    #[test]
    fn test_acquire_nested_fails_typed_when_the_held_lock_file_was_replaced() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(1));
        let _outer = lock.acquire().unwrap();
        replace_lock_file(&lock);

        let error = lock.acquire().unwrap_err();

        assert!(
            error.downcast_ref::<LockFileReplaced>().is_some(),
            "{error:#}"
        );
    }

    #[test]
    fn test_is_current_reports_replacement_of_the_held_lock_file() {
        let temp = TempDir::new().unwrap();
        let lock = RepoWriteLock::for_storage_root(temp.path(), Duration::from_millis(1));
        let guard = lock.acquire().unwrap();
        assert!(
            guard.is_current().unwrap(),
            "nothing has replaced the file yet"
        );

        replace_lock_file(&lock);

        assert!(!guard.is_current().unwrap());
    }
}
