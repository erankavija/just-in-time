//! `jit graph` handlers.

use super::{count_message, resolve_issue, CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::GraphCommands;
use crate::commands::graph::compute_dependency_summary;
use crate::commands::{DependencyTreeScope, GraphDepsTreeResponse, GraphTreeResponse};
use crate::domain::MinimalIssue;
use crate::output::{GraphDownstreamResponse, IssueScope};
use crate::storage::IssueStore;

fn deps<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    depth: u32,
) -> HandlerResult<GraphDepsTreeResponse> {
    let id = resolve_issue(ctx.executor, &id)?;
    let tree = ctx.executor.graph().build_dependency_tree(&id, depth)?;
    let summary = compute_dependency_summary(&tree);
    let message = count_message(summary.total, "", " dependencies");
    Ok(Outcome::success_with(
        GraphDepsTreeResponse::with_extras(
            tree,
            DependencyTreeScope {
                issue_id: id,
                depth,
                summary,
            },
        ),
        message,
    ))
}

fn rdeps<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    depth: u32,
) -> HandlerResult<GraphDownstreamResponse> {
    let id = resolve_issue(ctx.executor, &id)?;
    let issues = ctx.executor.graph().show_rdeps_with_depth(&id, depth)?;
    let message = count_message(issues.len(), "", " dependents");
    let dependents: Vec<MinimalIssue> = issues.iter().map(MinimalIssue::from).collect();
    Ok(Outcome::success_with(
        GraphDownstreamResponse::with_extras(dependents, IssueScope { issue_id: id }),
        message,
    ))
}

fn tree<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    root: Option<String>,
) -> HandlerResult<GraphTreeResponse> {
    let root = root
        .map(|root| resolve_issue(ctx.executor, &root))
        .transpose()?;
    let response = ctx.executor.graph().resolve_hierarchy_tree(root.as_ref())?;
    let message = count_message(response.count(), "", " nodes");
    Ok(Outcome::success_with(response, message))
}

command_group! {
    command: GraphCommands,
    storage: [HandlerStore],
    leaves: {
        "graph_deps" => GraphCommands::Deps { id, depth } => deps(id, depth) raises [RetryableConflict] -> GraphDepsTreeResponse,
        "graph_rdeps" => GraphCommands::Rdeps { id, depth } => rdeps(id, depth) raises [RetryableConflict] -> GraphDownstreamResponse,
        "graph_tree" => GraphCommands::Tree { root } => tree(root) raises [RetryableConflict] -> GraphTreeResponse,
    }
}

#[cfg(test)]
mod tests {
    use crate::dispatch::registered_output_schema;

    #[test]
    fn test_output_schema_graph_rdeps_names_downstream_envelope() {
        let registered = registered_output_schema("graph_rdeps").unwrap();

        assert_eq!(registered.success, "GraphDownstreamResponse");
    }
}
