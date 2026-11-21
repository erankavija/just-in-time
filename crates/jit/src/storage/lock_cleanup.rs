//! Stale lock cleanup for recovery
//!
//! Clears the metadata of control-plane locks no process holds; lock files
//! keep their inodes. Only activates when worktree/claim features are in use.

use crate::storage::worktree_paths::WorktreePaths;
use crate::storage::StorageWarning;
use anyhow::Result;
use cap_std::fs::{Dir, OpenOptions};
use std::path::Path;

/// Remove stale locks from the `locks/` directory of `paths`' control plane; an
/// absent directory holds no stale lock.
///
/// # Errors
///
/// The directory cannot be opened, such as through a linked `control/`, or
/// read.
pub fn cleanup_stale_control_locks(paths: &WorktreePaths) -> Result<Vec<StorageWarning>> {
    let lock_dir = paths.shared_jit.join("locks");
    if super::atomic_write::is_absent(&lock_dir)? {
        return Ok(Vec::new());
    }
    let held = super::atomic_write::open_control_dir(paths, &lock_dir, false)?;
    cleanup_stale_locks(&held, &lock_dir)
}

/// Clear stale lock metadata in the held directory `dir`, at `lock_dir`,
/// opening every entry without following a link.
///
/// A lock file is never unlinked or replaced: a claimant that opened it before
/// a removal and one that created it after would lock different inodes and
/// both enter the critical section. A lock no process holds has its `.meta`
/// cleared under the acquired lock; a held lock is left in place, and one
/// whose metadata is older than an hour is reported.
///
/// # Returns
///
/// The non-fatal [`StorageWarning`]s observed during cleanup (metadata
/// cleared, long-lived locks left in place). The caller's output layer decides
/// whether and how to render them; this function never writes to stderr
/// itself.
///
/// # Errors
///
/// Returns error if the lock directory cannot be read
pub(in crate::storage) fn cleanup_stale_locks(
    dir: &Dir,
    lock_dir: &Path,
) -> Result<Vec<StorageWarning>> {
    use crate::storage::lock::LockMetadata;
    use chrono::Utc;
    use fs4::fs_std::FileExt;

    let open = |leaf: &Path, write: bool| {
        let mut options = OpenOptions::new();
        options.read(!write).write(write);
        options._cap_fs_ext_follow(cap_primitives::fs::FollowSymlinks::No);
        dir.open_with(leaf, &options)
            .map(cap_std::fs::File::into_std)
    };
    let mut warnings = Vec::new();
    for entry in dir.entries()? {
        let entry = entry?;
        let leaf = std::path::PathBuf::from(entry.file_name());
        if leaf.extension().is_none_or(|ext| ext != "lock") || !entry.file_type()?.is_file() {
            continue;
        }
        let path = lock_dir.join(&leaf);
        let metadata_leaf = leaf.with_extension("lock.meta");

        let Ok(file) = open(&leaf, true) else {
            continue;
        };
        if file.try_lock_exclusive().unwrap_or(false) {
            // Holders write metadata only under the lock, so `file` keeps
            // this removal from racing a new holder's write.
            if dir.remove_file(&metadata_leaf).is_ok() {
                warnings.push(StorageWarning::StaleLockMetadataCleared { path });
            }
            continue;
        }
        let Some(meta) = open(&metadata_leaf, false)
            .and_then(std::io::read_to_string)
            .ok()
            .and_then(|json| serde_json::from_str::<LockMetadata>(&json).ok())
        else {
            continue;
        };
        let age = Utc::now().signed_duration_since(meta.created_at);
        if age.num_seconds() > 3600 {
            warnings.push(StorageWarning::LockVeryOld {
                path,
                age_secs: age.num_seconds(),
                pid: meta.pid,
                agent_id: meta.agent_id.clone(),
            });
        }
    }

    Ok(warnings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs4::fs_std::FileExt;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn held(dir: &Path) -> Dir {
        Dir::open_ambient_dir(dir, cap_std::ambient_authority()).unwrap()
    }

    /// A `locks/` directory holding an empty `test.lock`, with its path.
    fn lock_fixture() -> (TempDir, PathBuf, PathBuf) {
        let temp_dir = TempDir::new().unwrap();
        let lock_dir = temp_dir.path().join("locks");
        std::fs::create_dir(&lock_dir).unwrap();
        let lock_path = lock_dir.join("test.lock");
        std::fs::write(&lock_path, "").unwrap();
        (temp_dir, lock_dir, lock_path)
    }

    /// Write `.lock.meta` beside `lock_path`, naming `pid` as holder since
    /// `created_at`; returns its path.
    fn plant_metadata(
        lock_path: &Path,
        pid: u32,
        created_at: chrono::DateTime<chrono::Utc>,
    ) -> PathBuf {
        let meta_path = lock_path.with_extension("lock.meta");
        let metadata = crate::storage::lock::LockMetadata {
            pid,
            agent_id: "agent:test".to_string(),
            created_at,
            last_updated: created_at,
        };
        std::fs::write(&meta_path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        meta_path
    }

    fn open_lock(path: &Path) -> std::fs::File {
        std::fs::OpenOptions::new().write(true).open(path).unwrap()
    }

    #[test]
    fn test_cleanup_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let lock_dir = temp_dir.path().join("locks");
        std::fs::create_dir(&lock_dir).unwrap();

        let warnings = cleanup_stale_locks(&held(&lock_dir), &lock_dir).unwrap();
        assert!(warnings.is_empty(), "Empty directory yields no warnings");
    }

    /// The metadata of a lock no process holds is cleared, and the lock file
    /// keeps its inode: a handle opened before the sweep still excludes one
    /// opened after it.
    #[test]
    fn test_cleanup_stale_locks_clears_metadata_of_unheld_lock_and_keeps_its_inode() {
        let (_temp_dir, lock_dir, lock_path) = lock_fixture();
        let meta_path = plant_metadata(&lock_path, std::process::id(), chrono::Utc::now());
        let earlier = open_lock(&lock_path);

        let warnings = cleanup_stale_locks(&held(&lock_dir), &lock_dir).unwrap();

        assert!(!meta_path.exists(), "Stale metadata should be cleared");
        assert_eq!(
            warnings,
            vec![StorageWarning::StaleLockMetadataCleared {
                path: lock_path.clone()
            }]
        );
        earlier.lock_exclusive().unwrap();
        assert!(
            !open_lock(&lock_path).try_lock_exclusive().unwrap(),
            "the lock file was replaced"
        );
    }

    #[test]
    fn test_cleanup_stale_locks_reports_nothing_for_unheld_lock_without_metadata() {
        let (_temp_dir, lock_dir, lock_path) = lock_fixture();

        let warnings = cleanup_stale_locks(&held(&lock_dir), &lock_dir).unwrap();

        assert!(lock_path.exists());
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// A claimant holding `claims.lock` through recovery's sweep, with
    /// metadata naming a dead process, still excludes a second claimant.
    #[test]
    fn test_cleanup_stale_control_locks_keeps_held_claims_lock_excluding_second_claimant() {
        let temp_dir = TempDir::new().unwrap();
        let paths = crate::test_utils::primary_checkout_paths(temp_dir.path());
        std::fs::create_dir_all(&paths.common_dir).unwrap();
        let claimant = |timeout| {
            crate::storage::ClaimCoordinator::new(
                paths.clone(),
                crate::storage::FileLocker::new(timeout),
                "wt:0000aaaa".parse().unwrap(),
                crate::domain::Assignee::SYSTEM_RECOVERY,
            )
        };
        let first = claimant(std::time::Duration::from_secs(1));
        first.init().unwrap();
        let holding = first.lock().unwrap();
        plant_metadata(
            &paths.shared_jit.join("locks/claims.lock"),
            u32::MAX - 1,
            chrono::Utc::now(),
        );

        cleanup_stale_control_locks(&paths).unwrap();

        // A coordinator's guard order admits one claims lock per thread.
        let second = std::thread::scope(|scope| {
            scope
                .spawn(|| claimant(std::time::Duration::ZERO).lock().map(drop))
                .join()
                .unwrap()
        });
        let error = second.expect_err("the second claimant entered the claims lock");
        assert!(crate::storage::lock::is_lock_timeout(&error), "{error:?}");
        drop(holding);
    }

    #[test]
    fn test_cleanup_stale_locks_warns_about_old_held_lock_and_keeps_it() {
        let (_temp_dir, lock_dir, lock_path) = lock_fixture();
        let holding = open_lock(&lock_path);
        holding.lock_exclusive().unwrap();
        let created_at = chrono::Utc::now() - chrono::Duration::hours(2);
        let meta_path = plant_metadata(&lock_path, std::process::id(), created_at);

        let warnings = cleanup_stale_locks(&held(&lock_dir), &lock_dir).unwrap();

        assert!(lock_path.exists() && meta_path.exists());
        assert!(
            matches!(
                warnings.as_slice(),
                [StorageWarning::LockVeryOld { pid, .. }] if *pid == std::process::id()
            ),
            "An old held lock must surface a LockVeryOld warning, got {warnings:?}"
        );
    }
}
