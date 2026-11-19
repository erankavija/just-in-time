//! Human rendering of the `jit doc` responses.

use super::{DocumentDirectoryResponse, HumanRender, OutputMode};
use crate::commands::{
    DocumentAddResult, DocumentListResult, DocumentRemoveResult, LinkCheckResult,
};
use crate::domain::issue_documents::DocumentOrigin;
use std::fmt::Write;

impl HumanRender for DocumentAddResult {
    fn render_human(&self, _: OutputMode) -> String {
        let document = &self.document;
        let mut rendered = format!(
            "{} document reference on issue {}\n  Path: {}\n",
            if self.updated { "Updated" } else { "Added" },
            self.issue_id,
            document.path
        );
        for (name, value) in [
            ("Commit", document.commit.as_deref()),
            ("Label", document.label.as_deref()),
            ("Type", document.doc_type.as_deref()),
            ("Format", document.format.as_deref()),
        ] {
            if let Some(value) = value {
                let _ = writeln!(rendered, "  {name}: {value}");
            }
        }
        if !document.assets.is_empty() {
            let _ = writeln!(rendered, "  Assets: {} discovered", document.assets.len());
        }
        rendered
    }
}

impl HumanRender for DocumentListResult {
    fn render_human(&self, _: OutputMode) -> String {
        let issue = &self.extras.issue_id;
        if self.items.is_empty() {
            return format!("No documents for issue {issue}\n");
        }
        let mut rendered = format!("Documents for issue {issue}:\n");
        for listed in &self.items {
            let doc = &listed.document;
            let origin = match listed.origin {
                DocumentOrigin::Owned => "owned",
                DocumentOrigin::External => "external",
            };
            let _ = write!(rendered, "  - [{origin}] {}", doc.path);
            if let Some(label) = &doc.label {
                let _ = write!(rendered, " ({label})");
            }
            if let Some(commit) = &doc.commit {
                let _ = write!(rendered, " @{}", &commit[..7.min(commit.len())]);
            }
            if let Some(doc_type) = &doc.doc_type {
                let _ = write!(rendered, " <{doc_type}>");
            }
            rendered.push('\n');
        }
        let _ = writeln!(rendered, "\nTotal: {}", self.count());
        rendered
    }
}

impl HumanRender for DocumentRemoveResult {
    fn render_human(&self, _: OutputMode) -> String {
        format!(
            "Removed document reference {} from issue {}\n",
            self.path, self.issue_id
        )
    }
}

/// The bare absolute path, so the command composes into a shell substitution.
impl HumanRender for DocumentDirectoryResponse {
    fn render_human(&self, _: OutputMode) -> String {
        format!("{}\n", self.path.display())
    }
}

impl HumanRender for LinkCheckResult {
    fn render_human(&self, _: OutputMode) -> String {
        let summary = &self.summary;
        let mut rendered = format!(
            "Checking {} document(s) in scope '{}'...\n\n",
            summary.total_documents, self.scope
        );
        for (heading, findings) in [
            ("Errors found", &self.errors),
            ("Warnings", &self.link_warnings),
        ] {
            if findings.is_empty() {
                continue;
            }
            let _ = writeln!(rendered, "{heading} ({}):", findings.len());
            for finding in findings {
                let _ = writeln!(
                    rendered,
                    "  {} ({}): {}",
                    finding["document"].as_str().unwrap_or(""),
                    finding["type"].as_str().unwrap_or(""),
                    finding["message"].as_str().unwrap_or("")
                );
            }
            rendered.push('\n');
        }
        if self.errors.is_empty() && self.link_warnings.is_empty() {
            rendered.push_str("All documents valid\n");
        }
        let _ = writeln!(
            rendered,
            "Summary: {} document(s) checked, {} error(s), {} warning(s)",
            summary.total_documents, summary.errors, summary.warnings
        );
        rendered
    }
}
