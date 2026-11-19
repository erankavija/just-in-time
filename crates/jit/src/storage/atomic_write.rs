//! The shared file-write primitives: the file publication core
//! ([`publish_file`]) and its stage writer, the control-file entries over it,
//! directory durability, and no-replace rename.
//!
//! The module lives in the storage layer because persistence is storage's
//! responsibility: command/validation/output callers produce content and hand
//! it here rather than touching the filesystem themselves.
//!
//! Every item here except [`ControlFile`] and [`publish_control_file`] is
//! `pub(in crate::storage)`. Publication into a repository root belongs to the
//! mutation-session API, so `crate::commands` must not be able to name these
//! primitives at all; the compiler, not a source-text guard, enforces that. The
//! crate-visible entry writes only the data-root leaves [`ControlFile`] closes
//! over. Export publication to a caller-chosen path outside the repository roots
//! lives in [`super::external_publish`], which reaches these primitives from
//! inside `crate::storage`.

use crate::domain::relative_path::RootRelativePath;
use crate::repository_state::{FileMode, VirtualPath};
use crate::storage::worktree_paths::WorktreePaths;
use anyhow::{Context, Result};
use cap_primitives::fs::FollowSymlinks;
use cap_std::fs::{Dir, OpenOptions};
use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;

/// How much of a publication's durability [`publish_file`] completes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::storage) enum Durability {
    /// Sync the staged file, then the parent directory after the rename.
    Full,
    /// Sync the staged file; the caller syncs the parent directory.
    Deferred,
    /// Sync nothing, for tests whose subject is not crash durability.
    #[cfg(any(test, feature = "test-support"))]
    Unsynced,
}

/// Replace `leaf` in `parent` with `bytes` under `mode`.
///
/// Durability argument: the stage's bytes are synced before the rename, so a
/// rename that persists names durable bytes, and a crash leaves the target
/// holding either its previous content or `bytes` (`@/inv/atomic-writes`). The
/// rename itself persists once the parent directory is synced, which `Full`
/// does here and `Deferred` leaves to the caller; a test's `Unsynced` syncs
/// neither. `before_rename` runs between the synced stage and the rename: it
/// is the caller's last refusal.
///
/// # Errors
///
/// Returns the first failing step. A failure before the rename removes the
/// stage and leaves the previous target; a `Full` directory-sync failure is
/// reported after the rename has replaced the target.
pub(in crate::storage) fn publish_file<E: From<std::io::Error>>(
    parent: &Dir,
    leaf: impl AsRef<Path>,
    bytes: &[u8],
    mode: FileMode,
    durability: Durability,
    before_rename: impl FnOnce() -> Result<(), E>,
) -> Result<(), E> {
    let stage = unique_stage_name();
    create_staged_file(parent, &stage, bytes, mode)
        .and_then(|file| match durability {
            #[cfg(any(test, feature = "test-support"))]
            Durability::Unsynced => Ok(()),
            _ => file.sync_all(),
        })
        .map_err(E::from)
        .and_then(|()| before_rename())
        .and_then(|()| {
            parent
                .rename(&stage, parent, leaf.as_ref())
                .map_err(E::from)
        })
        .inspect_err(|_| {
            let _ = parent.remove_file(&stage);
        })?;
    match durability {
        Durability::Full => sync_capability_directory(parent).map_err(E::from),
        Durability::Deferred => Ok(()),
        #[cfg(any(test, feature = "test-support"))]
        Durability::Unsynced => Ok(()),
    }
}

/// A machine-local file jit publishes directly in the data root, outside the
/// repository state the redo record carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlFile {
    /// The identity of the data root's one checkout.
    WorktreeIdentity,
    /// The running server's process record.
    ServerPid,
}

impl ControlFile {
    fn path(self) -> VirtualPath {
        match self {
            Self::WorktreeIdentity => VirtualPath::WORKTREE_IDENTITY,
            Self::ServerPid => VirtualPath::SERVER_PID,
        }
    }
}

/// Replace `file` in the data root at `data_root` with `bytes`, fully durable.
///
/// # Errors
///
/// Fails when `data_root` is relative, absent or reached through a link, or
/// when [`publish_file`] fails.
pub(crate) fn publish_control_file(
    data_root: &Path,
    file: ControlFile,
    bytes: &[u8],
) -> Result<()> {
    let leaf = file.path();
    let root = super::capability_fs::open_absolute_dir_nofollow(data_root)
        .with_context(|| format!("opening data root {}", data_root.display()))?;
    publish_file(
        &root,
        leaf.relative().as_path(),
        bytes,
        FileMode::Regular,
        Durability::Full,
        || Ok::<(), std::io::Error>(()),
    )
    .with_context(|| {
        format!(
            "publishing {}",
            data_root.join(leaf.relative().as_path()).display()
        )
    })
}

/// Replace `target`, a file under one of `paths`' git control directories
/// ([`WorktreePaths::git_control_dirs`]), with `bytes`. Callers pass
/// `Durability::Full`, or `Unsynced` in a test.
///
/// The parent must exist; it is opened as [`open_control_parent`] describes. `before_rename` is
/// [`publish_file`]'s last refusal.
///
/// # Errors
///
/// Fails when `target` lies outside the control directories, its parent is
/// absent, or [`publish_file`] fails.
pub(in crate::storage) fn publish_git_control_file(
    paths: &WorktreePaths,
    target: &Path,
    bytes: &[u8],
    durability: Durability,
    before_rename: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let (parent, leaf) = open_control_parent(paths, target, false)?;
    publish_file(
        &parent,
        leaf,
        bytes,
        FileMode::Regular,
        durability,
        before_rename,
    )
    .with_context(|| format!("publishing {}", target.display()))
}

/// Remove `target`, a file under one of `paths`' git control directories, and
/// sync its directory unless `durability` is `Unsynced`; an absent file is
/// already removed.
///
/// # Errors
///
/// Fails when `target` lies outside the control directories, its parent is
/// absent, or the removal or the sync fails.
pub(in crate::storage) fn remove_git_control_file(
    paths: &WorktreePaths,
    target: &Path,
    durability: Durability,
) -> Result<()> {
    let (parent, leaf) = open_control_parent(paths, target, false)?;
    match parent.remove_file(leaf) {
        Ok(()) => sync_directory_for(&parent, durability),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
    .with_context(|| format!("removing {}", target.display()))
}

/// The parent of `target`, opened by [`open_control_dir`] (created first when
/// `create` holds), and its leaf name, once `target` is shown to lie beneath
/// one of `paths`' control directories.
///
/// # Errors
///
/// Fails when `target` lies outside the control directories or its parent
/// cannot be opened.
pub(in crate::storage) fn open_control_parent<'t>(
    paths: &WorktreePaths,
    target: &'t Path,
    create: bool,
) -> Result<(Dir, &'t OsStr)> {
    let beneath = |dir: &Path| {
        target.strip_prefix(dir).is_ok_and(|rest| {
            matches!(
                RootRelativePath::parse(rest),
                Ok(RootRelativePath::Descendant(_))
            )
        })
    };
    let (Some(parent), Some(leaf)) = (target.parent(), target.file_name()) else {
        anyhow::bail!("{} names no control file", target.display());
    };
    if !paths.git_control_dirs().any(|dir| beneath(&dir)) {
        anyhow::bail!(
            "{} lies outside the git control directories",
            target.display()
        );
    }
    Ok((open_control_dir(paths, parent, create)?, leaf))
}

/// Open `target`, a file under one of `paths`' control directories, for
/// appending, creating it when absent; its leaf is opened without following a
/// link.
///
/// # Errors
///
/// As [`open_control_parent`], or when the leaf is a link or cannot be opened.
pub(in crate::storage) fn open_control_append(
    paths: &WorktreePaths,
    target: &Path,
) -> Result<std::fs::File> {
    let (parent, leaf) = open_control_parent(paths, target, false)?;
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    options._cap_fs_ext_follow(FollowSymlinks::No);
    Ok(parent
        .open_with(leaf, &options)
        .with_context(|| format!("opening {}", target.display()))?
        .into_std())
}

/// The bytes of `target`, a file under one of `paths`' control directories,
/// read through [`open_control_parent`] with the leaf opened without following
/// a link; `None` when the file or its directory is absent.
///
/// # Errors
///
/// As [`open_control_parent`], or when the leaf is a link or cannot be read.
pub(in crate::storage) fn read_control_file(
    paths: &WorktreePaths,
    target: &Path,
) -> Result<Option<Vec<u8>>> {
    if target.parent().map_or(Ok(true), is_absent)? {
        return Ok(None);
    }
    let (parent, leaf) = open_control_parent(paths, target, false)?;
    match super::capability_fs::read_leaf_nofollow(&parent, leaf, target) {
        Ok(bytes) => Ok(bytes),
        // The I/O cause stays in the chain so its classification survives.
        Err(super::capability_fs::CapabilityFsError::Io(error)) => Err(anyhow::Error::from(error)),
        Err(error) => Err(anyhow::Error::from(error)),
    }
    .with_context(|| format!("reading {}", target.display()))
}

/// The entry names of `dir`, a directory under one of `paths`' control
/// directories, opened by [`open_control_dir`]; empty when it is absent.
///
/// # Errors
///
/// As [`open_control_dir`], or when the directory cannot be read.
pub(in crate::storage) fn list_control_dir(
    paths: &WorktreePaths,
    dir: &Path,
) -> Result<Vec<std::ffi::OsString>> {
    if is_absent(dir)? {
        return Ok(Vec::new());
    }
    open_control_dir(paths, dir, false)?
        .entries()?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<_>>()
        .with_context(|| format!("listing {}", dir.display()))
}

/// Whether `path` names no entry. Only `NotFound` means absent; any other
/// failure to inspect it is an error, so an unreadable control directory is
/// never reported as empty.
///
/// # Errors
///
/// The entry cannot be inspected for a reason other than its absence.
pub(in crate::storage) fn is_absent(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error).with_context(|| format!("inspecting {}", path.display())),
    }
}

/// `dir` relative to the data root, when it lies in a store repository's
/// `control/`.
fn store_control_relative<'d>(paths: &WorktreePaths, dir: &'d Path) -> Option<&'d Path> {
    (paths.has_store_control_plane() && dir.starts_with(&paths.shared_jit))
        .then(|| dir.strip_prefix(&paths.local_jit).ok())
        .flatten()
}

/// Open `dir`, a directory under one of `paths`' control directories, creating
/// it with its missing ancestors when `create` holds. In a store repository's
/// `control/` every component is reached from the data root without following
/// links and a created directory is synced; under a Git directory `dir` is
/// opened following links.
///
/// # Errors
///
/// Fails when a component is absent and not created, cannot be created, or, in
/// `control/`, is a link.
pub(in crate::storage) fn open_control_dir(
    paths: &WorktreePaths,
    dir: &Path,
    create: bool,
) -> Result<Dir> {
    let context = || format!("opening {}", dir.display());
    let Some(relative) = store_control_relative(paths, dir) else {
        if create {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        return open_dir_following(dir).with_context(context);
    };
    let root =
        super::capability_fs::open_absolute_dir_nofollow(&paths.local_jit).with_context(context)?;
    if !create {
        let relative = RootRelativePath::parse(relative).with_context(context)?;
        return super::capability_fs::open_descendant_dir_nofollow(&root, &relative)
            .with_context(context);
    }
    let mut handles = super::capability_fs::DirectoryHandles::new(&root);
    let opened = handles
        .open_or_create_dir(relative)
        .with_context(context)?
        .try_clone()?;
    handles.sync_changed().with_context(context)?;
    Ok(opened)
}

/// Create `dir` as [`open_control_dir`] does.
///
/// # Errors
///
/// As [`open_control_dir`].
pub(in crate::storage) fn create_control_dir(paths: &WorktreePaths, dir: &Path) -> Result<()> {
    open_control_dir(paths, dir, true).map(drop)
}

/// Open the directory at `path`, following links, as a handle that can be
/// synced; `Dir::open_ambient_dir` yields one fsync refuses.
pub(in crate::storage) fn open_dir_following(path: &Path) -> std::io::Result<Dir> {
    let directory = std::fs::File::open(path)?;
    match directory.metadata()?.is_dir() {
        true => Ok(Dir::from_std_file(directory)),
        false => Err(std::io::Error::new(
            std::io::ErrorKind::NotADirectory,
            format!("{} is not a directory", path.display()),
        )),
    }
}

const STAGE_PREFIX: &str = ".jit-stage.";
const STAGE_SUFFIX: &str = ".tmp";

/// A stage name for a publication beside its target: a random UUID, so no
/// other writer draws it and nothing can be waiting at it, and `.tmp`, so a
/// stage its publication never renamed is reclaimed by the orphan sweep in
/// [`super::temp_cleanup`].
pub(in crate::storage) fn unique_stage_name() -> String {
    format!(
        "{STAGE_PREFIX}{}{STAGE_SUFFIX}",
        uuid::Uuid::new_v4().simple()
    )
}

/// Whether `name` is one [`unique_stage_name`] draws.
#[cfg(test)]
pub(in crate::storage) fn is_stage_name(name: &str) -> bool {
    name.strip_prefix(STAGE_PREFIX)
        .and_then(|rest| rest.strip_suffix(STAGE_SUFFIX))
        .is_some_and(|id| uuid::Uuid::try_parse(id).is_ok())
}

/// [`create_staged_file`], returning once the file is durable.
pub(in crate::storage) fn write_staged_file(
    parent: &Dir,
    leaf: impl AsRef<Path>,
    content: impl Read,
    mode: FileMode,
) -> std::io::Result<()> {
    write_staged_file_for(parent, leaf, content, mode, Durability::Full)
}

/// [`write_staged_file`], leaving the file unsynced for `Unsynced`.
pub(in crate::storage) fn write_staged_file_for(
    parent: &Dir,
    leaf: impl AsRef<Path>,
    content: impl Read,
    mode: FileMode,
    durability: Durability,
) -> std::io::Result<()> {
    let file = create_staged_file(parent, leaf, content, mode)?;
    match durability {
        #[cfg(any(test, feature = "test-support"))]
        Durability::Unsynced => Ok(()),
        _ => file.sync_all(),
    }
}

/// Write `content` under `mode` as a new file named `leaf`, unsynced. Every
/// staged file in storage is created here, whichever publication writes it.
///
/// The open creates the file or fails: an occupied name is never opened
/// through, so no symlink carries the bytes elsewhere and no occupant is
/// truncated (`@/inv/atomic-writes`).
fn create_staged_file(
    parent: &Dir,
    leaf: impl AsRef<Path>,
    mut content: impl Read,
    mode: FileMode,
) -> std::io::Result<cap_std::fs::File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    options._cap_fs_ext_follow(FollowSymlinks::No);
    let mut file = parent.open_with(leaf, &options)?;
    std::io::copy(&mut content, &mut file)?;
    #[cfg(unix)]
    file.set_permissions(permissions(mode))?;
    #[cfg(not(unix))]
    let _ = mode;
    Ok(file)
}

/// The permission bits a staged file carries.
#[cfg(unix)]
fn permissions(mode: FileMode) -> cap_std::fs::Permissions {
    use cap_std::fs::PermissionsExt;

    cap_std::fs::Permissions::from_mode(match mode {
        FileMode::Regular => 0o644,
        FileMode::Executable => 0o755,
    })
}

/// Fsync `directory`, so entries created, renamed or removed in it survive a
/// crash; a file's own bytes need their own sync.
pub(in crate::storage) fn sync_capability_directory(directory: &Dir) -> std::io::Result<()> {
    directory.try_clone()?.into_std_file().sync_all()
}

/// [`sync_capability_directory`], skipped for `Unsynced`.
pub(in crate::storage) fn sync_directory_for(
    directory: &Dir,
    durability: Durability,
) -> std::io::Result<()> {
    match durability {
        #[cfg(any(test, feature = "test-support"))]
        Durability::Unsynced => Ok(()),
        _ => sync_capability_directory(directory),
    }
}

#[cfg(target_os = "linux")]
pub(in crate::storage) fn rename_noreplace_cap(
    source_dir: &Dir,
    source: impl AsRef<OsStr>,
    target_dir: &Dir,
    target: impl AsRef<OsStr>,
) -> std::io::Result<()> {
    use nix::fcntl::{renameat2, RenameFlags};
    renameat2(
        source_dir,
        source.as_ref(),
        target_dir,
        target.as_ref(),
        RenameFlags::RENAME_NOREPLACE,
    )
    .map_err(std::io::Error::from)
}

#[cfg(not(target_os = "linux"))]
pub(in crate::storage) fn rename_noreplace_cap(
    _source_dir: &Dir,
    _source: impl AsRef<OsStr>,
    _target_dir: &Dir,
    _target: impl AsRef<OsStr>,
) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "atomic no-replace rename is unsupported on this target",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::temp_cleanup::cleanup_orphaned_temp_files;
    use std::collections::HashSet;
    use tempfile::TempDir;

    /// A stage name a test can occupy, standing in for one drawn at random.
    const OCCUPIED_STAGE: &str = ".jit-stage.occupied.tmp";

    fn directory_handle(path: &Path) -> Dir {
        crate::storage::capability_fs::open_absolute_dir_nofollow(path).unwrap()
    }

    /// A handle to `path` that resolves names beneath it but cannot be synced:
    /// an `O_PATH` descriptor, which fsync refuses.
    #[cfg(target_os = "linux")]
    fn unsyncable_directory(path: &Path) -> Dir {
        use nix::fcntl::{open, OFlag};
        use nix::sys::stat::Mode;

        let descriptor = open(
            path,
            OFlag::O_PATH | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .unwrap();
        Dir::from_std_file(std::fs::File::from(descriptor))
    }

    /// Every entry name in `path`.
    fn entries(path: &Path) -> HashSet<String> {
        std::fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    fn publish(parent: &Dir, durability: Durability) -> std::io::Result<()> {
        publish_file(
            parent,
            "target.json",
            b"published",
            FileMode::Regular,
            durability,
            || Ok(()),
        )
    }

    #[test]
    fn test_publish_file_replaces_the_target_and_leaves_no_stage() {
        let directory = TempDir::new().unwrap();
        std::fs::write(directory.path().join("target.json"), b"previous").unwrap();

        publish(&directory_handle(directory.path()), Durability::Full).unwrap();

        assert_eq!(
            std::fs::read(directory.path().join("target.json")).unwrap(),
            b"published"
        );
        assert_eq!(
            entries(directory.path()),
            HashSet::from(["target.json".into()])
        );
    }

    /// A parent the process may not write into refuses the stage itself.
    #[cfg(unix)]
    #[test]
    fn test_publish_file_failed_stage_write_leaves_the_previous_target_and_no_stage() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TempDir::new().unwrap();
        let parent = directory.path().join("parent");
        std::fs::create_dir(&parent).unwrap();
        std::fs::write(parent.join("target.json"), b"previous").unwrap();
        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o500)).unwrap();

        let outcome = publish(&directory_handle(&parent), Durability::Full);

        std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(
            outcome.is_err(),
            "the stage was written into a read-only parent"
        );
        assert_eq!(
            std::fs::read(parent.join("target.json")).unwrap(),
            b"previous"
        );
        assert_eq!(entries(&parent), HashSet::from(["target.json".into()]));
    }

    /// A non-empty directory at the target is one the rename cannot replace.
    #[test]
    fn test_publish_file_failed_rename_leaves_the_previous_target_and_no_stage() {
        let directory = TempDir::new().unwrap();
        std::fs::create_dir(directory.path().join("target.json")).unwrap();
        std::fs::write(directory.path().join("target.json/held"), b"previous").unwrap();

        let outcome = publish(&directory_handle(directory.path()), Durability::Full);

        assert!(
            outcome.is_err(),
            "the rename replaced a non-empty directory"
        );
        assert_eq!(
            std::fs::read(directory.path().join("target.json/held")).unwrap(),
            b"previous"
        );
        assert_eq!(
            entries(directory.path()),
            HashSet::from(["target.json".into()])
        );
    }

    #[test]
    fn test_publish_file_refused_before_rename_leaves_the_previous_target_and_no_stage() {
        let directory = TempDir::new().unwrap();
        std::fs::write(directory.path().join("target.json"), b"previous").unwrap();

        let outcome = publish_file(
            &directory_handle(directory.path()),
            "target.json",
            b"published",
            FileMode::Regular,
            Durability::Full,
            || Err(std::io::Error::other("refused")),
        );

        assert!(outcome.is_err());
        assert_eq!(
            std::fs::read(directory.path().join("target.json")).unwrap(),
            b"previous"
        );
        assert_eq!(
            entries(directory.path()),
            HashSet::from(["target.json".into()])
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_publish_file_full_reports_a_directory_sync_failure() {
        let directory = TempDir::new().unwrap();

        let outcome = publish(&unsyncable_directory(directory.path()), Durability::Full);

        assert!(
            outcome.is_err(),
            "the publication returned without syncing its parent"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_publish_file_deferred_leaves_the_directory_sync_to_its_caller() {
        let directory = TempDir::new().unwrap();

        publish(
            &unsyncable_directory(directory.path()),
            Durability::Deferred,
        )
        .unwrap();

        assert_eq!(
            std::fs::read(directory.path().join("target.json")).unwrap(),
            b"published"
        );
    }

    #[test]
    fn test_unique_stage_name_is_distinct_across_concurrent_writers_to_one_target() {
        let names = std::thread::scope(|scope| {
            let writers = (0..16)
                .map(|_| scope.spawn(|| (0..16).map(|_| unique_stage_name()).collect::<Vec<_>>()))
                .collect::<Vec<_>>();
            writers
                .into_iter()
                .flat_map(|writer| writer.join().unwrap())
                .collect::<HashSet<_>>()
        });

        assert_eq!(
            names.len(),
            256,
            "two writers drew one stage name, which a create-new open turns into a refused publication"
        );
    }

    /// A stage is reconstructible from what its publication was given, so the
    /// sweep is its reclaim path.
    #[test]
    fn test_unique_stage_name_is_reclaimed_by_the_orphan_temp_sweep() {
        let directory = TempDir::new().unwrap();
        let orphan = directory.path().join(unique_stage_name());
        std::fs::write(&orphan, b"a stage its publication never renamed").unwrap();

        assert_eq!(cleanup_orphaned_temp_files(directory.path(), 0).unwrap(), 1);
        assert!(!orphan.exists(), "the sweep left the orphaned stage");
    }

    #[cfg(unix)]
    #[test]
    fn test_write_staged_file_refuses_a_symlink_occupying_the_staged_name() {
        let directory = TempDir::new().unwrap();
        let unrelated = directory.path().join("unrelated.json");
        std::fs::write(&unrelated, b"a file the record never named").unwrap();
        // Relative and in-tree: a confined handle resolves it, where it refuses
        // an absolute target outright.
        std::os::unix::fs::symlink("unrelated.json", directory.path().join(OCCUPIED_STAGE))
            .unwrap();
        let parent = directory_handle(directory.path());

        let outcome = write_staged_file(
            &parent,
            OCCUPIED_STAGE,
            &b"published"[..],
            FileMode::Regular,
        );

        assert!(
            outcome.is_err(),
            "the staging opened through a symlink waiting at its name"
        );
        assert_eq!(
            std::fs::read(&unrelated).unwrap(),
            b"a file the record never named",
            "the staged bytes landed on a path the record never named"
        );
    }

    #[test]
    fn test_write_staged_file_refuses_a_file_occupying_the_staged_name() {
        let directory = TempDir::new().unwrap();
        let occupant = directory.path().join(OCCUPIED_STAGE);
        std::fs::write(&occupant, b"a staging another application holds").unwrap();
        let parent = directory_handle(directory.path());

        let outcome = write_staged_file(
            &parent,
            OCCUPIED_STAGE,
            &b"published"[..],
            FileMode::Regular,
        );

        assert!(outcome.is_err(), "the staging truncated an occupied name");
        assert_eq!(
            std::fs::read(&occupant).unwrap(),
            b"a staging another application holds"
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_publish_control_file_refuses_a_symlinked_data_root() {
        let directory = TempDir::new().unwrap();
        let real = directory.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let linked = directory.path().join(".jit");
        std::os::unix::fs::symlink(&real, &linked).unwrap();

        let outcome = publish_control_file(&linked, ControlFile::ServerPid, b"published");

        assert!(
            outcome.is_err(),
            "the publication followed the data root link"
        );
        assert!(entries(&real).is_empty());
    }

    #[test]
    fn test_publish_control_file_over_an_absent_data_root_creates_nothing() {
        let directory = TempDir::new().unwrap();
        let data_root = directory.path().join(".jit");

        let outcome = publish_control_file(&data_root, ControlFile::WorktreeIdentity, b"published");

        assert!(outcome.is_err());
        assert!(!data_root.exists(), "the publication created the data root");
    }

    fn publish_git(paths: &WorktreePaths, target: &Path) -> Result<()> {
        publish_git_control_file(paths, target, b"published", Durability::Full, || Ok(()))
    }

    #[test]
    fn test_publish_git_control_file_refuses_a_target_outside_the_control_directories() {
        let directory = TempDir::new().unwrap();
        let paths = crate::test_utils::primary_checkout_paths(directory.path());
        std::fs::create_dir_all(&paths.shared_jit).unwrap();
        let outside = [
            paths.local_jit.join("worktree.json"),
            paths.common_dir.join("config"),
            paths.shared_jit.join("../config"),
            paths.shared_jit.clone(),
        ];

        for target in outside {
            assert!(
                publish_git(&paths, &target).is_err(),
                "{}",
                target.display()
            );
        }
        assert!(entries(&paths.shared_jit).is_empty());
        assert_eq!(entries(&paths.common_dir), HashSet::from(["jit".into()]));
    }

    #[test]
    fn test_publish_git_control_file_into_an_absent_directory_creates_nothing() {
        let directory = TempDir::new().unwrap();
        let paths = crate::test_utils::primary_checkout_paths(directory.path());
        std::fs::create_dir_all(&paths.shared_jit).unwrap();
        let leases = paths.shared_jit.join("leases");

        assert!(publish_git(&paths, &leases.join("lease.json")).is_err());
        assert!(!leases.exists(), "the publication created its parent");
    }

    /// A store repository's `control/` is reached without following links, so
    /// claims and identity writes refuse a linked one and write nothing
    /// through it.
    #[cfg(unix)]
    #[test]
    fn test_control_writes_over_a_store_repository_refuse_a_linked_control_directory() {
        let (directory, paths, coordinator) = store_control_fixture();
        let elsewhere = directory.path().join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("locks")).unwrap();
        std::fs::write(elsewhere.join("locks/stale.lock"), "").unwrap();
        std::fs::write(elsewhere.join("orphan.tmp"), "").unwrap();
        let before = crate::test_utils::tree_entries(&elsewhere);
        std::os::unix::fs::symlink(&elsewhere, &paths.shared_jit).unwrap();

        assert!(create_control_dir(&paths, &paths.shared_jit.join("leases")).is_err());
        assert!(publish_git(&paths, &paths.shared_jit.join("claims.seq")).is_err());
        assert!(coordinator.init().is_err());
        assert!(coordinator.lock().is_err());
        assert!(
            crate::storage::worktree_identity::load_or_create_worktree_identity(&paths, "main")
                .is_err()
        );
        assert!(crate::storage::temp_cleanup::cleanup_control_temp_files(&paths, 0).is_err());
        assert!(crate::storage::lock_cleanup::cleanup_stale_control_locks(&paths).is_err());
        assert_eq!(crate::test_utils::tree_entries(&elsewhere), before);
    }

    /// Leaves in a store repository's `control/` are opened without following
    /// links: a linked lock, lock metadata or claim log is refused and its
    /// target, beside it so that only the no-follow open refuses it, keeps its
    /// bytes.
    #[cfg(unix)]
    #[test]
    fn test_control_writes_over_a_store_repository_refuse_linked_leaves() {
        let (_directory, paths, coordinator) = store_control_fixture();
        let link = |leaf: &str| {
            let path = paths.shared_jit.join(leaf);
            let parent = path.parent().unwrap();
            std::fs::create_dir_all(parent).unwrap();
            std::fs::write(parent.join("kept"), "kept").unwrap();
            std::os::unix::fs::symlink("kept", &path).unwrap();
            path
        };

        let meta = link("locks/claims.lock.meta");
        assert!(
            coordinator.lock().is_err(),
            "the lock metadata was followed"
        );
        std::fs::remove_file(&meta).unwrap();

        let log = link("claims.jsonl");
        let issue = crate::test_utils::issue_id(1);
        let now = chrono::Utc::now();
        let expired = crate::storage::claim_coordinator::Lease {
            lease_id: uuid::Uuid::new_v4().to_string().try_into().unwrap(),
            issue_id: issue.clone(),
            agent_id: crate::domain::Assignee::SYSTEM_RECOVERY,
            worktree_id: "wt:0000aaaa".parse().unwrap(),
            branch: None,
            ttl_secs: 1,
            acquired_at: now - chrono::Duration::hours(1),
            expires_at: Some(now - chrono::Duration::minutes(59)),
            last_beat: now - chrono::Duration::hours(1),
        };
        std::fs::create_dir_all(WorktreePaths::leases_dir(&paths.shared_jit)).unwrap();
        std::fs::write(
            WorktreePaths::lease_path(&paths.shared_jit, &issue),
            serde_json::to_vec(&expired).unwrap(),
        )
        .unwrap();
        assert!(
            coordinator.evict_lapsed().is_err(),
            "the claim log was followed"
        );
        std::fs::remove_file(&log).unwrap();

        std::fs::remove_file(paths.shared_jit.join("locks/claims.lock")).unwrap();
        link("locks/claims.lock");
        assert!(coordinator.lock().is_err(), "the lock file was followed");

        for kept in ["kept", "locks/kept"] {
            assert_eq!(
                std::fs::read_to_string(paths.shared_jit.join(kept)).unwrap(),
                "kept"
            );
        }
    }

    /// Only absence reads as no leases: an unsearchable control directory
    /// fails the lease read instead of reporting none.
    #[cfg(unix)]
    #[test]
    fn test_lease_reads_over_a_store_repository_fail_on_an_unsearchable_control_directory() {
        use std::os::unix::fs::PermissionsExt;
        let (_directory, paths, _) = store_control_fixture();
        let leases = WorktreePaths::leases_dir(&paths.shared_jit);
        std::fs::create_dir_all(&leases).unwrap();
        let issue = crate::test_utils::issue_id(1);
        std::fs::write(WorktreePaths::lease_path(&paths.shared_jit, &issue), "{}").unwrap();
        let now = chrono::Utc::now();

        for dir in [&leases, &paths.shared_jit] {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o000)).unwrap();
            let unrestricted = std::fs::read_dir(dir).is_ok();
            let listed = crate::storage::claim_coordinator::read_leases(&paths);
            let read = crate::storage::claim_coordinator::read_active_lease(&paths, &issue, now);
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            if unrestricted {
                return; // Permissions do not bind this user, as for root.
            }
            assert!(listed.is_err(), "{}: {listed:?}", dir.display());
            assert!(read.is_err(), "{}: {read:?}", dir.display());
        }
    }

    /// A store repository's paths with a coordinator over them.
    fn store_control_fixture() -> (TempDir, WorktreePaths, crate::storage::ClaimCoordinator) {
        let directory = TempDir::new().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let (repository, _, store) = crate::test_utils::store_repository_layout(&root);
        let paths = WorktreePaths::detect_for_data_root(&store, repository.root()).unwrap();
        let coordinator = crate::storage::ClaimCoordinator::new(
            paths.clone(),
            crate::storage::FileLocker::new(std::time::Duration::from_secs(1)),
            "wt:0000aaaa".parse().unwrap(),
            crate::domain::Assignee::SYSTEM_RECOVERY,
        )
        .with_fsync(false);
        (directory, paths, coordinator)
    }

    #[cfg(unix)]
    #[test]
    fn test_publish_git_control_file_follows_a_linked_control_directory() {
        let directory = TempDir::new().unwrap();
        let paths = crate::test_utils::primary_checkout_paths(directory.path());
        let elsewhere = directory.path().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::create_dir_all(&paths.common_dir).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &paths.shared_jit).unwrap();

        publish_git(&paths, &paths.shared_jit.join("claims.seq")).unwrap();

        assert_eq!(
            std::fs::read(elsewhere.join("claims.seq")).unwrap(),
            b"published"
        );
        assert_eq!(entries(&elsewhere), HashSet::from(["claims.seq".into()]));
    }
}
