//! Where a reference written in an issue description or a document leads, for
//! a reader that links it: an issue, an item, a document an issue lists, a
//! repository file, an external URL, or an anchor in the same text.
//!
//! A markdown link destination resolves as link validation resolves it
//! ([`resolve_link_path`]); an item address, or a link label's value, as
//! validation decides what it names ([`resolve_item_address`]), so a
//! reference to no existing item leads nowhere.

use std::path::Path;

use serde::Serialize;

use super::link_target::{classify_link_target, LinkTarget};
use super::link_validator::{resolve_link_path, LinkType};
use crate::domain::identity::{IssueId, IssueIdPrefix};
use crate::domain::item::{
    resolve_item_address, ItemKind, ItemLookup, ISSUE_ADDRESS_SEGMENT, PROJECT_SCOPE_SENTINEL,
};

/// Where a reference leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkDestination {
    /// An issue, written `@/issue/<short-id>`.
    Issue { id: IssueId },
    /// An item, by its canonical address.
    Item { address: String },
    /// A document `issue` lists, by repository path.
    Document {
        issue: IssueId,
        path: String,
        fragment: String,
    },
    /// A repository file no issue lists.
    File { path: String, fragment: String },
    /// An http or https URL.
    External { href: String },
    /// A fragment of the text holding the reference.
    Anchor { fragment: String },
    /// An address of a declared kind that names no existing item.
    Dangling { address: String },
}

/// Where a reference is written: a document's repository path, or `None` for
/// an issue description, and the issue that holds it.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkOrigin<'o> {
    pub document: Option<&'o str>,
    pub issue: Option<&'o IssueId>,
}

/// The repository facts resolution reads; its [`ItemLookup`] answers which
/// items exist under the scope an address names.
pub trait LinkContext: ItemLookup {
    /// The declared item kinds.
    fn kinds(&self) -> &[ItemKind];
    /// This repository's project name, which a named-project address may use.
    fn local_project(&self) -> Option<&str>;
    /// The one issue `prefix` names, if exactly one.
    fn issue(&self, prefix: &IssueIdPrefix) -> Option<IssueId>;
    /// The issues listing a document at repository path `path`.
    fn owners(&self, path: &str) -> Vec<IssueId>;
}

/// Where `written`, a markdown link destination, leads from `origin`; `None`
/// for a foreign scheme, an empty path, or an address naming no declared kind.
pub fn resolve_destination(
    written: &str,
    origin: LinkOrigin<'_>,
    context: &impl LinkContext,
) -> Option<LinkDestination> {
    let written = written.trim();
    if written.starts_with(PROJECT_SCOPE_SENTINEL) {
        return address_destination(written, context);
    }
    if let Some(fragment) = written.strip_prefix('#') {
        return Some(LinkDestination::Anchor {
            fragment: fragment.to_string(),
        });
    }
    let fragment = written
        .split_once('#')
        .map_or("", |(_, fragment)| fragment)
        .to_string();
    match classify_link_target(written)? {
        // The whole destination: a fragment belongs to the external page.
        LinkTarget::External(_) => Some(LinkDestination::External {
            href: written.to_string(),
        }),
        LinkTarget::Local(target) => {
            let target = target.split_once('?').map_or(target, |(path, _)| path);
            let link_type = if target.starts_with('/') {
                LinkType::RootRelative
            } else {
                LinkType::Relative
            };
            let from = Path::new(origin.document.unwrap_or(""));
            let path = resolve_link_path(from, target, link_type)?
                .to_string_lossy()
                .into_owned();
            if path.is_empty() {
                return None;
            }
            let owners = context.owners(&path);
            let owner = owners
                .iter()
                .find(|owner| Some(*owner) == origin.issue)
                .or_else(|| owners.iter().min());
            Some(match owner {
                Some(issue) => LinkDestination::Document {
                    issue: issue.clone(),
                    path,
                    fragment,
                },
                None => LinkDestination::File { path, fragment },
            })
        }
    }
}

/// The address that starts `token`, a run of prose beginning with `@`, and
/// where it leads: the longest prefix naming an issue or item, so punctuation
/// written after an address stays outside it; failing that, the token without
/// its trailing punctuation when it is a dangling address.
pub fn resolve_address_token(
    token: &str,
    context: &impl LinkContext,
) -> Option<(String, LinkDestination)> {
    fn shorter<'t>(candidate: &&'t str) -> Option<&'t str> {
        let last = candidate.chars().next_back()?;
        (last.is_ascii_punctuation() && candidate.len() > 1)
            .then(|| &candidate[..candidate.len() - last.len_utf8()])
    }
    std::iter::successors(Some(token), shorter)
        .find_map(|candidate| match address_destination(candidate, context)? {
            LinkDestination::Dangling { .. } => None,
            found => Some((candidate.to_string(), found)),
        })
        .or_else(|| {
            let trimmed = token.trim_end_matches(|c: char| c.is_ascii_punctuation());
            address_destination(trimmed, context).map(|found| (trimmed.to_string(), found))
        })
}

/// Where a label leads: its value's item, when its namespace is a link
/// namespace of a declared kind and the value names an existing item.
pub fn resolve_label(label: &str, context: &impl LinkContext) -> Option<LinkDestination> {
    let (namespace, value) = label.split_once(':')?;
    let kinds = context.kinds();
    if !kinds
        .iter()
        .any(|kind| kind.link_namespaces().iter().any(|ns| ns == namespace))
    {
        return None;
    }
    item_destination(value, context)
}

/// Where a whole address leads: `@/issue/<short-id>` to the issue, any other
/// to the existing item it names.
fn address_destination(address: &str, context: &impl LinkContext) -> Option<LinkDestination> {
    let issue_form = format!("{PROJECT_SCOPE_SENTINEL}/{ISSUE_ADDRESS_SEGMENT}/");
    if let Some(prefix) = address.strip_prefix(&issue_form) {
        if !prefix.contains('/') {
            return context
                .issue(&prefix.parse().ok()?)
                .map(|id| LinkDestination::Issue { id });
        }
    }
    item_destination(address, context)
}

/// The existing item `value` names, under its canonical address; dangling
/// when `value` is a well-formed address of a declared kind naming none.
fn item_destination(value: &str, context: &impl LinkContext) -> Option<LinkDestination> {
    use crate::domain::item::{parse_kind_segmented_address, resolve_kind_alias};
    match resolve_item_address(value, context.kinds(), context.local_project(), context) {
        Ok(Some(address)) => Some(LinkDestination::Item { address }),
        Ok(None) => {
            let declared = parse_kind_segmented_address(value).map_or(true, |parsed| {
                resolve_kind_alias(context.kinds(), &parsed.kind).is_some()
            });
            declared.then(|| LinkDestination::Dangling {
                address: value.to_string(),
            })
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::issue_id;

    /// Two issues, each owning a `docs/<short-id>/` directory; one issue
    /// kind, `choice` (alias `ch`, id `CH-<n>`, linked through `picks`); and
    /// one item, `CH-1` of the first issue.
    struct Fixture {
        kinds: Vec<ItemKind>,
        issues: Vec<IssueId>,
        items: Vec<String>,
    }

    impl Fixture {
        fn new() -> Self {
            let config = crate::config::ItemKindConfig {
                section: Some("choices".to_string()),
                id_pattern: Some("CH-\\d+".to_string()),
                markers: Some(vec![]),
                link_namespaces: Some(vec!["picks".to_string()]),
                scope: Some(crate::domain::item::KindScope::Issue),
                source: None,
                source_of_truth: Some(crate::config::SourceOfTruth::MarkdownFirst),
                aliases: Some(vec!["ch".to_string()]),
            };
            let issues = vec![issue_id(1), issue_id(2)];
            Self {
                kinds: vec![ItemKind::from_config("choice", &config).unwrap()],
                items: vec![format!("@/issue/{}/choice/CH-1", issues[0].short_id())],
                issues,
            }
        }

        fn dir(id: &IssueId) -> String {
            format!("docs/{}/", id.short_id())
        }
    }

    impl ItemLookup for Fixture {
        fn issue_scope(
            &self,
            prefix: &IssueIdPrefix,
        ) -> Result<IssueIdPrefix, crate::domain::item::ItemError> {
            self.issue(prefix)
                .map(|id| id.short_id().parse().unwrap())
                .ok_or(crate::domain::item::ItemError::IssueScopeNotFound {
                    prefix: prefix.clone(),
                })
        }

        fn names_item(&self, address: &str) -> bool {
            self.items.iter().any(|item| item == address)
        }
    }

    impl LinkContext for Fixture {
        fn kinds(&self) -> &[ItemKind] {
            &self.kinds
        }

        fn local_project(&self) -> Option<&str> {
            None
        }

        fn issue(&self, prefix: &IssueIdPrefix) -> Option<IssueId> {
            let matches: Vec<_> = self
                .issues
                .iter()
                .filter(|id| {
                    id.as_str()
                        .replace('-', "")
                        .starts_with(prefix.normalised())
                })
                .collect();
            (matches.len() == 1).then(|| matches[0].clone())
        }

        fn owners(&self, path: &str) -> Vec<IssueId> {
            self.issues
                .iter()
                .filter(|id| path.starts_with(&Self::dir(id)))
                .cloned()
                .collect()
        }
    }

    #[test]
    fn test_resolve_destination_reads_paths_as_link_validation_does_and_prefers_the_holding_issue()
    {
        let f = Fixture::new();
        let [first, second] = [&f.issues[0], &f.issues[1]];
        let doc = format!("{}notes/a.md", Fixture::dir(first));
        let origin = LinkOrigin {
            document: Some(&doc),
            issue: Some(first),
        };
        let document = |issue: &IssueId, path: String, fragment: &str| {
            Some(LinkDestination::Document {
                issue: issue.clone(),
                path,
                fragment: fragment.into(),
            })
        };

        assert_eq!(
            resolve_destination("../b.md#top", origin, &f),
            document(first, format!("{}b.md", Fixture::dir(first)), "top")
        );
        assert_eq!(
            resolve_destination(&format!("/{}c.md", Fixture::dir(second)), origin, &f),
            document(second, format!("{}c.md", Fixture::dir(second)), "")
        );
        assert_eq!(
            resolve_destination("/README.md", LinkOrigin::default(), &f),
            Some(LinkDestination::File {
                path: "README.md".into(),
                fragment: String::new()
            })
        );
        assert_eq!(
            resolve_destination("#here", origin, &f),
            Some(LinkDestination::Anchor {
                fragment: "here".into()
            })
        );
        assert_eq!(
            resolve_destination("https://example.org/x#part", origin, &f),
            Some(LinkDestination::External {
                href: "https://example.org/x#part".into()
            })
        );
        assert_eq!(
            resolve_destination("mailto:a@example.org", origin, &f),
            None
        );
    }

    #[test]
    fn test_resolve_address_token_keeps_trailing_punctuation_outside_and_canonicalizes() {
        let f = Fixture::new();
        let short = f.issues[0].short_id();
        let written = format!("@/issue/{short}/ch/CH-1");

        assert_eq!(
            resolve_address_token(&format!("{written})."), &f),
            Some((
                written,
                LinkDestination::Item {
                    address: format!("@/issue/{short}/choice/CH-1")
                }
            ))
        );
        assert_eq!(
            resolve_address_token(&format!("@/issue/{short},"), &f),
            Some((
                format!("@/issue/{short}"),
                LinkDestination::Issue {
                    id: f.issues[0].clone()
                }
            ))
        );
        assert_eq!(
            resolve_address_token(&format!("@/issue/{short}/ch/CH-2."), &f),
            Some((
                format!("@/issue/{short}/ch/CH-2"),
                LinkDestination::Dangling {
                    address: format!("@/issue/{short}/ch/CH-2")
                }
            ))
        );
        for unresolved in ["@/no-such-kind/CH-1".to_string(), "@".to_string()] {
            assert_eq!(resolve_address_token(&unresolved, &f), None, "{unresolved}");
        }
    }

    #[test]
    fn test_resolve_label_links_link_namespace_values_naming_an_existing_item() {
        let f = Fixture::new();
        let short = f.issues[0].short_id();
        let address = format!("@/issue/{short}/choice/CH-1");

        for value in [address.clone(), format!("{short}/CH-1")] {
            assert_eq!(
                resolve_label(&format!("picks:{value}"), &f),
                Some(LinkDestination::Item {
                    address: address.clone()
                })
            );
        }
        assert_eq!(resolve_label(&format!("other:{address}"), &f), None);
        assert_eq!(resolve_label("picks:CH-1", &f), None);
        assert_eq!(
            resolve_label(&format!("picks:{short}/CH-2"), &f),
            Some(LinkDestination::Dangling {
                address: format!("{short}/CH-2")
            })
        );
    }
}
