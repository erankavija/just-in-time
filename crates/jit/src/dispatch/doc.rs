//! `jit doc` handlers.

use super::{count_message, resolve_issue, CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::DocCommands;
use crate::commands::DocumentDirectoryResponse;
use crate::commands::{DocumentAddResult, DocumentListResult, DocumentRemoveResult};
use crate::domain::identity::IssueId;
use crate::storage::IssueStore;

fn issue<S: IssueStore>(ctx: &CommandContext<'_, S>, id: &str) -> anyhow::Result<IssueId> {
    resolve_issue(ctx.executor, id)
}

#[allow(clippy::too_many_arguments)]
fn add<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: &str,
    path: &str,
    commit: Option<&str>,
    label: Option<&str>,
    doc_type: Option<&str>,
    skip_scan: bool,
) -> HandlerResult<DocumentAddResult> {
    let (result, warnings) = ctx.executor.documents().add_document_reference(
        &issue(ctx, id)?,
        path,
        commit,
        label,
        doc_type,
        skip_scan,
    )?;
    let verb = if result.updated { "Updated" } else { "Added" };
    let message = format!("{verb} document reference on issue {}", result.issue_id);
    Ok(Outcome::success_with(result, message).with_warnings(warnings))
}

fn list<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: &str,
) -> HandlerResult<DocumentListResult> {
    let result = ctx
        .executor
        .documents()
        .list_document_references(&issue(ctx, id)?)?;
    let message = count_message(result.count(), "", " document(s) attached");
    Ok(Outcome::success_with(result, message))
}

fn remove<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: &str,
    path: &str,
) -> HandlerResult<DocumentRemoveResult> {
    let (result, warnings) = ctx
        .executor
        .documents()
        .remove_document_reference(&issue(ctx, id)?, path)?;
    let message = format!(
        "Removed document reference {} from issue {}",
        result.path, result.issue_id
    );
    Ok(Outcome::success_with(result, message).with_warnings(warnings))
}

fn dir<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: &str,
) -> HandlerResult<DocumentDirectoryResponse> {
    let directory = ctx
        .executor
        .documents()
        .resolve_issue_document_directory(&issue(ctx, id)?)?;
    Ok(directory.into())
}

command_group! {
    command: DocCommands,
    storage: [HandlerStore],
    leaves: {
        "doc_add" => DocCommands::Add { id, path, commit, label, doc_type, skip_scan }
            => add(&id, &path, commit.as_deref(), label.as_deref(), doc_type.as_deref(), skip_scan)
            -> DocumentAddResult,
        "doc_list" => DocCommands::List { id } => list(&id) raises [RetryableConflict] -> DocumentListResult,
        "doc_remove" => DocCommands::Remove { id, path } => remove(&id, &path) -> DocumentRemoveResult,
        "doc_dir" => DocCommands::Dir { id } => dir(&id) raises [RetryableConflict] -> DocumentDirectoryResponse,
    }
}
