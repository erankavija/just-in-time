//! Human rendering of the `jit graph` responses.

use super::{
    plain_issue_rows, render_issue_list, GraphDepsTreeResponse, GraphDownstreamResponse,
    GraphTreeResponse, HumanRender, OutputMode,
};
use crate::commands::DependencyOccurrence;
use crate::domain::identity::IssueId;
use crate::domain::State;
use std::fmt::Write;

impl HumanRender for GraphDepsTreeResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        let scope = &self.extras;
        let depth = match scope.depth {
            0 => "all transitive".to_string(),
            1 => "immediate".to_string(),
            n => format!("depth {n}"),
        };
        let mut out = String::new();
        if !mode.quiet {
            let _ = writeln!(out, "Dependencies of {} ({depth}):", scope.issue_id);
        }
        if self.items.is_empty() {
            out.push_str("  (none)\n");
        } else {
            let done = scope.summary.by_state.get(&State::Done).unwrap_or(&0);
            if scope.summary.total > 0 {
                let _ = write!(
                    out,
                    "  Summary: {done}/{} complete\n\n",
                    scope.summary.total
                );
            }
            push_dependency_occurrences(&mut out, &self.items);
        }
        out
    }
}

/// Every depth uses its level number and at most 12 spaces of indentation.
fn push_dependency_occurrences(out: &mut String, nodes: &[DependencyOccurrence]) {
    for node in nodes {
        let indent = " ".repeat(node.level.min(6) as usize * 2);
        let shared_marker = match (node.reference, node.shared) {
            (true, _) => " (shared, reference)",
            (false, true) => " (shared)",
            (false, false) => "",
        };
        let _ = writeln!(
            out,
            "{indent}[level {}] {} - {} [{}]{shared_marker}",
            node.level,
            node.short_id,
            node.title,
            node.state.as_str()
        );
    }
}

impl HumanRender for GraphDownstreamResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        render_issue_list(
            &format!("Reverse dependencies of {}:", self.extras.issue_id),
            plain_issue_rows(&self.items),
            &[],
            mode.quiet,
        )
    }
}

impl HumanRender for GraphTreeResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        let mut out = String::new();
        if !mode.quiet {
            let scope = match &self.extras.root {
                Some(id) => format!("subtree of {}", id.short_id()),
                None => "repository".to_string(),
            };
            let _ = writeln!(out, "Resolved hierarchy ({scope}):");
        }
        if self.items.is_empty() {
            out.push_str("  (none)\n");
        }
        for node in &self.items {
            let parent = node
                .hierarchy
                .parent
                .as_ref()
                .map(IssueId::short_id)
                .unwrap_or("-");
            let _ = writeln!(
                out,
                "  {} | parent={parent} children={} rank={} | {}",
                node.short_id,
                node.hierarchy.children.len(),
                node.hierarchy.rank,
                node.title
            );
        }
        out
    }
}
