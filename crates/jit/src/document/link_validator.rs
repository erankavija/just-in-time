//! Internal document link validation
//!
//! Validates that Markdown links between documents resolve correctly
//! at the version selected for each document.

use super::link_target::{classify_link_target, LinkTarget};
use crate::domain::relative_path::{normalize_lexical, EscapePolicy, RelativeInput};
use std::path::{Component, Path, PathBuf};

/// Where a repository-relative path lies on disk, `None` when it names no
/// location.
pub type LocateFile = Box<dyn Fn(&Path) -> Option<PathBuf> + Send + Sync>;

/// Validates internal document links
pub struct LinkValidator {
    locate: LocateFile,
}

impl LinkValidator {
    /// A validator reading working-tree paths where `locate` places them.
    pub fn new(locate: LocateFile) -> Self {
        Self { locate }
    }

    /// Scan document content for internal links to other documents
    ///
    /// Uses pulldown_cmark parser to properly handle Markdown structure:
    /// inline, angle-bracket and reference links alike. Skips links inside
    /// code blocks (fenced and indented); inline code cannot contain links.
    ///
    /// Each link is positioned where its destination is written: an inline
    /// link at the link itself, a reference link at its definition.
    ///
    /// Taking content rather than a path lets a caller scan the version a
    /// document reference names, such as a commit-pinned document that the
    /// working tree no longer carries.
    pub fn scan_links(content: &str) -> Vec<InternalLink> {
        use pulldown_cmark::{Event, LinkType as MarkdownLink, Parser, Tag, TagEnd};

        let mut parsed = Parser::new(content).into_offset_iter();
        let events = parsed.by_ref().collect::<Vec<_>>();
        let definitions = parsed.reference_definitions();
        let lines = LineStarts::new(content);
        let mut in_code_block = false;
        let mut links = Vec::new();
        for (event, range) in events {
            match event {
                Event::Start(Tag::CodeBlock(_)) => in_code_block = true,
                Event::End(TagEnd::CodeBlock) => in_code_block = false,
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    id,
                    ..
                }) if !in_code_block => {
                    let Some(LinkTarget::Local(target)) = classify_link_target(dest_url.as_ref())
                    else {
                        continue;
                    };
                    let span = match link_type {
                        MarkdownLink::Reference
                        | MarkdownLink::Collapsed
                        | MarkdownLink::Shortcut => definitions
                            .get(id.as_ref())
                            .map_or(range, |definition| definition.span.clone()),
                        _ => range,
                    };
                    let (line_number, column) = lines.position(content, span.start);
                    links.push(InternalLink {
                        target: target.to_string(),
                        line_number,
                        column,
                        span,
                        link_type: if target.starts_with('/') {
                            LinkType::RootRelative
                        } else {
                            LinkType::Relative
                        },
                    });
                }
                _ => {}
            }
        }
        links
    }

    /// Validate a single link from a document against the working tree
    pub fn validate_link(&self, from_doc: &Path, link: &InternalLink) -> LinkValidationResult {
        self.validate_link_at(from_doc, link, |target| {
            (self.locate)(target).map_or(crate::document::DocumentTargetKind::Missing, |file| {
                crate::document::classify_filesystem_target(&file)
            })
        })
    }

    /// Validate a single link using the resolved target's kind at the document's version.
    ///
    /// The classifier names the version the link is read at, so a commit-pinned
    /// document's links resolve at its commit rather than in the working tree.
    pub fn validate_link_at(
        &self,
        from_doc: &Path,
        link: &InternalLink,
        target_kind_at_version: impl Fn(&Path) -> crate::document::DocumentTargetKind,
    ) -> LinkValidationResult {
        // A same-document anchor names no path, and is always valid
        let Some(normalized) = self.resolve_target(from_doc, link) else {
            return LinkValidationResult::Valid;
        };

        let target_kind = target_kind_at_version(&normalized);
        if target_kind == crate::document::DocumentTargetKind::Directory {
            return LinkValidationResult::Valid;
        }

        if target_kind == crate::document::DocumentTargetKind::Missing {
            LinkValidationResult::Broken {
                reason: format!(
                    "Document '{}' not found (resolved to {})",
                    link.target,
                    normalized.display()
                ),
            }
        } else if target_kind == crate::document::DocumentTargetKind::Unsupported {
            LinkValidationResult::Broken {
                reason: format!(
                    "Document '{}' resolves to an unsupported artifact type ({})",
                    link.target,
                    normalized.display()
                ),
            }
        } else {
            LinkValidationResult::Valid
        }
    }

    /// The normalized repository-relative path a link from `from_doc` names.
    ///
    /// Returns `None` for a same-document anchor, which names no path. Callers
    /// that must know a link's target before reading it — capturing the target's
    /// evidence at a pinned commit, for instance — resolve it here, so the path
    /// they read is the one [`validate_link_at`](Self::validate_link_at) asks
    /// about.
    pub fn resolve_target(&self, from_doc: &Path, link: &InternalLink) -> Option<PathBuf> {
        resolve_link_path(from_doc, &link.target, link.link_type.clone())
    }
}

/// The normalized repository-relative path `target`, a link destination of
/// `link_type` written in `from_doc`, names: a root-relative target from the
/// root, a relative one from the document's folder, with a climb above the
/// root clamped to it. `None` for an anchor.
pub fn resolve_link_path(from_doc: &Path, target: &str, link_type: LinkType) -> Option<PathBuf> {
    let from_dir = from_doc.parent().unwrap_or(Path::new(""));
    let target_path = match link_type {
        LinkType::RootRelative => PathBuf::from(target.trim_start_matches('/')),
        LinkType::Relative => from_dir.join(target),
        LinkType::Anchor => return None,
    };
    let mut relative = target_path.components();
    while matches!(
        relative.clone().next(),
        Some(Component::RootDir | Component::Prefix(_))
    ) {
        relative.next();
    }
    normalize_lexical(
        relative.as_path(),
        RelativeInput::From(Path::new("")),
        EscapePolicy::Clamp,
    )
    .ok()
}

/// An internal link found in a document
#[derive(Debug, Clone)]
pub struct InternalLink {
    pub target: String,
    /// 1-based line where the link's destination is written.
    pub line_number: usize,
    /// 1-based character column on that line.
    pub column: usize,
    /// Byte range of the link, or of its reference definition.
    pub span: std::ops::Range<usize>,
    pub link_type: LinkType,
}

/// Byte offsets where each line of a text starts.
struct LineStarts(Vec<usize>);

impl LineStarts {
    fn new(text: &str) -> Self {
        Self(
            std::iter::once(0)
                .chain(text.match_indices('\n').map(|(offset, _)| offset + 1))
                .collect(),
        )
    }

    /// The 1-based line and character column of byte `offset` in `text`.
    fn position(&self, text: &str, offset: usize) -> (usize, usize) {
        let line = self.0.partition_point(|start| *start <= offset);
        let start = self.0[line - 1];
        (line, text[start..offset].chars().count() + 1)
    }
}

/// Type of link
#[derive(Debug, Clone, PartialEq)]
pub enum LinkType {
    Relative,
    RootRelative,
    Anchor,
}

/// Result of link validation
#[derive(Debug, Clone)]
pub enum LinkValidationResult {
    Valid,
    Broken { reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A validator over paths under `root`.
    fn rooted(root: PathBuf) -> LinkValidator {
        LinkValidator::new(Box::new(move |path| Some(root.join(path))))
    }

    #[test]
    fn test_scan_simple_markdown_link() {
        let links = LinkValidator::scan_links("See [other doc](other.md) for details.");

        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target, "other.md");
        assert_eq!(links[0].link_type, LinkType::Relative);
    }

    #[test]
    fn test_scan_ignores_external_urls() {
        let links =
            LinkValidator::scan_links("See [example](https://example.com) and [local](other.md).");

        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target, "other.md");
    }

    #[test]
    fn test_validate_link_at_uses_the_resolved_targets_kind_at_the_selected_version() {
        use crate::document::DocumentTargetKind;

        let validator = rooted(PathBuf::new());
        let from = PathBuf::from("docs/report.md");
        let link = InternalLink {
            target: "appendix.md".to_string(),
            line_number: 1,
            column: 1,
            span: 0..0,
            link_type: LinkType::Relative,
        };

        for (kind, is_valid) in [
            (DocumentTargetKind::File, true),
            (DocumentTargetKind::Directory, true),
            (DocumentTargetKind::Missing, false),
            (DocumentTargetKind::Unsupported, false),
        ] {
            let result = validator.validate_link_at(&from, &link, |path| {
                assert_eq!(path, Path::new("docs/appendix.md"));
                kind
            });
            assert_eq!(
                matches!(result, LinkValidationResult::Valid),
                is_valid,
                "{kind:?}: {result:?}"
            );
        }
    }

    #[test]
    fn test_resolve_target_normalizes_relative_targets_and_skips_anchors() {
        let validator = rooted(PathBuf::from("/tmp"));
        let from = PathBuf::from("docs/guide/report.md");

        assert_eq!(
            validator.resolve_target(
                &from,
                &InternalLink {
                    target: "../assets/diagram.png".to_string(),
                    line_number: 1,
                    column: 1,
                    span: 0..0,
                    link_type: LinkType::Relative,
                }
            ),
            Some(PathBuf::from("docs/assets/diagram.png"))
        );
        assert_eq!(
            validator.resolve_target(
                &from,
                &InternalLink {
                    target: "/docs/index.md".to_string(),
                    line_number: 1,
                    column: 1,
                    span: 0..0,
                    link_type: LinkType::RootRelative,
                }
            ),
            Some(PathBuf::from("docs/index.md"))
        );
        assert_eq!(
            validator.resolve_target(
                &from,
                &InternalLink {
                    target: "section".to_string(),
                    line_number: 1,
                    column: 1,
                    span: 0..0,
                    link_type: LinkType::Anchor,
                }
            ),
            None
        );
    }

    #[test]
    fn test_scan_links_positions_each_link_where_its_destination_is_written() {
        let content = "# Title\n\nSee [ä](inline.md) and [b](<angle.md>).\n\nUse [the ref][r].\n\n[r]: ref.md\n";

        let positions = LinkValidator::scan_links(content)
            .into_iter()
            .map(|link| {
                let line = content.lines().nth(link.line_number - 1).unwrap();
                let at = line.chars().skip(link.column - 1).collect::<String>();
                (link.target, at, content[link.span].to_string())
            })
            .collect::<Vec<_>>();

        // An inline link sits at its own `[`; a reference link at its
        // definition, the text naming its destination.
        assert_eq!(positions.len(), 3);
        for (target, at, spanned) in &positions {
            assert!(
                at.starts_with('['),
                "{target} is positioned at a link: {at}"
            );
            assert!(
                at.starts_with(spanned.as_str()),
                "{target}: {at} / {spanned}"
            );
            assert!(
                spanned.contains(target.as_str()),
                "{target} lies in {spanned}"
            );
        }
        assert_eq!(
            positions
                .iter()
                .map(|(target, ..)| target.as_str())
                .collect::<Vec<_>>(),
            ["inline.md", "angle.md", "ref.md"]
        );
        assert!(positions[2].1.starts_with("[r]:"));
    }

    #[test]
    fn test_scan_skips_code_blocks() {
        let links = LinkValidator::scan_links(
            r#"# Document

This is a real link: [real](real.md)

```markdown
This is a fake link in a code block: [fake](fake.md)
```

Another real link: [another](another.md)
"#,
        );

        // Should only find the two real links, not the one in the code block
        assert_eq!(links.len(), 2);
        let targets: Vec<_> = links.iter().map(|l| l.target.as_str()).collect();
        assert!(targets.contains(&"real.md"));
        assert!(targets.contains(&"another.md"));
        assert!(!targets.contains(&"fake.md"));
    }

    #[test]
    fn test_scan_handles_inline_code_correctly() {
        // Note: In Markdown, inline code cannot contain actual links
        // The backticks prevent link parsing, so `[text](url)` is literal text

        let links = LinkValidator::scan_links(
            "Real link: [doc](doc.md). Inline code with literal brackets: `[not parsed as link](fake.md)`. Another: [other](other.md)",
        );

        // Should find both real links; inline code content is not parsed as Markdown
        assert_eq!(links.len(), 2);
        let targets: Vec<_> = links.iter().map(|l| l.target.as_str()).collect();
        assert!(targets.contains(&"doc.md"));
        assert!(targets.contains(&"other.md"));
    }
}
