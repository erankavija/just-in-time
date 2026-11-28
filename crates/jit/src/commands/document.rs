//! Document reference operations

use super::*;
use crate::domain::issue_documents::{list_issue_documents, DocumentDirectoryName, ListedDocument};
use schemars::JsonSchema;
use serde::Serialize;

/// Response for `doc dir`: the directory an issue owns, named whether or not
/// it exists.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentDirectoryResponse {
    /// Full identifier of the issue the directory belongs to.
    pub issue_id: IssueId,
    /// Short identifier the directory name opens with.
    pub short_id: String,
    /// Repository-relative spelling, the one document paths use.
    pub directory: String,
    /// Absolute path on disk.
    #[schemars(with = "String")]
    pub path: std::path::PathBuf,
}

/// An issue document's bytes at its selected version.
#[derive(Debug)]
pub struct DocumentReading {
    pub document: crate::domain::DocumentReference,
    pub bytes: Vec<u8>,
    /// Storage's resolved short commit, or `working-tree`.
    pub commit: String,
}

impl DocumentReading {
    /// The bytes decoded as UTF-8, with invalid sequences replaced by U+FFFD.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

/// Bounds for one document reference edit, which mutates one named issue while
/// also reading the document: the shared issue-mutation bounds at the depth
/// that worktree path reaches.
fn document_capture_budget() -> crate::repository_state::CaptureBudget {
    crate::repository_state::CaptureBudget {
        max_depth: 8,
        ..super::issue_mutation_capture_budget()
    }
}

struct DerivedDocumentMutation<T> {
    outcome: T,
    intents: Vec<crate::repository_state::MutationIntent>,
}

enum DocumentScanSource {
    Worktree(crate::repository_state::VirtualPath),
    Pinned { revision: String, path: String },
}

/// Capture bounds for one link check: the content of each reference that
/// resolves at a revision, plus the kinds of every reference and of the assets
/// and link targets that content names at its revision.
const LINK_CHECK_CAPTURE_BUDGET: crate::repository_state::CaptureBudget =
    crate::repository_state::CaptureBudget {
        max_listings: 0,
        max_bytes: super::CAPTURE_MAX_BYTES,
        max_depth: 32,
    };

/// One document reference as the link checker read it at the version it names.
enum CheckedDocument {
    /// The reference's file does not exist at that version: the
    /// document-reference pass's finding.
    Unresolved,
    /// The working tree holds the file, and answers for its neighbourhood.
    WorkingTree,
    /// The file resolves at a revision: a pin, or `HEAD` for an unpinned
    /// reference the working tree lacks. It and its neighbourhood are read
    /// there.
    AtRevision(RevisionDocumentReading),
}

/// The links and assets a document's content names.
#[derive(Clone)]
struct ScannedContent {
    links: Vec<crate::document::InternalLink>,
    assets: Vec<crate::document::AssetReference>,
}

impl ScannedContent {
    /// Scan `content` of the document at `path`.
    fn of(path: &str, content: &str) -> Self {
        Self {
            links: crate::document::LinkValidator::scan_links(content),
            assets: crate::document::discover_assets(
                &crate::document::AdapterRegistry::with_builtins(),
                std::path::Path::new(path),
                content,
            ),
        }
    }
}

/// A document's content and neighbourhood, read at the revision it resolves at.
struct RevisionDocumentReading {
    scanned: std::result::Result<ScannedContent, String>,
    target_kinds:
        std::collections::BTreeMap<std::path::PathBuf, crate::document::DocumentTargetKind>,
}

impl RevisionDocumentReading {
    /// Captured kind of `path` at the revision.
    ///
    /// Answers only for the assets and link targets the capture requested; any
    /// other path is reported absent rather than read from the working tree.
    fn target_kind(&self, path: &std::path::Path) -> crate::document::DocumentTargetKind {
        self.target_kinds
            .get(path)
            .copied()
            .unwrap_or(crate::document::DocumentTargetKind::Missing)
    }
}

/// Document operations of a [`CommandExecutor`].
pub struct DocumentOps<'a, S: IssueStore> {
    exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// The document family.
    pub fn documents(&self) -> DocumentOps<'_, S> {
        DocumentOps { exec: self }
    }
}

impl<S: IssueStore> DocumentOps<'_, S> {
    #[allow(clippy::too_many_arguments)] // CLI command parameters - refactoring would reduce clarity
    pub fn add_document_reference(
        &self,
        issue_id: &IssueId,
        path: &str,
        commit: Option<&str>,
        label: Option<&str>,
        doc_type: Option<&str>,
    ) -> Result<(DocumentAddResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.publish_document_add(issue_id, path, commit, label, doc_type)
    }

    /// Each of `issues` paired with its document listing, read from one image
    /// that holds the directories they own.
    pub fn with_issue_documents(
        &self,
        issues: Vec<crate::domain::Issue>,
    ) -> Result<Vec<(crate::domain::Issue, Vec<ListedDocument>)>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{CaptureSpec, VirtualPath};

        let layout = self.exec.require_layout()?;
        with_read_session(&self.exec.storage, &layout, "document listing", |session| {
            let spec = CaptureSpec::new([VirtualPath::CONFIG], super::DECLARATION_CAPTURE_BUDGET)?;
            let Some(image) = capture_discovering(session, spec, |image, spec| {
                let config = crate::repository_state::assemble_config(image)?;
                issues.iter().try_for_each(|issue| {
                    discover_owned_files(&derive_owned_files(image, issue, &config)?, spec)
                })
            })?
            else {
                return Ok(None);
            };
            let config = crate::repository_state::assemble_config(&image)?;
            issues
                .iter()
                .map(|issue| {
                    Ok((
                        issue.clone(),
                        captured_issue_documents(&image, issue, &config)?,
                    ))
                })
                .collect::<Result<Vec<_>>>()
                .map(Some)
        })
    }

    /// `issue`'s document listing: the files in its own directory, then its
    /// explicit references.
    pub fn issue_documents(&self, issue: &crate::domain::Issue) -> Result<Vec<ListedDocument>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        Ok(self
            .with_issue_documents(vec![issue.clone()])?
            .into_iter()
            .flat_map(|(_, documents)| documents)
            .collect())
    }

    /// The document of `issue` at `path`, owned or referenced.
    ///
    /// # Errors
    ///
    /// [`PathReadError::NotFound`](crate::storage::PathReadError::NotFound)
    /// when the issue has no document at `path`, and
    /// [`PathReadError::Other`](crate::storage::PathReadError::Other) when its
    /// directory cannot be listed.
    fn find_issue_document(
        &self,
        issue: crate::domain::Issue,
        path: &str,
    ) -> Result<crate::domain::DocumentReference, crate::storage::PathReadError>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::storage::PathReadError;

        let issue_id = issue.id.clone();
        self.issue_documents(&issue)
            .map_err(PathReadError::Other)?
            .into_iter()
            .map(|listed| listed.document)
            .find(|document| document.path == path)
            .ok_or_else(|| {
                PathReadError::NotFound(format!(
                    "Document reference {path} not found in issue {issue_id}"
                ))
            })
    }

    /// List `issue_id`'s documents ([`issue_documents`](Self::issue_documents)).
    pub fn list_document_references(
        &self,
        issue_id: &IssueId,
    ) -> Result<crate::commands::DocumentListResult>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let issue = self.exec.storage.load_issue(issue_id)?;
        let documents = self.issue_documents(&issue)?;
        Ok(crate::commands::DocumentListResult::with_extras(
            documents,
            crate::commands::DocumentListScope {
                issue_id: issue_id.clone(),
            },
        ))
    }

    /// Resolve the directory `issue_id` owns. A pure name: nothing is read
    /// from or written to the directory.
    pub fn resolve_issue_document_directory(
        &self,
        issue_id: &IssueId,
    ) -> Result<DocumentDirectoryResponse>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let issue = self.exec.storage.load_issue(issue_id)?;
        let declarations = self.exec.captured_declarations()?;
        let directory = issue_document_directory(&issue, declarations.config())?;
        Ok(DocumentDirectoryResponse {
            short_id: issue.short_id(),
            issue_id: issue.id,
            directory: directory.repository_relative(),
            path: self.exec.require_layout()?.resolve(&directory)?,
        })
    }

    pub fn remove_document_reference(
        &self,
        issue_id: &IssueId,
        path: &str,
    ) -> Result<(DocumentRemoveResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let full_id = issue_id.clone();
        self.publish_document_remove(&full_id, path)
    }

    /// Add or refresh one document reference from a coherent repository image.
    fn publish_document_add(
        &self,
        issue_id: &IssueId,
        path: &str,
        commit: Option<&str>,
        label: Option<&str>,
        doc_type: Option<&str>,
    ) -> Result<(DocumentAddResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{finalize, VirtualPath};
        use std::collections::BTreeSet;

        let relative = crate::domain::relative_path::RootRelativePath::parse(path)
            .map_err(|error| crate::storage::PathReadError::InvalidPath(error.to_string()))?;
        if relative.is_root() {
            return Err(crate::storage::PathReadError::InvalidPath(
                "repository root is not a document path".to_string(),
            )
            .into());
        }
        let layout = self.exec.require_layout()?;
        let claims_guard = super::claims_mutation_guard(self.exec.require_worktree_paths()?)?;
        let issue_path = VirtualPath::issue_record(issue_id);
        let document_path = layout
            .classify_repository_relative(path)
            .map_err(|error| crate::storage::PathReadError::InvalidPath(error.to_string()))?;
        let source = match commit {
            Some(revision) => DocumentScanSource::Pinned {
                revision: revision.to_string(),
                path: path.to_string(),
            },
            None => DocumentScanSource::Worktree(document_path.clone()),
        };
        let context = super::production_mutation_context();

        with_mutation_session(&self.exec.storage, &layout, "document add", |session| {
            let spec = document_scan_capture_spec(
                BTreeSet::from([VirtualPath::CONFIG, issue_path.clone()]),
                &source,
            )?;
            let Some(image) = capture_or_retry(session.capture(spec))? else {
                return Ok(SessionStep::Retry);
            };
            let config = crate::repository_state::assemble_config(&image)?;
            let lease_warnings = super::refuse_foreign_leases_held(
                config.enforcement_mode(),
                std::slice::from_ref(issue_id),
                claims_guard.as_ref(),
            )?;
            let issue = captured_issue(&image, &issue_path, issue_id)?;
            refuse_owned_reference(&issue, &config, &document_path)?;
            let format = detect_document_format(&image, path, &source)?;

            let derived = derive_document_add(issue, path, commit, label, doc_type, format);
            let warnings = lease_warnings;
            if derived.intents.is_empty() {
                return Ok(SessionStep::Done((derived.outcome, warnings)));
            }
            let plan = finalize(&layout, &image, &context, &derived.intents, None)?;
            Ok(SessionStep::Apply(plan, (derived.outcome, warnings)))
        })
    }

    /// Remove one path-selected document reference and its event atomically.
    fn publish_document_remove(
        &self,
        issue_id: &IssueId,
        path: &str,
    ) -> Result<(DocumentRemoveResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{finalize, VirtualPath};
        use std::collections::BTreeSet;

        let layout = self.exec.require_layout()?;
        let claims_guard = super::claims_mutation_guard(self.exec.require_worktree_paths()?)?;
        let issue_path = VirtualPath::issue_record(issue_id);
        let context = super::production_mutation_context();
        with_mutation_session(&self.exec.storage, &layout, "document removal", |session| {
            let paths = BTreeSet::from([VirtualPath::CONFIG, issue_path.clone()]);
            let Some(image) = capture_or_retry(session.capture(document_capture_spec(paths)?))?
            else {
                return Ok(SessionStep::Retry);
            };
            let warnings = super::refuse_foreign_leases_held(
                crate::repository_state::assemble_config(&image)?.enforcement_mode(),
                std::slice::from_ref(issue_id),
                claims_guard.as_ref(),
            )?;
            let issue = captured_issue(&image, &issue_path, issue_id)?;
            let derived = derive_document_remove(issue, path)?;
            let plan = finalize(&layout, &image, &context, &derived.intents, None)?;
            Ok(SessionStep::Apply(plan, (derived.outcome, warnings)))
        })
    }

    /// `issue_id`'s document at `path`, owned or referenced.
    ///
    /// # Errors
    ///
    /// [`PathReadError::NotFound`](crate::storage::PathReadError::NotFound)
    /// when the issue has no such document.
    fn require_issue_document(
        &self,
        issue_id: &IssueId,
        path: &str,
    ) -> Result<crate::domain::DocumentReference>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let issue = self.exec.storage.load_issue(issue_id)?;
        Ok(self.find_issue_document(issue, path)?)
    }

    /// Where the document `path` lives ([`locate_document`](crate::storage::document_location::locate_document)).
    pub fn locate_document(
        &self,
        path: &str,
    ) -> Result<crate::storage::document_location::DocumentLocation> {
        crate::storage::document_location::locate_document(
            &self.exec.require_layout()?,
            self.exec.require_worktree_paths()?,
            path,
        )
    }

    /// Read a document's bytes at `at_commit`, else its pinned commit, else
    /// the working tree.
    pub fn document_content(
        &self,
        issue_id: &IssueId,
        path: &str,
        at_commit: Option<&str>,
    ) -> Result<DocumentReading>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let document = self.require_issue_document(issue_id, path)?;
        let reference = at_commit.or(document.commit.as_deref());
        let (bytes, commit) = self
            .exec
            .storage
            .read_path_bytes(&document.path, reference)?;
        Ok(DocumentReading {
            document,
            bytes,
            commit,
        })
    }

    /// The commits that changed a document, newest first; empty without a
    /// Git checkout or before its first commit.
    pub fn document_history(&self, issue_id: &IssueId, path: &str) -> Result<DocumentHistory>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.require_issue_document(issue_id, path)?;
        let commits = match self.locate_document(path)?.git {
            None => Vec::new(),
            Some(git) => match git.checkout().file_history(&git.path) {
                Ok(commits) => commits,
                // `git log` fails on an unborn branch; only then is a failure empty history.
                Err(error) => match git.checkout().head() {
                    Ok(None) => Vec::new(),
                    _ => return Err(error.into()),
                },
            },
        }
        .into_iter()
        .map(commit_info_from_git)
        .collect();
        Ok(DocumentHistory {
            path: path.to_string(),
            commits,
        })
    }

    /// Every issue's document paths, owned or referenced, sorted and
    /// deduplicated.
    pub fn get_issue_document_paths(&self) -> Result<Vec<String>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        Ok(self
            .with_issue_documents(self.exec.storage.list_issues()?)?
            .into_iter()
            .flat_map(|(_, documents)| documents)
            .map(|listed| listed.document.path)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect())
    }

    /// Read a file as raw bytes from the repository, optionally at a git commit.
    ///
    /// Delegates to `IssueStore::read_path_bytes` so that all filesystem/git I/O
    /// stays in the storage layer.  Returns the raw byte content and a
    /// commit-hash string (`"working-tree"` for filesystem reads).
    ///
    /// Used by the server's raw document endpoints to serve binary-faithful
    /// content without UTF-8 conversion.
    pub fn read_path_bytes(
        &self,
        path: &str,
        at_commit: Option<&str>,
    ) -> Result<(Vec<u8>, String), crate::storage::PathReadError> {
        self.exec.storage.read_path_bytes(path, at_commit)
    }

    /// The stylesheet `[web] theme` declares, read from the working tree
    /// through the same confined read as any repository path; `None` when the
    /// repository declares none.
    ///
    /// # Errors
    ///
    /// A path outside the repository, or through a symbolic link leaving
    /// it, is [`PathReadError::OutsideRepoRoot`](crate::storage::PathReadError);
    /// a missing file is `NotFound`.
    pub fn web_theme(&self) -> Result<Option<Vec<u8>>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let declarations = self.exec.captured_declarations()?;
        let Some(path) = declarations
            .config()
            .web
            .as_ref()
            .and_then(|web| web.theme.clone())
        else {
            return Ok(None);
        };
        Ok(Some(self.read_path_bytes(&path, None)?.0))
    }

    /// The broken internal links and missing local assets of every document
    /// `issues` own or reference: the document-link findings `jit validate`
    /// reports, each naming its document and target. Only paths supported by
    /// a registered document format are scanned.
    ///
    /// Every reference is checked at the version it resolves at
    /// ([`resolve_document_reference`](crate::document::resolve_document_reference)):
    /// a commit-pinned reference at its commit, and an unpinned reference in the
    /// working tree, else at `HEAD`. Its links and assets are scanned from that
    /// one content and their targets judged at that version.
    /// A reference whose file does not resolve is the document-reference pass's
    /// finding, not this one's. A finding on a terminal issue's document is a
    /// warning: that document is history. Each document path resolves through
    /// [`locate_document`](crate::storage::document_location::locate_document),
    /// so a link from a separate store into the code checkout resolves there.
    pub(crate) fn document_link_findings(
        &self,
        issues: Vec<crate::domain::Issue>,
    ) -> Result<Vec<crate::validation::report::ReportFinding>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::declarations::rules::Severity;
        use crate::document::{
            AssetLocation, DocumentTargetKind, LinkValidationResult, LinkValidator,
        };
        use crate::storage::git::GitObjectType;
        use crate::validation::report::{BuiltInPass, ReportFinding};
        use std::path::PathBuf;

        let layout = self.exec.require_layout()?;
        let documented = self.with_issue_documents(issues)?;
        let all_documents = documented
            .iter()
            .flat_map(|(issue, documents)| {
                documents
                    .iter()
                    .map(move |listed| (issue, &listed.document))
            })
            .collect::<Vec<_>>();
        let link_validator = LinkValidator::new({
            let paths = self.exec.require_worktree_paths()?.clone();
            let layout = layout.clone();
            Box::new(move |path| {
                let path = path.to_str()?;
                crate::storage::document_location::locate_document(&layout, &paths, path)
                    .ok()
                    .map(|location| location.file)
            })
        });
        let registry = crate::document::AdapterRegistry::with_builtins();
        let all_documents = all_documents
            .into_iter()
            .filter(|(_, document)| registry.resolve_path(&document.path).is_some())
            .collect::<Vec<_>>();
        if all_documents.is_empty() {
            return Ok(Vec::new());
        }
        let references = all_documents
            .iter()
            .map(|(issue, document)| (issue.id.clone(), *document))
            .collect::<Vec<_>>();
        // Read every reference at the version it names, before any classification.
        let readings =
            self.read_documents_at_named_versions(&layout, &references, &link_validator)?;

        let in_worktree = |path: &std::path::Path| {
            path.to_str()
                .and_then(|path| self.locate_document(path).ok())
                .is_some_and(|location| location.file.exists())
        };
        // Each resolved reference's content, scanned once at the version it
        // resolves at: the image holds a revision's bytes, and the working tree
        // is read here.
        let scans = all_documents
            .iter()
            .zip(&readings)
            .map(|((_, document), reading)| match reading {
                CheckedDocument::Unresolved => None,
                CheckedDocument::AtRevision(reading) => Some(reading.scanned.clone()),
                CheckedDocument::WorkingTree => Some(
                    self.locate_document(&document.path)
                        .map_err(|error| error.to_string())
                        .and_then(|location| {
                            std::fs::read_to_string(location.file)
                                .map_err(|error| error.to_string())
                        })
                        .map(|content| ScannedContent::of(&document.path, &content)),
                ),
            })
            .collect::<Vec<_>>();
        let committed_assets = scans
            .iter()
            .zip(&readings)
            .filter(|(_, reading)| matches!(reading, CheckedDocument::WorkingTree))
            .filter_map(|(scan, _)| scan.as_ref()?.as_ref().ok())
            .flat_map(|scan| local_asset_targets(&scan.assets))
            .filter(|path| !in_worktree(path))
            .filter_map(|path| {
                let git = self.locate_document(path.to_str()?).ok()?.git?;
                Some((git, path))
            })
            .fold(
                std::collections::BTreeMap::<_, Vec<_>>::new(),
                |mut by_checkout, (git, path)| {
                    by_checkout
                        .entry(git.top_level.clone())
                        .or_default()
                        .push((git, path));
                    by_checkout
                },
            )
            .into_values()
            .map(|group| {
                let names = group
                    .iter()
                    .map(|(git, _)| format!("HEAD:{}", git.path))
                    .collect::<Vec<_>>();
                let types = group[0].0.checkout().object_types(names)?;
                Ok(group
                    .into_iter()
                    .zip(types)
                    .filter_map(|((_, path), object_type)| {
                        matches!(object_type, Some(GitObjectType::Blob | GitObjectType::Tree))
                            .then_some(path)
                    })
                    .collect::<Vec<_>>())
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<std::collections::BTreeSet<_>>();

        let mut findings = Vec::new();
        for (((issue, doc), reading), scan) in all_documents.iter().zip(&readings).zip(&scans) {
            // A reference resolved at a revision answers every question about
            // itself there; one in the working tree answers from the working tree.
            let (at_revision, Some(scan)) = (
                match reading {
                    CheckedDocument::AtRevision(reading) => Some(reading),
                    _ => None,
                },
                scan,
            ) else {
                continue;
            };
            let severity = if issue.state.is_terminal() || issue.state == State::Archived {
                Severity::Warn
            } else {
                Severity::Error
            };
            let mut report = |severity: Severity, message: String| {
                findings.push(ReportFinding::built_in(
                    BuiltInPass::DocumentLink,
                    Some(issue.id.clone()),
                    severity,
                    format!("document '{}': {message}", doc.path),
                ));
            };
            let scanned = match scan {
                Ok(scanned) => scanned,
                Err(message) => {
                    report(
                        Severity::Warn,
                        format!("document could not be scanned: {message}"),
                    );
                    continue;
                }
            };

            let doc_path = PathBuf::from(&doc.path);
            // A target reported as a broken link is not reported again as an asset.
            let mut broken = std::collections::HashSet::new();
            for link in &scanned.links {
                let result = match at_revision {
                    Some(reading) => link_validator
                        .validate_link_at(&doc_path, link, |target| reading.target_kind(target)),
                    None => link_validator.validate_link(&doc_path, link),
                };
                if let LinkValidationResult::Broken { reason } = result {
                    broken.insert(link.target.clone());
                    report(
                        severity,
                        format!(
                            "broken link '{}' (line {}): {reason}",
                            link.target, link.line_number
                        ),
                    );
                }
            }

            for asset in scanned
                .assets
                .iter()
                .filter(|asset| !broken.contains(&asset.target))
            {
                let target = &asset.target;
                let problem = match &asset.location {
                    // URLs are not judged.
                    AssetLocation::External => None,
                    AssetLocation::Unresolvable(reason) => {
                        Some(format!("asset '{target}' cannot be resolved: {reason}"))
                    }
                    AssetLocation::Local(path) => match at_revision {
                        Some(reading) => match reading.target_kind(path) {
                            // Directories are navigation targets.
                            DocumentTargetKind::File | DocumentTargetKind::Directory => None,
                            DocumentTargetKind::Missing => {
                                Some(format!("missing asset '{target}'"))
                            }
                            DocumentTargetKind::Unsupported => Some(format!(
                                "asset '{target}' resolves to an unsupported artifact type"
                            )),
                        },
                        None => (!(in_worktree(path) || committed_assets.contains(path)))
                            .then(|| format!("missing asset '{target}'")),
                    },
                };
                if let Some(message) = problem {
                    report(severity, message);
                }
            }
        }
        Ok(findings)
    }

    /// Read every document reference at the version it names, from one closed
    /// image.
    ///
    /// A reference that resolves at a revision has its content read there, and
    /// its link and asset targets are only known once that content is scanned,
    /// so the capture grows until the scans request nothing new.
    fn read_documents_at_named_versions(
        &self,
        layout: &crate::repository_state::RepositoryLayout,
        documents: &[(IssueId, &crate::domain::DocumentReference)],
        link_validator: &crate::document::LinkValidator,
    ) -> Result<Vec<CheckedDocument>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        with_read_session(
            &self.exec.storage,
            layout,
            "document link check",
            |session| capture_link_check_readings(session, documents, link_validator),
        )
    }
}

/// Refuse a reference to `path` when it lies inside the directory `issue`
/// owns under `config`, whose files the listing reports without one.
fn refuse_owned_reference(
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
    path: &crate::repository_state::VirtualPath,
) -> Result<()> {
    let directory = issue_document_directory(issue, config)?;
    if path.root_class() == directory.root_class()
        && directory.relative().contains(path.relative().as_str())
    {
        return Err(crate::errors::InvalidArgumentError::new(format!(
            "'{}' lies inside the directory issue {} owns ({}); its files are listed without a reference",
            path.repository_relative(),
            issue.short_id(),
            directory.repository_relative()
        ))
        .into());
    }
    Ok(())
}

/// The directory `issue` owns: its [`DocumentDirectoryName`] under the
/// configured documents root, a code checkout path, else under the data root's
/// `docs` directory.
/// Pure: reads the issue record and `config` alone.
pub(crate) fn issue_document_directory(
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
) -> Result<crate::repository_state::VirtualPath> {
    use crate::repository_state::VirtualPath;

    let name = DocumentDirectoryName::of(issue);
    Ok(
        match config.documentation.as_ref().and_then(|d| d.root.as_ref()) {
            Some(root) => {
                VirtualPath::worktree(std::path::Path::new(root.as_str()).join(name.as_str()))?
            }
            None => VirtualPath::data(VirtualPath::DOCS.relative().as_path().join(name.as_str()))?,
        },
    )
}

/// What a captured image holds of the directory an issue owns: the files it
/// lists, and the kinds and listings a capture must add to read the rest.
#[derive(Default)]
struct OwnedTreeWalk {
    files: Vec<String>,
    kinds: Vec<crate::repository_state::VirtualPath>,
    listings: Vec<crate::repository_state::VirtualPath>,
}

impl OwnedTreeWalk {
    fn is_complete(&self) -> bool {
        self.kinds.is_empty() && self.listings.is_empty()
    }
}

/// Walk the directory `issue` owns as far as `image` captured it, without
/// following a symbolic link: a root that is absent or not a directory lists
/// nothing, and every listed occupant that is not a directory is a file.
fn derive_owned_files(
    image: &crate::repository_state::RepositoryImage,
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
) -> Result<OwnedTreeWalk> {
    use crate::repository_state::{RepositoryEntry, VirtualPath};

    #[cfg(test)]
    crate::resolution_counts::count_in_image(
        crate::resolution_counts::Resolution::Documents,
        image,
    );
    let mut pending = vec![(issue_document_directory(issue, config)?, true)];
    let mut walk = OwnedTreeWalk::default();
    while let Some((path, is_root)) = pending.pop() {
        if !image.capture_spec().contains_path(&path) {
            walk.kinds.push(path);
            continue;
        }
        match image.entry(&path)? {
            RepositoryEntry::Directory { .. } => match image.directory_listings().get(&path) {
                Some(listing) => pending.extend(
                    listing
                        .names()
                        .iter()
                        .map(|name| {
                            Ok((
                                VirtualPath::from_root(
                                    path.root_class(),
                                    path.relative().join(name),
                                )?,
                                false,
                            ))
                        })
                        .collect::<Result<Vec<_>>>()?,
                ),
                None => walk.listings.push(path),
            },
            RepositoryEntry::Absent => {}
            _ if is_root => {}
            _ => walk.files.push(path.repository_relative()),
        }
    }
    Ok(walk)
}

/// Add to `spec` the kinds and listings `walk` still lacks, widening its
/// budget to the walk's depth.
fn discover_owned_files(
    walk: &OwnedTreeWalk,
    spec: &mut crate::repository_state::CaptureSpec,
) -> Result<()> {
    // A listing's children are one level below it.
    spec.widen_budget(crate::repository_state::CaptureBudget {
        max_listings: spec.listings().len() + walk.listings.len(),
        max_bytes: 0,
        max_depth: walk
            .kinds
            .iter()
            .map(|path| path.relative().depth())
            .chain(walk.listings.iter().map(|path| path.relative().depth() + 1))
            .max()
            .unwrap_or(0),
    });
    spec.discover_kinds(walk.kinds.clone())?;
    spec.discover_listings(walk.listings.clone())?;
    Ok(())
}

/// Add to `spec` what [`captured_issue_documents`] reads of `issue` from
/// `image`: the directory it owns and the references of every document it has.
///
/// Returns the documents when `image` already holds that directory, which is
/// then what [`captured_issue_documents`] returns for `image`.
pub(super) fn discover_issue_documents(
    image: &crate::repository_state::RepositoryImage,
    spec: &mut crate::repository_state::CaptureSpec,
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
) -> Result<Option<Vec<ListedDocument>>> {
    let walk = derive_owned_files(image, issue, config)?;
    discover_owned_files(&walk, spec)?;
    if !walk.is_complete() {
        return Ok(None);
    }
    let documents = listing_of_walk(issue, config, walk)?;
    super::validate::discover_document_references(
        &documents
            .iter()
            .map(|listed| listed.document.clone())
            .collect::<Vec<_>>(),
        spec,
    )?;
    Ok(Some(documents))
}

/// `issue`'s document listing in `image`, under `config`, the image's own
/// configuration.
///
/// # Errors
///
/// When `image` lacks what [`discover_issue_documents`] requests.
pub(super) fn captured_issue_documents(
    image: &crate::repository_state::RepositoryImage,
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
) -> Result<Vec<ListedDocument>> {
    let walk = derive_owned_files(image, issue, config)?;
    if !walk.is_complete() {
        anyhow::bail!(
            "the captured image does not hold the document directory issue {} owns",
            issue.id
        );
    }
    listing_of_walk(issue, config, walk)
}

/// `issue`'s document listing over a complete `walk` of its directory; the one
/// place the listing is computed.
fn listing_of_walk(
    issue: &crate::domain::Issue,
    config: &crate::config::JitConfig,
    walk: OwnedTreeWalk,
) -> Result<Vec<ListedDocument>> {
    Ok(list_issue_documents(
        issue,
        &issue_document_directory(issue, config)?.repository_relative(),
        walk.files,
    ))
}

/// Capture and read every document reference at the version it names, in one
/// discovering round of `session`. `None` is a retryable conflict.
fn capture_link_check_readings(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    documents: &[(IssueId, &crate::domain::DocumentReference)],
    link_validator: &crate::document::LinkValidator,
) -> Result<Option<Vec<CheckedDocument>>> {
    let spec = link_check_capture_spec(documents)?;
    let Some(image) = capture_discovering(session, spec, |image, spec| {
        documents.iter().try_for_each(|(_, document)| {
            let Some(revision) = resolved_revision(image, document)? else {
                return Ok(());
            };
            spec.discover_pinned(revision.as_str(), document.path.as_str())?;
            revision_content_targets(image, &revision, document, link_validator)
                .iter()
                .try_for_each(|path| discover_derived_pinned(spec, &revision, path))
        })
    })?
    else {
        return Ok(None);
    };
    read_documents(&image, documents, link_validator).map(Some)
}

/// The revision `document` resolves at in `image`, `None` when it resolves in
/// the working tree or not at all.
fn resolved_revision(
    image: &crate::repository_state::RepositoryImage,
    document: &crate::domain::DocumentReference,
) -> Result<Option<String>> {
    Ok(
        match crate::document::resolve_document_reference(image, document)?.version() {
            Some(crate::document::ResolvedVersion::Revision(revision)) => Some(revision.clone()),
            _ => None,
        },
    )
}

/// Repository-relative paths of the local targets among `assets`.
fn local_asset_targets(
    assets: &[crate::document::AssetReference],
) -> impl Iterator<Item = &std::path::PathBuf> {
    assets.iter().filter_map(|asset| match &asset.location {
        crate::document::AssetLocation::Local(path) => Some(path),
        _ => None,
    })
}

/// Declare the evidence a link check reads: the kind of each reference at the
/// version it names, and the content of a pinned reference. The content of an
/// unpinned reference that resolves at `HEAD`, and the targets any revision's
/// content names, are discovered from the image.
///
/// A reference in the working tree is read from the working tree itself, so
/// its content is never captured.
fn link_check_capture_spec(
    documents: &[(IssueId, &crate::domain::DocumentReference)],
) -> Result<crate::repository_state::CaptureSpec> {
    use crate::document::DocumentReferenceRequests;
    use crate::repository_state::CaptureSpec;
    use std::collections::BTreeSet;

    let mut spec = CaptureSpec::new(Vec::new(), LINK_CHECK_CAPTURE_BUDGET)?;
    let mut worktree = BTreeSet::new();
    for (_, document) in documents {
        let requests = DocumentReferenceRequests::for_reference(document)?;
        worktree.extend(requests.worktree().cloned());
        let (revision, path) = requests.pinned();
        if document.commit.is_some() {
            spec.discover_pinned(revision, path)?;
        } else {
            spec.discover_pinned_kind(revision, path)?;
        }
    }
    spec.discover_kinds(worktree)?;
    Ok(spec)
}

/// Request the pinned kind of a path derived from a document's content.
///
/// A derived path the pinned-request contract rejects — a link target that
/// climbs past the repository root, say — names no repository file, so it is
/// dropped from the request set and read as absent rather than failing the whole
/// check. A budget or layout failure still propagates.
fn discover_derived_pinned(
    spec: &mut crate::repository_state::CaptureSpec,
    revision: &str,
    path: &str,
) -> Result<()> {
    use crate::repository_state::CaptureError;

    match spec.discover_pinned_kind(revision, path) {
        Ok(()) | Err(CaptureError::InvalidPinnedRequest(..)) | Err(CaptureError::Layout(_)) => {
            Ok(())
        }
        Err(error) => Err(error.into()),
    }
}

/// The pinned bytes captured for `(revision, path)`, as text.
fn pinned_text(
    image: &crate::repository_state::RepositoryImage,
    revision: &str,
    path: &str,
) -> std::result::Result<String, String> {
    let bytes = image
        .pinned_evidence()
        .get(&(revision.to_string(), path.to_string()))
        .and_then(crate::repository_state::PinnedDocumentEvidence::bytes)
        .ok_or_else(|| format!("no captured content for '{path}' at '{revision}'"))?;
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|error| error.to_string())
}

/// Captured kind for `(revision, path)`, or missing when it was not requested.
fn pinned_target_kind(
    image: &crate::repository_state::RepositoryImage,
    revision: &str,
    path: &std::path::Path,
) -> crate::document::DocumentTargetKind {
    image
        .pinned_evidence()
        .get(&(revision.to_string(), path.to_string_lossy().into_owned()))
        .map(crate::repository_state::PinnedDocumentEvidence::target_kind)
        .unwrap_or(crate::document::DocumentTargetKind::Missing)
}

/// The link and local asset targets `document`'s content at `revision` names,
/// empty while that content is not captured.
fn revision_content_targets(
    image: &crate::repository_state::RepositoryImage,
    revision: &str,
    document: &crate::domain::DocumentReference,
    link_validator: &crate::document::LinkValidator,
) -> Vec<String> {
    pinned_text(image, revision, &document.path)
        .map(|content| {
            content_targets(
                &document.path,
                &ScannedContent::of(&document.path, &content),
                link_validator,
            )
        })
        .unwrap_or_default()
        .into_iter()
        .map(|target| target.to_string_lossy().into_owned())
        .collect()
}

/// The repository paths `scanned`'s links and local assets name from the
/// document at `path`.
fn content_targets(
    path: &str,
    scanned: &ScannedContent,
    link_validator: &crate::document::LinkValidator,
) -> Vec<std::path::PathBuf> {
    let from = std::path::Path::new(path);
    scanned
        .links
        .iter()
        .filter_map(|link| link_validator.resolve_target(from, link))
        .chain(local_asset_targets(&scanned.assets).cloned())
        .collect()
}

/// Derive each reference's reading from one closed image.
fn read_documents(
    image: &crate::repository_state::RepositoryImage,
    documents: &[(IssueId, &crate::domain::DocumentReference)],
    link_validator: &crate::document::LinkValidator,
) -> Result<Vec<CheckedDocument>> {
    documents
        .iter()
        .map(|(_, document)| read_document(image, document, link_validator))
        .collect()
}

fn read_document(
    image: &crate::repository_state::RepositoryImage,
    document: &crate::domain::DocumentReference,
    link_validator: &crate::document::LinkValidator,
) -> Result<CheckedDocument> {
    use crate::document::ResolvedVersion;

    let revision = match crate::document::resolve_document_reference(image, document)?.version() {
        None => return Ok(CheckedDocument::Unresolved),
        Some(ResolvedVersion::WorkingTree) => return Ok(CheckedDocument::WorkingTree),
        Some(ResolvedVersion::Revision(revision)) => revision.clone(),
    };
    let scanned = pinned_text(image, &revision, &document.path)
        .map(|content| ScannedContent::of(&document.path, &content));
    let target_kinds = scanned
        .as_ref()
        .map(|scanned| content_targets(&document.path, scanned, link_validator))
        .unwrap_or_default()
        .into_iter()
        .map(|path| {
            let kind = pinned_target_kind(image, &revision, &path);
            (path, kind)
        })
        .collect();
    Ok(CheckedDocument::AtRevision(RevisionDocumentReading {
        scanned,
        target_kinds,
    }))
}

fn document_capture_spec(
    paths: std::collections::BTreeSet<crate::repository_state::VirtualPath>,
) -> Result<crate::repository_state::CaptureSpec> {
    use crate::repository_state::{CaptureSpec, VirtualPath};

    let mut spec = CaptureSpec::new(paths, document_capture_budget())?;
    spec.discover_tail(VirtualPath::EVENTS)?;
    Ok(spec)
}

/// The capture of `data_paths` and the scan's source document.
fn document_scan_capture_spec(
    data_paths: std::collections::BTreeSet<crate::repository_state::VirtualPath>,
    source: &DocumentScanSource,
) -> Result<crate::repository_state::CaptureSpec> {
    let mut spec = document_capture_spec(data_paths)?;
    match source {
        DocumentScanSource::Worktree(document_path) => {
            spec.discover_paths([document_path.clone()])?
        }
        DocumentScanSource::Pinned { revision, path } => spec.discover_pinned(revision, path)?,
    }
    Ok(spec)
}

fn captured_issue(
    image: &crate::repository_state::RepositoryImage,
    issue_path: &crate::repository_state::VirtualPath,
    expected_id: &IssueId,
) -> Result<Issue> {
    use crate::repository_state::RepositoryEntry;

    let issue = match image.entry(issue_path)? {
        RepositoryEntry::File { content, .. } => {
            crate::repository_state::decode_issue_record(issue_path, content.bytes())?
        }
        RepositoryEntry::Absent => {
            return Err(crate::storage::IssueNotFoundError::new(expected_id.clone()).into())
        }
        _ => return Err(anyhow!("captured issue path is not an ordinary file")),
    };
    if &issue.id != expected_id {
        return Err(anyhow!(
            "captured issue identity mismatch: requested {expected_id}, found {}",
            issue.id
        ));
    }
    Ok(issue)
}

/// The format of the document `source` names in `image`, `None` when it is
/// not an ordinary file or no adapter recognises it. Content detection reads the bytes
/// lossily, so a binary document is still referenced.
fn detect_document_format(
    image: &crate::repository_state::RepositoryImage,
    path: &str,
    source: &DocumentScanSource,
) -> Result<Option<String>> {
    let bytes = match source {
        DocumentScanSource::Worktree(document_path) => match image.entry(document_path)? {
            crate::repository_state::RepositoryEntry::File { content, .. } => Some(content.bytes()),
            _ => None,
        },
        DocumentScanSource::Pinned { revision, path } => image
            .pinned_evidence()
            .get(&(revision.clone(), path.clone()))
            .ok_or_else(|| anyhow!("pinned evidence for '{path}' at '{revision}' is absent"))?
            .bytes(),
    };
    Ok(bytes.and_then(|bytes| {
        crate::document::AdapterRegistry::with_builtins()
            .resolve(path, &String::from_utf8_lossy(bytes))
            .map(|adapter| adapter.id().to_string())
    }))
}

fn derive_document_add(
    mut issue: Issue,
    path: &str,
    commit: Option<&str>,
    label: Option<&str>,
    doc_type: Option<&str>,
    format: Option<String>,
) -> DerivedDocumentMutation<DocumentAddResult> {
    use crate::domain::DocumentReference;
    use crate::repository_state::MutationIntent;

    let existing_index = issue
        .documents
        .iter()
        .position(|document| document.path == path);
    let updated = existing_index.is_some();
    let document = match existing_index {
        Some(index) => {
            let existing = &issue.documents[index];
            DocumentReference {
                path: path.to_string(),
                commit: commit.map(String::from),
                label: label.map(String::from).or_else(|| existing.label.clone()),
                doc_type: doc_type
                    .map(String::from)
                    .or_else(|| existing.doc_type.clone()),
                format,
            }
        }
        None => DocumentReference {
            path: path.to_string(),
            commit: commit.map(String::from),
            label: label.map(String::from),
            doc_type: doc_type.map(String::from),
            format,
        },
    };
    let outcome = DocumentAddResult {
        issue_id: issue.id.clone(),
        document: document.clone(),
        updated,
    };
    if existing_index.is_some_and(|index| issue.documents[index] == document) {
        return DerivedDocumentMutation {
            outcome,
            intents: Vec::new(),
        };
    }
    match existing_index {
        Some(index) => issue.documents[index] = document,
        None => issue.documents.push(document),
    }
    let event = crate::domain::EventBody::draft_issue_updated(
        issue.id.clone(),
        if updated { "doc-update" } else { "doc-add" }.to_string(),
        vec!["documents".to_string()],
    );
    DerivedDocumentMutation {
        outcome,
        intents: vec![
            MutationIntent::UpdateIssue {
                issue: Box::new(issue),
            },
            MutationIntent::RecordEvent {
                phase: 1,
                event: Box::new(event),
            },
        ],
    }
}

fn derive_document_remove(
    mut issue: Issue,
    path: &str,
) -> Result<DerivedDocumentMutation<DocumentRemoveResult>> {
    use crate::repository_state::MutationIntent;

    if !issue.documents.iter().any(|document| document.path == path) {
        return Err(crate::errors::NotFoundError::new(format!(
            "Document reference {path} not found in issue {}",
            issue.id
        ))
        .into());
    }
    issue.documents.retain(|document| document.path != path);
    let outcome = DocumentRemoveResult {
        issue_id: issue.id.clone(),
        path: path.to_string(),
    };
    let event = crate::domain::EventBody::draft_issue_updated(
        issue.id.clone(),
        "doc-remove".to_string(),
        vec!["documents".to_string()],
    );
    Ok(DerivedDocumentMutation {
        outcome,
        intents: vec![
            MutationIntent::UpdateIssue {
                issue: Box::new(issue),
            },
            MutationIntent::RecordEvent {
                phase: 1,
                event: Box::new(event),
            },
        ],
    })
}

fn commit_info_from_git(commit: crate::storage::git::FileHistoryCommit) -> CommitInfo {
    let datetime = chrono::DateTime::from_timestamp(commit.commit_time(), 0).unwrap_or_default();
    CommitInfo {
        sha: commit.commit().as_str()[..7].to_string(),
        author: commit.author().to_string(),
        date: datetime.format("%Y-%m-%d %H:%M:%S").to_string(),
        message: commit.message().trim().to_string(),
    }
}

/// Reads a project kind's item addresses from its declared source.
type ProjectAddresses<'a> = Box<dyn Fn(&str) -> Vec<String> + 'a>;

/// The indexes over a capture that link resolution reads, built once per
/// capture so a caller that keeps them resolves a link without a scan: issue
/// prefixes, the directory each issue owns, the issues referencing each
/// document, the issues carrying each label, and the labels naming each item.
#[derive(Debug, Clone)]
pub struct LinkFacts {
    index: crate::domain::queries::IdIndex,
    directories: std::collections::HashMap<String, IssueId>,
    referenced: std::collections::HashMap<String, Vec<IssueId>>,
    /// Positions of the issues carrying each label.
    labelled: std::collections::HashMap<String, Vec<usize>>,
    /// The link labels naming each existing item, by its canonical address,
    /// each label resolved once per capture.
    backlinks: std::collections::HashMap<String, Vec<String>>,
    /// The project items the backlinks were resolved against, from
    /// [`ItemOps::project_addresses`](crate::commands::ItemOps::project_addresses):
    /// a project source lives outside the tracker, so a cache compares this
    /// to see whether the facts still hold.
    projects: std::collections::BTreeMap<String, Vec<String>>,
}

impl LinkFacts {
    /// Whether these facts were resolved against `projects`, the project
    /// items as they stand now.
    pub fn resolved_against(
        &self,
        projects: &std::collections::BTreeMap<String, Vec<String>>,
    ) -> bool {
        &self.projects == projects
    }
}

/// The repository facts [`crate::document::LinkContext`] reads, over issues a
/// caller already captured: the declared kinds, the [`LinkFacts`] of the
/// capture, and the items under each scope an address names, indexed on first
/// use.
pub struct RepositoryLinks<'a> {
    kinds: Vec<crate::domain::item::ItemKind>,
    issues: &'a [crate::domain::Issue],
    facts: std::borrow::Cow<'a, LinkFacts>,
    local_project: Option<String>,
    content_format: crate::domain::ContentFormat,
    project_addresses: ProjectAddresses<'a>,
    /// Item addresses per scope key (an issue id or a project kind), read once.
    items: std::cell::RefCell<std::collections::HashMap<String, std::collections::HashSet<String>>>,
}

impl RepositoryLinks<'_> {
    /// The canonical item addresses under `key`, from `read` on first use.
    fn items_under(
        &self,
        key: String,
        read: impl FnOnce() -> Vec<String>,
    ) -> std::cell::Ref<'_, std::collections::HashSet<String>> {
        if !self.items.borrow().contains_key(&key) {
            let addresses = read().into_iter().collect();
            self.items.borrow_mut().insert(key.clone(), addresses);
        }
        std::cell::Ref::map(self.items.borrow(), |items| &items[&key])
    }
}

impl crate::domain::item::ItemLookup for RepositoryLinks<'_> {
    fn issue_scope(
        &self,
        prefix: &crate::domain::identity::IssueIdPrefix,
    ) -> std::result::Result<crate::domain::identity::IssueIdPrefix, crate::domain::item::ItemError>
    {
        crate::domain::item::issue_scope_of(prefix, &self.facts.index.named(self.issues, prefix))
    }

    fn names_item(&self, address: &str) -> bool {
        use crate::domain::item::{parse_kind_segmented_address, AddressScope};
        let Ok(parsed) = parse_kind_segmented_address(address) else {
            return false;
        };
        let found = match parsed.scope {
            AddressScope::Issue(prefix) => {
                let [issue] = self.facts.index.named(self.issues, &prefix)[..] else {
                    return false;
                };
                self.items_under(issue.id.to_string(), || {
                    let issue_kinds: Vec<_> = self
                        .kinds
                        .iter()
                        .filter(|kind| !kind.kind_scope().is_project())
                        .cloned()
                        .collect();
                    crate::document::content_parser_for(issue.content_format, self.content_format)
                        .ok()
                        .and_then(|parser| {
                            crate::domain::item::index_items(issue, &issue_kinds, parser.as_ref())
                                .ok()
                        })
                        .unwrap_or_default()
                        .into_iter()
                        .map(|item| item.qualified_id)
                        .collect()
                })
                .contains(address)
            }
            AddressScope::Project | AddressScope::NamedProject(_) => self
                .items_under(format!("@{}", parsed.kind), || {
                    (self.project_addresses)(&parsed.kind)
                })
                .contains(address),
        };
        found
    }
}

impl crate::document::LinkContext for RepositoryLinks<'_> {
    fn kinds(&self) -> &[crate::domain::item::ItemKind] {
        &self.kinds
    }

    fn local_project(&self) -> Option<&str> {
        self.local_project.as_deref()
    }

    fn issue(&self, prefix: &crate::domain::identity::IssueIdPrefix) -> Option<IssueId> {
        match self.facts.index.named(self.issues, prefix).as_slice() {
            [only] => Some(only.id.clone()),
            _ => None,
        }
    }

    fn owners(&self, path: &str) -> Vec<IssueId> {
        let owning = std::iter::successors(Some(path), |current| {
            current.rsplit_once('/').map(|(parent, _)| parent)
        })
        .skip(1)
        .filter_map(|directory| self.facts.directories.get(directory));
        self.facts
            .referenced
            .get(path)
            .into_iter()
            .flatten()
            .chain(owning)
            .cloned()
            .collect()
    }
}

impl<'a> RepositoryLinks<'a> {
    /// The issues whose link labels in one of `kind`'s link namespaces name
    /// `address`, in short-id order, each with the namespaces it links through.
    pub fn linking(
        &self,
        kind: &str,
        address: &str,
    ) -> Vec<(&'a crate::domain::Issue, Vec<String>)> {
        let Some(kind) = self.kinds.iter().find(|declared| declared.name() == kind) else {
            return Vec::new();
        };
        // The labels the capture resolved to the address, in the kind's link namespaces.
        let naming: std::collections::HashSet<&str> = self
            .facts
            .backlinks
            .get(address)
            .into_iter()
            .flatten()
            .filter(|label| {
                label.split_once(':').is_some_and(|(namespace, _)| {
                    kind.link_namespaces().iter().any(|ns| ns == namespace)
                })
            })
            .map(String::as_str)
            .collect();
        let carriers: std::collections::BTreeSet<usize> = naming
            .iter()
            .filter_map(|label| self.facts.labelled.get(*label))
            .flatten()
            .copied()
            .collect();
        let mut linking: Vec<_> = carriers
            .into_iter()
            .map(|position| &self.issues[position])
            .filter_map(|issue| {
                let mut via: Vec<String> = issue
                    .labels
                    .iter()
                    .filter(|label| naming.contains(label.as_str()))
                    .filter_map(|label| label.split_once(':').map(|(ns, _)| ns.to_string()))
                    .collect();
                via.dedup();
                (!via.is_empty()).then_some((issue, via))
            })
            .collect();
        linking.sort_by_key(|(issue, _)| issue.id.short_id());
        linking
    }
}

impl<'e, S: IssueStore> DocumentOps<'e, S> {
    /// The link context over `issues`, a capture the caller holds, with the
    /// repository's current declarations. A project kind's items are read
    /// from its source the first time an address names that kind.
    pub fn link_context<'a>(
        &self,
        issues: &'a [crate::domain::Issue],
    ) -> Result<RepositoryLinks<'a>>
    where
        'e: 'a,
        S: crate::storage::RepositoryStateStore,
    {
        let facts = self.link_facts(issues)?;
        self.link_context_with(issues, std::borrow::Cow::Owned(facts))
    }

    /// The link context over `issues` with `facts` a caller kept from
    /// [`Self::link_facts`] over the same capture.
    pub fn link_context_with<'a>(
        &self,
        issues: &'a [crate::domain::Issue],
        facts: std::borrow::Cow<'a, LinkFacts>,
    ) -> Result<RepositoryLinks<'a>>
    where
        'e: 'a,
        S: crate::storage::RepositoryStateStore,
    {
        let declarations = self.exec.captured_declarations()?;
        let config = declarations.config();
        let exec = self.exec;
        Ok(RepositoryLinks {
            kinds: self.exec.items().kinds()?,
            issues,
            facts,
            local_project: config
                .project
                .as_ref()
                .and_then(|project| project.name.as_ref())
                .map(|name| name.as_str().to_string()),
            content_format: config.content_format(),
            project_addresses: Box::new(move |kind| {
                exec.items()
                    .project_kind_addresses(kind)
                    .unwrap_or_default()
            }),
            items: Default::default(),
        })
    }

    /// The [`LinkFacts`] of `issues`, a capture the caller holds.
    pub fn link_facts(&self, issues: &[crate::domain::Issue]) -> Result<LinkFacts>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let declarations = self.exec.captured_declarations()?;
        let config = declarations.config();
        let directories = issues
            .iter()
            .map(|issue| {
                issue_document_directory(issue, config)
                    .map(|directory| (directory.repository_relative(), issue.id.clone()))
            })
            .collect::<Result<_>>()?;
        let referenced = issues.iter().fold(
            std::collections::HashMap::<String, Vec<IssueId>>::new(),
            |mut referenced, issue| {
                for document in &issue.documents {
                    referenced
                        .entry(document.path.clone())
                        .or_default()
                        .push(issue.id.clone());
                }
                referenced
            },
        );
        let labelled = issues.iter().enumerate().fold(
            std::collections::HashMap::<String, Vec<usize>>::new(),
            |mut labelled, (position, issue)| {
                for label in &issue.labels {
                    labelled.entry(label.clone()).or_default().push(position);
                }
                labelled
            },
        );
        let mut facts = LinkFacts {
            index: crate::domain::queries::IdIndex::new(issues),
            directories,
            referenced,
            labelled,
            backlinks: Default::default(),
            projects: self.exec.items().project_addresses()?,
        };
        let backlinks = {
            use crate::document::{resolve_label, LinkDestination};
            let links = self.link_context_with(issues, std::borrow::Cow::Borrowed(&facts))?;
            facts.labelled.keys().fold(
                std::collections::HashMap::<String, Vec<String>>::new(),
                |mut backlinks, label| {
                    if let Some(LinkDestination::Item { address }) = resolve_label(label, &links) {
                        backlinks.entry(address).or_default().push(label.clone());
                    }
                    backlinks
                },
            )
        };
        facts.backlinks = backlinks;
        Ok(facts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{InMemoryStorage, IssueStore, RepositoryStateStore};
    use crate::test_utils::document_reference;

    /// An issue owns the files below its directory and every path it
    /// references; a repository file outside both has no owner.
    #[test]
    fn test_link_context_names_the_issues_owning_or_referencing_a_path() {
        use crate::document::LinkContext;
        use crate::domain::Priority;

        let (repo, executor) = crate::test_utils::setup_test_repo_with_config(
            "[worktree]\nenforce_leases = \"off\"\n",
        )
        .unwrap();
        let create = |title: &str| {
            executor
                .issues()
                .create_issue(
                    title.into(),
                    String::new(),
                    Priority::Normal,
                    vec![],
                    vec![],
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id
        };
        let (owner, referrer) = (create("Owner"), create("Referrer"));
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&owner)
            .unwrap()
            .directory;
        let owned = format!("{directory}/deck/index.html");
        std::fs::create_dir_all(repo.path().join(&directory).join("deck")).unwrap();
        std::fs::write(repo.path().join(&owned), "<html></html>").unwrap();
        executor
            .documents()
            .add_document_reference(&referrer, &owned, None, None, None)
            .unwrap();
        let issues = executor.queries().capture_issues().unwrap();

        let links = executor.documents().link_context(&issues).unwrap();

        let mut owners = links.owners(&owned);
        owners.sort();
        let mut expected = vec![owner.clone(), referrer];
        expected.sort();
        assert_eq!(owners, expected);
        assert!(links.owners(&directory).is_empty());
        assert!(links.owners("README.md").is_empty());
        assert_eq!(links.issue(&owner.short_id().parse().unwrap()), Some(owner));
    }

    /// Linking an item reads no issue's items: every link label was resolved
    /// once, with the capture's facts.
    #[test]
    fn test_linking_reads_no_item_scope_once_the_facts_resolved_the_labels() {
        let harness = crate::test_harness::TestHarness::new().with_item_kinds();
        let host =
            harness.create_issue_with_desc("Host", "## Success Criteria\n\n- [hard] REQ-01: one\n");
        let other = harness
            .create_issue_with_desc("Other", "## Success Criteria\n\n- [hard] REQ-02: two\n");
        let items = harness.executor.items().list_items(None).unwrap().items;
        let address_of = |scope: &IssueId| {
            items
                .iter()
                .find(|item| item.scope == scope.short_id())
                .unwrap()
                .clone()
        };
        let (target, elsewhere) = (address_of(&host), address_of(&other));
        let namespace = harness
            .executor
            .items()
            .kinds()
            .unwrap()
            .into_iter()
            .find(|kind| kind.name() == target.kind)
            .and_then(|kind| kind.link_namespaces().first().cloned())
            .unwrap();
        let seed = |n: u128, label: String| {
            let mut issue = crate::domain::Issue::draft(
                crate::test_utils::issue_id(n),
                format!("Linker {n}"),
                String::new(),
            );
            issue.labels = vec![label];
            crate::test_harness::seed_memory_issue(harness.executor.storage(), &issue);
            issue.id
        };
        let linker = seed(91, format!("{namespace}:{}", target.qualified_id));
        seed(92, format!("{namespace}:{}", elsewhere.qualified_id));
        let issues = harness.executor.queries().capture_issues().unwrap();
        let links = harness.executor.documents().link_context(&issues).unwrap();

        let linking = links.linking(&target.kind, &target.qualified_id);

        assert_eq!(
            linking
                .iter()
                .map(|(issue, _)| issue.id.clone())
                .collect::<Vec<_>>(),
            vec![linker]
        );
        assert!(links.items.borrow().is_empty());
    }

    #[test]
    fn test_state_transitions_preserve_repository_files_and_document_references() {
        use crate::domain::{Priority, State};
        use crate::storage::IssueStore;
        use std::collections::BTreeMap;

        fn files(
            root: &std::path::Path,
            directory: &std::path::Path,
        ) -> BTreeMap<std::path::PathBuf, Vec<u8>> {
            std::fs::read_dir(directory)
                .unwrap()
                .flat_map(|entry| {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        files(root, &path)
                    } else {
                        let relative = path.strip_prefix(root).unwrap();
                        if relative.starts_with(".jit") && !relative.starts_with(".jit/docs") {
                            BTreeMap::new()
                        } else {
                            BTreeMap::from([(
                                relative.to_path_buf(),
                                std::fs::read(&path).unwrap(),
                            )])
                        }
                    }
                })
                .collect()
        }

        let (repo, executor) = crate::test_utils::setup_test_repo_with_config(
            "[worktree]\nenforce_leases = \"off\"\n",
        )
        .unwrap();
        let id = executor
            .issues()
            .create_issue(
                "Stable files".into(),
                String::new(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&id)
            .unwrap();
        let owned = directory.path;
        std::fs::create_dir_all(owned.join("assets")).unwrap();
        std::fs::write(
            owned.join("plan.md"),
            "[asset](assets/image.bin)\n[external](../../../reference.md)",
        )
        .unwrap();
        std::fs::write(owned.join("assets/image.bin"), [0, 255, 42]).unwrap();
        std::fs::write(repo.path().join("reference.md"), "External reference").unwrap();
        executor
            .documents()
            .add_document_reference(&id, "reference.md", None, None, None)
            .unwrap();
        let original = executor.storage.load_issue(&id).unwrap();
        let before = files(repo.path(), repo.path());
        let states = State::ALL;
        let mut reached = std::collections::HashSet::new();
        for source in states {
            for target in states {
                let mut issue = original.clone();
                issue.state = source;
                issue.archived_from = (source == State::Archived).then_some(State::Done);
                std::fs::write(
                    repo.path().join(format!(".jit/issues/{id}.json")),
                    serde_json::to_vec(&issue).unwrap(),
                )
                .unwrap();
                if crate::test_utils::transition_issue(&executor, &id, target).is_ok() {
                    reached.insert(target);
                }
                assert_eq!(
                    files(repo.path(), repo.path()),
                    before,
                    "{source:?} -> {target:?}"
                );
                assert_eq!(
                    executor.storage.load_issue(&id).unwrap().documents,
                    original.documents
                );
            }
        }
        assert!(states.iter().all(|state| reached.contains(state)));
    }

    /// Explicit commit, then pinned commit, then working tree select the
    /// bytes read, byte for byte.
    #[test]
    fn test_document_content_reads_the_selected_version_bytes() {
        let (repo, executor) = crate::test_utils::setup_test_repo_with_config(
            "[worktree]\nenforce_leases = \"off\"\n",
        )
        .unwrap();
        let git = crate::test_harness::git::GitRepository::init(repo.path());
        let path = "artifact.bin";
        let [pinned, explicit, working]: [&[u8]; 3] = [
            b"pinned\0\xff\r\n",
            b"explicit\0\xfe\r\n",
            b"working\0\xfd\r\n",
        ];
        let pin = git.write(path, pinned).commit("Pinned version");
        let at = git.write(path, explicit).commit("Explicit version");
        git.write(path, working);
        let [pinned_issue, unpinned_issue] = [Some(pin.as_str()), None].map(|commit| {
            let id = executor
                .issues()
                .create_issue(
                    "Bytes".into(),
                    String::new(),
                    crate::domain::Priority::Normal,
                    vec![],
                    vec![],
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id;
            executor
                .documents()
                .add_document_reference(&id, path, commit, None, None)
                .unwrap();
            id
        });
        let read = |id: &IssueId, at_commit: Option<&str>| {
            executor
                .documents()
                .document_content(id, path, at_commit)
                .unwrap()
        };

        for (reading, bytes, commit) in [
            (read(&pinned_issue, Some(&at)), explicit, &at[..7]),
            (read(&pinned_issue, None), pinned, &pin[..7]),
            (read(&unpinned_issue, None), working, "working-tree"),
        ] {
            assert_eq!(reading.bytes, bytes);
            assert_eq!(reading.commit, commit);
        }
    }

    /// History is an empty list, not an error, without a Git checkout and
    /// before the checkout's first commit.
    #[test]
    fn test_document_history_is_empty_without_git_or_commits() {
        let (repo, executor) = crate::test_utils::setup_test_repo_with_config(
            "[worktree]\nenforce_leases = \"off\"\n",
        )
        .unwrap();
        std::fs::write(repo.path().join("notes.md"), "notes").unwrap();
        let id = executor
            .issues()
            .create_issue(
                "History".into(),
                String::new(),
                crate::domain::Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        executor
            .documents()
            .add_document_reference(&id, "notes.md", None, None, None)
            .unwrap();
        let history = |executor: &CommandExecutor<crate::storage::JsonFileStorage>| {
            executor
                .documents()
                .document_history(&id, "notes.md")
                .unwrap()
                .commits
        };

        assert!(history(&executor).is_empty());
        crate::test_harness::git::GitRepository::init(repo.path());
        let paths = crate::storage::WorktreePaths::detect_for_data_root(
            &repo.path().join(".jit"),
            repo.path(),
        )
        .unwrap();
        assert!(history(&executor.with_worktree_paths(paths)).is_empty());
    }

    #[test]
    fn test_document_reading_text_replaces_invalid_utf8() {
        let reading = DocumentReading {
            document: document_reference("latin1.txt"),
            bytes: b"caf\xE9".to_vec(),
            commit: "working-tree".to_string(),
        };

        assert_eq!(reading.text(), "caf\u{FFFD}");
    }

    #[test]
    fn test_capture_link_check_readings_resolves_unscanned_document_larger_than_capture_budget() {
        let storage = InMemoryStorage::new();
        let max_bytes = 64 * 1024;
        storage.add_worktree_file("receipts/large.log", &"x".repeat(max_bytes * 2));
        let mut issue = crate::test_utils::fixture_issue("Receipts".into(), String::new());
        issue
            .documents
            .push(document_reference("receipts/large.log"));
        crate::commands::test_helpers::seed_issue(&storage, issue.clone());
        let layout = storage.repository_layout();
        let documents = issue
            .documents
            .iter()
            .map(|document| (issue.id.clone(), document))
            .collect::<Vec<_>>();
        let root = layout.worktree_root().to_path_buf();
        let link_validator =
            crate::document::LinkValidator::new(Box::new(move |path| Some(root.join(path))));
        let mut session = crate::commands::test_helpers::LimitedCaptureSession {
            inner: storage.open_mutation_session(layout).unwrap(),
            max_bytes: max_bytes as u64,
        };

        let readings = capture_link_check_readings(&mut session, &documents, &link_validator)
            .unwrap()
            .expect("a settled capture");

        assert!(matches!(
            readings.as_slice(),
            [CheckedDocument::WorkingTree]
        ));
    }

    #[test]
    fn test_document_link_findings_scan_only_paths_supported_by_a_document_format() {
        use crate::repository_state::VirtualPath;

        let files: [(&str, &[u8]); 5] = [
            ("plan.md", b"[missing](missing.md)\n"),
            ("page.html", b"<img src=\"missing.png\">\n"),
            ("vendor.js", b"[spurious](absent.md)\n"),
            ("script.sh", b"<!doctype html><img src=\"absent.png\">\n"),
            ("font.woff2", b"\xFF\xFE\x00"),
        ];
        let executor = crate::commands::test_helpers::setup();
        let issue = crate::test_utils::fixture_issue("Docs".into(), String::new());
        crate::commands::test_helpers::seed_issue(executor.storage(), issue.clone());
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&issue.id)
            .unwrap();
        std::fs::create_dir_all(&directory.path).unwrap();
        for (name, bytes) in files {
            let path = format!("{}/{name}", directory.directory);
            executor
                .storage()
                .add_repository_bytes(VirtualPath::from_repository_relative(&path).unwrap(), bytes);
            std::fs::write(directory.path.join(name), bytes).unwrap();
        }

        let findings = executor
            .documents()
            .document_link_findings(vec![issue])
            .unwrap();

        assert_eq!(findings.len(), 2, "{findings:?}");
        for (document, target) in [("plan.md", "missing.md"), ("page.html", "missing.png")] {
            assert!(
                findings.iter().any(|finding| {
                    finding.reported.message.contains(document)
                        && finding.reported.message.contains(target)
                }),
                "{findings:?}"
            );
        }
    }

    #[test]
    fn test_document_link_findings_for_one_issue_complete_beside_a_held_mutation_session() {
        let executor = crate::commands::test_helpers::setup();
        executor
            .storage()
            .add_worktree_file("docs/guide.md", "# Guide\n");
        let mut issue = crate::test_utils::fixture_issue("Docs".into(), String::new());
        issue.documents.push(document_reference("docs/guide.md"));
        crate::commands::test_helpers::seed_issue(executor.storage(), issue.clone());

        let checked = crate::commands::test_helpers::read_beside_held_mutation_session(
            executor.storage(),
            &executor.require_layout().unwrap(),
            || {
                executor
                    .documents()
                    .document_link_findings(vec![issue])
                    .unwrap()
            },
        );

        assert!(
            checked
                .iter()
                .all(|finding| finding.reported.severity
                    != crate::declarations::rules::Severity::Error),
            "{checked:?}"
        );
    }

    #[test]
    fn test_list_document_references_serializes_the_issue_beside_its_documents() {
        let storage = InMemoryStorage::new();
        let mut issue = crate::test_utils::fixture_issue("Docs".into(), String::new());
        issue.documents.push(document_reference("docs/guide.md"));
        let id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, issue);
        let layout = storage.repository_layout();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

        let listed = executor.documents().list_document_references(&id).unwrap();
        let value = serde_json::to_value(&listed).unwrap();

        assert_eq!(value["issue_id"], id.as_str());
        assert_eq!(value["documents"][0]["path"], "docs/guide.md");
    }

    #[test]
    fn test_document_remove_from_concurrent_image_preserves_other_fields() {
        let mut issue = crate::test_utils::fixture_issue("Docs".into(), String::new());
        issue.labels.push("owner:concurrent".into());
        issue
            .documents
            .extend(["docs/remove.md", "docs/keep.md"].map(document_reference));

        let derived = derive_document_remove(issue, "docs/remove.md").unwrap();
        let updated = derived
            .intents
            .iter()
            .find_map(|intent| match intent {
                crate::repository_state::MutationIntent::UpdateIssue { issue } => Some(issue),
                _ => None,
            })
            .unwrap();
        assert!(updated
            .labels
            .iter()
            .any(|label| label == "owner:concurrent"));
        assert_eq!(updated.documents.len(), 1);
        assert_eq!(updated.documents[0].path, "docs/keep.md");
    }

    #[test]
    fn test_document_add_preserves_typed_invalid_path_error() {
        let storage = InMemoryStorage::new();
        let issue = crate::test_utils::fixture_issue("Docs".into(), String::new());
        let id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, issue);
        let executor = CommandExecutor::new(storage.clone())
            .with_layout(storage.repository_layout())
            .unwrap();

        let error = executor
            .documents()
            .add_document_reference(&id, "../outside.md", None, None, None)
            .unwrap_err();
        assert!(matches!(
            error.downcast_ref::<crate::storage::PathReadError>(),
            Some(crate::storage::PathReadError::InvalidPath(_))
        ));
        assert!(storage.load_issue(&id).unwrap().documents.is_empty());
        assert!(storage.read_events().unwrap().is_empty());
    }

    /// A repository's accumulated history does not decide whether a document can
    /// be linked: the document capture charges no ceiling the log can outgrow,
    /// so a document links over a log past 64 MiB (jit:48e4f65c).
    #[test]
    fn test_add_document_reference_succeeds_over_an_event_log_past_the_former_ceiling() -> Result<()>
    {
        let (temp, storage) = crate::test_utils::setup_test_repo()?;
        let executor = CommandExecutor::new(storage.clone())
            .with_layout(storage.configured_layout()?)
            .unwrap();
        let issue_id = executor
            .issues()
            .create_issue(
                "Long History Issue".to_string(),
                String::new(),
                crate::domain::Priority::Normal,
                Vec::new(),
                Vec::new(),
                None,
                None,
                None,
                false,
            )?
            .issue
            .id;
        std::fs::create_dir_all(temp.path().join("docs"))?;
        std::fs::write(temp.path().join("docs/plan.md"), "# Plan\n")?;
        crate::test_utils::grow_event_log_beyond(&storage, 64 * 1024 * 1024)?;

        executor
            .documents()
            .add_document_reference(&issue_id, "docs/plan.md", None, None, None)?;

        assert_eq!(
            storage
                .load_issue(&issue_id)?
                .documents
                .iter()
                .map(|document| document.path.as_str())
                .collect::<Vec<_>>(),
            vec!["docs/plan.md"]
        );
        Ok(())
    }

    fn document_lease_fixture(
        mode: &str,
        leased: bool,
        with_reference: bool,
    ) -> (
        CommandExecutor<InMemoryStorage>,
        crate::domain::identity::IssueId,
        Option<crate::domain::Assignee>,
    ) {
        let executor = crate::commands::test_helpers::setup_coordinated_with_enforcement(mode);
        let mut issue =
            crate::test_utils::fixture_issue("Leased document".to_string(), String::new());
        if with_reference {
            issue.documents.push(document_reference("docs/guide.md"));
        }
        let issue_id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(executor.storage(), issue);
        let holder = leased
            .then(|| crate::commands::test_helpers::plant_foreign_lease(&executor, &issue_id));
        (executor, issue_id, holder)
    }

    #[test]
    fn test_document_add_obeys_lease_mode_for_referencing_issue() {
        for (mode, leased) in [("strict", true), ("warn", true), ("strict", false)] {
            let (executor, issue_id, holder) = document_lease_fixture(mode, leased, false);
            let before = executor.storage().load_issue(&issue_id).unwrap();

            let result = executor.documents().add_document_reference(
                &issue_id,
                "docs/guide.md",
                None,
                None,
                None,
            );

            if mode == "strict" && leased {
                let error = result.unwrap_err();
                assert!(
                    error
                        .downcast_ref::<crate::errors::ForeignLeaseError>()
                        .is_some(),
                    "{error:#}"
                );
                assert_eq!(executor.storage().load_issue(&issue_id).unwrap(), before);
                assert!(executor.storage().read_events().unwrap().is_empty());
            } else {
                let (_, warnings) = result.unwrap();
                if let Some(holder) = holder {
                    assert!(warnings
                        .iter()
                        .any(|warning| warning.contains(&holder.to_string())));
                } else {
                    assert!(warnings.is_empty());
                }
                assert!(executor
                    .storage()
                    .load_issue(&issue_id)
                    .unwrap()
                    .documents
                    .iter()
                    .any(|document| document.path == "docs/guide.md"));
            }
        }
    }

    #[test]
    fn test_document_remove_strict_refuses_another_agents_lease_without_writing() {
        let (executor, issue_id, _) = document_lease_fixture("strict", true, true);
        let before = executor.storage().load_issue(&issue_id).unwrap();

        let error = executor
            .documents()
            .remove_document_reference(&issue_id, "docs/guide.md")
            .unwrap_err();

        assert!(
            error
                .downcast_ref::<crate::errors::ForeignLeaseError>()
                .is_some(),
            "{error:#}"
        );
        assert_eq!(executor.storage().load_issue(&issue_id).unwrap(), before);
        assert!(executor.storage().read_events().unwrap().is_empty());
    }
}
