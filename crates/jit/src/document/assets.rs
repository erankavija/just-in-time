//! Asset discovery and management
//!
//! Scans documents for asset references, classifies them as per-doc vs shared,
//! resolves paths, and computes metadata (MIME types, hashes).

use crate::document::{link_target::is_external_reference, AdapterRegistry};
use crate::domain::relative_path::RootRelativePath;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Asset reference discovered in a document
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Asset {
    /// Original path as written in the document
    pub original_path: String,
    /// Resolved absolute path from repository root
    pub resolved_path: Option<PathBuf>,
    /// Asset type classification
    pub asset_type: AssetType,
    /// MIME type based on file extension
    pub mime_type: Option<String>,
    /// SHA256 hash of file content (if file exists)
    pub content_hash: Option<String>,
    /// Whether this asset is shared across multiple documents
    pub is_shared: bool,
}

/// Type of asset reference
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AssetType {
    /// Local file asset (relative or root-relative path)
    Local,
    /// External URL (http://, https://)
    External,
    /// File not found at resolved path
    Missing,
    /// Existing directory navigation target.
    Directory,
    /// Existing target which is not a readable ordinary file.
    Unsupported,
}

/// Asset scanner for documents
///
/// Scans documents using format adapters to discover asset references,
/// resolves paths, and computes metadata.
pub struct AssetScanner {
    registry: AdapterRegistry,
}

impl AssetScanner {
    /// Discover asset references and resolve their repository-relative paths
    /// without reading asset bytes. This is the first phase of image-backed
    /// scans: callers add every resolved local path to their capture closure.
    pub fn discover_assets(&self, doc_path: &Path, content: &str) -> Result<Vec<Asset>, String> {
        let doc_path_str = doc_path.to_string_lossy().to_string();
        let adapter = self
            .registry
            .resolve(&doc_path_str, content)
            .ok_or_else(|| format!("No adapter found for document: {doc_path_str}"))?;
        adapter
            .scan_assets(content)
            .into_iter()
            .map(|original_path| {
                if is_external_reference(&original_path) {
                    Ok(Asset {
                        original_path,
                        resolved_path: None,
                        asset_type: AssetType::External,
                        mime_type: None,
                        content_hash: None,
                        is_shared: false,
                    })
                } else {
                    let resolved_path = self.resolve_path(&original_path, doc_path)?;
                    Ok(Asset {
                        original_path,
                        resolved_path: Some(resolved_path),
                        asset_type: AssetType::Missing,
                        mime_type: None,
                        content_hash: None,
                        is_shared: false,
                    })
                }
            })
            .collect()
    }

    /// Classify discovered assets exclusively from one captured repository
    /// image, preserving the exact byte evidence used by the ensuing mutation.
    pub fn hydrate_assets_from_image(
        &self,
        discovered: Vec<Asset>,
        image: &crate::repository_state::RepositoryImage,
    ) -> Result<Vec<Asset>, String> {
        discovered
            .into_iter()
            .map(|mut asset| {
                let Some(path) = asset.resolved_path.as_ref() else {
                    return Ok(asset);
                };
                let virtual_path =
                    crate::repository_state::VirtualPath::from_repository_relative(path)
                        .map_err(|error| error.to_string())?;
                match crate::document::DocumentTargetKind::from_entry(
                    image
                        .entry(&virtual_path)
                        .map_err(|error| error.to_string())?,
                ) {
                    crate::document::DocumentTargetKind::File => {
                        let bytes = image
                            .file_bytes(&virtual_path)
                            .map_err(|error| error.to_string())?
                            .ok_or_else(|| {
                                format!(
                                    "captured file '{}' has no bytes",
                                    virtual_path.relative().as_path().display()
                                )
                            })?;
                        let mut hasher = Sha256::new();
                        hasher.update(bytes);
                        asset.asset_type = AssetType::Local;
                        asset.mime_type = Self::detect_mime_type(path);
                        asset.content_hash = Some(format!("{:x}", hasher.finalize()));
                    }
                    crate::document::DocumentTargetKind::Directory => {
                        asset.asset_type = AssetType::Directory;
                    }
                    crate::document::DocumentTargetKind::Unsupported => {
                        asset.asset_type = AssetType::Unsupported;
                    }
                    crate::document::DocumentTargetKind::Missing => {}
                }
                Ok(asset)
            })
            .collect()
    }

    /// A scanner discovering assets with `registry`'s format adapters.
    pub fn new(registry: AdapterRegistry) -> Self {
        Self { registry }
    }

    /// Detect the MIME type represented by a supported asset extension.
    pub(crate) fn detect_mime_type(path: &Path) -> Option<String> {
        path.extension().and_then(|ext| {
            let ext_str = ext.to_string_lossy().to_lowercase();
            match ext_str.as_str() {
                "png" => Some("image/png"),
                "jpg" | "jpeg" => Some("image/jpeg"),
                "gif" => Some("image/gif"),
                "svg" => Some("image/svg+xml"),
                "pdf" => Some("application/pdf"),
                "md" | "markdown" => Some("text/markdown"),
                "txt" => Some("text/plain"),
                _ => None,
            }
            .map(String::from)
        })
    }

    /// Resolve an asset link to its repository-relative path.
    ///
    /// Refuses a link that climbs above the repository root or resolves to
    /// anything other than a descendant
    /// [`VirtualPath::from_repository_relative`](crate::repository_state::VirtualPath::from_repository_relative)
    /// can represent. A destination the identity rejects therefore
    /// fails here, where the caller degrades it to a scan warning, rather than
    /// failing the mutation that consumes the resolved paths.
    fn resolve_path(&self, asset_path: &str, doc_path: &Path) -> Result<PathBuf, String> {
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

    /// Classify assets as shared or per-doc based on reference count
    ///
    /// Assets referenced by multiple documents are marked as shared.
    /// Per-doc assets follow the pattern: `<doc>_assets/...`
    pub fn classify_assets(
        &self,
        assets_by_doc: &HashMap<PathBuf, Vec<Asset>>,
    ) -> HashMap<PathBuf, Vec<Asset>> {
        // Count references to each asset
        let mut reference_counts: HashMap<PathBuf, usize> = HashMap::new();
        for assets in assets_by_doc.values() {
            for asset in assets {
                if let (AssetType::Local, Some(ref path)) =
                    (&asset.asset_type, &asset.resolved_path)
                {
                    *reference_counts.entry(path.clone()).or_insert(0) += 1;
                }
            }
        }

        // Update is_shared flag based on reference counts and path patterns
        let mut classified = HashMap::new();
        for (doc_path, assets) in assets_by_doc {
            let updated_assets = assets
                .iter()
                .map(|asset| {
                    let mut updated = asset.clone();
                    if let (AssetType::Local, Some(ref path)) =
                        (&asset.asset_type, &asset.resolved_path)
                    {
                        let ref_count = reference_counts.get(path).copied().unwrap_or(0);

                        // Shared if referenced by multiple docs
                        let multi_ref = ref_count > 1;

                        // Check if it's in a per-doc assets folder
                        let in_per_doc_folder = path.to_string_lossy().contains("_assets/");

                        // Shared if multi-referenced OR not in per-doc folder
                        updated.is_shared = multi_ref || !in_per_doc_folder;
                    }
                    updated
                })
                .collect();
            classified.insert(doc_path.clone(), updated_assets);
        }

        classified
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::AdapterRegistry;

    #[test]
    fn test_discover_assets_leaves_an_external_url_unresolved() {
        let scanner = AssetScanner::new(AdapterRegistry::with_builtins());

        let content = r#"![External](https://example.com/image.png)"#;

        let assets = scanner
            .discover_assets(Path::new("doc.md"), content)
            .unwrap();
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].asset_type, AssetType::External);
        assert!(assets[0].resolved_path.is_none());
    }

    #[test]
    fn test_resolve_path_relative() {
        let registry = AdapterRegistry::with_builtins();
        let scanner = AssetScanner::new(registry);

        let resolved = scanner
            .resolve_path("./logo.png", Path::new("dev/active/doc.md"))
            .unwrap();
        assert_eq!(resolved, PathBuf::from("dev/active/logo.png"));

        let resolved = scanner
            .resolve_path("../guide.md", Path::new("dev/active/doc.md"))
            .unwrap();
        assert_eq!(resolved, PathBuf::from("dev/guide.md"));
    }

    #[test]
    fn test_resolve_path_root_relative() {
        let registry = AdapterRegistry::with_builtins();
        let scanner = AssetScanner::new(registry);

        let resolved = scanner
            .resolve_path("/assets/logo.png", Path::new("dev/doc.md"))
            .unwrap();
        assert_eq!(resolved, PathBuf::from("assets/logo.png"));
    }

    #[test]
    fn test_resolve_path_escape_detection() {
        let registry = AdapterRegistry::with_builtins();
        let scanner = AssetScanner::new(registry);

        // Going up 3 levels from dev/active/ (depth 2) would escape
        let result = scanner.resolve_path("../../../etc/passwd", Path::new("dev/active/doc.md"));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("escape"));

        // Going up 2 levels from dev/active/ reaches repo root - this is OK
        let result = scanner.resolve_path("../../file.md", Path::new("dev/active/doc.md"));
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), PathBuf::from("file.md"));
    }

    #[test]
    fn test_resolve_path_keeps_a_double_dot_inside_a_file_name() {
        let scanner = AssetScanner::new(AdapterRegistry::with_builtins());

        let resolved = scanner.resolve_path("a..b..c.png", Path::new("doc.md"));

        assert_eq!(resolved, Ok(PathBuf::from("a..b..c.png")));
    }

    #[test]
    fn test_resolve_path_rejects_a_path_the_worktree_identity_cannot_represent() {
        let scanner = AssetScanner::new(AdapterRegistry::with_builtins());

        let result = scanner.resolve_path("memchr::symbol", Path::new("report.txt"));

        assert!(
            result
                .as_ref()
                .is_err_and(|error| error.contains("memchr::symbol")),
            "{result:?}"
        );
    }

    #[test]
    fn test_detect_mime_type() {
        assert_eq!(
            AssetScanner::detect_mime_type(Path::new("image.png")),
            Some("image/png".to_string())
        );
        assert_eq!(
            AssetScanner::detect_mime_type(Path::new("photo.jpg")),
            Some("image/jpeg".to_string())
        );
        assert_eq!(
            AssetScanner::detect_mime_type(Path::new("doc.pdf")),
            Some("application/pdf".to_string())
        );
        assert_eq!(
            AssetScanner::detect_mime_type(Path::new("file.unknown")),
            None
        );
    }

    #[test]
    fn test_classify_assets_single_reference() {
        let registry = AdapterRegistry::with_builtins();
        let scanner = AssetScanner::new(registry);

        let mut assets_by_doc = HashMap::new();
        assets_by_doc.insert(
            PathBuf::from("doc.md"),
            vec![Asset {
                original_path: "./doc_assets/image.png".to_string(),
                resolved_path: Some(PathBuf::from("doc_assets/image.png")),
                asset_type: AssetType::Local,
                mime_type: Some("image/png".to_string()),
                content_hash: None,
                is_shared: false,
            }],
        );

        let classified = scanner.classify_assets(&assets_by_doc);
        let assets = classified.get(&PathBuf::from("doc.md")).unwrap();
        assert!(!assets[0].is_shared);
    }

    #[test]
    fn test_classify_assets_multiple_references() {
        let registry = AdapterRegistry::with_builtins();
        let scanner = AssetScanner::new(registry);

        let shared_asset = PathBuf::from("shared/logo.png");
        let mut assets_by_doc = HashMap::new();

        assets_by_doc.insert(
            PathBuf::from("doc1.md"),
            vec![Asset {
                original_path: "/shared/logo.png".to_string(),
                resolved_path: Some(shared_asset.clone()),
                asset_type: AssetType::Local,
                mime_type: Some("image/png".to_string()),
                content_hash: None,
                is_shared: false,
            }],
        );

        assets_by_doc.insert(
            PathBuf::from("doc2.md"),
            vec![Asset {
                original_path: "/shared/logo.png".to_string(),
                resolved_path: Some(shared_asset.clone()),
                asset_type: AssetType::Local,
                mime_type: Some("image/png".to_string()),
                content_hash: None,
                is_shared: false,
            }],
        );

        let classified = scanner.classify_assets(&assets_by_doc);
        let assets1 = classified.get(&PathBuf::from("doc1.md")).unwrap();
        let assets2 = classified.get(&PathBuf::from("doc2.md")).unwrap();

        assert!(assets1[0].is_shared);
        assert!(assets2[0].is_shared);
    }
}
