//! The normalized repository-root-relative path identity.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum LexicalPathError {
    #[error("relative path requires a base")]
    Relative,
    #[error("path escapes its root")]
    Escape,
}

#[derive(Clone, Copy)]
pub(crate) enum RelativeInput<'a> {
    From(&'a Path),
    Reject,
}

#[derive(Clone, Copy)]
pub(crate) enum EscapePolicy {
    Clamp,
    Reject,
}

/// Apply path components lexically. An absolute input replaces the supplied base.
pub(crate) fn normalize_lexical(
    path: &Path,
    relative: RelativeInput<'_>,
    escape: EscapePolicy,
) -> Result<PathBuf, LexicalPathError> {
    let base = match relative {
        _ if path.is_absolute() => Path::new(""),
        RelativeInput::From(base) => base,
        RelativeInput::Reject => return Err(LexicalPathError::Relative),
    };
    let mut normalized = PathBuf::new();
    for component in base.components().chain(path.components()) {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() && matches!(escape, EscapePolicy::Reject) {
                    return Err(LexicalPathError::Escape);
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Ok(normalized)
}

/// The first component of a repository-relative spelling that addresses the
/// selected data root rather than the code checkout.
pub const DATA_ROOT_PREFIX: &str = ".jit";

/// A path that is not a normalized descendant of the selected root.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("path '{0}' is not lexically confined")]
pub struct RootRelativePathError(pub String);

/// Whether `path` is `reserved` itself or sits below it, by whole components.
pub(crate) fn enters(path: &str, reserved: &str) -> bool {
    path.strip_prefix(reserved)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// A normalized path relative to one selected repository root.
///
/// [`Root`](RootRelativePath::Root) denotes the selected root itself;
/// [`Descendant`](RootRelativePath::Descendant) holds a normalized, non-empty
/// path strictly below it (no parent, prefix, control, or alternate-separator
/// component). The root is a distinct variant, never an empty-string sentinel,
/// so root-vs-descendant is a type-level distinction rather than a value test.
///
/// The descendant payload is [`Cow<'static, str>`] so well-known paths can be
/// `Cow::Borrowed` const associated items, while parsing and
/// deserialization mint `Cow::Owned`. `Cow`'s `Eq`/`Ord`/`Hash` compare and
/// hash by `str` content, so a borrowed const and an owned parse of the same
/// path unify as one map key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RootRelativePath {
    /// The selected repository root itself.
    Root,
    /// A normalized, non-empty path strictly below the selected root.
    Descendant(Cow<'static, str>),
}

impl RootRelativePath {
    /// Parse a root-relative path without consulting the filesystem.
    ///
    /// Empty input denotes the root and yields [`RootRelativePath::Root`] through
    /// its own branch; any other input is validated as a normalized
    /// [`Descendant`](RootRelativePath::Descendant). The root is never minted as
    /// an empty descendant.
    pub fn parse(path: impl AsRef<Path>) -> Result<Self, RootRelativePathError> {
        let path = path.as_ref();
        if path.as_os_str().is_empty() {
            return Ok(Self::Root);
        }
        let text = path
            .to_str()
            .ok_or_else(|| RootRelativePathError(path.to_string_lossy().into()))?;
        if path.is_absolute()
            || text.contains('\\')
            || text.contains(':')
            || text.chars().any(char::is_control)
            || text
                .split('/')
                .any(|segment| segment.is_empty() || segment == "." || segment == "..")
            || !path
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err(RootRelativePathError(text.to_owned()));
        }
        Ok(Self::Descendant(Cow::Owned(text.to_owned())))
    }

    /// Return this identity as a relative filesystem path (empty for the root).
    pub fn as_path(&self) -> &Path {
        Path::new(self.as_str())
    }

    /// This identity as a string. The root is the empty string, which is also
    /// its stable serialized wire form.
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::Root => "",
            Self::Descendant(text) => text,
        }
    }

    /// Number of path components below the selected root (0 for the root).
    pub fn depth(&self) -> usize {
        self.as_path().components().count()
    }

    /// Whether this identity denotes the selected root itself.
    pub fn is_root(&self) -> bool {
        matches!(self, Self::Root)
    }

    /// Whether `path`, relative to the same root, is this path or lies beneath
    /// it by whole components.
    pub(crate) fn contains(&self, path: &str) -> bool {
        match self {
            Self::Root => true,
            Self::Descendant(prefix) => enters(path, prefix),
        }
    }

    /// The path's segments below the root (none for the root).
    pub(crate) fn segments(&self) -> impl Iterator<Item = &str> {
        self.as_str()
            .split('/')
            .filter(|segment| !segment.is_empty())
    }

    /// The parent and leaf of a descendant; `None` for the root.
    pub(crate) fn split_leaf(&self) -> Option<(Self, &str)> {
        match self.as_str().rsplit_once('/') {
            _ if self.is_root() => None,
            Some((parent, leaf)) => Some((Self::Descendant(Cow::Owned(parent.to_owned())), leaf)),
            None => Some((Self::Root, self.as_str())),
        }
    }

    /// `link`, a `/`-separated link spelled from this directory, with its `.`
    /// and `..` segments applied lexically. `None` when a `..` climbs above the
    /// root; the result is unvalidated text for [`parse`](Self::parse).
    pub(crate) fn resolve_link(&self, link: &str) -> Option<String> {
        normalize_lexical(
            Path::new(link.trim_start_matches('/')),
            RelativeInput::From(self.as_path()),
            EscapePolicy::Reject,
        )
        .ok()?
        .into_os_string()
        .into_string()
        .ok()
    }

    /// This path extended by `child`, a canonical relative path.
    pub(crate) fn join(&self, child: &str) -> Self {
        Self::Descendant(Cow::Owned(match self {
            Self::Root => child.to_owned(),
            Self::Descendant(prefix) => format!("{prefix}/{child}"),
        }))
    }
}

impl Serialize for RootRelativePath {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RootRelativePath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let path = String::deserialize(deserializer)?;
        Self::parse(path).map_err(serde::de::Error::custom)
    }
}

/// The published shape matches the wire form the hand-written [`Serialize`] and
/// [`Deserialize`] pair above produce and accept: a string. It is inlined
/// rather than referenced so a schema carrying one reads as the string it is.
impl schemars::JsonSchema for RootRelativePath {
    fn schema_name() -> String {
        "RootRelativePath".to_string()
    }

    fn is_referenceable() -> bool {
        false
    }

    fn json_schema(generator: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        String::json_schema(generator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_lexical_applies_the_selected_policies() {
        use EscapePolicy::{Clamp, Reject};
        use LexicalPathError::{Escape, Relative};

        let base = RelativeInput::From(Path::new("/base/dir/../sub"));
        let local = RelativeInput::From(Path::new("docs"));
        let absolute = RelativeInput::Reject;
        for (input, relative, escape, expected) in [
            ("../file", base, Reject, Ok("/base/file")),
            ("/./place/../file", base, Clamp, Ok("/file")),
            ("./", local, Clamp, Ok("docs")),
            ("../file", local, Reject, Ok("file")),
            ("../../file", local, Reject, Err(Escape)),
            ("../../file", local, Clamp, Ok("file")),
            ("/a/..", absolute, Reject, Ok("/")),
            ("/../file", absolute, Reject, Err(Escape)),
            ("/../file", absolute, Clamp, Ok("/file")),
            ("file", absolute, Clamp, Err(Relative)),
            ("file", absolute, Reject, Err(Relative)),
            ("//server/share", absolute, Clamp, Ok("/server/share")),
            ("C:/dir", local, Clamp, Ok("docs/C:/dir")),
            ("../a..b", local, Clamp, Ok("a..b")),
            ("..", local, Reject, Ok("")),
        ] {
            assert_eq!(
                normalize_lexical(Path::new(input), relative, escape),
                expected.map(std::path::PathBuf::from),
                "{input}"
            );
        }
    }

    #[test]
    fn test_parse_and_serde_reject_noncanonical_spellings() {
        let control = format!("a{}b", '\u{0007}');
        let invalid = [
            "../outside",
            "a//b",
            "a/./b",
            "a\\b",
            "C:/outside",
            "a:b",
            control.as_str(),
        ];
        for spelling in invalid {
            assert!(RootRelativePath::parse(spelling).is_err(), "{spelling:?}");
            let encoded = serde_json::to_string(spelling).unwrap();
            assert!(
                serde_json::from_str::<RootRelativePath>(&encoded).is_err(),
                "{spelling:?}"
            );
        }
    }

    #[test]
    fn test_resolve_link_treats_leading_separators_as_link_text_relative_to_the_directory() {
        let directory = RootRelativePath::parse("dev/active").unwrap();
        assert_eq!(
            directory.resolve_link("//../file").as_deref(),
            Some("dev/file")
        );
    }

    #[test]
    fn test_split_leaf_separates_a_descendant_and_refuses_the_root() {
        let nested = RootRelativePath::parse("a/b/c").unwrap();
        assert_eq!(
            nested.split_leaf(),
            Some((RootRelativePath::parse("a/b").unwrap(), "c"))
        );
        let top = RootRelativePath::parse("c").unwrap();
        assert_eq!(top.split_leaf(), Some((RootRelativePath::Root, "c")));
        assert_eq!(RootRelativePath::Root.split_leaf(), None);
        assert_eq!(nested.segments().collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(RootRelativePath::Root.segments().count(), 0);
    }

    #[test]
    fn test_root_relative_path_uses_variant_not_empty_string_sentinel() {
        assert_eq!(RootRelativePath::parse("").unwrap(), RootRelativePath::Root);
        assert!(RootRelativePath::parse("").unwrap().is_root());
        let issue_path = "issues/one.json";
        match RootRelativePath::parse(issue_path).unwrap() {
            RootRelativePath::Descendant(text) => assert_eq!(&*text, issue_path),
            RootRelativePath::Root => panic!("a non-empty path must be a descendant"),
        }
        assert!(!RootRelativePath::parse(issue_path).unwrap().is_root());
        assert_eq!(RootRelativePath::Root.depth(), 0);
        assert_eq!(RootRelativePath::parse("a/b").unwrap().depth(), 2);
        assert_eq!(
            serde_json::to_string(&RootRelativePath::Root).unwrap(),
            "\"\""
        );
        assert_eq!(
            serde_json::from_str::<RootRelativePath>("\"\"").unwrap(),
            RootRelativePath::Root
        );
    }
}
