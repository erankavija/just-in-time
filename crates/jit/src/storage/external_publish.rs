//! Publication to caller-chosen paths proven to lie outside the repository roots.
//!
//! Repository-owned bytes are published only through [`RepositoryStateStore`]
//! mutation sessions, and the in-repository writers in
//! [`super::atomic_write`] are `pub(in crate::storage)` so no command can name
//! them. Export destinations are different: `jit profile pack` writes where the
//! invoking user asked, which [`classify_repository_export`] has already proven
//! is outside both repository roots. That publication has no repository state to transact, so this module
//! is `pub(crate)` and the module name records why command code may call it.
//!
//! The wrappers here still publish safely: every path is reached through
//! capability handles opened without following symlinks, the parent directory's
//! identity is revalidated immediately before the commit point, and the
//! no-replace publishers refuse an occupied destination
//! (`@/inv/atomic-writes`).
//!
//! [`RepositoryStateStore`]: super::RepositoryStateStore
//! [`classify_repository_export`]: crate::repository_state::classify_repository_export

use super::atomic_write::{unique_stage_name, write_staged_file};
use crate::repository_state::FileMode;
use anyhow::{Context, Result};
use cap_std::fs::Dir;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

/// Successful external publication plus non-fatal durability/cleanup warnings
/// observed after the no-return commit point.
#[derive(Debug, Default)]
pub(crate) struct ExternalExportOutcome {
    pub(crate) warnings: Vec<String>,
}

fn revalidate_external_parent(path: &Path, held: &Dir) -> Result<()> {
    let fresh = super::capability_fs::open_absolute_dir_nofollow(path)
        .with_context(|| format!("revalidating external export parent {}", path.display()))?;
    let held_identity = super::capability_fs::capability_dir_identity(held)
        .ok_or_else(|| anyhow::anyhow!("external parent identity is unavailable"))?;
    let fresh_identity = super::capability_fs::capability_dir_identity(&fresh)
        .ok_or_else(|| anyhow::anyhow!("external parent identity is unavailable"))?;
    if held_identity != fresh_identity {
        anyhow::bail!("external export parent changed before publication");
    }
    Ok(())
}

/// Validate the no-follow parent and absent-leaf precondition for publishing
/// one external file, without creating a staging file or destination.
pub(crate) fn preflight_external_file_noreplace(
    path: &crate::repository_state::ExternalExportPath,
) -> Result<()> {
    external_file_noreplace_target(path).map(drop)
}

/// Publish one staged file to an absent external target without following links.
pub(crate) fn publish_external_file_noreplace(
    path: &crate::repository_state::ExternalExportPath,
    source: &Path,
) -> Result<ExternalExportOutcome> {
    let target = path.as_path();
    let (parent_path, leaf, parent) = external_file_noreplace_target(path)?;
    let tmp_name = unique_stage_name();
    let prepare = fs::File::open(source)
        .and_then(|input| write_staged_file(&parent, &tmp_name, input, FileMode::Regular))
        .map_err(anyhow::Error::from)
        .and_then(|()| revalidate_external_parent(parent_path, &parent));
    if let Err(error) = prepare {
        let _ = parent.remove_file(&tmp_name);
        return Err(error);
    }
    if let Err(error) = parent.hard_link(&tmp_name, &parent, leaf) {
        let _ = parent.remove_file(&tmp_name);
        return Err(if error.kind() == std::io::ErrorKind::AlreadyExists {
            crate::errors::AlreadyExistsError::new(format!(
                "Output path already exists: {}",
                target.display()
            ))
            .into()
        } else {
            anyhow::Error::new(error)
        });
    }

    let mut outcome = ExternalExportOutcome::default();
    if let Err(error) = parent
        .try_clone()
        .and_then(|dir| dir.into_std_file().sync_all())
    {
        outcome.warnings.push(format!(
            "external export committed but parent sync failed: {error}"
        ));
    }
    match parent.remove_file(&tmp_name) {
        Ok(()) => {
            if let Err(error) = parent
                .try_clone()
                .and_then(|dir| dir.into_std_file().sync_all())
            {
                outcome.warnings.push(format!(
                    "external export committed but cleanup sync failed: {error}"
                ));
            }
        }
        Err(error) => outcome.warnings.push(format!(
            "external export committed but temporary file cleanup failed: {error}"
        )),
    }
    Ok(outcome)
}

fn external_parent(target: &Path) -> Result<(&Path, &OsStr, Dir)> {
    let parent_path = target
        .parent()
        .ok_or_else(|| anyhow::anyhow!("external export target has no parent"))?;
    let leaf = target
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("external export target has no file name"))?;
    let parent = super::capability_fs::open_absolute_dir_nofollow(parent_path)
        .with_context(|| format!("opening external export parent {}", parent_path.display()))?;
    Ok((parent_path, leaf, parent))
}

/// Open an external file target's parent without following links and require
/// its leaf to be absent. Publication and rehearsal share this exact read-only
/// precondition; publication's final hard link still closes races after it.
fn external_file_noreplace_target(
    path: &crate::repository_state::ExternalExportPath,
) -> Result<(&Path, &OsStr, Dir)> {
    let target = path.as_path();
    let (parent_path, leaf, parent) = external_parent(target)?;
    match parent.symlink_metadata(leaf) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok((parent_path, leaf, parent))
        }
        Ok(_) => Err(crate::errors::AlreadyExistsError::new(format!(
            "Output path already exists: {}",
            target.display()
        ))
        .into()),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn external_target(root: &Path, name: &str) -> crate::repository_state::ExternalExportPath {
        use crate::repository_state::{
            classify_repository_export, RepositoryExportDestination, RepositoryLayout,
            RepositoryRootEvidence,
        };

        let repo = root.join("repo");
        std::fs::create_dir_all(repo.join(".jit")).unwrap();
        std::fs::create_dir_all(root.join("output")).unwrap();
        let layout = RepositoryLayout::new(
            RepositoryRootEvidence::new(&repo, "worktree", true),
            RepositoryRootEvidence::new(repo.join(".jit"), "data", true),
        )
        .unwrap();
        match classify_repository_export(&layout, &repo, &root.join("output").join(name)).unwrap() {
            RepositoryExportDestination::External(path) => path,
            RepositoryExportDestination::Repository(_) => panic!("expected external target"),
        }
    }

    #[test]
    fn test_external_file_noreplace_publishes_rejects_occupied_and_leaves_no_residue() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        std::fs::write(&source, b"snapshot").unwrap();
        let target = external_target(root.path(), "snapshot.tar");

        let outcome = publish_external_file_noreplace(&target, &source).unwrap();
        assert!(outcome.warnings.is_empty());
        assert_eq!(std::fs::read(target.as_path()).unwrap(), b"snapshot");
        assert!(publish_external_file_noreplace(&target, &source).is_err());
        assert_eq!(
            std::fs::read_dir(root.path().join("output"))
                .unwrap()
                .count(),
            1
        );
    }
}
