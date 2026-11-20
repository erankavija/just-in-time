//! `jit query` and `jit status` handlers.

use super::issue::ISSUE_LISTING;
use super::{count_message, CommandContext, HandlerResult, HandlerStore, Outcome};
use crate::cli::{CountDimension, IssueFilterArgs, QueryCommands};
use crate::commands::{DivergenceResponse, StateRollup};
use crate::domain::Issue;
use crate::output::{BlockedListing, SubsetListing};
use crate::storage::IssueStore;

fn subset(issues: Vec<Issue>, full: bool) -> HandlerResult<SubsetListing> {
    let message = count_message(issues.len(), "Found ", " issue(s)");
    Ok(Outcome::success_with(
        SubsetListing::new(issues, full),
        message,
    ))
}

fn available<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    filters: IssueFilterArgs,
    full: bool,
) -> HandlerResult<SubsetListing> {
    let issues = ctx.executor.queries().query_available(filters.parse()?)?;
    subset(issues, full)
}

fn blocked<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    filters: IssueFilterArgs,
    full: bool,
) -> HandlerResult<BlockedListing> {
    let blocked = ctx
        .executor
        .queries()
        .query_blocked_filtered(filters.parse()?)?;
    let message = count_message(blocked.len(), "Found ", " issue(s)");
    Ok(Outcome::success_with(
        BlockedListing::new(&blocked, full),
        message,
    ))
}

fn count<S: IssueStore>(
    ctx: &CommandContext<'_, S>,
    by: CountDimension,
    filters: IssueFilterArgs,
    container: Option<String>,
) -> HandlerResult<StateRollup> {
    let filters = filters.parse()?;
    let container = container
        .as_deref()
        .map(|id| super::resolve_issue(ctx.executor, id))
        .transpose()?;
    let rollup = match by {
        CountDimension::State => ctx
            .executor
            .queries()
            .query_count_by_state(filters, container.as_ref())?,
    };
    let message = format!(
        "{}/{} done ({}%)",
        rollup.extras.done, rollup.extras.total, rollup.extras.percent
    );
    Ok(Outcome::success_with(rollup, message))
}

fn divergence<S: HandlerStore>(ctx: &CommandContext<'_, S>) -> HandlerResult<DivergenceResponse> {
    let report = ctx.executor.graph().detect_divergences()?;
    let message = count_message(report.count(), "", " divergence(s)");
    Ok(Outcome::success_with(report, message))
}

command_group! {
    command: QueryCommands,
    storage: [HandlerStore],
    leaves: {
        "query_available" => QueryCommands::Available { filters, full } => available(filters, full) raises [RetryableConflict] -> SubsetListing
            as union [crate::output::IssueListResponse, crate::output::IssueListFullResponse]
            ISSUE_LISTING,
        "query_blocked" => QueryCommands::Blocked { filters, full } => blocked(filters, full) raises [RetryableConflict] -> BlockedListing
            as union [crate::output::BlockedListResponse, crate::output::BlockedFullListResponse]
            "Default shape: MinimalBlockedIssue entries (lean fields plus blocked_reasons strings). With --full: BlockedIssue entries (lean fields plus structured blocked_reasons). Neither shape carries gate-list fields; a blocking gate appears only as a reason entry.",
        "query_count" => QueryCommands::Count { by, filters, container } => count(by, filters, container) raises [RetryableConflict] -> StateRollup,
        "query_divergence" => QueryCommands::Divergence => divergence() raises [RetryableConflict] -> DivergenceResponse,
    }
}

/// `jit status`.
pub mod status {
    use super::*;
    use crate::output::StatusResponse;

    fn summary<S: IssueStore>(ctx: &CommandContext<'_, S>) -> HandlerResult<StatusResponse> {
        let status = ctx.executor.validation().get_status()?;
        let message = format!(
            "{} backlog, {} ready, {} in_progress, {} done",
            status.backlog, status.ready, status.in_progress, status.done
        );
        Ok(Outcome::success_with(status.into(), message))
    }

    command_group! {
        command: (),
        storage: [IssueStore],
        leaves: {
            "status" => () => summary() raises [RetryableConflict] -> StatusResponse,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{ExitCode, OutputMode};
    use crate::test_harness::TestHarness;
    use serde_json::Value;

    #[test]
    fn test_run_available_json_carries_found_message_and_issue_list() {
        let harness = TestHarness::new();
        harness.create_ready_issue("ready one");
        let ctx = CommandContext {
            executor: &harness.executor,
            mode: OutputMode {
                json: true,
                quiet: false,
            },
        };
        let mut out = Vec::new();
        let status = dispatch(
            QueryCommands::Available {
                filters: IssueFilterArgs::default(),
                full: false,
            },
            &ctx,
            &mut out,
            &mut Vec::new(),
        );

        assert_eq!(status.unwrap(), ExitCode::Success.into());
        let printed: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(printed["message"], "Found 1 issue(s)");
        assert_eq!(printed["issues"].as_array().unwrap().len(), 1);
    }
}
