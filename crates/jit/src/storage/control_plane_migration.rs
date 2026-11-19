//! Moves a store repository's control state out of the code repository's Git
//! directories into the data root's ignored `control/` (`@/charter/D-30`).
//!
//! A versioned migration boundary (`@/inv/canonical-cutover`): it reads the
//! layout binaries before D-30 wrote for a data root that is its own
//! repository's top level, where lease records, `claims.seq`, `claims.jsonl`
//! and the claims lock sat under the code repository's `<common dir>/jit/` and
//! each checkout's identity under its own `<git dir>/jit/`. Removal condition:
//! delete this module, its `jit recover` call, its refusal in
//! [`require_migrated`]'s callers and `RecoveryReport::control_plane_migrated`
//! in the first release after v1.0.

use crate::domain::Assignee;
use crate::storage::atomic_write::{
    open_dir_following, publish_git_control_file, sync_directory_for, Durability,
};
use crate::storage::claim_coordinator::{lock_claims_at, read_claim_seq};
use crate::storage::lock::FileLocker;
use crate::storage::worktree_paths::WorktreePaths;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Control state from before `@/charter/D-30` remains in the code
/// repository's Git directories.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "claims state from before the store repository held its own control plane remains at {}; \
     run `jit recover` to move it into {}",
    legacy.display(),
    control_plane.display()
)]
pub struct LegacyControlPlaneError {
    /// The legacy directory found.
    pub legacy: PathBuf,
    /// The store-owned control plane the state moves to.
    pub control_plane: PathBuf,
}

/// Refuse to use the control plane or this checkout's identity while legacy
/// state remains for it, so no lease or identity is read from or written to
/// the wrong place.
///
/// # Errors
///
/// [`LegacyControlPlaneError`] naming the first legacy directory found.
pub(crate) fn require_migrated(paths: &WorktreePaths) -> Result<()> {
    if !paths.has_store_control_plane() {
        return Ok(());
    }
    match std::iter::once(paths.common_dir.join("jit"))
        .chain(paths.checkout_git_dir().map(|dir| dir.join("jit")))
        .find(|dir| dir.is_dir())
    {
        Some(legacy) => Err(LegacyControlPlaneError {
            legacy,
            control_plane: paths.shared_jit.clone(),
        }
        .into()),
        None => Ok(()),
    }
}

/// One step of [`migrate`], named so a test can interrupt it there. A point
/// names the state before its step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MigrationPoint {
    Identities,
    Leases,
    Sequence,
    Log,
    CheckoutRemoval,
    CommonRemoval,
}

/// Legacy state found for one code repository.
struct LegacyState {
    /// The code repository's `<common dir>/jit`.
    common: PathBuf,
    /// Each listed checkout's legacy identity directory with the store-owned
    /// directory its identity moves to.
    identities: Vec<(PathBuf, PathBuf)>,
}

/// Move every lease record, `claims.seq`, `claims.jsonl` and every listed
/// checkout's identity from the code repository's Git directories into the
/// store-owned control plane, then remove jit's directories from those Git
/// directories. Returns whether legacy state was found.
///
/// Runs under the store's and the legacy claims locks. An interruption leaves
/// the legacy state for a rerun to complete: copies never overwrite a record
/// the control plane holds, the sequence never lowers, history lines already
/// moved are not appended again, and the legacy directories go last.
///
/// # Errors
///
/// A failure listing the code repository's checkouts, taking either lock, or
/// moving or removing a file.
pub fn migrate(paths: &WorktreePaths) -> Result<bool> {
    migrate_with(paths, &|_| Ok(()))
}

pub(crate) fn migrate_with(
    paths: &WorktreePaths,
    interrupt: &dyn Fn(MigrationPoint) -> std::io::Result<()>,
) -> Result<bool> {
    if !paths.has_store_control_plane() || legacy_state(paths)?.is_none() {
        return Ok(false);
    }
    let _order = crate::storage::guard_order::CoordinationOrderGuard::enter()
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    let locker = FileLocker::with_configured_timeout();
    let holder = Assignee::SYSTEM_RECOVERY.to_string();
    let _store_lock = lock_claims_at(&locker, &paths.shared_jit, &holder)?;
    // Another recovery may have finished while this one waited.
    let Some(legacy) = legacy_state(paths)? else {
        return Ok(false);
    };
    let _legacy_lock = legacy
        .common
        .is_dir()
        .then(|| lock_claims_at(&locker, &legacy.common, &holder))
        .transpose()?;
    let check = |point| interrupt(point).with_context(|| format!("migration stopped at {point:?}"));

    check(MigrationPoint::Identities)?;
    legacy
        .identities
        .iter()
        .try_for_each(|(from, to)| copy_absent(paths, &from.join(IDENTITY), &to.join(IDENTITY)))?;
    check(MigrationPoint::Leases)?;
    lease_records(&legacy.common)?.iter().try_for_each(|name| {
        copy_absent(
            paths,
            &WorktreePaths::leases_dir(&legacy.common).join(name),
            &WorktreePaths::leases_dir(&paths.shared_jit).join(name),
        )
    })?;
    check(MigrationPoint::Sequence)?;
    let legacy_seq = read_claim_seq(&legacy.common)?;
    if legacy_seq > read_claim_seq(&paths.shared_jit)? {
        publish(
            paths,
            &paths.shared_jit.join(SEQUENCE),
            legacy_seq.to_string().as_bytes(),
        )?;
    }
    check(MigrationPoint::Log)?;
    merge_history(paths, &legacy.common)?;
    check(MigrationPoint::CheckoutRemoval)?;
    legacy
        .identities
        .iter()
        .map(|(from, _)| from)
        .filter(|from| **from != legacy.common)
        .try_for_each(|dir| remove_durably(dir))?;
    check(MigrationPoint::CommonRemoval)?;
    remove_durably(&legacy.common)?;
    Ok(true)
}

const IDENTITY: &str = "worktree.json";
const SEQUENCE: &str = "claims.seq";
const HISTORY: &str = "claims.jsonl";

/// The legacy state of the code repository `paths` invokes from, or `None`
/// when its Git directories hold none.
fn legacy_state(paths: &WorktreePaths) -> Result<Option<LegacyState>> {
    let Some(code) = paths.write_checkout() else {
        return Ok(None);
    };
    let identities = code
        .list_worktrees()?
        .iter()
        .map(|worktree| paths.for_worktree_root(worktree.path().to_path_buf()))
        .filter_map(Result::transpose)
        .collect::<Result<Vec<_>>>()?
        .iter()
        .filter_map(|checkout| {
            Some((
                checkout.checkout_git_dir()?.join("jit"),
                checkout.checkout_control_dir()?,
            ))
        })
        .filter(|(legacy, _)| legacy.is_dir())
        .collect::<Vec<_>>();
    let common = paths.common_dir.join("jit");
    Ok((common.is_dir() || !identities.is_empty()).then_some(LegacyState { common, identities }))
}

/// The file names in `common`'s lease directory that name a lease record.
fn lease_records(common: &Path) -> Result<Vec<std::ffi::OsString>> {
    let dir = WorktreePaths::leases_dir(common);
    match fs::read_dir(&dir) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.file_name()))
            .filter(|name| {
                name.as_ref().map_or(true, |name| {
                    WorktreePaths::lease_record_issue(name).is_some()
                })
            })
            .collect::<std::io::Result<Vec<_>>>()
            .with_context(|| format!("listing {}", dir.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error).with_context(|| format!("listing {}", dir.display())),
    }
}

/// Publish `from`'s bytes at `to` unless `from` is absent or `to` exists.
fn copy_absent(paths: &WorktreePaths, from: &Path, to: &Path) -> Result<()> {
    if to.try_exists()? {
        return Ok(());
    }
    let bytes = match fs::read(from) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).with_context(|| format!("reading {}", from.display())),
    };
    publish(paths, to, &bytes)
}

/// Publish `bytes` at `target` under the control plane, creating and syncing
/// its parent directories.
fn publish(paths: &WorktreePaths, target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target
        .parent()
        .with_context(|| format!("{} has no parent", target.display()))?;
    if !parent.try_exists()? {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        parent
            .ancestors()
            .skip(1)
            .take_while(|dir| dir.starts_with(&paths.shared_jit))
            .chain(paths.shared_jit.parent())
            .try_for_each(|dir| sync_directory_for(&open_dir_following(dir)?, Durability::Full))
            .with_context(|| format!("syncing the directories above {}", parent.display()))?;
    }
    publish_git_control_file(paths, target, bytes, Durability::Full, || Ok(()))
}

/// Append to the store's claim history every legacy line it lacks, in one
/// atomic replacement, so a rerun appends nothing twice.
fn merge_history(paths: &WorktreePaths, common: &Path) -> Result<()> {
    let read = |path: &Path| match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    };
    let legacy = read(&common.join(HISTORY))?;
    let target = paths.shared_jit.join(HISTORY);
    let current = read(&target)?;
    let held = current.lines().collect::<HashSet<_>>();
    let missing = legacy
        .lines()
        .filter(|line| !line.is_empty() && !held.contains(line))
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return Ok(());
    }
    let separator = match current.is_empty() || current.ends_with('\n') {
        true => "",
        false => "\n",
    };
    let merged = missing
        .iter()
        .fold(current.clone() + separator, |text, line| text + line + "\n");
    publish(paths, &target, merged.as_bytes())
}

/// Remove `dir` and everything below it, then sync its parent so the removal
/// survives a crash and no moved lease reappears.
fn remove_durably(dir: &Path) -> Result<()> {
    match fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).with_context(|| format!("removing {}", dir.display())),
    }
    dir.parent()
        .map(|parent| sync_directory_for(&open_dir_following(parent)?, Durability::Full))
        .transpose()
        .with_context(|| format!("syncing the directory above {}", dir.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::worktree_identity::read_worktree_id;
    use crate::test_utils::{store_repository_layout, tree_entries};

    /// `(primary paths, linked paths)` over a store repository whose code
    /// repository's Git directories hold every kind of legacy state.
    fn legacy_layout(dir: &Path) -> (WorktreePaths, WorktreePaths) {
        let (repository, linked, store) = store_repository_layout(dir);
        let primary = WorktreePaths::detect_for_data_root(&store, repository.root()).unwrap();
        let linked = WorktreePaths::detect_for_data_root(&store, &linked).unwrap();
        let common = primary.common_dir.join("jit");
        let write = |path: PathBuf, text: &str| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            common.join(IDENTITY),
            &identity("wt:0000aaaa", repository.root()),
        );
        write(
            linked
                .checkout_git_dir()
                .unwrap()
                .join("jit")
                .join(IDENTITY),
            &identity("wt:0000bbbb", linked.checkout_top_level()),
        );
        for issue in LEASED {
            write(
                WorktreePaths::leases_dir(&common).join(format!("{issue}.json")),
                issue,
            );
        }
        write(common.join(SEQUENCE), "7");
        write(common.join(HISTORY), &history(1..=7));
        write(common.join("locks/claims.lock"), "");
        (primary, linked)
    }

    const LEASED: [&str; 2] = [
        "00000000-0000-4000-8000-000000000001",
        "00000000-0000-4000-8000-000000000002",
    ];

    fn identity(id: &str, root: &Path) -> String {
        serde_json::json!({
            "schema_version": 1,
            "worktree_id": id,
            "branch": "main",
            "root": root,
            "created_at": "2026-01-06T20:00:00Z",
        })
        .to_string()
    }

    fn history(seqs: std::ops::RangeInclusive<u64>) -> String {
        seqs.map(|seq| format!("{{\"seq\":{seq}}}\n")).collect()
    }

    fn assert_migrated(primary: &WorktreePaths, linked: &WorktreePaths) {
        let control = &primary.shared_jit;
        assert!(
            control.starts_with(&primary.local_jit),
            "{}",
            control.display()
        );
        for issue in LEASED {
            assert_eq!(
                fs::read_to_string(
                    WorktreePaths::leases_dir(control).join(format!("{issue}.json"))
                )
                .unwrap(),
                issue
            );
        }
        assert_eq!(read_claim_seq(control).unwrap(), 7);
        assert_eq!(
            fs::read_to_string(control.join(HISTORY)).unwrap(),
            history(1..=7)
        );
        assert_eq!(
            read_worktree_id(primary).unwrap().unwrap().as_str(),
            "wt:0000aaaa"
        );
        assert_eq!(
            read_worktree_id(linked).unwrap().unwrap().as_str(),
            "wt:0000bbbb"
        );
        let code_git_jit = tree_entries(&primary.common_dir)
            .into_iter()
            .filter(|entry| entry.file_name() == Some(std::ffi::OsStr::new("jit")))
            .collect::<Vec<_>>();
        assert_eq!(code_git_jit, Vec::<PathBuf>::new());
        require_migrated(primary).unwrap();
        require_migrated(linked).unwrap();
    }

    #[test]
    fn test_require_migrated_refuses_each_checkout_naming_recover_until_migration() {
        let dir = tempfile::tempdir().unwrap();
        let (primary, linked) = legacy_layout(&dir.path().canonicalize().unwrap());

        for paths in [&primary, &linked] {
            let error = require_migrated(paths).unwrap_err();
            let refusal = error.downcast_ref::<LegacyControlPlaneError>().unwrap();
            assert_eq!(refusal.control_plane, primary.shared_jit);
            assert!(error.to_string().contains("jit recover"), "{error}");
        }
        assert!(read_worktree_id(&linked).is_err());

        assert!(migrate(&primary).unwrap());
        assert!(!migrate(&linked).unwrap());
        assert_migrated(&primary, &linked);
    }

    #[test]
    fn test_migrate_with_interruption_at_each_point_completes_on_rerun() {
        for point in [
            MigrationPoint::Identities,
            MigrationPoint::Leases,
            MigrationPoint::Sequence,
            MigrationPoint::Log,
            MigrationPoint::CheckoutRemoval,
            MigrationPoint::CommonRemoval,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let (primary, linked) = legacy_layout(&dir.path().canonicalize().unwrap());
            let stop = |at| match at == point {
                true => Err(std::io::Error::other("interrupted")),
                false => Ok(()),
            };

            migrate_with(&linked, &stop).unwrap_err();
            assert!(require_migrated(&primary).is_err(), "{point:?}");

            assert!(migrate(&linked).unwrap(), "{point:?}");
            assert_migrated(&primary, &linked);
        }
    }

    /// Rerunning over a store whose history and records an earlier attempt
    /// already moved neither duplicates history nor replaces a record.
    #[test]
    fn test_migrate_over_partly_moved_state_keeps_store_records_and_never_lowers_the_sequence() {
        let dir = tempfile::tempdir().unwrap();
        let (primary, linked) = legacy_layout(&dir.path().canonicalize().unwrap());
        let control = &primary.shared_jit;
        fs::create_dir_all(WorktreePaths::leases_dir(control)).unwrap();
        let kept = WorktreePaths::leases_dir(control).join(format!("{}.json", LEASED[0]));
        fs::write(&kept, "kept").unwrap();
        fs::write(control.join(SEQUENCE), "9").unwrap();
        fs::write(control.join(HISTORY), history(1..=3)).unwrap();

        assert!(migrate(&primary).unwrap());

        assert_eq!(fs::read_to_string(&kept).unwrap(), "kept");
        assert_eq!(read_claim_seq(control).unwrap(), 9);
        assert_eq!(
            fs::read_to_string(control.join(HISTORY)).unwrap(),
            history(1..=7)
        );
        require_migrated(&linked).unwrap();
    }

    #[test]
    fn test_migrate_outside_a_store_repository_reads_and_moves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let repository = crate::test_harness::git::GitRepository::init(dir.path().join("repo"));
        repository.write("base", "base").commit("base");
        let legacy = repository.root().join(".git/jit");
        fs::create_dir_all(&legacy).unwrap();
        let paths =
            WorktreePaths::detect_for_data_root(&dir.path().join("store"), repository.root())
                .unwrap();

        assert!(!migrate(&paths).unwrap());
        require_migrated(&paths).unwrap();
        assert!(legacy.is_dir());
    }
}
