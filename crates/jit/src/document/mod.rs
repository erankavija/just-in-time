//! Document format adapter system
//!
//! This module provides a pluggable adapter system for handling multiple document formats
//! (Markdown, AsciiDoc, reStructuredText, MDX, etc.). Format-specific operations like
//! asset scanning are isolated in adapter implementations.

mod adapter;
mod assets;
mod link_destination;
mod link_target;
mod link_validator;
pub mod parser;
mod reference;

pub use adapter::{AdapterRegistry, DocFormatAdapter, HtmlAdapter, MarkdownAdapter};
pub use assets::{discover_assets, AssetLocation, AssetReference};
pub use link_destination::{
    resolve_address_token, resolve_destination, resolve_label, LinkContext, LinkDestination,
    LinkOrigin,
};
pub use link_validator::{
    resolve_link_path, InternalLink, LinkType, LinkValidationResult, LinkValidator,
};
pub use parser::{
    content_parser_for, slugify_heading, ContentParser, ContentParserError, MarkdownContentParser,
    ParsedContent, Section,
};
pub use reference::{
    classify_filesystem_target, resolve_document_reference, DocumentReferenceError,
    DocumentReferenceRequests, DocumentReferenceResolution, DocumentTargetKind, ResolvedVersion,
    UnresolvedDocumentReference,
};

#[cfg(feature = "html")]
pub use parser::HtmlContentParser;
#[cfg(feature = "xml")]
pub use parser::XmlContentParser;
