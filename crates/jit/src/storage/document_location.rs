//! Where a repository-relative document path lives: on disk, and in Git.
//!
//! A logical `.jit/...` path lies in the selected data root, wherever it sits,
//! and every other path in the selected code root. Each root's Git checkout is
//! the one containing it, so a store in its own repository answers for its own
//! documents. Every consumer that reads, searches, or asks Git about a document
//! path resolves it here.

use crate::repository_state::{RepositoryLayout, RepositoryRootClass, VirtualPath};
use crate::storage::WorktreePaths;
use std::path::PathBuf;

/// The location of one document path.
#[derive(Debug, Clone)]
pub struct DocumentLocation {
    /// The path's semantic identity.
    pub identity: VirtualPath,
    /// The selected root the path lies in.
    pub root: PathBuf,
    /// The file on disk.
    pub file: PathBuf,
    /// The Git checkout containing the root; `None` outside Git.
    pub git: Option<GitPath>,
}

/// A document path inside one Git checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitPath {
    /// The checkout's top level.
    pub top_level: PathBuf,
    /// The path relative to `top_level`.
    pub path: String,
}

impl GitPath {
    /// The checkout, run by the default Git executable.
    pub fn checkout(&self) -> crate::storage::git::GitCheckout {
        crate::storage::git::GitCheckout::new(
            crate::storage::git::Git::default(),
            self.top_level.clone(),
        )
    }
}

/// Locate the repository-relative document `path` under `layout`, probing Git
/// through `paths`.
///
/// # Errors
///
/// A path that is not a repository-relative descendant, a worktree spelling
/// beneath a nested data root, or a failed Git probe.
pub fn locate_document(
    layout: &RepositoryLayout,
    paths: &WorktreePaths,
    path: &str,
) -> anyhow::Result<DocumentLocation> {
    let identity = layout.classify_repository_relative(path)?;
    let root = match identity.root_class() {
        RepositoryRootClass::Worktree => paths.worktree_root.clone(),
        RepositoryRootClass::Data => layout.data_root().to_path_buf(),
    };
    let top_level = paths.checkout_top_level_at(&root)?;
    let file = root.join(identity.relative().as_path());
    let git = top_level.and_then(|top_level| {
        let path = file.strip_prefix(&top_level).ok()?.to_str()?.to_owned();
        Some(GitPath { top_level, path })
    });
    Ok(DocumentLocation {
        identity,
        root,
        file,
        git,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::discover_repository_layout;
    use crate::test_harness::git::GitRepository;
    use std::path::Path;

    const OWNED: &str = ".jit/docs/abcd1234-notes/plan.md";

    /// `path` located with the code checkout at `code` and the store at `data`.
    fn locate(code: &Path, data: &Path, path: &str) -> DocumentLocation {
        let layout = discover_repository_layout(code, data).unwrap();
        let paths = WorktreePaths::detect_for_data_root(layout.data_root(), layout.worktree_root())
            .unwrap();
        locate_document(&layout, &paths, path).unwrap()
    }

    fn git_path(top_level: &Path, path: &str) -> Option<GitPath> {
        Some(GitPath {
            top_level: top_level.canonicalize().unwrap(),
            path: path.to_string(),
        })
    }

    #[test]
    fn test_locate_document_places_an_in_checkout_store_document_in_the_code_checkout() {
        let dir = tempfile::tempdir().unwrap();
        let code = GitRepository::init(dir.path().join("code"))
            .root()
            .to_path_buf();
        let data = code.join(".jit");
        std::fs::create_dir_all(&data).unwrap();

        let owned = locate(&code, &data, OWNED);
        assert_eq!(
            owned.file,
            data.canonicalize()
                .unwrap()
                .join("docs/abcd1234-notes/plan.md")
        );
        assert_eq!(owned.git, git_path(&code, OWNED));

        // A documents root under `[documentation] root` is a checkout path.
        let relocated = locate(&code, &data, "notes/issues/abcd1234/plan.md");
        assert_eq!(
            relocated.git,
            git_path(&code, "notes/issues/abcd1234/plan.md")
        );
    }

    #[test]
    fn test_locate_document_places_a_store_repository_document_in_the_store_repository() {
        let dir = tempfile::tempdir().unwrap();
        let code = GitRepository::init(dir.path().join("code"))
            .root()
            .to_path_buf();
        let data = GitRepository::init(code.join(".jit")).root().to_path_buf();

        let owned = locate(&code, &data, OWNED);
        assert_eq!(owned.git, git_path(&data, "docs/abcd1234-notes/plan.md"));
    }

    #[test]
    fn test_locate_document_places_a_relocated_store_document_in_the_store_outside_git() {
        let dir = tempfile::tempdir().unwrap();
        let code = GitRepository::init(dir.path().join("code"))
            .root()
            .to_path_buf();
        let data = dir.path().join("store");
        std::fs::create_dir_all(&data).unwrap();

        let owned = locate(&code, &data, OWNED);
        assert_eq!(
            owned.file,
            data.canonicalize()
                .unwrap()
                .join("docs/abcd1234-notes/plan.md")
        );
        assert_eq!(owned.git, None);
    }
}
