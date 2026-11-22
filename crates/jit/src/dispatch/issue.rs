//! `jit issue` handlers.

use super::{count_message, resolve_issue, CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::{IssueCommands, IssueFilterArgs};
use crate::commands::bulk_update::UpdateOperations;
use crate::commands::{
    BatchDryRunOutcome, BatchIssueDef, DescriptionUpdate, IssueLocalUpdate, IssueMutation,
    ItemShowResult,
};
use crate::commands::{IssueShowResponse, IssueStatusResponse};
use crate::domain::identity::{GateKey, IssueIdPrefix, IssueSlug};
use crate::domain::{Assignee, ContentFormat, Issue, MinimalIssue, Priority, State};
use crate::errors::{InvalidArgumentError, ValidationFailedError};
use crate::output::{
    BatchCreateResponse, ErrorCode, FieldProjection, IssueBatchCreateOutput, IssueCreateResponse,
    IssueDeleteResponse, IssueLifecycleResponse, IssueListFullResponse, IssueListResponse,
    IssueListing, IssueSearchFullResponse, IssueSearchQuery, IssueSearchResponse,
    IssueSearchResults, IssueShowListResponse, IssueShowOutput, IssueShowSummaryResponse,
    IssueStatusListResponse, IssueStatusOutput, IssueUpdateOutput, IssueUpdateResponse,
};
use crate::query_engine::QueryFilter;
use crate::storage::IssueStore;
use anyhow::Context as _;

fn show_response<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    requested: &str,
) -> anyhow::Result<IssueShowResponse> {
    let issues = ctx.executor.issues();
    let id = resolve_issue(ctx.executor, requested)?;
    let issue = issues
        .show_issue(&id)
        .with_context(|| format!("Failed to load issue {id}"))?;
    issues.show_response(issue)
}

fn show<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    ids: Vec<String>,
    summary: bool,
    field: Option<String>,
    fields: Vec<String>,
) -> HandlerResult<IssueShowOutput> {
    let projecting = field.is_some() || !fields.is_empty();
    // Projection targets a single issue.
    if projecting && ids.len() > 1 {
        return Err(InvalidArgumentError::new(format!(
            "invalid arguments: --field/--fields require exactly one issue id (got {})",
            ids.len()
        ))
        .into());
    }
    let [requested] = ids.as_slice() else {
        let shown = ids
            .iter()
            .map(|id| show_response(ctx, id))
            .collect::<anyhow::Result<Vec<_>>>()?;
        return Ok(IssueShowOutput::Many(IssueShowListResponse::new(shown)).into());
    };
    // A `<issue>/<self-id>` argument addresses an item; issue ids never
    // contain '/'.
    if !projecting && !summary && requested.contains('/') {
        let item = ctx.executor.items().show_item(requested)?;
        return Ok(IssueShowOutput::Item(item).into());
    }
    let issues = ctx.executor.issues();
    let issue = issues.show_issue(&resolve_issue(ctx.executor, requested)?)?;
    if summary && ctx.mode.json && !projecting {
        let summary = IssueShowSummaryResponse::from(&issue);
        let message = format!(
            "Issue {}: {} [{}]",
            summary.short_id, summary.title, summary.state
        );
        return Ok(Outcome::success_with(
            IssueShowOutput::Summary(summary),
            message,
        ));
    }
    let shown = issues.show_response(issue)?;
    if projecting {
        let value = serde_json::to_value(&shown)?;
        let unknown = |name: &str| {
            InvalidArgumentError::new(format!(
                "invalid field: unknown field '{name}' for issue show"
            ))
        };
        let projection = match field {
            Some(name) => FieldProjection::field(&value, &name).ok_or_else(|| unknown(&name))?,
            None => FieldProjection::fields(&value, &fields).map_err(|e| unknown(&e.0))?,
        };
        return Ok(IssueShowOutput::Projection(projection).into());
    }
    let message = format!(
        "Issue {}: {} [{}]",
        shown.id.short_id(),
        shown.title,
        shown.state
    );
    Ok(Outcome::success_with(
        IssueShowOutput::Issue(Box::new(shown)),
        message,
    ))
}

/// The schema description of every [`IssueListing`] leaf.
pub(super) const ISSUE_LISTING: &str = "Default shape: lean MinimalIssue entries (id, short_id, title, state, priority) with no gate fields. With --full: complete stored issue records, whose gate list is carried under gates_required / gates_status.";

/// `jit issue list`.
fn list<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    filters: IssueFilterArgs,
    full: bool,
    closed: bool,
    strategic: bool,
    no_dependencies: bool,
    include_archived: bool,
) -> HandlerResult<IssueListing> {
    let filters = crate::domain::queries::AllFilter {
        include_archived,
        ..filters.parse()?
    };
    let issues = ctx.executor.queries().list_issues(
        filters,
        crate::commands::ListingOptions {
            closed,
            strategic,
            no_dependencies,
        },
    )?;
    let message = count_message(issues.len(), "Found ", " issue(s)");
    Ok(Outcome::success_with(
        IssueListing::new(issues, full),
        message,
    ))
}

fn search<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    query: Option<String>,
    filters: IssueFilterArgs,
    full: bool,
) -> HandlerResult<IssueSearchResults> {
    let filters = filters.parse()?;
    // A query-less search needs a filter; otherwise it would dump every issue.
    let has_filter = filters.state.is_some()
        || filters.assignee.is_some()
        || filters.priority.is_some()
        || !filters.labels.is_empty();
    if query.is_none() && !has_filter {
        return Err(InvalidArgumentError::new(
            "invalid arguments: provide a search query or at least one filter (--label/--state/--assignee/--priority)",
        )
        .into());
    }
    let issues = ctx.executor.queries().search_issues_with_filters(
        query.as_deref().unwrap_or(""),
        filters.priority,
        filters.state,
        filters.assignee,
        filters.labels,
    )?;
    let count = issues.len();
    let message = match &query {
        Some(q) => count_message(count, "Found ", &format!(" issue(s) matching '{q}'")),
        None => count_message(count, "Found ", " issue(s)"),
    };
    let echoed = IssueSearchQuery { query };
    let results = if full {
        IssueSearchResults::Full(IssueSearchFullResponse::with_extras(issues, echoed))
    } else {
        IssueSearchResults::Summary(IssueSearchResponse::with_extras(
            issues.iter().map(MinimalIssue::from).collect(),
            echoed,
        ))
    };
    Ok(Outcome::success_with(results, message))
}

fn status<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    ids: Vec<String>,
) -> HandlerResult<IssueStatusOutput> {
    let issues = ctx.executor.issues();
    let statuses = ids
        .iter()
        .map(|id| {
            issues.issue_status_response(issues.show_issue(&resolve_issue(ctx.executor, id)?)?)
        })
        .collect::<anyhow::Result<Vec<IssueStatusResponse>>>()?;
    let unpassed = statuses.iter().any(|status| {
        status
            .gates
            .iter()
            .any(|gate| gate.status != crate::domain::GateStatus::Passed)
    });
    // A single id stays a bare object, like `issue show`.
    let output = match <[IssueStatusResponse; 1]>::try_from(statuses) {
        Ok([only]) => IssueStatusOutput::One(only),
        Err(many) => IssueStatusOutput::Many(IssueStatusListResponse::new(many)),
    };
    Ok(if unpassed {
        Outcome::Verdict {
            response: output,
            code: ErrorCode::GateFailed,
        }
    } else {
        output.into()
    })
}

/// Read `--description-file` / `--append-description-file` content verbatim;
/// `-` reads stdin.
fn read_description_source(path: &str) -> anyhow::Result<String> {
    if path == "-" {
        std::io::read_to_string(std::io::stdin()).context("Failed to read description from stdin")
    } else {
        std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read description file: {path}"))
    }
}

/// The hint a creation without a slug carries.
const SLUG_HINT: &str = "no slug given: the issue's document directory is its bare short id; \
pass --slug <lowercase-kebab> (batch entry field `slug`) at creation to name it";

const SLUG_OPTION: &str = "--slug <slug>";

/// `error` with a [`MissingContainerSlugError`] restated to name `remedy`,
/// the option that supplies the missing slug; any other error unchanged.
///
/// [`MissingContainerSlugError`]: crate::domain::issue_documents::MissingContainerSlugError
fn name_slug_remedy(error: anyhow::Error, remedy: &str) -> anyhow::Error {
    match error.downcast::<crate::domain::issue_documents::MissingContainerSlugError>() {
        Ok(missing) => ValidationFailedError::new(format!("{missing}; {remedy}")).into(),
        Err(error) => error,
    }
}

fn name_update_slug_remedy(error: anyhow::Error) -> anyhow::Error {
    name_slug_remedy(
        error,
        &format!(
            "a slug is fixed at creation by `jit issue create {SLUG_OPTION}` \
             (lowercase kebab-case), and this issue was created without one"
        ),
    )
}

fn parse_gate_keys(keys: Vec<String>) -> anyhow::Result<Vec<GateKey>> {
    Ok(keys
        .iter()
        .map(|key| key.parse())
        .collect::<Result<_, _>>()?)
}

#[allow(clippy::too_many_arguments)]
fn create<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    title: String,
    description: Option<String>,
    description_file: Option<String>,
    priority: String,
    issue_type: Option<String>,
    gate: Vec<String>,
    label: Vec<String>,
    content_format: Option<String>,
    slug: Option<String>,
    force: bool,
) -> HandlerResult<IssueCreateResponse> {
    let gate = parse_gate_keys(gate)?;
    let slug = slug
        .map(|slug| {
            slug.parse::<IssueSlug>()
                .map_err(|error| InvalidArgumentError::new(error.to_string()))
        })
        .transpose()?;
    let priority = priority.parse::<Priority>()?;
    let content_format = content_format
        .map(|format| format.parse::<ContentFormat>())
        .transpose()?;
    let description = match (description, description_file) {
        (Some(text), _) => text,
        (None, Some(path)) => read_description_source(&path)
            .map_err(|error| InvalidArgumentError::new(format!("{error:#}")))?,
        (None, None) => String::new(),
    };
    let creation = ctx
        .executor
        .issues()
        .create_issue(
            title,
            description,
            priority,
            gate,
            label,
            content_format,
            issue_type,
            slug,
            force,
        )
        .map_err(|error| {
            name_slug_remedy(
                error,
                &format!("supply one with {SLUG_OPTION} (lowercase kebab-case)"),
            )
        })?;
    let issue = creation.issue;
    let message = format!("Created issue {} - {}", issue.short_id(), issue.title);
    let hint = issue.slug.is_none().then(|| SLUG_HINT.to_string());
    // A new issue has no dependencies and no gate runs.
    let response = IssueCreateResponse {
        issue: IssueShowResponse::from_issue(issue, vec![], &[]),
        findings: creation.findings,
        hint,
    };
    Ok(Outcome::success_with(response, message))
}

fn batch_create<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    from_json: std::path::PathBuf,
    dry_run: bool,
) -> HandlerResult<IssueBatchCreateOutput> {
    let contents = std::fs::read_to_string(&from_json)
        .with_context(|| format!("Failed to read batch file {}", from_json.display()))?;
    let defs: Vec<BatchIssueDef> = serde_json::from_str(&contents).map_err(|error| {
        let message = format!(
            "Failed to parse batch file {} as a JSON array of issue definitions: {error}",
            from_json.display()
        );
        anyhow::Error::new(error).context(message)
    })?;
    let issues = ctx.executor.issues();
    if dry_run {
        let outcome: BatchDryRunOutcome = issues.validate_batch_from_json(&defs)?;
        return Ok(IssueBatchCreateOutput::DryRun(outcome).into());
    }
    let slugless = defs.iter().any(|def| def.slug.is_none());
    let created = BatchCreateResponse::from(issues.batch_create_from_json(defs)?)
        .with_hint(slugless.then(|| SLUG_HINT.to_string()));
    let message = format!("Created {} issue(s)", created.ids.len());
    Ok(Outcome::success_with(
        IssueBatchCreateOutput::Created(created),
        message,
    ))
}

/// The guards of `--filter` batch mode, which applies only fields shared by
/// every matched issue.
fn check_update_selection(
    id: Option<&String>,
    filter: Option<&String>,
    per_issue: &[(bool, &str)],
) -> anyhow::Result<()> {
    let refusal = match (id, filter) {
        (None, None) => Some("Must specify either issue ID or --filter for batch mode"),
        (Some(_), Some(_)) => Some("Cannot specify both ID and --filter (mutually exclusive)"),
        (None, Some(_)) => per_issue
            .iter()
            .find_map(|(given, refusal)| given.then_some(*refusal)),
        (Some(_), None) => None,
    };
    refusal.map_or(Ok(()), |refusal| {
        Err(InvalidArgumentError::new(refusal).into())
    })
}

#[allow(clippy::too_many_arguments)]
fn update<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: Option<String>,
    filter: Option<String>,
    title: Option<String>,
    description: Option<String>,
    description_file: Option<String>,
    append_description: Option<String>,
    append_description_file: Option<String>,
    priority: Option<String>,
    state: Option<String>,
    issue_type: Option<String>,
    label: Vec<String>,
    remove_label: Vec<String>,
    add_gate: Vec<String>,
    remove_gate: Vec<String>,
    assignee: Option<String>,
    unassign: bool,
    content_format: Option<String>,
    force: bool,
) -> HandlerResult<IssueUpdateOutput> {
    let add_gates = parse_gate_keys(add_gate)?;
    let remove_gates = parse_gate_keys(remove_gate)?;
    let assignee = assignee
        .map(|value| value.parse::<Assignee>())
        .transpose()?;
    let describes = description.is_some()
        || description_file.is_some()
        || append_description.is_some()
        || append_description_file.is_some();
    check_update_selection(
        id.as_ref(),
        filter.as_ref(),
        &[
            (
                content_format.is_some(),
                "--content-format is not supported with --filter (batch mode); set it per issue",
            ),
            (
                issue_type.is_some(),
                "--type is not supported with --filter (batch mode); set it per issue",
            ),
            (
                describes,
                "description flags (--description/--description-file/--append-description/--append-description-file) are not supported with --filter (batch mode); update descriptions per issue",
            ),
        ],
    )?;
    let priority = priority.map(|p| p.parse::<Priority>()).transpose()?;
    let state = state.map(|s| s.parse::<State>()).transpose()?;

    let Some(id) = id else {
        let filter = QueryFilter::parse(filter.as_deref().unwrap_or_default())?;
        let operations = UpdateOperations {
            state,
            add_labels: label,
            remove_labels: remove_label,
            assignee,
            unassign,
            priority,
            add_gates,
            remove_gates,
        };
        let result = ctx
            .executor
            .issues()
            .apply_bulk_update(&filter, &operations, force)?
            .map_errors(name_update_slug_remedy);
        let message = format!("Modified {} issue(s)", result.summary.total_modified);
        let warnings = result
            .warnings
            .iter()
            .map(|(id, warning)| format!("{}: {warning}", id.short_id()))
            .collect::<Vec<_>>();
        return Ok(
            Outcome::success_with(IssueUpdateOutput::Bulk(result), message).with_warnings(warnings),
        );
    };

    // The description flags are mutually exclusive (clap-enforced).
    let description = match (
        description,
        description_file,
        append_description,
        append_description_file,
    ) {
        (Some(text), ..) => Some(DescriptionUpdate::Replace(text)),
        (_, Some(path), ..) => Some(DescriptionUpdate::Replace(read_description_source(&path)?)),
        (_, _, Some(text), _) => Some(DescriptionUpdate::Append(text)),
        (.., Some(path)) => Some(DescriptionUpdate::Append(read_description_source(&path)?)),
        _ => None,
    };
    // Absent leaves the override unchanged; `inherit`/`default` clears it.
    let content_format = match content_format.as_deref() {
        None => None,
        Some("inherit" | "default") => Some(None),
        Some(format) => Some(Some(format.parse::<ContentFormat>()?)),
    };
    let IssueMutation { issue, warnings } = ctx
        .executor
        .issues()
        .update_issue_resolved(
            &id.parse::<IssueIdPrefix>()?,
            title,
            description,
            priority,
            state,
            label,
            remove_label,
            content_format,
            issue_type,
            IssueLocalUpdate {
                add_gates,
                remove_gates,
                assignee,
                unassign,
            },
            force,
        )
        .map_err(name_update_slug_remedy)?;
    let message = format!("Updated issue {} to {}", issue.short_id(), issue.state);
    Ok(Outcome::success_with(
        IssueUpdateOutput::One(IssueUpdateResponse::from(&issue)),
        message,
    )
    .with_warnings(warnings))
}

fn delete<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
) -> HandlerResult<IssueDeleteResponse> {
    // Deletion is refused unless the operator confirms it (jit:0daba57d).
    let allowed = std::env::var("JIT_ALLOW_DELETION").is_ok_and(|value| value == "1");
    let deletion = ctx
        .executor
        .issues()
        .delete_issue(&id.parse::<IssueIdPrefix>()?, allowed)?;
    let message = format!("Deleted issue {}", deletion.id.short_id());
    let response = IssueDeleteResponse {
        id: deletion.id,
        deleted: true,
    };
    Ok(Outcome::success_with(response, message).with_warnings(deletion.warnings))
}

/// A lifecycle mutation's outcome: `message` under `--json`, `line(id)` in
/// human mode.
fn lifecycle(
    IssueMutation { issue, warnings }: IssueMutation,
    message: impl FnOnce(&Issue) -> String,
    line: impl FnOnce(&Issue) -> String,
) -> HandlerResult<IssueLifecycleResponse> {
    let (message, line) = (message(&issue), line(&issue));
    Ok(
        Outcome::success_with(IssueLifecycleResponse::new(issue, line), message)
            .with_warnings(warnings),
    )
}

fn assignee_of(issue: &Issue) -> String {
    issue
        .assignee
        .as_ref()
        .map_or_else(|| "unknown".to_string(), ToString::to_string)
}

fn claim<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    assignee: String,
    assign_only: bool,
) -> HandlerResult<IssueLifecycleResponse> {
    let (id, assignee) = (id.parse()?, assignee.parse()?);
    let issues = ctx.executor.issues();
    if assign_only {
        return lifecycle(
            issues.assign_issue(&id, assignee)?,
            |issue| {
                format!(
                    "Assigned issue {} to {} (assign-only)",
                    issue.short_id(),
                    assignee_of(issue)
                )
            },
            |issue| format!("Assigned issue {} (assign-only)", issue.id),
        );
    }
    lifecycle(
        issues.claim_issue(&id, assignee)?,
        |issue| format!("Claimed issue {}", issue.short_id()),
        |issue| format!("Claimed issue: {}", issue.id),
    )
}

fn reject<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    reason: Option<String>,
) -> HandlerResult<IssueLifecycleResponse> {
    lifecycle(
        ctx.executor
            .issues()
            .reject_issue(&id.parse()?, reason.as_deref())?,
        |issue| format!("Rejected issue {}", issue.short_id()),
        |issue| match &reason {
            Some(reason) => format!("Rejected issue: {} (reason: {reason})", issue.id),
            None => format!("Rejected issue: {}", issue.id),
        },
    )
}

fn claim_next<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    assignee: String,
    filter: Option<String>,
) -> HandlerResult<IssueLifecycleResponse> {
    lifecycle(
        ctx.executor
            .issues()
            .claim_next(assignee.parse()?, filter)?,
        |issue| format!("Claimed issue {}", issue.short_id()),
        |issue| format!("Claimed issue: {}", issue.id),
    )
}

command_group! {
    command: IssueCommands,
    storage: [HandlerStore],
    leaves: {
        "issue_show" => IssueCommands::Show { ids, summary, field, fields } => show(ids, summary, field, fields) raises [RetryableConflict] -> IssueShowOutput
            as union [IssueShowResponse, IssueShowSummaryResponse, IssueShowListResponse, ItemShowResult, FieldProjection]
            "Single id: a bare IssueShowResponse (IssueShowSummaryResponse with --summary; the addressed item for an <issue>/<self-id> argument; the projected value with --field/--fields). Multiple ids: the {count, issues} envelope of full IssueShowResponse objects in argument order.",
        "issue_list" => IssueCommands::List { filters, full, closed, strategic, no_dependencies, include_archived } => list(filters, full, closed, strategic, no_dependencies, include_archived) raises [RetryableConflict] -> IssueListing
            as union [IssueListResponse, IssueListFullResponse]
            ISSUE_LISTING,
        "issue_search" => IssueCommands::Search { query, filters, full } => search(query, filters, full) raises [RetryableConflict] -> IssueSearchResults
            as union [IssueSearchResponse, IssueSearchFullResponse]
            "Default shape: lean MinimalIssue entries with no gate fields, plus the echoed query. With --full: complete stored issue records, whose gate list is carried under gates_required / gates_status.",
        "issue_status" => IssueCommands::Status { ids } => status(ids)
            findings GateFailed "A named issue has a required gate that is pending or failed; stdout carries the same status output as on success." -> IssueStatusOutput
            as union [IssueStatusResponse, IssueStatusListResponse]
            "Single id: a bare IssueStatusResponse. Multiple ids: the {count, issues} envelope of IssueStatusResponse objects in argument order.",
        "issue_create" => IssueCommands::Create { positional_title, title, description, description_file, priority, issue_type, gate, label, content_format, slug, force } => create(positional_title.or(title).unwrap_or_default(), description, description_file, priority, issue_type, gate, label, content_format, slug, force)
            raises [ValidationFailed] -> IssueCreateResponse,
        "issue_batch-create" => IssueCommands::BatchCreate { from_json, dry_run } => batch_create(from_json, dry_run) raises [RetryableConflict] -> IssueBatchCreateOutput
            as union [BatchCreateResponse, BatchDryRunOutcome]
            "Default shape: the ids map from each entry's symbolic key to its created issue's full id. With --dry-run: the validation result; nothing is created.",
        "issue_update" => IssueCommands::Update { id, filter, title, description, description_file, append_description, append_description_file, priority, state, issue_type, label, remove_label, add_gate, remove_gate, assignee, unassign, content_format, force } => update(id, filter, title, description, description_file, append_description, append_description_file, priority, state, issue_type, label, remove_label, add_gate, remove_gate, assignee, unassign, content_format, force)
            raises [Blocked, ValidationFailed, RetryableConflict] -> IssueUpdateOutput
            as union [IssueUpdateResponse, crate::commands::BulkUpdateResult]
            "With an issue id: the updated issue's lean confirmation. With --filter: the batch result (matched, modified, skipped and failed ids with a summary).",
        "issue_delete" => IssueCommands::Delete { id } => delete(id)
            raises [DeletionNotConfirmed] -> IssueDeleteResponse,
        "issue_claim" => IssueCommands::Claim { id, assignee, assign_only } => claim(id, assignee, assign_only)
            raises [Blocked, ValidationFailed, RetryableConflict] -> IssueLifecycleResponse,
        "issue_reject" => IssueCommands::Reject { id, reason } => reject(id, reason) -> IssueLifecycleResponse,
        "issue_claim-next" => IssueCommands::ClaimNext { assignee, filter } => claim_next(assignee, filter)
            raises [Blocked, ValidationFailed, RetryableConflict] -> IssueLifecycleResponse,
    }
}

#[cfg(test)]
mod tests {
    use crate::dispatch::registered_output_schema;

    #[test]
    fn test_issue_update_filtered_refusals_match_single_issue_errors_and_preserve_the_issue() {
        use crate::commands::test_helpers::{
            memory_executor_declaring, seed_issue, MemoryDeclarations,
        };
        use crate::domain::Priority;
        use crate::storage::{InMemoryStorage, IssueStore};
        use clap::Parser;

        let add = &["--label", "type:bundle"][..];
        let replace = &["--remove-label", "type:action", "--label", "type:bundle"][..];
        let set_type = &["--type", "bundle"][..];
        for (name, unique, stored_types, single_edit, filtered_edit, error_marker) in [
            (
                "second type",
                false,
                vec!["action"],
                add,
                add,
                Some("breakable type 'bundle'"),
            ),
            (
                "unique second type",
                true,
                vec!["action"],
                add,
                add,
                Some("namespace-unique-type"),
            ),
            (
                "label replacement",
                false,
                vec!["action"],
                replace,
                replace,
                Some("breakable type 'bundle'"),
            ),
            (
                "unique label replacement",
                true,
                vec!["action"],
                replace,
                replace,
                Some("breakable type 'bundle'"),
            ),
            (
                "type replacement",
                false,
                vec!["action"],
                set_type,
                replace,
                Some("breakable type 'bundle'"),
            ),
            (
                "unique type replacement",
                true,
                vec!["action"],
                set_type,
                replace,
                Some("breakable type 'bundle'"),
            ),
            (
                "stored slugless container, unchanged types",
                false,
                vec!["action", "bundle"],
                add,
                add,
                None,
            ),
        ] {
            let storage = InMemoryStorage::new();
            let config = format!(
                r#"[type_hierarchy]
                types = {{ bundle = 1, action = 2 }}
                [namespaces.type]
                description = "Issue type"
                unique = {unique}
                [worktree]
                enforce_leases = "off"
                "#
            );
            let executor = memory_executor_declaring(
                storage.clone(),
                MemoryDeclarations {
                    config: Some(&config),
                    templates: Some(
                        "[[template]]\nname = \"bracket\"\napplies_to = [\"bundle\"]\n\
                         [[template.nodes]]\nrole = \"work\"\ntype = \"action\"\n",
                    ),
                    gates: Some(
                        "[[gates]]\nkey = \"precheck\"\ntitle = \"Precheck\"\n\
                         description = \"\"\nstage = \"precheck\"\nmode = \"auto\"\n\
                         [gates.checker]\ntype = \"exec\"\ncommand = \"true\"\ntimeout_seconds = 10\n",
                    ),
                    ..Default::default()
                },
            );
            let mut refused = crate::test_utils::fixture_issue("Bare".into(), String::new());
            refused.labels = stored_types
                .into_iter()
                .map(crate::labels::type_label)
                .collect();
            refused.state = crate::domain::State::Ready;
            if error_marker.is_some() {
                refused.gates_required = vec!["precheck".parse().unwrap()];
            }
            let mut accepted = crate::test_utils::fixture_issue("Named".into(), String::new());
            accepted.labels = vec!["type:bundle".into()];
            accepted.slug = Some("named".parse().unwrap());
            seed_issue(&storage, refused.clone());
            seed_issue(&storage, accepted.clone());
            let ctx = crate::dispatch::CommandContext {
                executor: &executor,
                mode: crate::output::OutputMode {
                    json: true,
                    quiet: false,
                },
            };
            let run = |selection: &[&str], edit: &[&str], out: &mut Vec<u8>| {
                let cli = crate::cli::Cli::try_parse_from(
                    ["jit", "issue", "update"]
                        .into_iter()
                        .chain(selection.iter().copied())
                        .chain(["--priority", "high", "--state", "in_progress"])
                        .chain(edit.iter().copied()),
                )
                .unwrap();
                let Some(crate::cli::Commands::Issue(command)) = cli.command else {
                    unreachable!()
                };
                super::dispatch(*command, &ctx, out, &mut Vec::new())
            };
            let before = storage.repository_state().entries.clone();

            let single = run(&[refused.id.as_str()], single_edit, &mut Vec::new());
            if let Some(marker) = error_marker {
                let error = single.unwrap_err().to_string();
                assert!(error.contains(marker), "{name}: {error}");
                assert_eq!(storage.repository_state().entries, before, "{name}");
                let mut out = Vec::new();
                run(&["--filter", "priority:normal"], filtered_edit, &mut out).unwrap();
                let result: serde_json::Value = serde_json::from_slice(&out).unwrap();

                assert_eq!(
                    result["errors"],
                    serde_json::json!([[refused.id, error]]),
                    "{name}"
                );
                assert_eq!(
                    result["modified"],
                    serde_json::json!([accepted.id]),
                    "{name}"
                );
                assert_eq!(storage.load_issue(&refused.id).unwrap(), refused, "{name}");
                assert!(
                    storage
                        .read_events()
                        .unwrap()
                        .iter()
                        .all(|event| event.issue_id() != Some(&refused.id)),
                    "{name}"
                );
            } else {
                single.unwrap();
                let mut updated = storage.load_issue(&refused.id).unwrap();
                assert_eq!(updated.labels, refused.labels);
                assert!(updated.slug.is_none());
                assert_eq!(updated.priority, Priority::High);
                assert_eq!(updated.state, crate::domain::State::InProgress);
                // Replay the same accepted change through the filtered path.
                seed_issue(&storage, refused.clone());
                let mut out = Vec::new();
                run(&["--filter", "priority:normal"], filtered_edit, &mut out).unwrap();
                let result: serde_json::Value = serde_json::from_slice(&out).unwrap();
                assert_eq!(result["errors"], serde_json::json!([]));
                let filtered = storage.load_issue(&refused.id).unwrap();
                updated.updated_at = filtered.updated_at;
                assert_eq!(filtered, updated);
            }
            assert_eq!(
                storage.load_issue(&accepted.id).unwrap().priority,
                Priority::High
            );
        }
    }

    /// The exit status alone follows the named issue's required-gate
    /// readiness: stdout is the status object, carrying the gate's status, in
    /// every case.
    #[test]
    fn test_dispatch_status_exits_gate_failed_unless_every_required_gate_passed() {
        use crate::cli::IssueCommands;
        use crate::commands::test_helpers::{memory_executor, seed_issue, ExecutorTestAccess};
        use crate::dispatch::CommandContext;
        use crate::domain::{GateState, GateStatus};
        use crate::output::{ErrorCode, OutputMode};
        use crate::storage::InMemoryStorage;

        for (status, failing) in [
            (None, true),
            (Some(GateStatus::Failed), true),
            (Some(GateStatus::Passed), false),
        ] {
            let executor = memory_executor(InMemoryStorage::new());
            crate::test_harness::seed_memory_gate_keys(
                executor.storage(),
                &["tests".parse().unwrap()],
            );
            let mut issue = crate::test_utils::fixture_issue("Gated".into(), String::new());
            issue.gates_required = vec!["tests".parse().unwrap()];
            issue.gates_status = status
                .map(|status| {
                    (
                        "tests".parse().unwrap(),
                        GateState {
                            status,
                            updated_by: None,
                            updated_at: chrono::DateTime::default(),
                            run_id: None,
                        },
                    )
                })
                .into_iter()
                .collect();
            let id = issue.id.to_string();
            seed_issue(executor.storage(), issue);
            let ctx = CommandContext {
                executor: &executor,
                mode: OutputMode {
                    json: true,
                    quiet: false,
                },
            };
            let mut out = Vec::new();

            let exit = super::dispatch(
                IssueCommands::Status { ids: vec![id] },
                &ctx,
                &mut out,
                &mut Vec::new(),
            )
            .unwrap();

            let expected = if failing {
                ErrorCode::GateFailed.exit_code().into()
            } else {
                crate::output::ExitCode::Success.into()
            };
            assert_eq!(exit, expected, "{status:?}");
            let printed: serde_json::Value = serde_json::from_slice(&out).unwrap();
            let shown = status.unwrap_or(GateStatus::Pending);
            assert_eq!(printed["gates"][0]["status"], shown.as_str(), "{printed}");
        }
    }

    fn run_update(
        h: &crate::test_harness::TestHarness,
        id: &str,
        options: &[&str],
    ) -> anyhow::Result<crate::output::RunStatus> {
        use clap::Parser;
        let argv = ["jit", "issue", "update", id]
            .into_iter()
            .chain(options.iter().copied());
        let cli = crate::cli::Cli::try_parse_from(argv).unwrap();
        let Some(crate::cli::Commands::Issue(command)) = cli.command else {
            unreachable!()
        };
        let ctx = crate::dispatch::CommandContext {
            executor: &h.executor,
            mode: Default::default(),
        };
        super::dispatch(*command, &ctx, &mut Vec::new(), &mut Vec::new())
    }

    #[test]
    fn test_issue_update_assignee_set_and_clear_reuse_assignment_events() {
        use crate::domain::EventBody;
        use crate::storage::IssueStore;
        let h = crate::test_harness::TestHarness::new();
        let id = h.create_ready_issue("Task");
        let before = h.storage.read_events().unwrap().len();
        run_update(&h, id.as_str(), &["--assignee", "agent:worker"]).unwrap();
        assert_eq!(
            h.get_issue(&id).assignee,
            Some("agent:worker".parse().unwrap())
        );
        run_update(&h, id.as_str(), &["--unassign"]).unwrap();
        assert!(h.get_issue(&id).assignee.is_none());
        let events = h.storage.read_events().unwrap();
        let assignment = events[before..]
            .iter()
            .filter_map(|event| match event.body() {
                EventBody::IssueClaimed { issue_id, assignee } if issue_id == &id => {
                    Some(assignee.to_string())
                }
                EventBody::IssueUpdated {
                    issue_id,
                    updated_by,
                    fields,
                } if issue_id == &id && fields.iter().any(|field| field == "assignee") => {
                    Some(updated_by.clone())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(assignment, ["agent:worker", "issue-unassign"]);
    }

    #[test]
    fn test_issue_update_rejects_malformed_assignee_without_mutation() {
        use crate::storage::IssueStore;
        let h = crate::test_harness::TestHarness::new();
        let id = h.create_ready_issue("Task");
        let before = h.get_issue(&id);
        let events = h.storage.read_events().unwrap();
        assert!(run_update(&h, id.as_str(), &["--assignee", "invalid"]).is_err());
        assert_eq!(h.get_issue(&id), before);
        assert_eq!(h.storage.read_events().unwrap(), events);
    }

    #[test]
    fn test_registered_output_schema_types_every_issue_leaf_and_unions_the_multi_shape_ones() {
        for (path, union) in [
            ("issue_show", true),
            ("issue_list", true),
            ("issue_search", true),
            ("issue_status", true),
            ("issue_create", false),
            ("issue_batch-create", true),
            ("issue_update", true),
            ("issue_delete", false),
            ("issue_claim", false),
            ("issue_reject", false),
            ("issue_claim-next", false),
        ] {
            let schema = registered_output_schema(path)
                .unwrap()
                .success_schema
                .unwrap();
            assert_eq!(schema.get("oneOf").is_some(), union, "{path}");
        }
    }
}
