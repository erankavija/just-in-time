//! Asset discovery: the asset targets a document's content names, resolved to
//! repository-relative paths.

use crate::document::{link_target::is_external_reference, AdapterRegistry};
use crate::domain::relative_path::RootRelativePath;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// One asset target a document names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetReference {
    /// The target as written in the document.
    pub target: String,
    pub location: AssetLocation,
}

/// Where an asset target lies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetLocation {
    /// An http or https URL.
    External,
    /// A repository-relative path.
    Local(PathBuf),
    /// A target naming no repository path, and why.
    Unresolvable(String),
}

/// Every asset target `content` of the document at `doc_path` names, in target
/// order; empty when no adapter in `registry` reads the document.
///
/// Each target resolves on its own, so one unresolvable target leaves the
/// others' locations intact.
pub fn discover_assets(
    registry: &AdapterRegistry,
    doc_path: &Path,
    content: &str,
) -> Vec<AssetReference> {
    let Some(adapter) = registry.resolve(&doc_path.to_string_lossy(), content) else {
        return Vec::new();
    };
    adapter
        .scan_assets(content)
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|target| {
            let location = if is_external_reference(&target) {
                AssetLocation::External
            } else {
                resolve_path(&target, doc_path)
                    .map_or_else(AssetLocation::Unresolvable, AssetLocation::Local)
            };
            AssetReference { target, location }
        })
        .collect()
}

/// Resolve an asset link to its repository-relative path.
///
/// Refuses a link that climbs above the repository root or resolves to
/// anything other than a descendant
/// [`VirtualPath::from_repository_relative`](crate::repository_state::VirtualPath::from_repository_relative)
/// can represent.
fn resolve_path(asset_path: &str, doc_path: &Path) -> Result<PathBuf, String> {
    let (directory, link) = match asset_path.strip_prefix('/') {
        Some(stripped) => (RootRelativePath::Root, stripped),
        None => (
            RootRelativePath::parse(doc_path.parent().unwrap_or(Path::new("")))
                .map_err(|error| error.to_string())?,
            asset_path,
        ),
    };
    let resolved = directory.resolve_link(link).ok_or_else(|| {
        format!(
            "Path escape detected: {} would escape repository root (going up {} levels from depth {})",
            asset_path,
            link.split('/').filter(|segment| *segment == "..").count(),
            directory.depth()
        )
    })?;
    match crate::repository_state::VirtualPath::from_repository_relative(&resolved)
        .map_err(|error| error.to_string())?
        .relative()
    {
        RootRelativePath::Descendant(_) => Ok(PathBuf::from(resolved)),
        RootRelativePath::Root => Err(format!("{asset_path} resolves to the repository root")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discover_assets_leaves_an_external_url_unresolved() {
        let assets = discover_assets(
            &AdapterRegistry::with_builtins(),
            Path::new("doc.md"),
            "![External](https://example.com/image.png)",
        );

        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].location, AssetLocation::External);
    }

    #[test]
    fn test_resolve_path_relative() {
        assert_eq!(
            resolve_path("./logo.png", Path::new("dev/active/doc.md")),
            Ok(PathBuf::from("dev/active/logo.png"))
        );
        assert_eq!(
            resolve_path("../guide.md", Path::new("dev/active/doc.md")),
            Ok(PathBuf::from("dev/guide.md"))
        );
    }

    #[test]
    fn test_resolve_path_root_relative() {
        assert_eq!(
            resolve_path("/assets/logo.png", Path::new("dev/doc.md")),
            Ok(PathBuf::from("assets/logo.png"))
        );
    }

    #[test]
    fn test_resolve_path_escape_detection() {
        // Going up 3 levels from dev/active/ (depth 2) would escape
        let result = resolve_path("../../../etc/passwd", Path::new("dev/active/doc.md"));
        assert!(result.is_err_and(|error| error.contains("escape")));

        // Going up 2 levels from dev/active/ reaches repo root - this is OK
        assert_eq!(
            resolve_path("../../file.md", Path::new("dev/active/doc.md")),
            Ok(PathBuf::from("file.md"))
        );
    }

    #[test]
    fn test_resolve_path_keeps_a_double_dot_inside_a_file_name() {
        assert_eq!(
            resolve_path("a..b..c.png", Path::new("doc.md")),
            Ok(PathBuf::from("a..b..c.png"))
        );
    }

    #[test]
    fn test_resolve_path_rejects_a_path_the_worktree_identity_cannot_represent() {
        let result = resolve_path("memchr::symbol", Path::new("report.txt"));

        assert!(
            result
                .as_ref()
                .is_err_and(|error| error.contains("memchr::symbol")),
            "{result:?}"
        );
    }
}
