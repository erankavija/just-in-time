//! Gate requirements, status and evaluation.

use super::{
    count_message, resolve_gate_key, resolve_gate_key_for, resolve_issue, CommandContext,
    HandlerResult, HandlerStore, Outcome,
};
use crate::cli::GateCommands;
use crate::commands::GateStatusArgumentsTransposedError;
use crate::commands::NamedGateRun;
use crate::domain::identity::{GateKey, GateRunId, IssueId};
use crate::domain::{GateRunStatus, GateStatus};
use crate::errors::InvalidArgumentError;
use crate::output::gate::{
    ForIssue, GateAddResponse, GateEvaluateResponse, GateFailResponse, GateNeverRun, GateRunAbsent,
    GateStatusOutput,
};
use crate::output::{
    GateFindingsResponse, GateFlatReportResponse, GateRunHistoryResponse, GateRunSummary,
};
use std::str::FromStr;

fn add<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    gate_keys: Vec<String>,
) -> HandlerResult<GateAddResponse> {
    let keys = gate_keys
        .into_iter()
        .map(|key| key.parse())
        .collect::<Result<Vec<GateKey>, _>>()?;
    let full_id = resolve_issue(ctx.executor, &id)?;
    let (result, warnings) = ctx.executor.gates().add_gates(&full_id, &keys)?;
    Ok(
        Outcome::from(GateAddResponse::new(id, result.added, result.already_exist))
            .with_warnings(warnings),
    )
}

/// The last `tail` lines of `text`, or all of it without `--tail`.
fn tail_lines(text: &str, tail: Option<usize>) -> String {
    tail.map_or_else(
        || text.to_owned(),
        |n| {
            let lines: Vec<&str> = text.lines().collect();
            lines[lines.len().saturating_sub(n)..].join("\n")
        },
    )
}

/// `id` resolved to an issue; a gate key in its place with an issue in the
/// gate position is reported as transposed.
fn resolve_status_issue<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: &str,
    gate_key: &str,
) -> anyhow::Result<IssueId> {
    resolve_issue(ctx.executor, id).map_err(|error| {
        if ctx
            .executor
            .gates()
            .are_gate_status_arguments_transposed(id, gate_key)
        {
            GateStatusArgumentsTransposedError {
                issue: gate_key.to_owned(),
                gate_key: id.to_owned(),
            }
            .into()
        } else {
            error
        }
    })
}

fn never_run(key: GateKey, issue_id: IssueId) -> Outcome<GateStatusOutput> {
    let never_run = GateNeverRun { key, issue_id };
    let message = never_run.text();
    Outcome::success_with(GateStatusOutput::NeverRun(never_run), message)
}

fn absent_run(
    key: GateKey,
    issue_id: IssueId,
    status: GateStatus,
    absent_run_id: GateRunId,
) -> Outcome<GateStatusOutput> {
    let absent = GateRunAbsent {
        key,
        issue_id,
        status,
        absent_run_id,
    };
    let message = absent.text();
    Outcome::success_with(GateStatusOutput::Absent(absent), message)
}

#[allow(clippy::too_many_arguments)]
fn gate_status<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    gate_key: Option<String>,
    gate_flag: Option<String>,
    all: bool,
    limit: Option<usize>,
    status: Option<String>,
    stdout: bool,
    stderr: bool,
    tail: Option<usize>,
    findings: bool,
) -> HandlerResult<GateStatusOutput> {
    let history = all || limit.is_some();
    let flat = stdout || stderr || tail.is_some();
    if [history, flat, findings]
        .into_iter()
        .filter(|on| *on)
        .count()
        > 1
    {
        return Err(InvalidArgumentError::new(
            "history (--all/--limit), flat-output (--stdout/--stderr/--tail), and findings \
             (--findings) views are mutually exclusive.",
        )
        .into());
    }
    if status.is_some() && !history {
        return Err(InvalidArgumentError::new(
            "--status only applies to the history view; pass --all or --limit.",
        )
        .into());
    }
    let gates = ctx.executor.gates();
    if history {
        let filter = match (gate_key, gate_flag) {
            (None, None) => None,
            (positional, flag) => Some(resolve_gate_key_for(positional, flag, "gate status")?),
        };
        let wanted = status
            .map(|value| {
                let value = value.to_ascii_lowercase();
                GateRunStatus::from_str(&value).map_err(|_| {
                    InvalidArgumentError::new(format!(
                        "unknown --status value '{value}'; expected one of: {}.",
                        GateRunStatus::ALL.map(GateRunStatus::as_str).join(", ")
                    ))
                })
            })
            .transpose()?;
        let issue_id = resolve_issue(ctx.executor, &id)?;
        let runs = gates
            .list_gate_runs(&issue_id, filter.as_ref())?
            .into_iter()
            .filter(|run| wanted.is_none_or(|status| run.status == status))
            .take(limit.unwrap_or(usize::MAX))
            .map(|run| GateRunSummary::full(&run))
            .collect::<Vec<_>>();
        let message = count_message(
            runs.len(),
            "",
            &format!(" gate run(s) listed for issue {issue_id}"),
        );
        let history = GateStatusOutput::History(ForIssue {
            issue_id,
            response: GateRunHistoryResponse::new(runs),
        });
        return Ok(Outcome::success_with(history, message));
    }
    if findings || flat {
        let key = resolve_gate_key_for(gate_key, gate_flag, "gate status")?;
        let issue_id = resolve_issue(ctx.executor, &id)?;
        return Ok(match gates.get_last_gate_run(&issue_id, &key)? {
            None => never_run(key, issue_id),
            Some(NamedGateRun::Absent { run_id, status }) => {
                absent_run(key, issue_id, status, run_id)
            }
            Some(NamedGateRun::Recorded(run)) if findings => {
                GateStatusOutput::Findings(GateFindingsResponse::of_run(&run)).into()
            }
            // `--stderr` alone shows only stderr; the tail-only form includes stdout.
            Some(NamedGateRun::Recorded(run)) => GateStatusOutput::Report(GateFlatReportResponse {
                key,
                run_id: run.run_id.clone(),
                stdout: (stdout || !stderr).then(|| tail_lines(&run.stdout, tail)),
                stderr: stderr.then(|| tail_lines(&run.stderr, tail)),
            })
            .into(),
        });
    }
    let key = resolve_gate_key(gate_key, gate_flag, "gate status")?;
    let issue_id = resolve_status_issue(ctx, &id, &key)?;
    let key: GateKey = key.parse()?;
    Ok(match gates.get_last_gate_run(&issue_id, &key)? {
        None => never_run(key, issue_id),
        Some(NamedGateRun::Absent { run_id, status }) => absent_run(key, issue_id, status, run_id),
        Some(NamedGateRun::Recorded(run)) => {
            let message = format!("Gate '{key}': {}", run.status);
            Outcome::success_with(
                GateStatusOutput::Latest(Box::new(GateRunSummary::full(&run))),
                message,
            )
        }
    })
}

fn evaluate<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    gate_key: Option<String>,
    gate_flag: Option<String>,
    by: Option<String>,
    force: bool,
) -> HandlerResult<GateEvaluateResponse> {
    let key = resolve_gate_key_for(gate_key, gate_flag, "gate evaluate")?;
    let full_id = resolve_issue(ctx.executor, &id)?;
    let outcome = ctx.executor.gates().pass_gate(&full_id, &key, by, force)?;
    Ok(Outcome::from(GateEvaluateResponse::new(id, key)).with_warnings(outcome.warnings))
}

fn fail<S: HandlerStore>(
    ctx: &CommandContext<'_, S>,
    id: String,
    gate_key: String,
    by: Option<String>,
) -> HandlerResult<GateFailResponse> {
    let key = gate_key.parse()?;
    let full_id = resolve_issue(ctx.executor, &id)?;
    let warnings = ctx.executor.gates().fail_gate(&full_id, &key, by)?;
    Ok(Outcome::from(GateFailResponse::new(id, key)).with_warnings(warnings))
}

command_group! {
    command: GateCommands,
    storage: [HandlerStore],
    leaves: {
        "gate_add" => GateCommands::Add { id, gate_keys } => add(id, gate_keys) -> GateAddResponse,
        "gate_status" => GateCommands::Status { id, gate_key, gate_flag, all, limit, status, stdout, stderr, tail, findings } => gate_status(id, gate_key, gate_flag, all, limit, status, stdout, stderr, tail, findings) -> GateStatusOutput
            as union [GateRunSummary, GateRunHistoryResponse, GateFlatReportResponse, GateFindingsResponse, GateNeverRun, GateRunAbsent]
            "Default shape: the gate's latest run. With --all or --limit: the count-wrapped run history. With --stdout, --stderr or --tail: the stored report text. With --findings: the structured findings and verdict. GateNeverRun when the selected gate has not run. GateRunAbsent when its state names a run whose record is absent.",
        "gate_evaluate" => GateCommands::Evaluate { id, gate_key, gate_flag, by, force } => evaluate(id, gate_key, gate_flag, by, force)
            raises [GateFailed, Blocked, ValidationFailed, RetryableConflict] -> GateEvaluateResponse,
        "gate_fail" => GateCommands::Fail { id, gate_key, by } => fail(id, gate_key, by) -> GateFailResponse,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::test_helpers::{
        memory_executor, seed_gate_registry, seed_issue, ExecutorTestAccess,
    };
    use crate::commands::CommandExecutor;
    use crate::declarations::{GateDefinition as Declared, GateMode, GateStage};
    use crate::domain::State;
    use crate::output::failure::classify;
    use crate::output::{ErrorCode, ExitCode, OutputMode, RunStatus};
    use crate::schema::OutputSchema;
    use crate::storage::InMemoryStorage;
    use std::collections::HashMap;

    /// An executor whose one issue requires the manual gate `tests`; returns the issue id.
    fn requiring_manual_gate() -> (CommandExecutor<InMemoryStorage>, String) {
        requiring_manual_gate_in(InMemoryStorage::new(), State::Backlog)
    }

    /// [`requiring_manual_gate`] over `storage`, with the issue in `state`.
    fn requiring_manual_gate_in(
        storage: InMemoryStorage,
        state: State,
    ) -> (CommandExecutor<InMemoryStorage>, String) {
        let executor = memory_executor(storage);
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        let key: GateKey = "tests".parse().unwrap();
        registry.gates.insert(
            key.clone(),
            Declared {
                version: 1,
                key: key.clone(),
                title: "Tests".to_owned(),
                description: String::new(),
                stage: GateStage::Postcheck,
                mode: GateMode::Manual,
                checker: None,
                inputs: None,
                priority: 100,
                reserved: HashMap::new(),
            },
        );
        seed_gate_registry(executor.storage(), &registry);
        let mut issue = crate::test_utils::fixture_issue("Gated".to_owned(), String::new());
        issue.state = state;
        let id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor.gates().add_gate(&id, &key).unwrap();
        (executor, id.to_string())
    }

    fn run(
        executor: &CommandExecutor<InMemoryStorage>,
        command: GateCommands,
    ) -> anyhow::Result<(RunStatus, serde_json::Value)> {
        let ctx = CommandContext {
            executor,
            mode: OutputMode {
                json: true,
                quiet: false,
            },
        };
        let mut out = Vec::new();
        let status = dispatch(command, &ctx, &mut out, &mut Vec::new())?;
        Ok((status, serde_json::from_slice(&out).unwrap()))
    }

    fn status_args(id: &str, gate_key: Option<&str>) -> GateCommands {
        GateCommands::Status {
            id: id.to_owned(),
            gate_key: gate_key.map(str::to_owned),
            gate_flag: None,
            all: false,
            limit: None,
            status: None,
            stdout: false,
            stderr: false,
            tail: None,
            findings: false,
        }
    }

    #[test]
    fn test_dispatch_status_reports_the_recorded_verdict_and_absent_run_of_a_gate() {
        let executor = memory_executor(InMemoryStorage::new());
        crate::test_harness::seed_memory_gate_keys(executor.storage(), &["tests".parse().unwrap()]);
        let absent = crate::test_utils::gate_run_id(1);
        let issue = crate::commands::test_helpers::seed_issue_naming_absent_runs(
            executor.storage(),
            1,
            &[("tests", absent.clone())],
        );

        let (status, printed) =
            run(&executor, status_args(issue.id.as_ref(), Some("tests"))).unwrap();

        assert_eq!(status, ExitCode::Success.into(), "{printed}");
        assert_eq!(
            printed["status"],
            serde_json::to_value(issue.gates_status[&"tests".parse::<GateKey>().unwrap()].status)
                .unwrap()
        );
        assert_eq!(printed["absent_run_id"], absent.as_str());
    }

    #[test]
    fn test_dispatch_status_of_a_gate_never_run_prints_a_typed_object_with_the_explanation() {
        let (executor, id) = requiring_manual_gate();

        let (status, printed) = run(&executor, status_args(&id, Some("tests"))).unwrap();

        assert_eq!(status, ExitCode::Success.into());
        assert_eq!(printed["key"], "tests");
        assert_eq!(printed["issue_id"], id);
        assert!(printed["message"]
            .as_str()
            .unwrap()
            .contains("has not been run yet"));
    }

    #[test]
    fn test_dispatch_status_of_an_unknown_issue_fails_with_the_classifiers_code() {
        let (executor, _) = requiring_manual_gate();
        let missing = crate::test_utils::issue_id(0x99).to_string();

        let error = run(&executor, status_args(&missing, Some("tests"))).unwrap_err();

        let envelope = classify(&error);
        assert_eq!(envelope.error.code, ErrorCode::IssueNotFound);
    }

    #[test]
    fn test_dispatch_status_with_transposed_arguments_is_an_invalid_argument() {
        let (executor, id) = requiring_manual_gate();

        let error = run(&executor, status_args("tests", Some(&id))).unwrap_err();

        assert!(error.is::<GateStatusArgumentsTransposedError>());
        let envelope = classify(&error);
        assert_eq!(envelope.error.code, ErrorCode::InvalidArgument);
        assert_eq!(envelope.exit_code().code(), 2);
    }

    /// A completion a rule blocks fails `gate evaluate` under a code its
    /// registration declares.
    #[test]
    fn test_dispatch_evaluate_whose_completion_a_rule_blocks_fails_with_a_declared_code() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "[worktree]\nenforce_leases = \"off\"\n");
        storage.add_data_file(
            "rules.toml",
            r#"
[[rules]]
name = "done-needs-design"
when = { state = "done" }
severity = "error"
enforce = true
assert = { dependency-shape = { target = { type = "design" }, mode = "must" } }
"#,
        );
        let (executor, id) = requiring_manual_gate_in(storage, State::InProgress);

        let error = run(
            &executor,
            GateCommands::Evaluate {
                id,
                gate_key: Some("tests".to_owned()),
                gate_flag: None,
                by: Some("human:reviewer".to_owned()),
                force: false,
            },
        )
        .unwrap_err();

        let code = classify(&error).error.code;
        let declared = crate::dispatch::REGISTERED_GROUPS
            .iter()
            .flat_map(|group| group.leaves)
            .find(|leaf| leaf.path == "gate_evaluate")
            .unwrap()
            .raises;
        assert!(declared.contains(&code), "{code:?} not in {declared:?}");
        assert_eq!(code.exit_code(), ExitCode::ValidationFailed);
    }

    #[test]
    fn test_output_schema_gate_leaves_publish_registered_response_types() {
        for (path, expected) in [
            ("gate_add", OutputSchema::of::<GateAddResponse>()),
            ("gate_evaluate", OutputSchema::of::<GateEvaluateResponse>()),
            ("gate_fail", OutputSchema::of::<GateFailResponse>()),
        ] {
            let actual = crate::dispatch::registered_output_schema(path).unwrap();
            assert_eq!(actual.success, expected.success, "{path}");
            assert_eq!(actual.success_schema, expected.success_schema, "{path}");
        }
    }
}
