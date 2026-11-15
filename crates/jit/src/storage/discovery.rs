//! Repository root discovery.
//!
//! Mirrors git's own algorithm for locating a repository from an arbitrary
//! working directory: start at the current directory and walk upward through
//! ancestors, stopping at the first directory that contains an *initialized*
//! `.jit` repository. A directory counts only when its `.jit` holds an
//! `index.json`; a bare or partial `.jit` (stray test litter, an interrupted
//! `jit init`, a lone `worktree.json`) is skipped and the walk continues, so
//! an unrelated `.jit` in a shared ancestor cannot hijack resolution. The walk
//! does not cross a `.git` boundary — once an ancestor containing `.git` has
//! been checked (inclusive) and found not to hold an initialized `.jit`,
//! discovery halts there rather than escaping into an unrelated ancestor's
//! `.jit`. A boundary that is itself an initialized `.jit` is a store kept in
//! its own repository, selected from inside. The walk is naturally bounded:
//! `Path::ancestors` yields a finite chain that ends at the filesystem root.
//!
//! An explicit `JIT_DATA_DIR` override always takes precedence over discovery;
//! that check lives in the caller (`main.rs`), not here.

use crate::repository_state::{
    RepositoryLayout, RepositoryLayoutError, RepositoryRootEvidence, VirtualPath,
};
use crate::storage::redo_record::{RECORD_FILE_NAME, RECORD_SCRATCH_DIR};
use std::path::{Path, PathBuf};

// This layout only names lexical discovery probes; opening the selected repository
// acquires filesystem evidence at the storage boundary.
fn discovery_index_path(worktree: &Path, data: &Path) -> Result<PathBuf, RepositoryLayoutError> {
    let layout = RepositoryLayout::new(
        RepositoryRootEvidence::new(worktree, "discovery-worktree", true),
        RepositoryRootEvidence::new(data, "discovery-data", true),
    )?;
    layout.resolve(&VirtualPath::INDEX)
}

/// A store discovery selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredStore {
    /// The selected data root.
    pub data_root: PathBuf,
    /// The root Git-optional commands use when the store is outside Git: the
    /// directory holding the `.jit`, or the invocation directory when the walk
    /// started inside a store that is its own repository's top level.
    pub worktree_root: PathBuf,
}

/// Walk upward from `start`, using `exists` to probe each candidate path, to
/// find the nearest ancestor directory containing an initialized `.jit`
/// repository.
///
/// This is the pure core of [`discover_jit_dir`]: it takes an existence
/// predicate rather than touching the filesystem directly, so the traversal
/// and boundary logic can be unit tested against a synthetic directory layout.
///
/// A candidate `.jit` counts only when it holds an `index.json` — the predicate
/// is probed at `<ancestor>/.jit/index.json`, not merely `<ancestor>/.jit`. A
/// bare or partial `.jit` is ignored and the walk continues upward, so stray
/// or interrupted `.jit` directories in shared ancestors (e.g. a CI temp root)
/// cannot capture discovery.
///
/// Stops as soon as an ancestor containing `.git` has been checked (inclusive)
/// and found not to hold an initialized `.jit` — it does not consult any
/// ancestor above that directory. A boundary ancestor that is itself an
/// initialized `.jit` is a store kept in its own repository and is selected,
/// with `start` as its worktree root.
pub fn discover_from(start: &Path, exists: impl Fn(&Path) -> bool) -> Option<DiscoveredStore> {
    discover_with(start, &exists, |parent, data| {
        Some(exists(&discovery_index_path(parent, data).ok()?))
    })
}

/// Find the nearest ancestor of `start` (inclusive) that contains an
/// initialized `.jit` repository, mirroring git's own repository-root
/// discovery.
///
/// Returns `None` when no such ancestor exists within the `.git` boundary (see
/// [`discover_from`]) or up to the filesystem root. Callers should fall back
/// to a default location (conventionally `<start>/.jit`) in that case, so the
/// eventual "repository not found" error names a sensible path.
///
/// Does not consult the `JIT_DATA_DIR` override — callers must check that
/// first, as it always takes precedence over discovery.
pub fn discover_jit_dir(start: &Path) -> Option<DiscoveredStore> {
    discover_from(start, Path::exists)
}

/// Discover the nearest repository that may need mutation-time recovery.
///
/// In addition to an initialized `.jit/index.json`, this recognizes a pending
/// redo record under the data root's scratch directory, so a repository whose
/// index a crash left unwritten still reaches the session open that applies it.
/// A random bare `.jit/` still does not capture discovery.
pub fn discover_recovery_jit_dir(start: &Path) -> Option<DiscoveredStore> {
    discover_recovery_from(start, Path::exists)
}

/// Pure core of [`discover_recovery_jit_dir`].
pub fn discover_recovery_from(
    start: &Path,
    exists: impl Fn(&Path) -> bool,
) -> Option<DiscoveredStore> {
    discover_with(start, &exists, |parent, data| {
        let initialized = exists(&discovery_index_path(parent, data).ok()?);
        Some(initialized || exists(&data.join(RECORD_SCRATCH_DIR).join(RECORD_FILE_NAME)))
    })
}

/// The walk shared by both discoveries; `holds_store(parent, data)` answers
/// whether `data`, mounted in `parent`, is a store, and `None` aborts the walk.
fn discover_with(
    start: &Path,
    exists: impl Fn(&Path) -> bool,
    holds_store: impl Fn(&Path, &Path) -> Option<bool>,
) -> Option<DiscoveredStore> {
    for ancestor in start.ancestors() {
        let candidate = ancestor.join(".jit");
        if holds_store(ancestor, &candidate)? {
            return Some(DiscoveredStore {
                data_root: candidate,
                worktree_root: ancestor.to_path_buf(),
            });
        }
        if exists(&ancestor.join(".git")) {
            let parent = ancestor.parent()?;
            let is_own_store = ancestor.file_name() == Some(std::ffi::OsStr::new(".jit"))
                && holds_store(parent, ancestor)?;
            return is_own_store.then(|| DiscoveredStore {
                data_root: ancestor.to_path_buf(),
                worktree_root: start.to_path_buf(),
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::fs;

    /// Build an `exists` predicate backed by a fixed set of paths, so tests
    /// exercise the traversal/boundary logic without touching the real
    /// filesystem.
    fn exists_in(set: HashSet<PathBuf>) -> impl Fn(&Path) -> bool {
        move |p: &Path| set.contains(p)
    }

    /// The data root a discovery selected.
    fn data_root(discovered: Option<DiscoveredStore>) -> Option<PathBuf> {
        discovered.map(|store| store.data_root)
    }

    /// Path to the `index.json` marker inside a `.jit` at `dir`, the presence
    /// of which is what makes a directory count as an initialized repository.
    fn index_in(dir: &str) -> PathBuf {
        let data = PathBuf::from(dir).join(".jit");
        discovery_index_path(Path::new(dir), &data).unwrap()
    }

    #[test]
    fn test_discover_from_finds_jit_in_current_directory() {
        let set = HashSet::from([index_in("/repo")]);
        let found = data_root(discover_from(Path::new("/repo"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_walks_up_from_nested_subdirectory() {
        // REQ-01: a deeply nested cwd resolves to the repo root's `.jit`.
        let set = HashSet::from([index_in("/repo")]);
        let found = data_root(discover_from(
            Path::new("/repo/crates/jit/src"),
            exists_in(set),
        ));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_finds_repo_when_cwd_is_inside_dot_jit() {
        // REQ-01: running from inside `.jit/issues` itself still resolves —
        // `.jit` has no nested `.jit` of its own, so the walk climbs past it to
        // the repo root, which does.
        let set = HashSet::from([index_in("/repo")]);
        let data = Path::new("/repo/.jit");
        let layout = RepositoryLayout::new(
            RepositoryRootEvidence::new("/repo", "test-worktree", true),
            RepositoryRootEvidence::new(data, "test-data", true),
        )
        .unwrap();
        let found = data_root(discover_from(
            &layout.resolve(&VirtualPath::ISSUES).unwrap(),
            exists_in(set),
        ));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_skips_bare_jit_without_index() {
        // Regression: a bare `.jit` (no index.json) in a shared ancestor — e.g.
        // stray CI-temp litter — must NOT be bound. The walk skips it and finds
        // the initialized repo higher up instead.
        let set = HashSet::from([
            PathBuf::from("/shared/.jit"), // bare, no index.json -> skipped
            index_in("/shared/proj"),      // initialized repo
        ]);
        let found = data_root(discover_from(Path::new("/shared/proj/sub"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/shared/proj/.jit")));
    }

    #[test]
    fn test_discover_from_bare_jit_only_yields_none() {
        // A bare `.jit` and nothing initialized anywhere resolves to None, so
        // the caller reports "not found" rather than binding to the partial dir.
        let set = HashSet::from([PathBuf::from("/shared/.jit")]);
        let found = data_root(discover_from(Path::new("/shared/tmp/xyz"), exists_in(set)));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_from_stops_at_git_boundary() {
        // REQ-02: an unrelated ancestor `.jit` beyond the `.git` boundary must
        // never be reached.
        let set = HashSet::from([
            index_in("/workspace"),                // unrelated ancestor repo
            PathBuf::from("/workspace/repo/.git"), // boundary
        ]);
        let found = data_root(discover_from(
            Path::new("/workspace/repo/sub"),
            exists_in(set),
        ));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_from_checks_git_directory_itself_inclusive() {
        // The directory containing `.git` is still checked for `.jit` before
        // the boundary halts discovery (the boundary is inclusive).
        let set = HashSet::from([index_in("/repo"), PathBuf::from("/repo/.git")]);
        let found = data_root(discover_from(Path::new("/repo/sub"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_returns_none_when_nothing_found_up_to_root() {
        // REQ-05: the walk terminates (rather than looping forever) when
        // nothing matches anywhere up to the filesystem root.
        let found = data_root(discover_from(
            Path::new("/a/b/c/d/e/f"),
            exists_in(HashSet::new()),
        ));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_from_stops_at_root_even_without_git_boundary() {
        // REQ-05, restated at the root itself: with no `.git` anywhere and no
        // `.jit` anywhere, the walk still reaches "/" and halts rather than
        // panicking or looping.
        let found = data_root(discover_from(Path::new("/x/y"), exists_in(HashSet::new())));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_jit_dir_uses_real_filesystem() {
        // Smoke test for the real-filesystem wrapper against a tempdir fixture.
        let temp = tempfile::tempdir().unwrap();
        let jit = temp.path().join(".jit");
        fs::create_dir(&jit).unwrap();
        let layout = crate::test_utils::repository_layout_for_data_root(&jit);
        fs::write(layout.resolve(&VirtualPath::INDEX).unwrap(), "{}").unwrap();
        let nested = temp.path().join("a/b");
        fs::create_dir_all(&nested).unwrap();

        let found = data_root(discover_jit_dir(&nested));
        assert_eq!(found, Some(temp.path().join(".jit")));
    }

    #[test]
    fn test_discover_jit_dir_real_filesystem_skips_bare_jit() {
        // Regression for the shared-temp-root poisoning: a bare `.jit` (no
        // index.json) at an ancestor is ignored, so discovery reports None
        // rather than binding to it. `.git` bounds the walk within the tempdir.
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join(".git")).unwrap();
        fs::create_dir(temp.path().join(".jit")).unwrap(); // bare, no index.json
        let nested = temp.path().join("a/b");
        fs::create_dir_all(&nested).unwrap();

        let found = data_root(discover_jit_dir(&nested));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_jit_dir_real_filesystem_none_within_bounded_tree() {
        // A `.git` marker bounds discovery within the tempdir so this assertion
        // holds regardless of what exists further up the real filesystem.
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join(".git")).unwrap();
        let nested = temp.path().join("a/b");
        fs::create_dir_all(&nested).unwrap();

        let found = data_root(discover_jit_dir(&nested));
        assert_eq!(found, None);
    }

    #[test]
    fn test_recovery_discovery_finds_a_pending_record_without_an_index() {
        let set = HashSet::from([
            PathBuf::from("/repo/.git"),
            PathBuf::from("/repo/.jit")
                .join(RECORD_SCRATCH_DIR)
                .join(RECORD_FILE_NAME),
        ]);
        let found = data_root(discover_recovery_from(
            Path::new("/repo/sub"),
            exists_in(set),
        ));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_recovery_discovery_still_skips_unrelated_bare_jit() {
        let set = HashSet::from([PathBuf::from("/repo/.git"), PathBuf::from("/repo/.jit")]);
        let found = data_root(discover_recovery_from(
            Path::new("/repo/sub"),
            exists_in(set),
        ));
        assert_eq!(found, None);
    }

    /// The markers of a store at `<dir>/.jit` that is its own repository's top level.
    fn own_store_markers(dir: &str) -> [PathBuf; 2] {
        [index_in(dir), PathBuf::from(dir).join(".jit/.git")]
    }

    #[test]
    fn test_discover_from_inside_a_store_kept_in_its_own_repository_selects_it_from_the_start() {
        for start in ["/code/.jit", "/code/.jit/issues"] {
            let set = HashSet::from(own_store_markers("/code"));

            let found = discover_from(Path::new(start), exists_in(set));

            assert_eq!(
                found,
                Some(DiscoveredStore {
                    data_root: PathBuf::from("/code/.jit"),
                    worktree_root: PathBuf::from(start),
                }),
                "{start}"
            );
        }
    }

    #[test]
    fn test_discover_from_a_boundary_not_named_jit_never_selects_it_as_a_store() {
        let set = HashSet::from([
            PathBuf::from("/project/.git"),
            discovery_index_path(Path::new("/"), Path::new("/project")).unwrap(),
        ]);

        assert_eq!(
            discover_from(Path::new("/project/sub"), exists_in(set)),
            None
        );
    }

    #[test]
    fn test_recovery_discovery_inside_a_store_kept_in_its_own_repository_finds_a_pending_record() {
        let set = HashSet::from([
            PathBuf::from("/code/.jit/.git"),
            PathBuf::from("/code/.jit")
                .join(RECORD_SCRATCH_DIR)
                .join(RECORD_FILE_NAME),
        ]);

        let found = data_root(discover_recovery_from(
            Path::new("/code/.jit"),
            exists_in(set),
        ));

        assert_eq!(found, Some(PathBuf::from("/code/.jit")));
    }
}
