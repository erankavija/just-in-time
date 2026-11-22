//! Success payloads for dependency edits.

use super::{HumanRender, OutputMode};
use crate::commands::{DependencyEdge, ImpliedDependency};
use crate::domain::identity::IssueId;
use schemars::JsonSchema;
use serde::Serialize;
use std::fmt::Write;

fn section(
    text: &mut String,
    heading: Option<String>,
    mut rows: impl ExactSizeIterator<Item = String>,
) {
    if rows.len() == 0 {
        return;
    }
    let _ = heading.map(|heading| writeln!(text, "{heading}"));
    let _ = rows.try_for_each(|row| writeln!(text, "  • {row}"));
}

fn dependency_count(verb: &str, count: usize) -> String {
    format!(
        "{verb} {count} dependenc{}:",
        if count == 1 { "y" } else { "ies" }
    )
}

/// A requested edge left unwritten because the graph already implies it.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SkippedDependency {
    pub from: IssueId,
    pub to: IssueId,
    /// Names the dependency path that implies the edge.
    pub reason: String,
}

impl From<ImpliedDependency> for SkippedDependency {
    fn from(implied: ImpliedDependency) -> Self {
        Self {
            reason: implied.reason_with(ToString::to_string),
            from: implied.edge.from,
            to: implied.edge.to,
        }
    }
}

/// The skipped section of an edge-writing command's report.
pub(super) fn render_skipped(text: &mut String, skipped: impl ExactSizeIterator<Item = String>) {
    section(text, Some(format!("Skipped ({}):", skipped.len())), skipped);
}

/// The skipped and reduced sections an edge-writing command reports.
pub(super) fn render_reduction(
    text: &mut String,
    skipped: &[SkippedDependency],
    reduced: &[DependencyEdge],
) {
    render_skipped(
        text,
        skipped
            .iter()
            .map(|skip| format!("{} → {}: {}", skip.from, skip.to, skip.reason)),
    );
    section(
        text,
        Some(format!("Removed redundant ({}):", reduced.len())),
        reduced
            .iter()
            .map(|edge| format!("{} → {}", edge.from, edge.to)),
    );
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DependencyAddResponse {
    pub from_id: IssueId,
    pub added: Vec<IssueId>,
    pub already_exist: Vec<IssueId>,
    /// Requested edges the graph already implies.
    pub skipped: Vec<SkippedDependency>,
    /// Existing edges the added edges made redundant, removed in the same publication.
    pub reduced: Vec<DependencyEdge>,
}

impl HumanRender for DependencyAddResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        let mut text = String::new();
        section(
            &mut text,
            (!mode.quiet).then(|| dependency_count("Added", self.added.len())),
            self.added
                .iter()
                .map(|id| format!("{} → {id}", self.from_id)),
        );
        section(
            &mut text,
            Some(format!("Already exist ({}):", self.already_exist.len())),
            self.already_exist.iter().map(ToString::to_string),
        );
        render_reduction(&mut text, &self.skipped, &self.reduced);
        text
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DependencyRemoveResponse {
    pub from_id: IssueId,
    pub removed: Vec<IssueId>,
    pub not_found: Vec<String>,
}

impl HumanRender for DependencyRemoveResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        let mut text = String::new();
        section(
            &mut text,
            (!mode.quiet).then(|| dependency_count("Removed", self.removed.len())),
            self.removed.iter().map(ToString::to_string),
        );
        section(
            &mut text,
            Some(format!("Not found ({}):", self.not_found.len())),
            self.not_found.iter().map(ToString::to_string),
        );
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_add_render_human_preserves_sections_and_quiet_detail_rows() {
        let from_id = IssueId::from_uuid(uuid::Uuid::new_v4());
        let target = IssueId::from_uuid(uuid::Uuid::new_v4());
        let response = DependencyAddResponse {
            from_id: from_id.clone(),
            added: vec![target.clone()],
            already_exist: vec![target.clone()],
            skipped: vec![SkippedDependency {
                from: from_id.clone(),
                to: target.clone(),
                reason: "implied".to_owned(),
            }],
            reduced: vec![DependencyEdge {
                from: target.clone(),
                to: from_id.clone(),
            }],
        };
        let details = format!(
            "  • {from_id} → {target}\nAlready exist (1):\n  • {target}\nSkipped (1):\n  • {from_id} → {target}: implied\nRemoved redundant (1):\n  • {target} → {from_id}\n"
        );
        assert_eq!(
            response.render_human(OutputMode::default()),
            format!("Added 1 dependency:\n{details}")
        );
        assert_eq!(
            response.render_human(OutputMode {
                quiet: true,
                json: false
            }),
            details
        );
        let multiple = DependencyAddResponse {
            added: vec![target.clone(), target],
            already_exist: Vec::new(),
            skipped: Vec::new(),
            reduced: Vec::new(),
            ..response
        };
        assert!(multiple
            .render_human(OutputMode::default())
            .starts_with("Added 2 dependencies:\n"));
        let empty = DependencyAddResponse {
            added: Vec::new(),
            ..multiple
        };
        assert!(empty.render_human(OutputMode::default()).is_empty());
    }

    #[test]
    fn test_skipped_dependency_from_implied_names_the_implying_path() {
        let [from, via, to] = [1, 2, 3].map(crate::test_utils::issue_id);
        let skipped = SkippedDependency::from(ImpliedDependency {
            edge: DependencyEdge {
                from: from.clone(),
                to: to.clone(),
            },
            path: vec![from.clone(), via.clone(), to.clone()],
        });

        assert_eq!((&skipped.from, &skipped.to), (&from, &to));
        assert!(skipped.reason.contains(&format!("{from} → {via} → {to}")));
    }

    #[test]
    fn test_dependency_remove_render_human_preserves_sections_and_quiet_detail_rows() {
        let from_id = IssueId::from_uuid(uuid::Uuid::new_v4());
        let target = IssueId::from_uuid(uuid::Uuid::new_v4());
        let response = DependencyRemoveResponse {
            from_id,
            removed: vec![target.clone()],
            not_found: vec!["missing".to_owned()],
        };
        let details = format!("  • {target}\nNot found (1):\n  • missing\n");
        assert_eq!(
            response.render_human(OutputMode::default()),
            format!("Removed 1 dependency:\n{details}")
        );
        assert_eq!(
            response.render_human(OutputMode {
                quiet: true,
                json: false
            }),
            details
        );
        let multiple = DependencyRemoveResponse {
            removed: vec![target.clone(), target],
            not_found: Vec::new(),
            ..response
        };
        assert!(multiple
            .render_human(OutputMode::default())
            .starts_with("Removed 2 dependencies:\n"));
        let empty = DependencyRemoveResponse {
            removed: Vec::new(),
            ..multiple
        };
        assert!(empty.render_human(OutputMode::default()).is_empty());
    }
}
