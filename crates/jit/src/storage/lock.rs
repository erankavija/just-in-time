//! File locking for multi-agent safety
//!
//! This module provides cross-platform file locking using advisory locks
//! to prevent race conditions when multiple processes access `.jit/` concurrently.

use super::capability_fs::capability_metadata_identity;
use super::warnings::StorageWarning;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use fs4::fs_std::FileExt as Fs4FileExt;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The access a caller was waiting for when its lock wait expired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockMode {
    /// Sole access, held by one caller at a time.
    Exclusive,
    /// Read access, held by any number of callers at once.
    Shared,
}

impl std::fmt::Display for LockMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Exclusive => "exclusive",
            Self::Shared => "shared",
        })
    }
}

/// A lock wait that expired before the lock became available.
///
/// This says the caller was still queued when its wait ran out. It is not the
/// lock holder's answer, and it does not mean the resource was refused: a caller
/// that waits again may well be admitted. Code that must tell those apart —
/// "contention I have not cleared yet" from "the operation was rejected" —
/// matches on this type through [`is_lock_timeout`] rather than reading the
/// message, so the distinction survives any rewording.
#[derive(Debug, thiserror::Error)]
#[error("Lock timeout: could not acquire {mode} lock on {} after {waited:?}", path.display())]
pub struct LockTimeout {
    /// The access that was being waited for.
    pub mode: LockMode,
    /// The lock file or directory the caller was queued on.
    pub path: PathBuf,
    /// The wait that expired.
    pub waited: Duration,
}

/// True when `error`, or any cause beneath it, is a lock wait that expired
/// rather than an outcome the locked operation decided.
///
/// The whole cause chain is searched because a session-level failure carries
/// the timeout inside
/// [`RepositoryStateStoreError`](crate::storage::repository_state_store::RepositoryStateStoreError),
/// whose transparent variant hides the inner error from the chain.
pub fn is_lock_timeout(error: &anyhow::Error) -> bool {
    error.chain().any(is_lock_timeout_cause)
}

fn is_lock_timeout_cause(cause: &(dyn std::error::Error + 'static)) -> bool {
    use crate::storage::repository_state_store::RepositoryStateStoreError;
    cause.downcast_ref::<LockTimeout>().is_some()
        || matches!(
            cause.downcast_ref::<RepositoryStateStoreError>(),
            Some(RepositoryStateStoreError::Other(inner)) if is_lock_timeout(inner)
        )
}

/// The configured lock acquisition timeout: `JIT_LOCK_TIMEOUT` whole seconds
/// when set and valid, otherwise
/// [`LOCK_TIMEOUT_SECS`](crate::runtime_defaults::LOCK_TIMEOUT_SECS).
///
/// Every production lock resolves its wait here, so one setting governs the
/// repository lock chain, the shared `.jit` file locks, and claim
/// coordination. A caller that waits on a process performing its own recovery
/// (`commands::serve`'s startup bound) allows for this same wait.
pub fn configured_lock_timeout() -> Duration {
    std::env::var("JIT_LOCK_TIMEOUT")
        .ok()
        .and_then(|value| value.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or(Duration::from_secs(
            crate::runtime_defaults::LOCK_TIMEOUT_SECS,
        ))
}

/// Metadata for lock diagnostics
///
/// Written alongside lock files to enable diagnosis of stuck processes.
/// Only used when claim coordination is active.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockMetadata {
    /// Process ID of lock holder
    pub pid: u32,
    /// Agent identifier (e.g., "agent:copilot-1")
    pub agent_id: String,
    /// When the lock was acquired
    pub created_at: DateTime<Utc>,
    /// Last time the lock was updated
    pub last_updated: DateTime<Utc>,
}

/// Attempts an acquisition makes to lock the file currently at its path before
/// it fails with [`LockFileReplaced`].
const LOCK_FILE_ATTEMPTS: usize = 8;

/// A lock whose file is no longer the one at its lock path, through a replaced
/// entry or containing directory: an acquisition that met a replacement on
/// every attempt, or a reentry into a held lock whose file was replaced.
#[derive(Debug, thiserror::Error)]
#[error(
    "Lock path {} was replaced at its path, so a lock on the replaced target guards nothing",
    path.display()
)]
pub struct LockFileReplaced {
    /// The lock path whose file was replaced.
    pub path: PathBuf,
}

/// Opens the directory holding a dir-relative lock file, the same way on every
/// call, so a replaced directory is seen at its path.
pub(crate) type LockDirOpener = Arc<dyn Fn() -> Result<cap_std::fs::Dir> + Send + Sync>;

/// Opens a site's lock file for one attempt, with the directory a dir-relative
/// site opened it in; `None` for a shared request that proceeds without an OS
/// lock.
type OpenLockFile<'a> = &'a dyn Fn() -> Result<Option<(File, Option<cap_std::fs::Dir>)>>;

/// Where a lock file or directory lives; reopened the same way to compare
/// identities.
#[derive(Clone)]
enum LockSite {
    /// An ambient path to a lock file or directory, opened following links.
    Path(PathBuf),
    /// `path`'s leaf in the directory `open_dir` yields, opened without
    /// following a link; `path` names it in errors.
    In {
        open_dir: LockDirOpener,
        path: PathBuf,
    },
}

impl std::fmt::Debug for LockSite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path(path) => formatter.debug_tuple("Path").field(path).finish(),
            Self::In { path, .. } => formatter.debug_struct("In").field("path", path).finish(),
        }
    }
}

impl LockSite {
    fn path(&self) -> &Path {
        match self {
            Self::Path(path) | Self::In { path, .. } => path,
        }
    }

    fn leaf(path: &Path) -> Result<&Path> {
        path.file_name()
            .map(Path::new)
            .with_context(|| format!("{} names no lock file", path.display()))
    }

    /// Identity of the file now at this site, or `None` when nothing is there.
    fn current_identity(&self) -> Result<Option<String>> {
        let opened = match self {
            Self::Path(path) => File::open(path),
            Self::In { open_dir, path } => {
                let mut options = cap_std::fs::OpenOptions::new();
                options.read(true);
                options._cap_fs_ext_follow(cap_primitives::fs::FollowSymlinks::No);
                open_dir()?
                    .open_with(Self::leaf(path)?, &options)
                    .map(cap_std::fs::File::into_std)
            }
        };
        match opened {
            Ok(file) => file_identity(&file, self.path()).map(Some),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error)
                .with_context(|| format!("Failed to reopen lock file {}", self.path().display())),
        }
    }
}

/// The identity the capability layer records for a directory, of an open file.
fn file_identity(file: &File, path: &Path) -> Result<String> {
    cap_std::fs::Metadata::from_file(file)
        .map_err(anyhow::Error::from)
        .and_then(|metadata| Ok(capability_metadata_identity(&metadata)?))
        .with_context(|| format!("Failed to identify lock file {}", path.display()))
}

/// The locked file, its identity, and for a dir-relative site the directory
/// it was opened in.
#[derive(Debug)]
struct HeldFile {
    file: File,
    identity: String,
    dir: Option<cap_std::fs::Dir>,
}

/// Lock guard that releases the lock when dropped.
///
/// It records the identity of the file it locked, and acquisition returns it
/// only while that file is the one at its lock path (see
/// [`LockGuard::is_current`]). Optionally tracks lock metadata for diagnostics
/// when claim coordination is active.
#[derive(Debug)]
pub struct LockGuard {
    /// `None` for a shared request granted without an OS lock.
    held: Option<HeldFile>,
    site: LockSite,
    /// The metadata file beside the lock, in its held directory (if tracking
    /// enabled).
    meta: Option<(cap_std::fs::Dir, PathBuf)>,
}

impl LockGuard {
    /// Whether the file now at this guard's lock path, reopened the way it was
    /// acquired, is the file this guard holds locked. `false` when the entry or
    /// a containing directory was replaced, and for a guard holding no OS lock.
    ///
    /// # Errors
    ///
    /// Fails when the lock path cannot be reopened for a reason other than
    /// being absent.
    pub fn is_current(&self) -> Result<bool> {
        let Some(held) = &self.held else {
            return Ok(false);
        };
        Ok(self.site.current_identity()?.as_deref() == Some(held.identity.as_str()))
    }

    /// Get the path of the locked file
    #[cfg(test)]
    pub fn path(&self) -> &Path {
        self.site.path()
    }
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        if let Some(held) = self.held.as_ref() {
            let _ = Fs4FileExt::unlock(&held.file);
        }

        // Clean up metadata file if it exists
        if let Some((dir, leaf)) = self.meta.as_ref() {
            let _ = dir.remove_file(leaf);
        }
    }
}

#[cfg(test)]
thread_local! {
    static OPEN_HOOK: std::cell::RefCell<Option<Box<dyn FnMut()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `body` with `hook` called on this thread after each lock-file open and
/// before its lock is requested.
#[cfg(test)]
pub(in crate::storage) fn with_open_hook<R>(
    hook: impl FnMut() + 'static,
    body: impl FnOnce() -> R,
) -> R {
    OPEN_HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
    let result = body();
    OPEN_HOOK.with(|slot| slot.borrow_mut().take());
    result
}

#[cfg(test)]
fn run_open_hook() {
    // Taken out while it runs, so a hook that locks does not reenter itself.
    if let Some(mut hook) = OPEN_HOOK.with(|slot| slot.borrow_mut().take()) {
        hook();
        OPEN_HOOK.with(|slot| *slot.borrow_mut() = Some(hook));
    }
}

/// File locking abstraction for cross-platform safety
///
/// Uses advisory file locks (flock on Unix, LockFileEx on Windows) to coordinate
/// access between multiple processes. Locks are automatically released when the
/// `LockGuard` is dropped, ensuring cleanup even on panic.
#[derive(Debug, Clone)]
pub struct FileLocker {
    timeout: Duration,
    warnings: Arc<Mutex<Vec<StorageWarning>>>,
}

impl FileLocker {
    /// Create a new FileLocker with the specified timeout
    ///
    /// # Arguments
    ///
    /// * `timeout` - Maximum time to wait for lock acquisition
    pub fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            warnings: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Create a FileLocker that waits for [`configured_lock_timeout`].
    pub fn with_configured_timeout() -> Self {
        Self::new(configured_lock_timeout())
    }

    /// Return the non-fatal warnings recorded by this locker and its clones.
    pub fn warnings(&self) -> Vec<StorageWarning> {
        self.warnings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Acquire an exclusive (write) lock on the file
    ///
    /// This will block until the lock is acquired or the timeout expires.
    /// Only one process can hold an exclusive lock at a time, and exclusive
    /// locks block both readers and writers.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The file cannot be opened
    /// - The lock cannot be acquired within the timeout
    /// - The file at `path` was replaced on every attempt ([`LockFileReplaced`])
    pub fn lock_exclusive(&self, path: &Path) -> Result<LockGuard> {
        self.wait(
            LockSite::Path(path.to_path_buf()),
            LockMode::Exclusive,
            &|| self.open_or_create(path).map(|file| Some((file, None))),
        )
    }

    /// Acquire a shared (read) lock on the file
    ///
    /// Multiple processes can hold shared locks simultaneously, but shared
    /// locks block writers (exclusive locks).
    ///
    /// # Errors
    ///
    /// Returns an error if the lock cannot be acquired within the timeout, or
    /// the file at `path` was replaced on every attempt ([`LockFileReplaced`]).
    /// If the lock file cannot be created or opened for reading, the shared
    /// request succeeds without an OS lock and records a storage warning.
    pub fn lock_shared(&self, path: &Path) -> Result<LockGuard> {
        self.wait(
            LockSite::Path(path.to_path_buf()),
            LockMode::Shared,
            &|| Ok(self.open_for_shared(path).map(|file| (file, None))),
        )
    }

    /// Try to acquire an exclusive lock without blocking
    ///
    /// Returns `Ok(Some(guard))` if the lock was acquired immediately,
    /// `Ok(None)` if the lock is held by another process.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened, or was replaced on every
    /// attempt.
    #[cfg(any(test, feature = "test-support"))]
    pub fn try_lock_exclusive(&self, path: &Path) -> Result<Option<LockGuard>> {
        self.acquire(
            &LockSite::Path(path.to_path_buf()),
            LockMode::Exclusive,
            Duration::ZERO,
            &|| self.open_or_create(path).map(|file| Some((file, None))),
        )
    }

    /// Try to acquire a shared lock without blocking
    ///
    /// Returns `Ok(Some(guard))` if the lock was acquired immediately,
    /// `Ok(None)` if an exclusive lock is held by another process.
    ///
    /// # Errors
    ///
    /// Returns an error only if the OS reports an error while acquiring the
    /// lock. If the lock file cannot be created or opened for reading, this
    /// returns an unlocked guard and records a storage warning.
    #[cfg(test)]
    pub fn try_lock_shared(&self, path: &Path) -> Result<Option<LockGuard>> {
        self.acquire(
            &LockSite::Path(path.to_path_buf()),
            LockMode::Shared,
            Duration::ZERO,
            &|| Ok(self.open_for_shared(path).map(|file| (file, None))),
        )
    }

    /// Acquire a `mode` lock on the directory at `path` itself, opened
    /// read-only, so the lock creates nothing and needs no write access.
    ///
    /// The lock excludes exactly as a lock file's does, with the same identity
    /// guarantee: the guard holds the directory now at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` cannot be opened or is not a directory, the
    /// lock cannot be acquired within the timeout, or the directory at `path`
    /// was replaced on every attempt ([`LockFileReplaced`]).
    pub fn lock_directory(&self, path: &Path, mode: LockMode) -> Result<LockGuard> {
        self.wait(LockSite::Path(path.to_path_buf()), mode, &|| {
            open_directory(path).map(|dir| Some((dir, None)))
        })
    }

    /// Acquire an exclusive lock on `path`'s leaf in the directory `open_dir`
    /// yields, opening the leaf without following a link; `path` names it in
    /// errors. Each attempt, and [`LockGuard::is_current`], reopens the
    /// directory through `open_dir`.
    ///
    /// With `holder`, writes a `.lock.meta` file beside the lock the same way,
    /// carrying PID, holder and timestamps for diagnostics, and removes it
    /// through the directory when the lock is released.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The directory, the lock or the metadata leaf cannot be opened, or a
    ///   leaf is a link
    /// - The lock cannot be acquired within the timeout
    /// - The file at `path` was replaced on every attempt ([`LockFileReplaced`])
    /// - Metadata cannot be written
    pub(crate) fn lock_exclusive_in(
        &self,
        open_dir: LockDirOpener,
        path: &Path,
        holder: Option<&str>,
    ) -> Result<LockGuard> {
        let leaf = LockSite::leaf(path)?;
        let mut guard = self.wait(
            LockSite::In {
                open_dir: Arc::clone(&open_dir),
                path: path.to_path_buf(),
            },
            LockMode::Exclusive,
            &|| {
                let dir = open_dir()?;
                let file = open_in(&dir, leaf, false).with_context(|| {
                    format!("Failed to open file for locking: {}", path.display())
                })?;
                Ok(Some((file, Some(dir))))
            },
        )?;
        let dir = guard
            .held
            .as_ref()
            .and_then(|held| held.dir.as_ref())
            .map(cap_std::fs::Dir::try_clone)
            .transpose()?;
        guard.meta = holder
            .zip(dir)
            .map(|(agent_id, dir)| -> Result<_> {
                let meta_leaf = leaf.with_extension("lock.meta");
                let metadata = LockMetadata {
                    pid: std::process::id(),
                    agent_id: agent_id.to_string(),
                    created_at: Utc::now(),
                    last_updated: Utc::now(),
                };
                let bytes = serde_json::to_vec_pretty(&metadata)
                    .context("Failed to serialize lock metadata")?;
                std::io::Write::write_all(&mut open_in(&dir, &meta_leaf, true)?, &bytes)
                    .with_context(|| {
                        format!("Failed to write lock metadata beside {}", path.display())
                    })?;
                Ok((dir, meta_leaf))
            })
            .transpose()?;
        Ok(guard)
    }

    /// [`Self::acquire`] within this locker's timeout, reporting an expired
    /// wait as [`LockTimeout`].
    fn wait(&self, site: LockSite, mode: LockMode, open: OpenLockFile) -> Result<LockGuard> {
        self.acquire(&site, mode, self.timeout, open)?
            .ok_or_else(|| {
                LockTimeout {
                    mode,
                    path: site.path().to_path_buf(),
                    waited: self.timeout,
                }
                .into()
            })
    }

    /// Lock the file currently at `site`, opened by `open`, in `mode`, waiting
    /// up to `timeout`; `Ok(None)` when the wait expires.
    ///
    /// A lock taken on a file that is no longer the one at `site` guards
    /// nothing another caller can see, so it is released and the current file
    /// opened and locked instead, up to [`LOCK_FILE_ATTEMPTS`] times.
    fn acquire(
        &self,
        site: &LockSite,
        mode: LockMode,
        timeout: Duration,
        open: OpenLockFile,
    ) -> Result<Option<LockGuard>> {
        let start = Instant::now();
        for _ in 0..LOCK_FILE_ATTEMPTS {
            let Some((file, dir)) = open()? else {
                return Ok(Some(LockGuard {
                    held: None,
                    site: site.clone(),
                    meta: None,
                }));
            };
            #[cfg(test)]
            run_open_hook();
            if !self.poll_lock(&file, site.path(), mode, start, timeout)? {
                return Ok(None);
            }
            let identity = file_identity(&file, site.path())?;
            let guard = LockGuard {
                held: Some(HeldFile {
                    file,
                    identity,
                    dir,
                }),
                site: site.clone(),
                meta: None,
            };
            if guard.is_current()? {
                return Ok(Some(guard));
            }
        }
        Err(LockFileReplaced {
            path: site.path().to_path_buf(),
        }
        .into())
    }

    /// Poll for `mode` on `file` until it is granted (`true`) or `timeout`
    /// counted from `start` expires (`false`).
    fn poll_lock(
        &self,
        file: &File,
        path: &Path,
        mode: LockMode,
        start: Instant,
        timeout: Duration,
    ) -> Result<bool> {
        let poll_interval = Duration::from_millis(crate::runtime_defaults::LOCK_POLL_INTERVAL_MS);

        loop {
            match try_lock(file, mode) {
                Ok(true) => return Ok(true),
                Ok(false) if start.elapsed() >= timeout => return Ok(false),
                Ok(false) => std::thread::sleep(poll_interval),
                Err(e) => {
                    anyhow::bail!("IO error while trying to lock {}: {}", path.display(), e);
                }
            }
        }
    }

    /// Open file for locking, creating it if it doesn't exist
    fn open_or_create(&self, path: &Path) -> Result<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .with_context(|| format!("Failed to open file for locking: {}", path.display()))
    }

    /// Open a shared lock without making write access a prerequisite.
    fn open_for_shared(&self, path: &Path) -> Option<File> {
        if let Ok(file) = self.open_or_create(path) {
            return Some(file);
        }

        // A read-only open is enough for a shared `flock`, so a lock file this
        // caller may read but not write still yields real exclusion against a
        // writer. The descriptor has to name a regular file to mean that: a
        // directory opens for reading on Unix and accepts a lock that excludes
        // nobody, since a writer cannot open it at all.
        if let Ok(file) = OpenOptions::new().read(true).open(path) {
            if file.metadata().is_ok_and(|meta| meta.is_file()) {
                return Some(file);
            }
        }

        // A missing lock file that cannot be created leaves this reader with no
        // OS lock, but publication is still atomic: it observes a complete
        // previous or next version rather than torn bytes either way. Record the
        // degraded advisory protection through the storage warning channel.
        self.warnings
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(StorageWarning::SharedLockUnavailable {
                path: path.to_path_buf(),
            });
        None
    }
}

/// Open the directory at `path` read-only for locking.
fn open_directory(path: &Path) -> Result<File> {
    let context = || format!("Failed to open directory for locking: {}", path.display());
    let file = File::open(path).with_context(context)?;
    anyhow::ensure!(
        file.metadata().with_context(context)?.is_dir(),
        "{} is not a directory",
        path.display()
    );
    Ok(file)
}

/// Open `leaf` in `dir` read-write, creating it, without following a link.
fn open_in(dir: &cap_std::fs::Dir, leaf: &Path, truncate: bool) -> std::io::Result<File> {
    let mut options = cap_std::fs::OpenOptions::new();
    options
        .read(true)
        .write(true)
        .create(true)
        .truncate(truncate);
    options._cap_fs_ext_follow(cap_primitives::fs::FollowSymlinks::No);
    dir.open_with(leaf, &options)
        .map(cap_std::fs::File::into_std)
}

/// One non-blocking attempt at `mode`; `Ok(false)` means another holder blocks it.
fn try_lock(file: &File, mode: LockMode) -> std::io::Result<bool> {
    match mode {
        LockMode::Exclusive => Fs4FileExt::try_lock_exclusive(file),
        LockMode::Shared => Fs4FileExt::try_lock_shared(file),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::contention_probe::{admitted_when_reached, Contenders};
    use crate::storage::StorageWarning;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;
    use tempfile::TempDir;

    #[test]
    fn test_exclusive_lock_acquired() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");

        let locker = FileLocker::new(Duration::from_millis(100));
        let guard = locker.lock_exclusive(&file_path).unwrap();

        assert_eq!(guard.path(), file_path);
    }

    #[test]
    fn test_shared_lock_acquired() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");

        let locker = FileLocker::new(Duration::from_millis(100));
        let _guard = locker.lock_shared(&file_path).unwrap();
    }

    #[test]
    fn test_try_lock_non_blocking() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");

        let locker = FileLocker::new(Duration::from_millis(100));

        // First try should succeed
        let guard = locker.try_lock_exclusive(&file_path).unwrap();
        assert!(guard.is_some());

        // Second try should fail (lock held)
        let result = locker.try_lock_exclusive(&file_path).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_lock_released_on_drop() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");

        let locker = FileLocker::new(Duration::from_millis(100));

        {
            let _guard = locker.lock_exclusive(&file_path).unwrap();
            // Lock held here
        } // Lock dropped and released

        // Should be able to acquire lock again
        let _guard2 = locker.lock_exclusive(&file_path).unwrap();
    }

    /// While one caller holds the exclusive lock, every other caller that asks
    /// for it is refused.
    ///
    /// The test thread takes the lock itself, so the hold is read off the
    /// lock's own answer rather than assumed of a thread the host may not have
    /// scheduled. It releases only once every contender has recorded its
    /// refusal, so the refusals cannot invert into grants by the hold ending
    /// before a contender asked.
    /// Shorter than any hold these tests take, so a contender that meets the
    /// lock held is refused it and says so.
    const EXPIRING_LOCK_WAIT: Duration = Duration::from_millis(1);

    #[test]
    fn test_lock_exclusive_refuses_every_contender_that_asks_while_the_lock_is_held() {
        const CONTENDER_COUNT: usize = 4;

        let temp_dir = TempDir::new().unwrap();
        let file_path = Arc::new(temp_dir.path().join("test.lock"));
        let contenders = Contenders::new();

        let held = FileLocker::new(EXPIRING_LOCK_WAIT)
            .try_lock_exclusive(&file_path)
            .unwrap()
            .expect("no contender has started yet, so the lock is free");

        let asking = (0..CONTENDER_COUNT)
            .map(|_| {
                let file_path = Arc::clone(&file_path);
                let contenders = Arc::clone(&contenders);
                thread::spawn(move || {
                    // The hold outlives this wait by construction, so the
                    // wait's length decides how soon this contender reports,
                    // not what it reports.
                    let outcome = FileLocker::new(EXPIRING_LOCK_WAIT).lock_exclusive(&file_path);
                    if outcome.as_ref().err().is_some_and(is_lock_timeout) {
                        contenders.record_refusal();
                    } else {
                        // Anything that is not an expired wait is the lock
                        // deciding: this contender reached the critical
                        // section. Recorded so a lock that lets it through
                        // while the hold is live is reported by the wait below
                        // rather than waited out.
                        contenders.record_admission();
                    }
                    outcome.map(drop)
                })
            })
            .collect::<Vec<_>>();

        contenders.await_refusals(CONTENDER_COUNT);
        drop(held);

        let outcomes = asking
            .into_iter()
            .map(|contender| contender.join().unwrap())
            .collect::<Vec<_>>();

        assert!(
            outcomes
                .iter()
                .all(|outcome| outcome.as_ref().err().is_some_and(is_lock_timeout)),
            "every contender that asked while the lock was held was refused it, \
             and reports an expired wait rather than an outcome of its own: \
             {outcomes:?}"
        );
        assert!(
            FileLocker::new(EXPIRING_LOCK_WAIT)
                .try_lock_exclusive(&file_path)
                .unwrap()
                .is_some(),
            "the same lock is granted once the hold is released, so the hold is \
             what refused the contenders"
        );
    }

    /// Contenders that keep asking until the lock lets them through never hold
    /// it together: the number inside the critical section at once peaks at
    /// one.
    ///
    /// Every fact the verdict rests on is one the callers observed of
    /// themselves. An expired wait is put back to the lock rather than read as
    /// its answer, so a contender the host was slow to schedule changes how
    /// many times it asks and nothing about the outcome.
    #[test]
    fn test_lock_exclusive_grants_the_lock_to_one_contender_at_a_time() {
        const CONTENDER_COUNT: usize = 8;
        let temp_dir = TempDir::new().unwrap();
        let file_path = Arc::new(temp_dir.path().join("test.lock"));
        let contenders = Contenders::new();
        // Contenders inside the critical section, and the most ever seen there
        // together. A peak above one is two callers writing at once.
        let holding = Arc::new(AtomicUsize::new(0));
        let peak_holding = Arc::new(AtomicUsize::new(0));

        // Held until every contender has been refused it, so all of them are
        // queued before any is admitted. Without that, a host free to run the
        // contenders one after another would hold the peak at one whether the
        // lock excludes or not, and the assertion below would pass a lock that
        // does not.
        let held = FileLocker::new(EXPIRING_LOCK_WAIT)
            .try_lock_exclusive(&file_path)
            .unwrap()
            .expect("no contender has started yet, so the lock is free");

        let asking = (0..CONTENDER_COUNT)
            .map(|_| {
                let file_path = Arc::clone(&file_path);
                let contenders = Arc::clone(&contenders);
                let holding = Arc::clone(&holding);
                let peak_holding = Arc::clone(&peak_holding);
                thread::spawn(move || {
                    let locker = FileLocker::new(EXPIRING_LOCK_WAIT);
                    let guard = admitted_when_reached(
                        &contenders,
                        "the exclusive file lock",
                        || locker.lock_exclusive(&file_path),
                        is_lock_timeout,
                    )
                    .expect("an expired wait is asked again, so the lock answers every contender");
                    let now_holding = holding.fetch_add(1, Ordering::SeqCst) + 1;
                    peak_holding.fetch_max(now_holding, Ordering::SeqCst);
                    // The exclusion itself, asked of the lock while this
                    // contender holds it. A peak of one cannot establish it —
                    // a host free to run admitted contenders one after another
                    // observes a peak of one whether the lock excludes or not —
                    // so the holder asks directly instead, and gets an answer
                    // that does not depend on anyone else being scheduled.
                    let while_held = FileLocker::new(EXPIRING_LOCK_WAIT)
                        .try_lock_exclusive(&file_path)
                        .expect("asking whether the lock is free is not an error");
                    assert!(
                        while_held.is_none(),
                        "the lock this contender holds is granted to a second \
                         caller, so it excludes nobody"
                    );
                    holding.fetch_sub(1, Ordering::SeqCst);
                    drop(guard);
                })
            })
            .collect::<Vec<_>>();

        contenders.await_refusals(CONTENDER_COUNT);
        drop(held);

        asking
            .into_iter()
            .for_each(|contender| contender.join().unwrap());

        assert_eq!(
            peak_holding.load(Ordering::SeqCst),
            1,
            "the exclusive lock is held by one contender at a time"
        );
        assert_eq!(
            holding.load(Ordering::SeqCst),
            0,
            "every contender left the critical section it entered"
        );
        assert_eq!(
            contenders.admitted_count(),
            CONTENDER_COUNT,
            "the lock admitted every contender"
        );
    }

    /// Releasing the exclusive hold before the final acquisition proves the
    /// earlier refusals came from that hold rather than from the lock file.
    #[test]
    fn test_lock_shared_is_refused_while_the_exclusive_lock_is_held() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");
        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);

        let held = locker
            .try_lock_exclusive(&file_path)
            .unwrap()
            .expect("the exclusive lock must report that it was acquired");

        let shared_try = locker.try_lock_shared(&file_path).unwrap();
        assert!(
            shared_try.is_none(),
            "a shared lock request is refused while the exclusive lock is held"
        );

        let shared_wait = locker.lock_shared(&file_path);
        assert!(
            shared_wait.as_ref().err().is_some_and(is_lock_timeout),
            "a shared lock wait expires while the exclusive lock is held"
        );

        drop(held);

        assert!(
            locker.try_lock_shared(&file_path).unwrap().is_some(),
            "a shared lock succeeds after the exclusive lock is released"
        );
    }

    fn write_is_denied(path: &Path) -> bool {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .is_err()
    }

    fn assert_write_is_denied(path: &Path) {
        assert!(
            write_is_denied(path),
            "required precondition not established: this process can open lock path {} for writing",
            path.display()
        );
    }

    #[test]
    fn test_lock_shared_is_granted_when_the_lock_file_cannot_be_opened_for_writing() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("read-only.lock");
        std::fs::write(&file_path, b"").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file_path, std::fs::Permissions::from_mode(0o444)).unwrap();
        }

        assert_write_is_denied(&file_path);

        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);
        let guard = locker.lock_shared(&file_path).unwrap();

        assert_eq!(guard.path(), file_path);
        assert!(locker.warnings().is_empty());
    }

    /// A lock path occupied by a directory holds no lock, and says so.
    ///
    /// A directory opens for reading on Unix, so the read-only fallback would
    /// otherwise report a guard that excludes nobody: a writer cannot open that
    /// path at all, so there is no holder for the shared side to be excluded
    /// by. The reader proceeds — publication is atomic either way — and the
    /// warning records that it did so unprotected.
    #[test]
    fn test_lock_shared_takes_no_os_lock_when_the_lock_path_is_not_a_regular_file() {
        let temp_dir = TempDir::new().unwrap();
        let lock_path = temp_dir.path().join("occupied.lock");
        std::fs::create_dir(&lock_path).unwrap();

        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);
        let guard = locker.lock_shared(&lock_path).unwrap();

        assert_eq!(guard.path(), lock_path);
        assert!(
            locker.warnings().iter().any(|warning| matches!(
                warning,
                StorageWarning::SharedLockUnavailable { path } if path == &lock_path
            )),
            "a shared read over a lock path that is no regular file records that it holds no lock"
        );
    }

    #[test]
    fn test_lock_shared_is_granted_when_the_lock_file_cannot_be_created() {
        let temp_dir = TempDir::new().unwrap();
        let denied_dir = temp_dir.path().join("denied");
        std::fs::create_dir(&denied_dir).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&denied_dir, std::fs::Permissions::from_mode(0o500)).unwrap();
        }

        let file_path = denied_dir.join("missing.lock");
        assert_write_is_denied(&file_path);

        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);
        let guard = locker.lock_shared(&file_path).unwrap();

        assert_eq!(guard.path(), file_path);
        assert!(
            locker.warnings().iter().any(|warning| matches!(
                warning,
                StorageWarning::SharedLockUnavailable { path } if path == &file_path
            )),
            "a shared read with no lock file must record its advisory warning"
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&denied_dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        }

        assert!(
            locker.try_lock_exclusive(&file_path).unwrap().is_some(),
            "the shared fallback must not have retained an OS lock on an absent file"
        );
    }

    #[test]
    fn test_lock_exclusive_fails_when_it_cannot_open_its_lock_file() {
        let temp_dir = TempDir::new().unwrap();
        let denied_dir = temp_dir.path().join("denied");
        std::fs::create_dir(&denied_dir).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&denied_dir, std::fs::Permissions::from_mode(0o500)).unwrap();
        }

        let file_path = denied_dir.join("missing.lock");
        assert_write_is_denied(&file_path);

        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);

        assert!(
            locker.lock_exclusive(&file_path).is_err(),
            "exclusive acquisition must still fail when it cannot create its lock file"
        );
    }

    #[test]
    fn test_lock_shared_is_refused_while_the_exclusive_lock_is_held_when_only_read_open_is_possible(
    ) {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("read-only.lock");
        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);
        let held = locker
            .try_lock_exclusive(&file_path)
            .unwrap()
            .expect("the exclusive lock must report that it was acquired");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file_path, std::fs::Permissions::from_mode(0o444)).unwrap();
        }

        assert_write_is_denied(&file_path);

        let shared_try = FileLocker::new(EXPIRING_LOCK_WAIT)
            .try_lock_shared(&file_path)
            .unwrap();
        assert!(
            shared_try.is_none(),
            "a read-only-open shared request is refused while the exclusive lock is held"
        );

        drop(held);
    }

    /// Shared holds coexist: while one is live the lock grants a second, and
    /// the exclusive lock is refused until the last of them is released.
    ///
    /// Every fact is asked of the lock by a caller that already holds it, so a
    /// host that runs the requests one after another proves the property as
    /// well as one that interleaves them. The exclusive requests are what
    /// separate a shared lock from no lock at all: an implementation that
    /// granted every request would satisfy the two shared grants alone.
    #[test]
    fn test_lock_shared_is_granted_to_a_second_caller_while_a_shared_hold_is_live() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");
        let locker = FileLocker::new(EXPIRING_LOCK_WAIT);

        let first = locker
            .try_lock_shared(&file_path)
            .unwrap()
            .expect("nobody holds the lock yet, so the shared lock is free");
        let second = locker
            .try_lock_shared(&file_path)
            .unwrap()
            .expect("a live shared hold does not exclude a second shared caller");

        assert!(
            locker.try_lock_exclusive(&file_path).unwrap().is_none(),
            "the exclusive lock is granted while two shared holds are live, so \
             those holds exclude nobody"
        );

        drop(first);
        assert!(
            locker.try_lock_exclusive(&file_path).unwrap().is_none(),
            "the exclusive lock is granted while one shared hold remains, so the \
             refusal above came from the released hold alone"
        );

        drop(second);
        assert!(
            locker.try_lock_shared(&file_path).unwrap().is_some(),
            "the shared lock is refused after every hold on it was released"
        );
        assert!(
            locker.try_lock_exclusive(&file_path).unwrap().is_some(),
            "the exclusive lock is still refused after the last shared hold was \
             released, so something other than those holds refuses it"
        );
    }

    /// Opens `dir` ambiently on every call.
    fn ambient_opener(dir: &Path) -> LockDirOpener {
        let dir = dir.to_path_buf();
        Arc::new(move || {
            Ok(cap_std::fs::Dir::open_ambient_dir(
                &dir,
                cap_std::ambient_authority(),
            )?)
        })
    }

    #[test]
    fn test_lock_with_metadata_writes_meta_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");

        let locker = FileLocker::new(Duration::from_millis(100));
        let _guard = locker
            .lock_exclusive_in(
                ambient_opener(temp_dir.path()),
                &file_path,
                Some("agent:test-1"),
            )
            .unwrap();

        // Metadata file should exist
        let meta_path = file_path.with_extension("lock.meta");
        assert!(meta_path.exists(), "Metadata file should exist");

        // Verify metadata content
        let content = std::fs::read_to_string(&meta_path).unwrap();
        let metadata: LockMetadata = serde_json::from_str(&content).unwrap();

        assert_eq!(metadata.agent_id, "agent:test-1");
        assert_eq!(metadata.pid, std::process::id());
    }

    #[test]
    fn test_lock_with_metadata_cleans_up_on_drop() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.lock");
        let meta_path = file_path.with_extension("lock.meta");

        let locker = FileLocker::new(Duration::from_millis(100));

        {
            let _guard = locker
                .lock_exclusive_in(
                    ambient_opener(temp_dir.path()),
                    &file_path,
                    Some("agent:test-1"),
                )
                .unwrap();
            assert!(meta_path.exists(), "Metadata should exist while locked");
        } // Lock dropped

        // Metadata should be cleaned up
        assert!(
            !meta_path.exists(),
            "Metadata file should be removed on lock release"
        );
    }

    /// Whether some caller other than the guard's holder can lock `path`.
    fn is_free(path: &Path) -> bool {
        FileLocker::new(EXPIRING_LOCK_WAIT)
            .try_lock_exclusive(path)
            .unwrap()
            .is_some()
    }

    /// A hook that runs `step` on its first call only and counts every call.
    fn once(step: impl FnOnce() + 'static) -> (impl FnMut() + 'static, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let mut step = Some(step);
        let hook = move || {
            counted.fetch_add(1, Ordering::SeqCst);
            if let Some(step) = step.take() {
                step();
            }
        };
        (hook, calls)
    }

    #[test]
    fn test_lock_exclusive_relocks_the_current_file_when_the_entry_is_replaced_before_locking() {
        let temp_dir = TempDir::new().unwrap();
        let lock_path = temp_dir.path().join("test.lock");
        let displaced = temp_dir.path().join("displaced.lock");
        let (hook, opens) = once({
            let (lock_path, displaced) = (lock_path.clone(), displaced.clone());
            move || {
                std::fs::rename(&lock_path, &displaced).unwrap();
                std::fs::write(&lock_path, b"").unwrap();
            }
        });

        let guard = with_open_hook(hook, || {
            FileLocker::new(EXPIRING_LOCK_WAIT).lock_exclusive(&lock_path)
        })
        .unwrap();

        assert_eq!(
            opens.load(Ordering::SeqCst),
            2,
            "acquisition reopened the lock path"
        );
        assert!(guard.is_current().unwrap());
        assert!(
            !is_free(&lock_path),
            "the file now at the lock path is held"
        );
        assert!(is_free(&displaced), "the detached file is not held");
    }

    #[test]
    fn test_lock_exclusive_relocks_the_current_file_when_the_entry_goes_a_to_b_to_a() {
        let temp_dir = TempDir::new().unwrap();
        let lock_path = temp_dir.path().join("test.lock");
        let saved_a = temp_dir.path().join("a.lock");
        let saved_b = temp_dir.path().join("b.lock");
        // A is swapped out for B before the open, so the open reaches B.
        std::fs::write(&saved_a, b"").unwrap();
        std::fs::write(&lock_path, b"").unwrap();
        let (hook, opens) = once({
            let (lock_path, saved_a, saved_b) =
                (lock_path.clone(), saved_a.clone(), saved_b.clone());
            move || {
                std::fs::rename(&lock_path, &saved_b).unwrap();
                std::fs::rename(&saved_a, &lock_path).unwrap();
            }
        });

        let guard = with_open_hook(hook, || {
            FileLocker::new(EXPIRING_LOCK_WAIT).lock_exclusive(&lock_path)
        })
        .unwrap();

        assert_eq!(
            opens.load(Ordering::SeqCst),
            2,
            "acquisition reopened the lock path"
        );
        assert!(guard.is_current().unwrap());
        assert!(!is_free(&lock_path), "A, back at the lock path, is held");
        assert!(is_free(&saved_b), "B, the file first opened, is not held");
    }

    #[test]
    fn test_lock_exclusive_in_relocks_the_current_file_when_its_directory_is_replaced() {
        let temp_dir = TempDir::new().unwrap();
        let locks = temp_dir.path().join("locks");
        let displaced = temp_dir.path().join("displaced");
        std::fs::create_dir(&locks).unwrap();
        let lock_path = locks.join("test.lock");
        let (hook, _) = once({
            let (locks, displaced) = (locks.clone(), displaced.clone());
            move || {
                std::fs::rename(&locks, &displaced).unwrap();
                std::fs::create_dir(&locks).unwrap();
            }
        });

        let guard = with_open_hook(hook, || {
            FileLocker::new(EXPIRING_LOCK_WAIT).lock_exclusive_in(
                ambient_opener(&locks),
                &lock_path,
                None,
            )
        })
        .unwrap();

        assert!(guard.is_current().unwrap());
        assert!(
            !is_free(&lock_path),
            "the file in the current directory is held"
        );
        assert!(
            is_free(&displaced.join("test.lock")),
            "the file in the replaced directory is not held"
        );
    }

    #[test]
    fn test_lock_exclusive_fails_typed_when_the_entry_is_replaced_on_every_attempt() {
        let temp_dir = TempDir::new().unwrap();
        let lock_path = temp_dir.path().join("test.lock");
        let opens = Arc::new(AtomicUsize::new(0));
        let hook = {
            let (lock_path, opens) = (lock_path.clone(), Arc::clone(&opens));
            move || {
                opens.fetch_add(1, Ordering::SeqCst);
                std::fs::remove_file(&lock_path).unwrap();
                std::fs::write(&lock_path, b"").unwrap();
            }
        };

        let error = with_open_hook(hook, || {
            FileLocker::new(EXPIRING_LOCK_WAIT).lock_exclusive(&lock_path)
        })
        .unwrap_err();

        assert!(
            error.downcast_ref::<LockFileReplaced>().is_some(),
            "{error:#}"
        );
        assert_eq!(opens.load(Ordering::SeqCst), LOCK_FILE_ATTEMPTS);
        assert!(is_free(&lock_path), "the failed acquisition holds nothing");
    }

    #[test]
    fn test_is_current_reports_a_lock_file_replaced_after_acquisition() {
        let temp_dir = TempDir::new().unwrap();
        let lock_path = temp_dir.path().join("test.lock");
        let guard = FileLocker::new(EXPIRING_LOCK_WAIT)
            .lock_exclusive(&lock_path)
            .unwrap();
        assert!(
            guard.is_current().unwrap(),
            "nothing has replaced the file yet"
        );

        std::fs::rename(&lock_path, temp_dir.path().join("displaced.lock")).unwrap();
        std::fs::write(&lock_path, b"").unwrap();

        assert!(!guard.is_current().unwrap());
    }

    /// Whether a caller with its own open file description can take an
    /// exclusive lock on the directory at `path` right now.
    fn is_directory_free(path: &Path) -> bool {
        FileLocker::new(EXPIRING_LOCK_WAIT)
            .lock_directory(path, LockMode::Exclusive)
            .is_ok()
    }

    /// Each locker opens its own descriptor, so the refusals below come from
    /// the OS lock on the directory rather than from shared in-process state.
    #[test]
    fn test_lock_directory_excludes_an_independent_locker_while_held_exclusively() {
        let temp_dir = TempDir::new().unwrap();
        let held = FileLocker::new(EXPIRING_LOCK_WAIT)
            .lock_directory(temp_dir.path(), LockMode::Exclusive)
            .unwrap();

        let contender = FileLocker::new(EXPIRING_LOCK_WAIT);
        for mode in [LockMode::Exclusive, LockMode::Shared] {
            assert!(
                contender
                    .lock_directory(temp_dir.path(), mode)
                    .err()
                    .is_some_and(|error| is_lock_timeout(&error)),
                "a {mode} request is refused while the directory is held exclusively"
            );
        }

        drop(held);
        assert!(contender
            .lock_directory(temp_dir.path(), LockMode::Exclusive)
            .is_ok());
    }

    #[test]
    fn test_lock_directory_grants_shared_holds_together_and_refuses_exclusive_while_any_is_live() {
        let temp_dir = TempDir::new().unwrap();
        let shared = |_| {
            FileLocker::new(EXPIRING_LOCK_WAIT)
                .lock_directory(temp_dir.path(), LockMode::Shared)
                .unwrap()
        };
        let holds: Vec<_> = (0..2).map(shared).collect();

        assert!(
            !is_directory_free(temp_dir.path()),
            "an exclusive request is refused while shared holds are live"
        );
        drop(holds);
        assert!(is_directory_free(temp_dir.path()));
    }

    /// The lock opens the directory read-only, so it adds no entry and needs
    /// no write access to it.
    #[test]
    fn test_lock_directory_creates_nothing_in_a_directory_it_cannot_write() {
        use std::os::unix::fs::PermissionsExt;

        let temp_dir = TempDir::new().unwrap();
        let locked = temp_dir.path().join("read-only");
        std::fs::create_dir(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
        assert_write_is_denied(&locked.join("probe"));

        for mode in [LockMode::Exclusive, LockMode::Shared] {
            let guard = FileLocker::new(EXPIRING_LOCK_WAIT)
                .lock_directory(&locked, mode)
                .unwrap();
            assert!(guard.is_current().unwrap(), "{mode}");
        }
        assert_eq!(std::fs::read_dir(&locked).unwrap().count(), 0);
    }

    #[test]
    fn test_lock_directory_fails_when_the_path_is_not_a_directory() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("plain");
        std::fs::write(&file_path, b"").unwrap();

        let error = FileLocker::new(EXPIRING_LOCK_WAIT)
            .lock_directory(&file_path, LockMode::Exclusive)
            .unwrap_err();

        assert!(!is_lock_timeout(&error), "{error:#}");
    }

    #[test]
    fn test_lock_directory_relocks_the_current_directory_when_it_is_replaced_before_locking() {
        let temp_dir = TempDir::new().unwrap();
        let locked = temp_dir.path().join("locked");
        let displaced = temp_dir.path().join("displaced");
        std::fs::create_dir(&locked).unwrap();
        let (hook, opens) = once({
            let (locked, displaced) = (locked.clone(), displaced.clone());
            move || {
                std::fs::rename(&locked, &displaced).unwrap();
                std::fs::create_dir(&locked).unwrap();
            }
        });

        let guard = with_open_hook(hook, || {
            FileLocker::new(EXPIRING_LOCK_WAIT).lock_directory(&locked, LockMode::Exclusive)
        })
        .unwrap();

        assert_eq!(
            opens.load(Ordering::SeqCst),
            2,
            "acquisition reopened the path"
        );
        assert!(guard.is_current().unwrap());
        assert!(
            !is_directory_free(&locked),
            "the directory now at the path is held"
        );
        assert!(
            is_directory_free(&displaced),
            "the detached directory is not held"
        );
    }
}
