//! The document directory each issue owns and the listing of its documents.
//!
//! An issue owns one directory, named [`DocumentDirectoryName::of`] the issue,
//! under the repository's documents root: the data root's `docs` directory, or
//! the [`DocumentsRoot`] configured in its place. The name reads only the short
//! id and the slug stored at creation, so no later edit to the issue moves it.

use crate::domain::relative_path::{enters, RootRelativePath, DATA_ROOT_PREFIX};
use crate::domain::{DocumentReference, Issue};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A newly created or retyped container has no document-directory slug.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("issue of breakable type '{issue_type}' has no slug")]
pub struct MissingContainerSlugError {
    pub issue_type: String,
}

/// Require a slug when a declared template can bracket any of the issue's types.
pub fn validate_container_slug(
    issue: &Issue,
    templates: &crate::templates::TemplateRegistry,
) -> Result<(), MissingContainerSlugError> {
    if issue.slug.is_none() {
        if let Some(issue_type) = crate::labels::type_label_values(&issue.labels)
            .find(|kind| templates.template_for_container(kind).is_some())
        {
            return Err(MissingContainerSlugError {
                issue_type: issue_type.to_string(),
            });
        }
    }
    Ok(())
}

/// A configured documents root: a normalized path below the code checkout
/// root outside the logical data-root prefix, so an absolute path, one
/// escaping the repository, or one spelled under `.jit` is rejected at
/// configuration load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct DocumentsRoot(String);

/// A documents root that is not a path below the repository root.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("documents root '{0}' must be a relative path inside the code checkout, outside '.jit'")]
pub struct InvalidDocumentsRootError(String);

impl DocumentsRoot {
    /// The repository-relative spelling of the root.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for DocumentsRoot {
    type Error = InvalidDocumentsRootError;

    fn try_from(input: String) -> Result<Self, Self::Error> {
        match RootRelativePath::parse(&input) {
            Ok(path @ RootRelativePath::Descendant(_))
                if path.segments().next() != Some(DATA_ROOT_PREFIX) =>
            {
                Ok(Self(input))
            }
            _ => Err(InvalidDocumentsRootError(input)),
        }
    }
}

impl From<DocumentsRoot> for String {
    fn from(root: DocumentsRoot) -> Self {
        root.0
    }
}

/// The name of the directory an issue owns: `<short_id>-<slug>`, or the bare
/// short id for an issue created without a slug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct DocumentDirectoryName(String);

impl DocumentDirectoryName {
    /// The directory name `issue` owns.
    pub fn of(issue: &Issue) -> Self {
        let short_id = issue.id.short_id();
        Self(match &issue.slug {
            Some(slug) => format!("{short_id}-{slug}"),
            None => short_id.to_string(),
        })
    }

    /// The name as one path component.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where a listed document sits relative to the issue's own directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DocumentOrigin {
    /// Inside the directory the issue owns.
    Owned,
    /// Outside it, named by an explicit reference.
    External,
}

/// One entry of an issue's document listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListedDocument {
    /// Whether the document lies inside the issue's own directory.
    pub origin: DocumentOrigin,
    /// The document's path in its `<short-id>/doc/<path>` address: below the
    /// issue's directory for an owned file, its repository path otherwise.
    pub address_path: String,
    /// The document; an owned file no reference names carries its path alone.
    #[serde(flatten)]
    pub document: DocumentReference,
}

impl ListedDocument {
    /// `document` as an external reference, the label a stored reference
    /// carries before its issue's directory is listed.
    pub fn external(document: DocumentReference) -> Self {
        Self {
            origin: DocumentOrigin::External,
            address_path: document.path.clone(),
            document,
        }
    }
}

/// The documents of `issue` whose own directory is spelled `directory`: each
/// file of `owned_files` no reference names, then each explicit reference.
///
/// Paths share one repository-relative spelling. An entry is owned when its
/// path lies beneath `directory`, external otherwise.
pub fn list_issue_documents(
    issue: &Issue,
    directory: &str,
    owned_files: impl IntoIterator<Item = String>,
) -> Vec<ListedDocument> {
    let origin = |path: &str| {
        if path != directory && enters(path, directory) {
            DocumentOrigin::Owned
        } else {
            DocumentOrigin::External
        }
    };
    let mut files = owned_files
        .into_iter()
        .filter(|file| {
            !issue
                .documents
                .iter()
                .any(|document| &document.path == file)
        })
        .collect::<Vec<_>>();
    files.sort();
    files.dedup();
    files
        .into_iter()
        .map(|path| DocumentReference {
            path,
            commit: None,
            label: None,
            doc_type: None,
            format: None,
        })
        .chain(issue.documents.iter().cloned())
        .map(|document| {
            let origin = origin(&document.path);
            let address_path = match origin {
                DocumentOrigin::Owned => document.path[directory.len()..]
                    .trim_start_matches('/')
                    .to_string(),
                DocumentOrigin::External => document.path.clone(),
            };
            ListedDocument {
                origin,
                address_path,
                document,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::identity::IssueSlug;
    use crate::test_utils::{document_reference, fixture_issue};
    use proptest::prelude::*;

    const DIRECTORY: &str = ".jit/docs/abc";

    #[test]
    fn test_document_directory_name_is_the_short_id_with_the_stored_slug_when_present() {
        let mut issue = fixture_issue("Title".into(), String::new());
        let short_id = issue.short_id();
        assert_eq!(DocumentDirectoryName::of(&issue).as_str(), short_id);

        issue.slug = Some(IssueSlug::try_from("stable-docs").unwrap());
        assert_eq!(
            DocumentDirectoryName::of(&issue).as_str(),
            format!("{short_id}-stable-docs")
        );
    }

    proptest! {
        /// REQ-05: the name reads the short id and slug alone.
        #[test]
        fn test_document_directory_name_ignores_title_labels_dependencies_and_state(
            title in ".{0,24}",
            label in "[a-z]{1,8}:[a-z]{1,8}",
            state_index in 0usize..crate::domain::State::ALL.len(),
        ) {
            let mut issue = fixture_issue("Original".into(), String::new());
            issue.slug = Some(IssueSlug::try_from("kept").unwrap());
            let before = DocumentDirectoryName::of(&issue);

            issue.title = title;
            issue.labels.push(label);
            issue.dependencies.push(fixture_issue("Dep".into(), String::new()).id);
            issue.state = crate::domain::State::ALL[state_index];
            prop_assert_eq!(DocumentDirectoryName::of(&issue), before);
        }
    }

    #[test]
    fn test_documents_root_rejects_absolute_escaping_and_data_root_paths() {
        assert!(DocumentsRoot::try_from("notes/issues".to_string()).is_ok());
        for rejected in [
            "",
            "/abs/docs",
            "../outside",
            "notes/../../outside",
            "./",
            ".jit/docs",
        ] {
            assert!(
                DocumentsRoot::try_from(rejected.to_string()).is_err(),
                "{rejected}"
            );
        }
    }

    #[test]
    fn test_list_issue_documents_labels_owned_files_and_external_references() {
        let mut issue = fixture_issue("Title".into(), String::new());
        let linked_inside = format!("{DIRECTORY}/linked.md");
        issue.documents = vec![
            document_reference("docs/design.md"),
            document_reference(linked_inside.clone()),
        ];
        let owned = vec![
            format!("{DIRECTORY}/b.md"),
            format!("{DIRECTORY}/a/plan.md"),
            linked_inside.clone(),
        ];

        let listed = list_issue_documents(&issue, DIRECTORY, owned)
            .into_iter()
            .map(|entry| (entry.document.path, entry.origin))
            .collect::<Vec<_>>();

        assert_eq!(
            listed,
            vec![
                (format!("{DIRECTORY}/a/plan.md"), DocumentOrigin::Owned),
                (format!("{DIRECTORY}/b.md"), DocumentOrigin::Owned),
                ("docs/design.md".to_string(), DocumentOrigin::External),
                (linked_inside, DocumentOrigin::Owned),
            ]
        );
    }

    #[test]
    fn test_list_issue_documents_addresses_owned_files_below_the_directory() {
        let mut issue = fixture_issue("Title".into(), String::new());
        issue.documents = vec![document_reference("docs/design.md")];

        let addressed =
            list_issue_documents(&issue, DIRECTORY, vec![format!("{DIRECTORY}/a/plan.md")])
                .into_iter()
                .map(|entry| entry.address_path)
                .collect::<Vec<_>>();

        assert_eq!(addressed, vec!["a/plan.md", "docs/design.md"]);
    }

    #[test]
    fn test_list_issue_documents_is_empty_for_an_issue_with_neither() {
        let issue = fixture_issue("Title".into(), String::new());
        assert!(list_issue_documents(&issue, DIRECTORY, Vec::new()).is_empty());
    }

    #[test]
    fn test_list_issue_documents_labels_a_sibling_prefix_external() {
        let mut issue = fixture_issue("Title".into(), String::new());
        issue.documents = vec![document_reference(format!("{DIRECTORY}-other/x.md"))];
        let listed = list_issue_documents(&issue, DIRECTORY, Vec::new());
        assert_eq!(listed[0].origin, DocumentOrigin::External);
    }
}
