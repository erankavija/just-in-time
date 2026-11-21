//! Resolution of an issue's document references against captured evidence.
//!
//! A reference names a version: a commit pin names that commit, and an unpinned
//! reference names the current one. One rule serves every reader — whole-repository
//! validation and link checking classify a reference identically because they call
//! [`resolve_document_reference`] over the evidence [`DocumentReferenceRequests`]
//! declares, rather than each deciding for itself what a reference points at.
//!
//! Resolution is pure: every filesystem and Git read happens at the capture
//! boundary that closes the [`RepositoryImage`]. A pin can only be resolved
//! through Git, so where Git is unavailable the boundary records that as the
//! evidence's unavailable reason and the reference resolves to
//! [`UnresolvedDocumentReference::PinUnavailable`]; an unpinned reference is
//! unaffected, because the working tree answers it.

use crate::domain::DocumentReference;
use crate::repository_state::{CaptureError, RepositoryImage, RepositoryLayoutError, VirtualPath};
use thiserror::Error;

/// Semantic classification shared by working-tree and pinned target evidence.
pub use crate::repository_state::RepositoryTargetKind as DocumentTargetKind;

/// Classify a working-tree path with no-follow metadata.
///
/// An unreadable target is unsupported rather than missing: it may exist, but
/// cannot safely be treated as a document file.
pub fn classify_filesystem_target(path: &std::path::Path) -> DocumentTargetKind {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => DocumentTargetKind::File,
        Ok(metadata) if metadata.file_type().is_dir() => DocumentTargetKind::Directory,
        Ok(_) => DocumentTargetKind::Unsupported,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DocumentTargetKind::Missing,
        Err(_) => DocumentTargetKind::Unsupported,
    }
}

/// Revision an unpinned reference falls back to when the working tree lacks its
/// file — the reference names the current version, which `HEAD` still carries
/// after a working-tree deletion.
const UNPINNED_REVISION: &str = "HEAD";

/// Failure to derive or resolve a document reference's evidence.
#[derive(Debug, Error)]
pub enum DocumentReferenceError {
    /// The reference's path is not a repository-relative path.
    #[error(transparent)]
    Path(#[from] RepositoryLayoutError),
    /// The image does not carry the requested evidence.
    #[error(transparent)]
    Capture(#[from] CaptureError),
}

/// The evidence one document reference needs before it can be resolved.
///
/// A capturing caller enqueues every request; [`resolve_document_reference`]
/// then reads exactly those. Requesting less is a capture error at resolution
/// time rather than a silently different answer. Resolution reads only each
/// request's kind, so a caller that does not consume the content may request
/// it as [`ReadMode::Kind`](crate::repository_state::ReadMode::Kind).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentReferenceRequests {
    worktree: Option<VirtualPath>,
    pinned: (String, String),
}

impl DocumentReferenceRequests {
    /// Derive the requests `document` resolves against.
    ///
    /// A pinned reference needs its `(commit, path)` evidence alone. An unpinned
    /// reference needs its working-tree entry and its `HEAD` evidence, because
    /// either one carries the current version.
    pub fn for_reference(document: &DocumentReference) -> Result<Self, DocumentReferenceError> {
        Ok(match document.commit.as_deref() {
            Some(commit) => Self {
                worktree: None,
                pinned: (commit.to_string(), document.path.clone()),
            },
            None => Self {
                worktree: Some(VirtualPath::from_repository_relative(&document.path)?),
                pinned: (UNPINNED_REVISION.to_string(), document.path.clone()),
            },
        })
    }

    /// The working-tree entry to capture, present for an unpinned reference.
    pub fn worktree(&self) -> Option<&VirtualPath> {
        self.worktree.as_ref()
    }

    /// The `(revision, path)` pinned-evidence request.
    pub fn pinned(&self) -> (&str, &str) {
        (&self.pinned.0, &self.pinned.1)
    }
}

/// Why a document reference does not resolve at the version it names.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UnresolvedDocumentReference {
    /// The reference names a present target which is not an ordinary file.
    #[error("unsupported artifact type at '{path}': {kind}")]
    UnsupportedArtifactType {
        /// Repository-relative path the reference names.
        path: String,
        /// Stable description of the captured target kind.
        kind: &'static str,
    },
    /// The pinned `(commit, path)` pair carried no bytes at the capture
    /// boundary, either because the path is absent at that commit or because
    /// the commit itself could not be resolved.
    #[error("pinned document '{path}' at commit '{commit}' is unavailable: {reason}")]
    PinUnavailable {
        /// Repository-relative path the reference names.
        path: String,
        /// Commit the reference pins.
        commit: String,
        /// Stable boundary diagnostic for the missing evidence.
        reason: String,
    },
    /// The image was closed without the reference's pinned evidence.
    #[error("pinned document '{path}' at commit '{commit}' was not captured")]
    PinNotCaptured {
        /// Repository-relative path the reference names.
        path: String,
        /// Commit the reference pins.
        commit: String,
    },
    /// Neither the working tree nor `HEAD` carries an unpinned reference's file.
    #[error("file '{path}' not found in the working tree or at HEAD")]
    AbsentFromWorkingTreeAndHead {
        /// Repository-relative path the reference names.
        path: String,
    },
}

/// Where a resolved reference's file is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedVersion {
    /// The working tree holds the file.
    WorkingTree,
    /// The pinned evidence at this revision holds the file: the reference's
    /// pin, or `HEAD` for an unpinned reference the working tree lacks.
    Revision(String),
}

/// How a document reference resolves against captured evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentReferenceResolution {
    /// The reference's file exists at the version it names.
    Resolved(ResolvedVersion),
    /// The reference's file does not exist at the version it names.
    Unresolved(UnresolvedDocumentReference),
}

impl DocumentReferenceResolution {
    /// Whether the reference resolves.
    pub fn is_resolved(&self) -> bool {
        matches!(self, Self::Resolved(_))
    }

    /// Where the reference's file is read, when it resolves.
    pub fn version(&self) -> Option<&ResolvedVersion> {
        match self {
            Self::Resolved(version) => Some(version),
            Self::Unresolved(_) => None,
        }
    }

    /// The reason the reference does not resolve, when it does not.
    pub fn unresolved(&self) -> Option<&UnresolvedDocumentReference> {
        match self {
            Self::Resolved(_) => None,
            Self::Unresolved(reason) => Some(reason),
        }
    }
}

/// Resolve `document` against `image`.
///
/// A pinned reference resolves exactly when the image's evidence for its
/// `(commit, path)` request carries bytes, so a pin keeps naming its version
/// after the working tree moves past it, and a pin whose file is absent at that
/// commit stays unresolved even while the working tree holds the path. An
/// unpinned reference resolves from its working-tree entry, falling back to
/// `HEAD`.
///
/// # Errors
///
/// Returns [`DocumentReferenceError::Capture`] when `image` was closed without
/// the evidence [`DocumentReferenceRequests::for_reference`] declares, and
/// [`DocumentReferenceError::Path`] when the reference's path is not
/// repository-relative.
pub fn resolve_document_reference(
    image: &RepositoryImage,
    document: &DocumentReference,
) -> Result<DocumentReferenceResolution, DocumentReferenceError> {
    let requests = DocumentReferenceRequests::for_reference(document)?;
    let (revision, path) = requests.pinned();
    let evidence = image
        .pinned_evidence()
        .get(&(revision.to_string(), path.to_string()));

    let Some(worktree) = requests.worktree() else {
        return Ok(match evidence {
            Some(evidence) if evidence.target_kind().is_file() => {
                DocumentReferenceResolution::Resolved(ResolvedVersion::Revision(
                    revision.to_string(),
                ))
            }
            Some(evidence) if matches!(evidence.target_kind(), DocumentTargetKind::Directory) => {
                DocumentReferenceResolution::Unresolved(
                    UnresolvedDocumentReference::UnsupportedArtifactType {
                        path: path.to_string(),
                        kind: "directory",
                    },
                )
            }
            Some(evidence) if matches!(evidence.target_kind(), DocumentTargetKind::Unsupported) => {
                DocumentReferenceResolution::Unresolved(
                    UnresolvedDocumentReference::UnsupportedArtifactType {
                        path: path.to_string(),
                        kind: "unsupported",
                    },
                )
            }
            Some(evidence) => DocumentReferenceResolution::Unresolved(
                UnresolvedDocumentReference::PinUnavailable {
                    path: path.to_string(),
                    commit: revision.to_string(),
                    reason: evidence
                        .unavailable_reason()
                        .unwrap_or("not found")
                        .to_string(),
                },
            ),
            None => DocumentReferenceResolution::Unresolved(
                UnresolvedDocumentReference::PinNotCaptured {
                    path: path.to_string(),
                    commit: revision.to_string(),
                },
            ),
        });
    };

    let in_worktree = DocumentTargetKind::from_entry(image.entry(worktree)?);
    let unsupported_kind = match in_worktree {
        DocumentTargetKind::Directory => Some("directory"),
        DocumentTargetKind::Unsupported => Some("unsupported"),
        DocumentTargetKind::File | DocumentTargetKind::Missing => None,
    };
    if let Some(kind) = unsupported_kind {
        return Ok(DocumentReferenceResolution::Unresolved(
            UnresolvedDocumentReference::UnsupportedArtifactType {
                path: path.to_string(),
                kind,
            },
        ));
    }
    let in_head = evidence.is_some_and(crate::repository_state::PinnedDocumentEvidence::exists);
    Ok(if in_worktree.is_file() {
        DocumentReferenceResolution::Resolved(ResolvedVersion::WorkingTree)
    } else if in_head {
        DocumentReferenceResolution::Resolved(ResolvedVersion::Revision(revision.to_string()))
    } else {
        DocumentReferenceResolution::Unresolved(
            UnresolvedDocumentReference::AbsentFromWorkingTreeAndHead {
                path: path.to_string(),
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository_state::{
        EntryIdentity, PinnedDocumentEvidence, PinnedSourceClass, RepositoryEntry,
    };
    use crate::test_harness::image::ImageBuilder;
    use crate::test_utils::{document_reference, document_reference_at};

    fn present_evidence(revision: &str, path: &str) -> PinnedDocumentEvidence {
        let bytes = b"captured".to_vec();
        PinnedDocumentEvidence::new(
            revision,
            path,
            PinnedSourceClass::GitObject,
            DocumentTargetKind::File,
            Some("a".repeat(40)),
            Some("b".repeat(40)),
            Some(EntryIdentity::for_bytes("git-blob:b", &bytes).unwrap()),
            Some(bytes),
            None,
        )
        .unwrap()
    }

    fn absent_evidence(revision: &str, path: &str, reason: &str) -> PinnedDocumentEvidence {
        PinnedDocumentEvidence::new(
            revision,
            path,
            PinnedSourceClass::GitUnavailable,
            DocumentTargetKind::Missing,
            None,
            None,
            None,
            None,
            Some(reason.to_string()),
        )
        .unwrap()
    }

    fn directory_evidence(revision: &str, path: &str) -> PinnedDocumentEvidence {
        PinnedDocumentEvidence::new(
            revision,
            path,
            PinnedSourceClass::GitObject,
            DocumentTargetKind::Directory,
            Some("a".repeat(40)),
            Some("b".repeat(40)),
            None,
            None,
            None,
        )
        .unwrap()
    }

    #[test]
    fn test_for_reference_requests_only_the_pin_for_a_pinned_reference() {
        let pinned = DocumentReferenceRequests::for_reference(&document_reference_at(
            "docs/design.md",
            "c".repeat(40),
        ))
        .unwrap();
        assert!(pinned.worktree().is_none());
        assert_eq!(pinned.pinned(), ("c".repeat(40).as_str(), "docs/design.md"));

        let unpinned =
            DocumentReferenceRequests::for_reference(&document_reference("docs/design.md"))
                .unwrap();
        assert_eq!(
            unpinned.worktree(),
            Some(&VirtualPath::worktree("docs/design.md").unwrap())
        );
        assert_eq!(unpinned.pinned(), (UNPINNED_REVISION, "docs/design.md"));
    }

    #[test]
    fn test_resolve_document_reference_honours_the_pin_over_the_working_tree() {
        let commit = "d".repeat(40);
        let document = document_reference_at("docs/design.md", commit.as_str());

        let present = ImageBuilder::new()
            .pinned(
                &commit,
                "docs/design.md",
                present_evidence(&commit, "docs/design.md"),
            )
            .build();
        assert!(resolve_document_reference(&present, &document)
            .unwrap()
            .is_resolved());

        let absent = ImageBuilder::new()
            .pinned(
                &commit,
                "docs/design.md",
                absent_evidence(&commit, "docs/design.md", "path not in tree"),
            )
            .build();
        assert!(matches!(
            resolve_document_reference(&absent, &document)
                .unwrap()
                .unresolved(),
            Some(UnresolvedDocumentReference::PinUnavailable { reason, .. })
                if reason.contains("path not in tree")
        ));
    }

    #[test]
    fn test_resolve_document_reference_reports_pinned_directory_as_unsupported() {
        let commit = "f".repeat(40);
        let document = document_reference_at("docs/studies", commit.as_str());
        let image = ImageBuilder::new()
            .pinned(
                &commit,
                "docs/studies",
                directory_evidence(&commit, "docs/studies"),
            )
            .build();

        assert!(matches!(
            resolve_document_reference(&image, &document)
                .unwrap()
                .unresolved(),
            Some(UnresolvedDocumentReference::UnsupportedArtifactType { path, kind })
                if path == "docs/studies" && *kind == "directory"
        ));
    }

    #[test]
    fn test_resolve_document_reference_reports_an_uncaptured_pin() {
        let commit = "e".repeat(40);
        let document = document_reference_at("docs/design.md", commit.as_str());
        assert!(matches!(
            resolve_document_reference(&ImageBuilder::new().build(), &document)
                .unwrap()
                .unresolved(),
            Some(UnresolvedDocumentReference::PinNotCaptured { .. })
        ));
    }

    #[test]
    fn test_resolve_document_reference_falls_back_to_head_for_an_unpinned_reference() {
        let document = document_reference("docs/design.md");

        assert_eq!(
            resolve_document_reference(
                &ImageBuilder::new()
                    .file("docs/design.md", "working tree")
                    .pinned(
                        UNPINNED_REVISION,
                        "docs/design.md",
                        absent_evidence(UNPINNED_REVISION, "docs/design.md", "deleted"),
                    )
                    .build(),
                &document
            )
            .unwrap()
            .version(),
            Some(&ResolvedVersion::WorkingTree)
        );
        assert_eq!(
            resolve_document_reference(
                &ImageBuilder::new()
                    .entry("docs/design.md", RepositoryEntry::Absent)
                    .pinned(
                        UNPINNED_REVISION,
                        "docs/design.md",
                        present_evidence(UNPINNED_REVISION, "docs/design.md"),
                    )
                    .build(),
                &document
            )
            .unwrap()
            .version(),
            Some(&ResolvedVersion::Revision(UNPINNED_REVISION.to_string()))
        );
        assert!(matches!(
            resolve_document_reference(
                &ImageBuilder::new()
                    .entry("docs/design.md", RepositoryEntry::Absent)
                    .pinned(
                        UNPINNED_REVISION,
                        "docs/design.md",
                        absent_evidence(UNPINNED_REVISION, "docs/design.md", "deleted"),
                    )
                    .build(),
                &document
            )
            .unwrap()
            .unresolved(),
            Some(UnresolvedDocumentReference::AbsentFromWorkingTreeAndHead { .. })
        ));
    }
}
