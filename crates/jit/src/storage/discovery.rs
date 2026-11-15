//! Repository root discovery: a git-like upward walk to the nearest `.jit`
//! holding a store, bounded by the first `.git` boundary, with one Git-backed
//! fallback from a linked worktree to the store its primary checkout mounts
//! (see [`discover_from`]). An explicit `JIT_DATA_DIR` override outranks
//! discovery; that check lives in the caller.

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
    /// directory holding the `.jit`, the invocation directory when the walk
    /// started inside a store that is its own repository's top level, or the
    /// linked checkout's top level when the store is its primary checkout's.
    pub worktree_root: PathBuf,
}

/// The stores a discovery accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoveryMode {
    /// A `.jit` holding `index.json`.
    Initialized,
    /// Also a `.jit` holding a pending redo record, so a store whose index a
    /// crash left unwritten still reaches the session open that applies it.
    Recovery,
}

/// What discovery found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Discovery {
    Found(DiscoveredStore),
    /// No store. `rejected_primary_store` names the primary checkout's `.jit`
    /// the linked-worktree fallback probed and found unusable.
    Missing {
        rejected_primary_store: Option<PathBuf>,
    },
}

impl Discovery {
    /// The selected store, if any.
    pub fn found(self) -> Option<DiscoveredStore> {
        match self {
            Self::Found(store) => Some(store),
            Self::Missing { .. } => None,
        }
    }
}

/// A linked checkout and the primary checkout it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedCheckout {
    pub top_level: PathBuf,
    pub primary_root: PathBuf,
}

/// The Git facts the linked-worktree fallback reads.
pub trait CheckoutFacts {
    /// The linked checkout containing `dir` whose Git common directory is
    /// named `.git`, mapping it to that directory's parent as the primary
    /// checkout. `None` in a primary checkout, outside Git, or when the probe
    /// fails.
    fn linked_checkout(&self, dir: &Path) -> Option<LinkedCheckout>;

    /// Whether `dir` is the top level of its own Git repository; false when
    /// the probe fails.
    fn is_repository_top_level(&self, dir: &Path) -> bool;
}

/// Facts that consult no Git, for a purely lexical discovery.
#[derive(Debug, Clone, Copy, Default)]
pub struct WithoutGit;

impl CheckoutFacts for WithoutGit {
    fn linked_checkout(&self, _dir: &Path) -> Option<LinkedCheckout> {
        None
    }

    fn is_repository_top_level(&self, _dir: &Path) -> bool {
        false
    }
}

/// Walk upward from `start`, using `exists` to probe each candidate path, to
/// find the nearest ancestor directory containing a store `mode` accepts.
///
/// This is the pure core of [`discover_jit_dir`]: it takes an existence
/// predicate and the Git facts rather than touching the filesystem or Git
/// directly, so the traversal, boundary and fallback logic can be unit tested
/// against a synthetic layout.
///
/// A candidate `.jit` counts only when it holds an `index.json` (or, in
/// recovery, a pending redo record). A bare or partial `.jit` is ignored and
/// the walk continues upward, so stray or interrupted `.jit` directories in
/// shared ancestors (e.g. a CI temp root) cannot capture discovery.
///
/// The walk stops as soon as an ancestor containing `.git` has been checked
/// (inclusive) and found not to hold a store — it does not consult any
/// ancestor above that directory. A boundary ancestor that is itself an
/// initialized `.jit` is a store kept in its own repository and is selected,
/// with `start` as its worktree root.
///
/// Only a walk that stopped at a boundary without a store reads `facts`: when
/// the boundary lies in a linked checkout, the primary checkout's `.jit` is
/// selected if it holds an accepted store and is the top level of its own Git
/// repository, with the linked checkout's top level as the worktree root. A
/// `.jit` the primary checkout tracks belongs to its branch and is never
/// selected.
pub fn discover_from(
    start: &Path,
    mode: DiscoveryMode,
    exists: impl Fn(&Path) -> bool,
    facts: &impl CheckoutFacts,
) -> Discovery {
    let holds_store = |parent: &Path, data: &Path| -> Option<bool> {
        let initialized = exists(&discovery_index_path(parent, data).ok()?);
        Some(
            initialized
                || (mode == DiscoveryMode::Recovery
                    && exists(&data.join(RECORD_SCRATCH_DIR).join(RECORD_FILE_NAME))),
        )
    };
    match walk(start, &exists, holds_store) {
        Walk::Found(store) => Discovery::Found(store),
        Walk::Boundary(boundary) => primary_store(&boundary, holds_store, facts),
        Walk::Exhausted => Discovery::Missing {
            rejected_primary_store: None,
        },
    }
}

/// Find the nearest store `mode` accepts from `start`, mirroring git's own
/// repository-root discovery (see [`discover_from`]).
///
/// On [`Discovery::Missing`] callers fall back to a default location
/// (conventionally `<start>/.jit`), so the eventual "repository not found"
/// error names a sensible path.
///
/// Does not consult the `JIT_DATA_DIR` override — callers must check that
/// first, as it always takes precedence over discovery.
pub fn discover_jit_dir(
    start: &Path,
    mode: DiscoveryMode,
    facts: &impl CheckoutFacts,
) -> Discovery {
    discover_from(start, mode, Path::exists, facts)
}

/// How the lexical walk ended.
enum Walk {
    Found(DiscoveredStore),
    /// At this `.git` boundary, holding no store.
    Boundary(PathBuf),
    Exhausted,
}

/// The lexical walk; `holds_store(parent, data)` answers whether `data`,
/// mounted in `parent`, is a store, and `None` aborts the walk.
fn walk(
    start: &Path,
    exists: impl Fn(&Path) -> bool,
    holds_store: impl Fn(&Path, &Path) -> Option<bool>,
) -> Walk {
    for ancestor in start.ancestors() {
        let candidate = ancestor.join(".jit");
        match holds_store(ancestor, &candidate) {
            None => return Walk::Exhausted,
            Some(true) => {
                return Walk::Found(DiscoveredStore {
                    data_root: candidate,
                    worktree_root: ancestor.to_path_buf(),
                })
            }
            Some(false) => {}
        }
        if exists(&ancestor.join(".git")) {
            let is_own_store = ancestor.file_name() == Some(std::ffi::OsStr::new(".jit"))
                && ancestor
                    .parent()
                    .and_then(|parent| holds_store(parent, ancestor))
                    == Some(true);
            return if is_own_store {
                Walk::Found(DiscoveredStore {
                    data_root: ancestor.to_path_buf(),
                    worktree_root: start.to_path_buf(),
                })
            } else {
                Walk::Boundary(ancestor.to_path_buf())
            };
        }
    }
    Walk::Exhausted
}

/// The linked-worktree fallback from a `.git` boundary holding no store.
fn primary_store(
    boundary: &Path,
    holds_store: impl Fn(&Path, &Path) -> Option<bool>,
    facts: &impl CheckoutFacts,
) -> Discovery {
    let Some(linked) = facts.linked_checkout(boundary) else {
        return Discovery::Missing {
            rejected_primary_store: None,
        };
    };
    let candidate = linked.primary_root.join(".jit");
    if holds_store(&linked.primary_root, &candidate) == Some(true)
        && facts.is_repository_top_level(&candidate)
    {
        Discovery::Found(DiscoveredStore {
            data_root: candidate,
            worktree_root: linked.top_level,
        })
    } else {
        Discovery::Missing {
            rejected_primary_store: Some(candidate),
        }
    }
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

    /// A discovery of initialized stores that consults no Git.
    fn lexical(start: &Path, exists: impl Fn(&Path) -> bool) -> Option<DiscoveredStore> {
        discover_from(start, DiscoveryMode::Initialized, exists, &WithoutGit).found()
    }

    /// A recovery discovery that consults no Git.
    fn lexical_recovery(start: &Path, exists: impl Fn(&Path) -> bool) -> Option<DiscoveredStore> {
        discover_from(start, DiscoveryMode::Recovery, exists, &WithoutGit).found()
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
        let found = data_root(lexical(Path::new("/repo"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_walks_up_from_nested_subdirectory() {
        // REQ-01: a deeply nested cwd resolves to the repo root's `.jit`.
        let set = HashSet::from([index_in("/repo")]);
        let found = data_root(lexical(Path::new("/repo/crates/jit/src"), exists_in(set)));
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
        let found = data_root(lexical(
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
        let found = data_root(lexical(Path::new("/shared/proj/sub"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/shared/proj/.jit")));
    }

    #[test]
    fn test_discover_from_bare_jit_only_yields_none() {
        // A bare `.jit` and nothing initialized anywhere resolves to None, so
        // the caller reports "not found" rather than binding to the partial dir.
        let set = HashSet::from([PathBuf::from("/shared/.jit")]);
        let found = data_root(lexical(Path::new("/shared/tmp/xyz"), exists_in(set)));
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
        let found = data_root(lexical(Path::new("/workspace/repo/sub"), exists_in(set)));
        assert_eq!(found, None);
    }

    #[test]
    fn test_discover_from_checks_git_directory_itself_inclusive() {
        // The directory containing `.git` is still checked for `.jit` before
        // the boundary halts discovery (the boundary is inclusive).
        let set = HashSet::from([index_in("/repo"), PathBuf::from("/repo/.git")]);
        let found = data_root(lexical(Path::new("/repo/sub"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_discover_from_returns_none_when_nothing_found_up_to_root() {
        // REQ-05: the walk terminates (rather than looping forever) when
        // nothing matches anywhere up to the filesystem root.
        let found = data_root(lexical(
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
        let found = data_root(lexical(Path::new("/x/y"), exists_in(HashSet::new())));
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

        let found =
            data_root(discover_jit_dir(&nested, DiscoveryMode::Initialized, &WithoutGit).found());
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

        let found =
            data_root(discover_jit_dir(&nested, DiscoveryMode::Initialized, &WithoutGit).found());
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

        let found =
            data_root(discover_jit_dir(&nested, DiscoveryMode::Initialized, &WithoutGit).found());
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
        let found = data_root(lexical_recovery(Path::new("/repo/sub"), exists_in(set)));
        assert_eq!(found, Some(PathBuf::from("/repo/.jit")));
    }

    #[test]
    fn test_recovery_discovery_still_skips_unrelated_bare_jit() {
        let set = HashSet::from([PathBuf::from("/repo/.git"), PathBuf::from("/repo/.jit")]);
        let found = data_root(lexical_recovery(Path::new("/repo/sub"), exists_in(set)));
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

            let found = lexical(Path::new(start), exists_in(set));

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

        assert_eq!(lexical(Path::new("/project/sub"), exists_in(set)), None);
    }

    #[test]
    fn test_recovery_discovery_inside_a_store_kept_in_its_own_repository_finds_a_pending_record() {
        let set = HashSet::from([
            PathBuf::from("/code/.jit/.git"),
            PathBuf::from("/code/.jit")
                .join(RECORD_SCRATCH_DIR)
                .join(RECORD_FILE_NAME),
        ]);

        let found = data_root(lexical_recovery(Path::new("/code/.jit"), exists_in(set)));

        assert_eq!(found, Some(PathBuf::from("/code/.jit")));
    }

    /// Git facts of one code repository: `/main` is its primary checkout and
    /// `/feature` a linked checkout; `top_levels` are the directories at the
    /// top level of their own repository. Records every directory consulted.
    struct Checkouts {
        top_levels: HashSet<PathBuf>,
        consulted: std::cell::RefCell<Vec<PathBuf>>,
    }

    impl Checkouts {
        fn with_top_levels<const N: usize>(top_levels: [&str; N]) -> Self {
            Self {
                top_levels: top_levels.into_iter().map(PathBuf::from).collect(),
                consulted: Default::default(),
            }
        }
    }

    impl CheckoutFacts for Checkouts {
        fn linked_checkout(&self, dir: &Path) -> Option<LinkedCheckout> {
            self.consulted.borrow_mut().push(dir.to_path_buf());
            dir.starts_with("/feature").then(|| LinkedCheckout {
                top_level: PathBuf::from("/feature"),
                primary_root: PathBuf::from("/main"),
            })
        }

        fn is_repository_top_level(&self, dir: &Path) -> bool {
            self.consulted.borrow_mut().push(dir.to_path_buf());
            self.top_levels.contains(dir)
        }
    }

    fn checkout_markers() -> [PathBuf; 2] {
        [PathBuf::from("/main/.git"), PathBuf::from("/feature/.git")]
    }

    fn rejected(path: &str) -> Discovery {
        Discovery::Missing {
            rejected_primary_store: Some(PathBuf::from(path)),
        }
    }

    #[test]
    fn test_discover_from_linked_checkout_without_store_selects_the_primary_store_repository() {
        let set: HashSet<_> = checkout_markers()
            .into_iter()
            .chain([index_in("/main")])
            .collect();
        let facts = Checkouts::with_top_levels(["/main/.jit"]);
        for (start, mode) in [
            ("/feature", DiscoveryMode::Initialized),
            ("/feature/sub/dir", DiscoveryMode::Initialized),
            ("/feature/sub", DiscoveryMode::Recovery),
        ] {
            let found = discover_from(Path::new(start), mode, exists_in(set.clone()), &facts);

            assert_eq!(
                found,
                Discovery::Found(DiscoveredStore {
                    data_root: PathBuf::from("/main/.jit"),
                    worktree_root: PathBuf::from("/feature"),
                }),
                "{start} {mode:?}"
            );
        }
    }

    #[test]
    fn test_discover_from_linked_checkout_never_selects_a_primary_store_outside_its_own_repository()
    {
        let tracked: HashSet<_> = checkout_markers()
            .into_iter()
            .chain([index_in("/main")])
            .collect();
        let absent: HashSet<_> = checkout_markers().into_iter().collect();
        for set in [tracked, absent] {
            let found = discover_from(
                Path::new("/feature/sub"),
                DiscoveryMode::Initialized,
                exists_in(set),
                &Checkouts::with_top_levels([]),
            );

            assert_eq!(found, rejected("/main/.jit"));
        }
    }

    #[test]
    fn test_recovery_discovery_from_linked_checkout_finds_a_pending_record_in_the_primary_store() {
        let record = PathBuf::from("/main/.jit")
            .join(RECORD_SCRATCH_DIR)
            .join(RECORD_FILE_NAME);
        let set: HashSet<_> = checkout_markers().into_iter().chain([record]).collect();
        let facts = Checkouts::with_top_levels(["/main/.jit"]);
        let discover =
            |mode| discover_from(Path::new("/feature"), mode, exists_in(set.clone()), &facts);

        assert_eq!(
            data_root(discover(DiscoveryMode::Recovery).found()),
            Some(PathBuf::from("/main/.jit"))
        );
        assert_eq!(discover(DiscoveryMode::Initialized), rejected("/main/.jit"));
    }

    #[test]
    fn test_discover_from_consults_git_only_at_a_git_boundary_without_a_store() {
        let own_store: HashSet<_> = checkout_markers()
            .into_iter()
            .chain([index_in("/main"), index_in("/feature")])
            .collect();
        let no_boundary = HashSet::from([index_in("/main")]);
        for (start, set) in [("/feature/sub", own_store), ("/feature/sub", no_boundary)] {
            let facts = Checkouts::with_top_levels(["/main/.jit"]);

            let found = discover_from(
                Path::new(start),
                DiscoveryMode::Initialized,
                exists_in(set),
                &facts,
            );

            assert_ne!(data_root(found.found()), Some(PathBuf::from("/main/.jit")));
            assert_eq!(facts.consulted.borrow().as_slice(), &[] as &[PathBuf]);
        }
    }

    #[test]
    fn test_discover_from_a_boundary_in_no_linked_checkout_reports_no_rejected_store() {
        let set: HashSet<_> = checkout_markers().into_iter().collect();

        let found = discover_from(
            Path::new("/main/sub"),
            DiscoveryMode::Initialized,
            exists_in(set),
            &Checkouts::with_top_levels(["/main/.jit"]),
        );

        assert_eq!(
            found,
            Discovery::Missing {
                rejected_primary_store: None
            }
        );
    }
}
