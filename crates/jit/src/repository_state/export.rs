//! Typed classification and pure finalization of repository export files.

use super::{
    CaptureBudget, CaptureError, CaptureSpec, ExpectedPreimage, FileMode, MaterializationPlan,
    MutationContext, RepositoryAction, RepositoryActionOwner, RepositoryDelta, RepositoryEntry,
    RepositoryImage, RepositoryLayout, RepositoryLayoutError, VirtualPath,
};
use crate::domain::relative_path::RootRelativePath;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// A lexically normalized output path classified outside both repository roots.
///
/// This type has no public constructor. External persistence boundaries accept it
/// instead of an arbitrary [`Path`], preventing repository-owned exports from
/// accidentally bypassing [`crate::storage::RepositoryStateStore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExternalExportPath(PathBuf);

impl ExternalExportPath {
    /// Return the normalized external filesystem path.
    pub(crate) fn as_path(&self) -> &Path {
        &self.0
    }
}

/// Classification of one requested export destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RepositoryExportDestination {
    /// A canonical Data- or Worktree-owned target.
    Repository(VirtualPath),
    /// A normalized target outside both repository roots.
    External(ExternalExportPath),
}

/// Exact typed input to repository export finalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RepositoryExportIntent {
    target: VirtualPath,
    bytes: Vec<u8>,
}

impl RepositoryExportIntent {
    /// Select an absent repository target for one archive.
    pub(crate) fn new(target: VirtualPath, bytes: Vec<u8>) -> Self {
        Self { target, bytes }
    }

    /// Build the bounded capture declaration for this export.
    ///
    /// The exact target, its immediate parent, and the parent's complete
    /// non-recursive listing are revalidated before publication; the event
    /// log's tail positions the record's append.
    pub(crate) fn capture_spec(
        &self,
        budget: CaptureBudget,
    ) -> Result<CaptureSpec, RepositoryExportError> {
        let parent = immediate_parent(&self.target)?;
        let paths = BTreeSet::from([self.target.clone(), parent.clone()]);
        let mut spec = CaptureSpec::new(paths, budget)?;
        spec.discover_listing(parent)?;
        spec.discover_tail(VirtualPath::EVENTS)?;
        Ok(spec)
    }
}

/// Export classification or pure finalization failure.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RepositoryExportError {
    #[error(transparent)]
    Layout(#[from] RepositoryLayoutError),
    #[error(transparent)]
    Capture(#[from] CaptureError),
    #[error(transparent)]
    Delta(#[from] super::DeltaError),
    #[error("repository export target must be below a selected root: {0:?}")]
    RootTarget(VirtualPath),
    #[error("repository export parent is not an ordinary directory: {0:?}")]
    UnsafeParent(VirtualPath),
    #[error("repository export target already exists: {0:?}")]
    OccupiedTarget(VirtualPath),
    #[error(transparent)]
    Mutation(#[from] super::MutationError),
}

/// Lexically normalize and classify a requested output path.
///
/// Relative paths are resolved against the explicit invocation directory. Data
/// classification is authoritative when the selected data root is nested under
/// the worktree; only `OutsideRepositoryRoots` becomes an external destination.
pub(crate) fn classify_repository_export(
    layout: &RepositoryLayout,
    invocation_dir: &Path,
    requested: &Path,
) -> Result<RepositoryExportDestination, RepositoryExportError> {
    let physical = normalize_absolute(if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        invocation_dir.join(requested)
    })?;
    match layout.classify_and_canonicalize(&physical) {
        Ok(path) => Ok(RepositoryExportDestination::Repository(path)),
        Err(RepositoryLayoutError::OutsideRepositoryRoots(_)) => Ok(
            RepositoryExportDestination::External(ExternalExportPath(physical)),
        ),
        Err(error) => Err(error.into()),
    }
}

/// Finalize one repository-contained export as an exact recoverable plan.
pub(crate) fn finalize_repository_export(
    base: &RepositoryImage,
    context: &MutationContext,
    intent: &RepositoryExportIntent,
) -> Result<MaterializationPlan, RepositoryExportError> {
    finalize_export_payload(base, context, &intent.target, intent.bytes.clone())
}

fn finalize_export_payload(
    base: &RepositoryImage,
    context: &MutationContext,
    target: &VirtualPath,
    bytes: Vec<u8>,
) -> Result<MaterializationPlan, RepositoryExportError> {
    base.layout().ensure_canonical(target)?;
    let parent = immediate_parent(target)?;
    if !base.directory_listings().contains_key(&parent) {
        return Err(CaptureError::UndiscoveredRepositoryPath(parent).into());
    }
    if !matches!(base.entry(&parent)?, RepositoryEntry::Directory { .. }) {
        return Err(RepositoryExportError::UnsafeParent(parent));
    }
    let target_entry = base.entry(target)?;
    require_absent(target_entry, target)?;
    let actions = vec![RepositoryAction::WriteFile {
        path: target.clone(),
        owner: RepositoryActionOwner::RepositoryExport,
        expected: ExpectedPreimage::Absent,
        bytes,
        mode: FileMode::Regular,
    }];
    let delta = RepositoryDelta::new(base.layout(), actions)?;
    Ok(MaterializationPlan::new(base, delta, context)?)
}

fn require_absent(
    entry: &RepositoryEntry,
    path: &VirtualPath,
) -> Result<(), RepositoryExportError> {
    if matches!(entry, RepositoryEntry::Absent) {
        Ok(())
    } else {
        Err(RepositoryExportError::OccupiedTarget(path.clone()))
    }
}

fn immediate_parent(path: &VirtualPath) -> Result<VirtualPath, RepositoryExportError> {
    let relative = path.relative().as_path();
    if relative.as_os_str().is_empty() {
        return Err(RepositoryExportError::RootTarget(path.clone()));
    }
    Ok(VirtualPath::from_root(
        path.root_class(),
        RootRelativePath::parse(relative.parent().unwrap_or_else(|| Path::new("")))
            .map_err(RepositoryLayoutError::from)?,
    )?)
}

fn normalize_absolute(path: PathBuf) -> Result<PathBuf, RepositoryLayoutError> {
    if !path.is_absolute() {
        return Err(RepositoryLayoutError::RelativeRoot(path));
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::Normal(value) => {
                if value.to_string_lossy().chars().any(char::is_control) {
                    return Err(RepositoryLayoutError::LexicalEscape(
                        path.to_string_lossy().into_owned(),
                    ));
                }
                normalized.push(value);
            }
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(RepositoryLayoutError::LexicalEscape(
                        path.to_string_lossy().into_owned(),
                    ));
                }
            }
            Component::Prefix(_) => {
                return Err(RepositoryLayoutError::LexicalEscape(
                    path.to_string_lossy().into_owned(),
                ));
            }
        }
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository_state::{DirectoryListing, EntryIdentity};
    use crate::test_harness::image::{synthetic_layout, ImageBuilder};

    const CAPTURE_BUDGET: CaptureBudget = CaptureBudget {
        max_listings: 1,
        max_bytes: 1024,
        max_depth: 8,
    };

    fn identity(name: &str, bytes: &[u8]) -> EntryIdentity {
        EntryIdentity::for_bytes(name, bytes).unwrap()
    }

    #[test]
    fn test_classify_repository_export_prefers_data_then_worktree_then_external() {
        let layout = synthetic_layout();
        assert!(matches!(
            classify_repository_export(&layout, Path::new("/repo"), Path::new(".jit/out.json"))
                .unwrap(),
            RepositoryExportDestination::Repository(path)
                if path == VirtualPath::data("out.json").unwrap()
        ));
        assert!(matches!(
            classify_repository_export(&layout, Path::new("/repo/sub"), Path::new("../out.json"))
                .unwrap(),
            RepositoryExportDestination::Repository(path)
                if path == VirtualPath::worktree("out.json").unwrap()
        ));
        assert!(matches!(
            classify_repository_export(&layout, Path::new("/repo"), Path::new("../out.json"))
                .unwrap(),
            RepositoryExportDestination::External(_)
        ));
    }

    #[test]
    fn test_finalize_repository_export_requires_an_absent_target() {
        let target = VirtualPath::worktree("snapshot.tar").unwrap();
        let intent = RepositoryExportIntent::new(target.clone(), b"new".to_vec());
        let parent = immediate_parent(&target).unwrap();
        let image = ImageBuilder::new()
            .with_spec(intent.capture_spec(CAPTURE_BUDGET).unwrap())
            .file(target.clone(), b"old")
            .entry(
                parent.clone(),
                RepositoryEntry::Directory {
                    identity: identity("parent", b"directory"),
                    mode: FileMode::Regular,
                },
            )
            .listing(parent, DirectoryListing::default())
            .build();
        let result = finalize_repository_export(&image, &MutationContext::preview(), &intent);
        assert!(matches!(
            result,
            Err(RepositoryExportError::OccupiedTarget(path)) if path == target
        ));
    }
}
