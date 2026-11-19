//! Orphaned temporary file cleanup
//!
//! Removes `.tmp` files left behind by crashed or interrupted operations.
//! Part of the startup recovery system.

use crate::storage::worktree_paths::WorktreePaths;
use anyhow::{Context, Result};
use cap_std::fs::Dir;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Clean up orphaned temporary files older than the threshold.
///
/// Scans the given directory recursively for `*.tmp` files and removes those
/// that are older than `threshold_secs`, never entering the data root's issue
/// document directories ([`VirtualPath::DOCS`](crate::repository_state::VirtualPath::DOCS)),
/// which hold repository content rather than engine state. This handles cases where atomic write
/// operations were interrupted (process crash, kill -9, power failure).
///
/// # Arguments
///
/// * `root` - Root directory to scan (typically `.jit/`)
/// * `threshold_secs` - Age threshold in seconds (recovery passes
///   [`crate::runtime_defaults::TEMP_CLEANUP_THRESHOLD_SECS`])
///
/// # Returns
///
/// Number of files removed
///
/// # Errors
///
/// Returns error if directory traversal fails. Individual file removal failures
/// are logged but don't fail the operation (best-effort cleanup).
pub fn cleanup_orphaned_temp_files(root: &Path, threshold_secs: u64) -> Result<usize> {
    let dir = match super::atomic_write::open_dir_following(root) {
        Ok(dir) => dir,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error).with_context(|| format!("opening {}", root.display())),
    };
    let documents = crate::repository_state::VirtualPath::DOCS;
    sweep_temp_files(
        &dir,
        Path::new(""),
        Some(documents.relative().as_path()),
        threshold_secs,
    )
}

/// [`cleanup_orphaned_temp_files`] over each of `paths`' control directories
/// that exists, each opened as
/// [`open_control_dir`](super::atomic_write::open_control_dir) opens it.
///
/// # Errors
///
/// A control directory that cannot be opened, such as a linked `control/`, or
/// a traversal failure.
pub fn cleanup_control_temp_files(paths: &WorktreePaths, threshold_secs: u64) -> Result<usize> {
    paths
        .git_control_dirs()
        .map(|dir| match super::atomic_write::is_absent(&dir)? {
            true => Ok(0),
            false => {
                let held = super::atomic_write::open_control_dir(paths, &dir, false)?;
                sweep_temp_files(&held, Path::new(""), None, threshold_secs)
            }
        })
        .sum()
}

/// Remove the aged `*.tmp` files below the held `dir`, whose path below the
/// swept root is `at`, without following links and without entering
/// `excluded`.
fn sweep_temp_files(
    dir: &Dir,
    at: &Path,
    excluded: Option<&Path>,
    threshold_secs: u64,
) -> Result<usize> {
    let threshold = Duration::from_secs(threshold_secs);
    let now = SystemTime::now();
    dir.entries()
        .context("Failed to read directory")?
        .map(|entry| -> Result<usize> {
            let entry = entry.context("Failed to read directory entry")?;
            let name = entry.file_name();
            let kind = entry.file_type()?;
            let relative = at.join(&name);
            if kind.is_dir() {
                return match excluded == Some(relative.as_path()) {
                    true => Ok(0),
                    false => sweep_temp_files(
                        &super::capability_fs::open_child_dir_nofollow(dir, &name)?,
                        &relative,
                        excluded,
                        threshold_secs,
                    ),
                };
            }
            let aged = kind.is_file()
                && Path::new(&name).extension().and_then(|ext| ext.to_str()) == Some("tmp")
                && entry
                    .metadata()
                    .and_then(|metadata| metadata.modified())
                    .ok()
                    .and_then(|modified| now.duration_since(modified.into_std()).ok())
                    .is_some_and(|age| age > threshold);
            Ok(usize::from(aged && dir.remove_file(&name).is_ok()))
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::fs::File;
    use std::thread::sleep;
    use tempfile::TempDir;

    #[test]
    fn test_no_temp_files() {
        let dir = TempDir::new().unwrap();
        let removed = cleanup_orphaned_temp_files(dir.path(), 1).unwrap();
        assert_eq!(
            removed, 0,
            "No files should be removed from empty directory"
        );
    }

    #[test]
    fn test_ignores_recent_temp_files() {
        let dir = TempDir::new().unwrap();
        let tmp_file = dir.path().join("recent.tmp");
        File::create(&tmp_file).unwrap();

        // Threshold = 10 seconds, file is fresh
        let removed = cleanup_orphaned_temp_files(dir.path(), 10).unwrap();
        assert_eq!(removed, 0, "Recent temp file should not be removed");
        assert!(tmp_file.exists(), "Recent temp file should still exist");
    }

    #[test]
    fn test_removes_old_temp_files() {
        let dir = TempDir::new().unwrap();
        let tmp_file = dir.path().join("old.tmp");
        File::create(&tmp_file).unwrap();

        // Wait to make file "old"
        sleep(Duration::from_millis(100));

        // Threshold = 0.05 seconds (50ms), file is older
        let removed = cleanup_orphaned_temp_files(dir.path(), 0).unwrap();
        assert_eq!(removed, 1, "Old temp file should be removed");
        assert!(!tmp_file.exists(), "Old temp file should be deleted");
    }

    #[test]
    fn test_removes_multiple_old_files() {
        let dir = TempDir::new().unwrap();
        let tmp1 = dir.path().join("old1.tmp");
        let tmp2 = dir.path().join("old2.tmp");
        let tmp3 = dir.path().join("subdir").join("old3.tmp");

        fs::create_dir_all(tmp3.parent().unwrap()).unwrap();
        File::create(&tmp1).unwrap();
        File::create(&tmp2).unwrap();
        File::create(&tmp3).unwrap();

        sleep(Duration::from_millis(100));

        let removed = cleanup_orphaned_temp_files(dir.path(), 0).unwrap();
        assert_eq!(removed, 3, "All old temp files should be removed");
        assert!(!tmp1.exists());
        assert!(!tmp2.exists());
        assert!(!tmp3.exists());
    }

    #[test]
    fn test_cleanup_orphaned_temp_files_leaves_an_aged_tmp_document_in_the_docs_directory() {
        let dir = TempDir::new().unwrap();
        let document = dir
            .path()
            .join(
                crate::repository_state::VirtualPath::DOCS
                    .relative()
                    .as_path(),
            )
            .join("abcd1234-notes/draft.tmp");
        fs::create_dir_all(document.parent().unwrap()).unwrap();
        File::create(&document).unwrap();

        assert_eq!(cleanup_orphaned_temp_files(dir.path(), 0).unwrap(), 0);
        assert!(document.exists());
    }

    #[test]
    fn test_ignores_non_tmp_files() {
        let dir = TempDir::new().unwrap();
        let json_file = dir.path().join("data.json");
        let txt_file = dir.path().join("notes.txt");

        File::create(&json_file).unwrap();
        File::create(&txt_file).unwrap();

        sleep(Duration::from_millis(100));

        let removed = cleanup_orphaned_temp_files(dir.path(), 0).unwrap();
        assert_eq!(removed, 0, "Non-.tmp files should be ignored");
        assert!(json_file.exists());
        assert!(txt_file.exists());
    }

    #[test]
    fn test_mixed_old_and_recent_files() {
        let dir = TempDir::new().unwrap();
        let old_tmp = dir.path().join("old.tmp");
        File::create(&old_tmp).unwrap();

        sleep(Duration::from_millis(200));

        let recent_tmp = dir.path().join("recent.tmp");
        File::create(&recent_tmp).unwrap();

        // Threshold = 0.1 seconds (100ms) - old file is ~200ms, recent is ~0ms
        let removed = cleanup_orphaned_temp_files(dir.path(), 0).unwrap();
        assert_eq!(removed, 2, "With zero threshold, both files are old enough");
        assert!(!old_tmp.exists(), "Old file should be deleted");
        assert!(
            !recent_tmp.exists(),
            "Recent file is also old enough with threshold=0"
        );
    }

    #[test]
    fn test_handles_missing_directory() {
        let dir = TempDir::new().unwrap();
        let nonexistent = dir.path().join("nonexistent");

        let removed = cleanup_orphaned_temp_files(&nonexistent, 1).unwrap();
        assert_eq!(removed, 0, "Should handle missing directory gracefully");
    }

    #[test]
    fn test_recursive_scan() {
        let dir = TempDir::new().unwrap();
        let subdir1 = dir.path().join("sub1");
        let subdir2 = dir.path().join("sub1/sub2");

        fs::create_dir_all(&subdir2).unwrap();

        File::create(dir.path().join("root.tmp")).unwrap();
        File::create(subdir1.join("level1.tmp")).unwrap();
        File::create(subdir2.join("level2.tmp")).unwrap();

        sleep(Duration::from_millis(100));

        let removed = cleanup_orphaned_temp_files(dir.path(), 0).unwrap();
        assert_eq!(removed, 3, "Should find temp files in all subdirectories");
    }
}
