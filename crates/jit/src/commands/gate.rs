//! Quality gate operations

use super::*;
use crate::declarations::GateMode;
use crate::domain::identity::GateKey;
use crate::domain::{GateRunResult, GateRunStatus};

/// Error returned when `jit gate evaluate` runs an automated checker that does not pass.
///
/// The checker result is preserved so CLI callers can report the failed status
/// without disagreeing with the persisted `gates_status` value.
#[derive(Debug, thiserror::Error)]
#[error(
    "Gate '{gate_key}' failed for issue {issue_id}. Checker status: {status}, exit code: {exit_code:?}. Inspect details with: jit gate status {issue_id} {gate_key} (add --all for run history, --findings for structured findings)"
)]
pub struct GatePassFailed {
    /// Issue whose gate was checked.
    pub issue_id: IssueId,
    /// Gate key that failed.
    pub gate_key: GateKey,
    /// Raw checker status.
    pub status: GateRunStatus,
    /// Checker process exit code, when available.
    pub exit_code: Option<i32>,
    /// Full checker result persisted under `.jit/gate-runs/`.
    pub result: GateRunResult,
    /// Warnings gathered before running the checker.
    pub warnings: Vec<String>,
}

/// Error returned when `jit gate evaluate` targets a gate that the issue does not require.
///
/// This is an argument/lookup error raised before any checker runs: the named
/// gate is simply not in the issue's `gates_required` list. CLI callers classify
/// it as an invalid-argument condition (exit code `2`), distinct from a checker
/// failure or a runner error.
#[derive(Debug, thiserror::Error)]
#[error("Gate '{gate_key}' is not required for issue {issue_id}")]
pub struct GateNotRequiredError {
    /// Issue that was targeted.
    pub issue_id: IssueId,
    /// Gate key that is not in the issue's required set.
    pub gate_key: GateKey,
}

/// Error returned by `jit gate status` when its two positionals look swapped:
/// the first names a registered gate and the second resolves to an issue.
///
/// An invalid-argument condition (exit code `2`) whose message names the
/// canonical argument order.
#[derive(Debug)]
pub struct GateStatusArgumentsTransposedError {
    /// The issue, as written in the gate position.
    pub issue: String,
    /// The gate key, as written in the issue position.
    pub gate_key: String,
}

impl GateStatusArgumentsTransposedError {
    /// The invocation with the arguments in canonical order.
    pub fn canonical_command(&self) -> String {
        format!("jit gate status {} {}", self.issue, self.gate_key)
    }
}

impl std::fmt::Display for GateStatusArgumentsTransposedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "'{}' is a gate key and '{}' is an issue; the issue id and gate key look transposed.\n  Did you mean: {}",
            self.gate_key,
            self.issue,
            self.canonical_command()
        )
    }
}

impl std::error::Error for GateStatusArgumentsTransposedError {}

/// Error returned when `jit gate evaluate`/`pass` targets a MANUAL gate with no
/// `--by` attestor.
///
/// A manual gate has no checker to run, so its "evaluation" is a human
/// attestation — recording it without saying who attested is indistinguishable
/// from a silent, unverified pass (the exact failure mode this type closes:
/// jit:1d59070d). This is an argument/usage error (exit code `2`), raised
/// before any write happens. Automated gates are
/// unaffected — their verdict comes from the checker, not `--by`.
#[derive(Debug, thiserror::Error)]
#[error(
    "Gate '{gate_key}' is manual and requires an attestor. Record the pass with: jit gate evaluate {issue_id} {gate_key} --by <attestor>"
)]
pub struct ManualGateAttestationRequiredError {
    /// Issue whose gate was targeted.
    pub issue_id: IssueId,
    /// Manual gate key that was targeted without `--by`.
    pub gate_key: GateKey,
}

/// Outcome of a successful [`pass_gate`](GateOps::pass_gate) call.
///
/// Carries any warnings gathered along the way (e.g. lease warnings).
#[derive(Debug, Clone)]
pub struct GatePassOutcome {
    /// Warnings gathered while passing the gate (e.g. lease warnings).
    pub warnings: Vec<String>,
}

/// Per-gate entry in a [`PassAllOutcome`].
///
/// Records which gate was passed, plus any warnings gathered.
#[derive(Debug, Clone)]
pub struct GatePassAllEntry {
    /// The gate that was passed.
    pub gate_key: GateKey,
    /// Warnings gathered while passing this gate.
    pub warnings: Vec<String>,
}

/// Outcome of a successful [`pass_all_gates`](GateOps::pass_all_gates) run.
///
/// `results` holds one [`GatePassAllEntry`] per required gate, in declaration
/// order. When the issue has no required gates the list is empty (the command
/// still succeeds with exit `0`). On the first non-passing gate `pass_all_gates`
/// fails fast and returns the underlying error instead of this outcome, so a
/// `PassAllOutcome` always describes an all-green run.
#[derive(Debug, Clone)]
pub struct PassAllOutcome {
    /// Per-gate results, in `gates_required` order.
    pub results: Vec<GatePassAllEntry>,
}

/// The outcome of evaluating one gate across several issues.
pub struct GateEvaluateManyEntry {
    /// Issue identifier as supplied to the command.
    pub issue_id: IssueId,
    /// The per-issue gate result, or the error that prevented a verdict.
    pub result: Result<GatePassOutcome>,
}

/// Per-issue results from [`GateOps::pass_gate_many`].
pub struct GateEvaluateManyOutcome {
    /// Results in the same order as the requested issue identifiers.
    pub results: Vec<GateEvaluateManyEntry>,
}

/// Result of adding multiple gates
#[derive(Debug, Serialize)]
pub struct GateAddResult {
    pub added: Vec<GateKey>,
    pub already_exist: Vec<GateKey>,
}

/// Result of removing multiple gates
#[derive(Debug, Serialize)]
pub struct GateRemoveResult {
    pub removed: Vec<GateKey>,
    pub not_found: Vec<GateKey>,
}

/// Quality-gate operations of a [`CommandExecutor`].
pub struct GateOps<'a, S: IssueStore> {
    pub(super) exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// The quality-gate family.
    pub fn gates(&self) -> GateOps<'_, S> {
        GateOps { exec: self }
    }
}

impl<S: IssueStore> GateOps<'_, S> {
    /// Add a single gate to an issue.
    ///
    /// Returns warnings (e.g., lease warnings) if any.
    pub fn add_gate(&self, issue_id: &IssueId, gate_key: &GateKey) -> Result<Vec<String>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.add_gates(issue_id, std::slice::from_ref(gate_key))
            .map(|(_, warnings)| warnings)
    }

    /// Add multiple gates to an issue atomically.
    ///
    /// Returns (result, warnings) where warnings contains lease warnings if any.
    pub fn add_gates(
        &self,
        issue_id: &IssueId,
        gate_keys: &[GateKey],
    ) -> Result<(GateAddResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        // Validate input
        if gate_keys.is_empty() {
            return Err(anyhow!("Must provide at least one gate key"));
        }

        let outcome = self
            .exec
            .publish_captured_field_update(CapturedFieldUpdate::issue_local(
                issue_id.clone(),
                super::issue::IssueLocalUpdate {
                    add_gates: gate_keys.to_vec(),
                    ..Default::default()
                },
            ))?;
        let Some(CapturedIssueMutationOutcome::GatesAdded {
            added,
            already_exist,
        }) = outcome.local_outcomes.into_iter().next()
        else {
            return Err(anyhow!("unexpected result from captured gate addition"));
        };

        Ok((
            GateAddResult {
                added,
                already_exist,
            },
            outcome.warnings,
        ))
    }

    /// Remove multiple gates from an issue.
    ///
    /// Returns (result, warnings) where warnings contains lease warnings if any.
    pub fn remove_gates(
        &self,
        issue_id: &IssueId,
        gate_keys: &[GateKey],
    ) -> Result<(GateRemoveResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        // Validate input
        if gate_keys.is_empty() {
            return Err(anyhow!("Must provide at least one gate key"));
        }

        let outcome = self
            .exec
            .publish_captured_field_update(CapturedFieldUpdate::issue_local(
                issue_id.clone(),
                super::issue::IssueLocalUpdate {
                    remove_gates: gate_keys.to_vec(),
                    ..Default::default()
                },
            ))?;
        let Some(CapturedIssueMutationOutcome::GatesRemoved { removed, not_found }) =
            outcome.local_outcomes.into_iter().next()
        else {
            return Err(anyhow!("unexpected result from captured gate removal"));
        };

        Ok((GateRemoveResult { removed, not_found }, outcome.warnings))
    }

    /// Mark a gate as passed, then complete the issue if that cleared the last
    /// unpassed gate of a gated issue.
    ///
    /// Returns a [`GatePassOutcome`] carrying any warnings (e.g. lease warnings).
    pub fn pass_gate(
        &self,
        issue_id: &IssueId,
        gate_key: &GateKey,
        by: Option<String>,
        force: bool,
    ) -> Result<GatePassOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let outcome = self.record_gate_pass(issue_id, gate_key, by, force)?;
        self.exec.auto_transition_to_done(issue_id)?;
        Ok(outcome)
    }

    /// Record a gate's pass without advancing the issue.
    ///
    /// For an automated gate this runs the checker; for a manual gate it records
    /// the attestation. A gate declaring inputs a prior run's verdict already
    /// covers reuses that verdict ([`check_gate`](GateOps::check_gate)); `force`
    /// refuses reuse and executes. Manual attestations are always recorded as
    /// fresh evidence.
    fn record_gate_pass(
        &self,
        issue_id: &IssueId,
        gate_key: &GateKey,
        by: Option<String>,
        force: bool,
    ) -> Result<GatePassOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.checker_repo_root()?;
        // Validate the actor through the one `Assignee` path before it is stored
        // on the gate state.
        let by = by
            .map(|s| s.parse::<crate::domain::Assignee>())
            .transpose()?;
        let full_id = issue_id.clone();
        let issue = self.exec.storage.load_issue(&full_id)?;

        if !issue.gates_required.contains(gate_key) {
            return Err(GateNotRequiredError {
                issue_id: full_id,
                gate_key: gate_key.clone(),
            }
            .into());
        }

        let declarations = self.exec.captured_declarations()?;
        let gate = declarations
            .gates()
            .gates
            .get(gate_key)
            .ok_or_else(|| crate::storage::GateNotFoundError::single(gate_key))?;

        // Check if gate is automated - if so, run the checker instead
        if gate.mode == GateMode::Auto {
            // Smart behavior: auto-run the checker. `force` is the explicit
            // re-run request, so it also refuses a verdict recorded by an
            // earlier run over the same declared inputs.
            let source = if force {
                crate::commands::VerdictSource::Execute
            } else {
                crate::commands::VerdictSource::ReuseUnchangedInputs
            };
            let (result, mut warnings) = self.check_gate_with(&full_id, gate_key, source)?;
            if result.status != GateRunStatus::Passed {
                return Err(GatePassFailed {
                    issue_id: full_id,
                    gate_key: gate_key.clone(),
                    status: result.status,
                    exit_code: result.exit_code,
                    result,
                    warnings,
                }
                .into());
            }
            if let Some(message) = result.message {
                warnings.push(message);
            }
            return Ok(GatePassOutcome { warnings });
        }

        // Manual gate: a pass must be attributable (jit:1d59070d REQ-03). A
        // manual gate has no checker to run, so evaluating it bare would
        // silently record a pass with no evidence of who attested. Require
        // --by before writing anything.
        let Some(by) = by else {
            return Err(ManualGateAttestationRequiredError {
                issue_id: full_id,
                gate_key: gate_key.clone(),
            }
            .into());
        };

        let warnings = self.exec.publish_captured_issue_mutation(
            full_id,
            gate_key.clone(),
            GateStatus::Passed,
            Some(by),
        )?;

        Ok(GatePassOutcome { warnings })
    }

    /// Pass every required gate for an issue in declaration order, fail-fast.
    ///
    /// Each gate is recorded via `record_gate_pass`, so
    /// automated gates inherit its verdict reuse and manual gates record fresh
    /// evidence. The issue advances only after the last gate, so a re-evaluated
    /// gate that now fails cannot follow a completion. On the FIRST gate that does
    /// not pass, the underlying error is propagated unchanged and no later gate is
    /// attempted, so the caller can map it to the right exit code (checker
    /// failure, runner error, etc.). An issue with no required gates succeeds
    /// with an empty result set.
    pub fn pass_all_gates(
        &self,
        issue_id: &IssueId,
        by: Option<String>,
        force: bool,
    ) -> Result<PassAllOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.checker_repo_root()?;
        let full_id = issue_id.clone();
        let issue = self.exec.storage.load_issue(&full_id)?;

        // Fail-fast: pass each required gate in order, stopping at the first that
        // does not pass and propagating its error unchanged. `try_fold` short-
        // circuits on the first `Err`, so later gates are never attempted.
        let results = issue.gates_required.iter().try_fold(
            Vec::with_capacity(issue.gates_required.len()),
            |mut results, gate_key| {
                let outcome = self.record_gate_pass(&full_id, gate_key, by.clone(), force)?;
                results.push(GatePassAllEntry {
                    gate_key: gate_key.clone(),
                    warnings: outcome.warnings,
                });
                Ok::<_, anyhow::Error>(results)
            },
        )?;
        self.exec.auto_transition_to_done(&full_id)?;

        Ok(PassAllOutcome { results })
    }

    /// Evaluate one gate for several issues in sequence.
    ///
    /// Each issue is passed through [`pass_gate`](Self::pass_gate), preserving
    /// its per-issue locking, verdict reuse, and run recording semantics. An
    /// error for one issue is retained in that issue's result and does not
    /// prevent later issue identifiers from being evaluated.
    pub fn pass_gate_many(
        &self,
        issue_ids: &[IssueId],
        gate_key: &GateKey,
        by: Option<String>,
        force: bool,
    ) -> GateEvaluateManyOutcome
    where
        S: crate::storage::RepositoryStateStore,
    {
        let results = issue_ids
            .iter()
            .map(|issue_id| GateEvaluateManyEntry {
                issue_id: issue_id.clone(),
                result: self.pass_gate(issue_id, gate_key, by.clone(), force),
            })
            .collect();

        GateEvaluateManyOutcome { results }
    }

    /// Mark a gate as failed.
    ///
    /// Returns warnings (e.g., lease warnings) if any.
    pub fn fail_gate(
        &self,
        issue_id: &IssueId,
        gate_key: &GateKey,
        by: Option<String>,
    ) -> Result<Vec<String>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        // Validate the actor through the one `Assignee` path before it is stored
        // on the gate state.
        let by = by
            .map(|s| s.parse::<crate::domain::Assignee>())
            .transpose()?;
        let full_id = issue_id.clone();
        let issue = self.exec.storage.load_issue(&full_id)?;

        if !issue.gates_required.contains(gate_key) {
            return Err(GateNotRequiredError {
                issue_id: full_id,
                gate_key: gate_key.clone(),
            }
            .into());
        }

        // Check if gate is automated - reject manual pass/fail
        if let Some(gate) = self
            .exec
            .captured_declarations()?
            .gates()
            .gates
            .get(gate_key)
        {
            if gate.mode == GateMode::Auto {
                return Err(anyhow!(
                    "Gate '{}' is automated and cannot be manually failed. Use 'jit gate evaluate {} {}' to run the checker.",
                    gate_key, full_id, gate_key
                ));
            }
        }

        let warnings = self.exec.publish_captured_issue_mutation(
            full_id,
            gate_key.clone(),
            GateStatus::Failed,
            by,
        )?;

        Ok(warnings)
    }

    pub fn list_gates(&self) -> Result<Vec<GateDefinition>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        Ok(self
            .exec
            .captured_declarations()?
            .gates()
            .gates
            .values()
            .cloned()
            .collect())
    }

    /// Whether `jit gate status <issue> <gate_key>` has its positionals swapped:
    /// `issue` names a registered gate and `gate_key` resolves to an issue.
    pub fn are_gate_status_arguments_transposed(&self, issue: &str, gate_key: &str) -> bool
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.list_gates()
            .is_ok_and(|gates| gates.iter().any(|gate| gate.key.as_str() == issue))
            && gate_key
                .parse::<crate::domain::identity::IssueIdPrefix>()
                .is_ok_and(|prefix| self.exec.storage.resolve_issue_id(&prefix).is_ok())
    }

    /// List all gate run results for an issue, optionally filtered by gate key.
    ///
    /// Results are sorted newest-first by `started_at`.
    pub fn list_gate_runs(
        &self,
        issue_id: &IssueId,
        gate_key_filter: Option<&GateKey>,
    ) -> Result<Vec<crate::domain::GateRunResult>> {
        let full_id = issue_id.clone();
        let mut runs = self.exec.storage.list_gate_runs_for_issue(&full_id)?;

        if let Some(key) = gate_key_filter {
            runs.retain(|r| &r.gate_key == key);
        }

        runs.sort_by_key(|run| std::cmp::Reverse(run.started_at));
        Ok(runs)
    }

    /// Load a single gate run result belonging to the issue.
    pub fn get_gate_run_result(
        &self,
        issue_id: &IssueId,
        run_id: &crate::domain::identity::GateRunId,
    ) -> Result<crate::domain::GateRunResult> {
        self.exec.storage.load_gate_run_result(issue_id, run_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::test_helpers::{seed_gate_registry, seed_issue, setup};
    use crate::declarations::GateDefinition;
    use crate::declarations::{GateChecker, GateMode, GateStage};
    use crate::domain::EventBody;
    use crate::storage::InMemoryStorage;
    use std::collections::HashMap;

    #[test]
    fn test_pass_of_automated_gate_runs_checker() {
        let executor = setup();

        // Define an automated gate that will pass
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        registry.gates.insert(
            "auto-gate".parse().unwrap(),
            GateDefinition {
                version: 1,
                key: "auto-gate".parse().unwrap(),
                title: "Automated Gate".to_string(),
                description: "Auto gate".to_string(),
                stage: GateStage::Postcheck,
                mode: GateMode::Auto,
                checker: Some(GateChecker::Exec {
                    command: "exit 0".to_string(),
                    timeout_seconds: 10,
                    working_dir: None,
                    env: HashMap::new(),
                    pass_context: false,
                    prompt: None,
                    prompt_file: None,
                }),
                priority: 100,
                reserved: HashMap::new(),
                inputs: None,
            },
        );
        seed_gate_registry(executor.storage(), &registry);

        // Create issue with the gate
        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .gates()
            .add_gate(&issue_id, &"auto-gate".parse().unwrap())
            .unwrap();

        // Smart pass should auto-run the checker
        let result = executor.gates().pass_gate(
            &issue_id,
            &"auto-gate".parse().unwrap(),
            Some("human:test".to_string()),
            false,
        );

        assert!(
            result.is_ok(),
            "Pass of automated gate should run checker and succeed"
        );

        // Verify gate is marked as passed
        let issue = executor.storage.load_issue(&issue_id).unwrap();
        assert_eq!(
            issue
                .gates_status
                .get(&"auto-gate".parse().unwrap())
                .unwrap()
                .status,
            crate::domain::GateStatus::Passed
        );
    }

    #[test]
    fn test_are_gate_status_arguments_transposed_requires_a_gate_then_an_issue() {
        let executor = setup();
        define_manual_gate(&executor, &"tests".parse().unwrap());
        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let id = issue.id.to_string();
        seed_issue(executor.storage(), issue);
        let gates = executor.gates();

        assert!(gates.are_gate_status_arguments_transposed("tests", &id));
        assert!(!gates.are_gate_status_arguments_transposed(&id, "tests"));
        assert!(!gates.are_gate_status_arguments_transposed("tests", "other"));
        assert!(!gates.are_gate_status_arguments_transposed("unknown", &id));
    }

    /// Register a simple manual gate so it can be added to issues in tests.
    fn define_manual_gate(executor: &CommandExecutor<InMemoryStorage>, key: &GateKey) {
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        registry.gates.insert(
            key.clone(),
            GateDefinition {
                version: 1,
                key: key.clone(),
                title: key.to_string(),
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
    }

    #[test]
    fn test_add_existing_gate_is_noop() {
        let executor = setup();
        define_manual_gate(&executor, &"g1".parse().unwrap());

        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);

        // Add the gate for real, then snapshot updated_at.
        let (res1, _) = executor
            .gates()
            .add_gates(&issue_id, &["g1".parse().unwrap()])
            .unwrap();
        assert_eq!(res1.added, vec!["g1".parse::<GateKey>().unwrap()]);
        let updated_after_add = executor.storage.load_issue(&issue_id).unwrap().updated_at;

        // Re-adding the same gate is a no-op: it must not bump updated_at.
        let (res2, _) = executor
            .gates()
            .add_gates(&issue_id, &["g1".parse().unwrap()])
            .unwrap();
        assert!(res2.added.is_empty());
        assert_eq!(res2.already_exist, vec!["g1".parse::<GateKey>().unwrap()]);
        assert_eq!(
            executor.storage.load_issue(&issue_id).unwrap().updated_at,
            updated_after_add,
            "re-adding an existing gate must not bump updated_at"
        );
    }

    #[test]
    fn test_remove_absent_gate_is_noop() {
        let executor = setup();
        define_manual_gate(&executor, &"g1".parse().unwrap());

        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        let updated_before = executor.storage.load_issue(&issue_id).unwrap().updated_at;

        // Removing a gate the issue does not have is a no-op.
        let (res, _) = executor
            .gates()
            .remove_gates(&issue_id, &["g1".parse().unwrap()])
            .unwrap();
        assert!(res.removed.is_empty());
        assert_eq!(res.not_found, vec!["g1".parse::<GateKey>().unwrap()]);
        assert_eq!(
            executor.storage.load_issue(&issue_id).unwrap().updated_at,
            updated_before,
            "removing an absent gate must not bump updated_at"
        );
    }

    #[test]
    fn test_pass_of_automated_gate_that_fails() {
        let executor = setup();

        // Define an automated gate that will fail
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        registry.gates.insert(
            "auto-gate".parse().unwrap(),
            GateDefinition {
                version: 1,
                key: "auto-gate".parse().unwrap(),
                title: "Automated Gate".to_string(),
                description: "Auto gate".to_string(),
                stage: GateStage::Postcheck,
                mode: GateMode::Auto,
                checker: Some(GateChecker::Exec {
                    command: "exit 1".to_string(),
                    timeout_seconds: 10,
                    working_dir: None,
                    env: HashMap::new(),
                    pass_context: false,
                    prompt: None,
                    prompt_file: None,
                }),
                priority: 100,
                reserved: HashMap::new(),
                inputs: None,
            },
        );
        seed_gate_registry(executor.storage(), &registry);

        // Create issue with the gate
        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .gates()
            .add_gate(&issue_id, &"auto-gate".parse().unwrap())
            .unwrap();

        // Smart pass runs the checker, which fails
        let result = executor.gates().pass_gate(
            &issue_id,
            &"auto-gate".parse().unwrap(),
            Some("human:test".to_string()),
            false,
        );

        assert!(
            result.is_err(),
            "Pass should fail when the automated checker fails"
        );

        // Verify gate is marked as failed (checker failed)
        let issue = executor.storage.load_issue(&issue_id).unwrap();
        assert_eq!(
            issue
                .gates_status
                .get(&"auto-gate".parse().unwrap())
                .unwrap()
                .status,
            crate::domain::GateStatus::Failed
        );
    }

    /// Pass the only manual gate of a `Gated` issue, optionally blocking a
    /// `Backlog` dependent; returns the session opens the pass took, the
    /// issue's state, and the dependent's state.
    fn pass_last_gate_of_gated_issue(with_dependent: bool) -> (usize, State, Option<State>) {
        use crate::commands::test_helpers::{memory_executor, SessionOpenCounter};

        let counter = SessionOpenCounter::new();
        let executor = memory_executor(
            InMemoryStorage::new().with_mutation_interruption_view(counter.clone()),
        );
        let key: GateKey = "review".parse().unwrap();
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        registry.gates.insert(
            key.clone(),
            GateDefinition {
                version: 1,
                key: key.clone(),
                title: "Review".to_string(),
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
        let mut gated = crate::test_utils::fixture_issue("Gated".into(), String::new());
        gated.state = State::Gated;
        gated.gates_required = vec![key.clone()];
        let gated_id = gated.id.clone();
        seed_issue(executor.storage(), gated);
        let dependent_id = with_dependent.then(|| {
            let mut dependent = crate::test_utils::fixture_issue("Dependent".into(), String::new());
            dependent.dependencies = vec![gated_id.clone()];
            let id = dependent.id.clone();
            seed_issue(executor.storage(), dependent);
            id
        });
        let opened = counter.mutation_opens();

        executor
            .gates()
            .pass_gate(&gated_id, &key, Some("human:reviewer".to_string()), false)
            .unwrap();

        (
            counter.mutation_opens() - opened,
            executor.storage.load_issue(&gated_id).unwrap().state,
            dependent_id.map(|id| executor.storage.load_issue(&id).unwrap().state),
        )
    }

    #[test]
    fn test_pass_gate_completing_an_issue_promotes_its_dependent_in_the_same_publication() {
        let (baseline, _, _) = pass_last_gate_of_gated_issue(false);
        let (sessions, state, dependent) = pass_last_gate_of_gated_issue(true);

        assert_eq!(state, State::Done);
        assert_eq!(dependent, Some(State::Ready));
        assert_eq!(
            sessions, baseline,
            "the dependent's promotion must add no session to the automatic completion"
        );
    }

    #[test]
    fn test_manual_pass_of_manual_gate_should_succeed() {
        let executor = setup();

        // Define a manual gate
        let mut registry = executor.captured_declarations().unwrap().gates().clone();
        registry.gates.insert(
            "manual-gate".parse().unwrap(),
            GateDefinition {
                version: 1,
                key: "manual-gate".parse().unwrap(),
                title: "Manual Gate".to_string(),
                description: "Manual gate".to_string(),
                stage: GateStage::Postcheck,
                mode: GateMode::Manual,
                checker: None,
                inputs: None,
                priority: 100,
                reserved: HashMap::new(),
            },
        );
        seed_gate_registry(executor.storage(), &registry);

        // Create issue with the gate
        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .gates()
            .add_gate(&issue_id, &"manual-gate".parse().unwrap())
            .unwrap();

        // Manual pass of manual gate should succeed
        let result = executor.gates().pass_gate(
            &issue_id,
            &"manual-gate".parse().unwrap(),
            Some("human:reviewer".to_string()),
            false,
        );
        assert!(result.is_ok(), "Manual pass of manual gate should succeed");

        // Verify gate is marked as passed
        let issue = executor.storage.load_issue(&issue_id).unwrap();
        assert_eq!(
            issue
                .gates_status
                .get(&"manual-gate".parse().unwrap())
                .unwrap()
                .status,
            crate::domain::GateStatus::Passed
        );
    }

    /// REQ-03 (jit:1d59070d): a bare pass_gate on a manual gate — no `by` —
    /// must not silently record a pass. A manual gate has no checker to run,
    /// so evaluating it without an attestor is indistinguishable from an
    /// unverified pass.
    #[test]
    fn test_manual_pass_of_manual_gate_without_by_fails() {
        let executor = setup();
        define_manual_gate(&executor, &"manual-gate".parse().unwrap());

        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .gates()
            .add_gate(&issue_id, &"manual-gate".parse().unwrap())
            .unwrap();

        let result =
            executor
                .gates()
                .pass_gate(&issue_id, &"manual-gate".parse().unwrap(), None, false);
        let err = result.expect_err("bare pass_gate on a manual gate must fail");
        assert!(
            err.downcast_ref::<ManualGateAttestationRequiredError>()
                .is_some(),
            "expected ManualGateAttestationRequiredError, got: {err}"
        );
        assert!(
            err.to_string().contains("--by <attestor>"),
            "error must hint the attested form: {err}"
        );

        // Nothing was written after the rejected pass: canonical gate addition
        // left the gate Pending.
        let issue = executor.storage.load_issue(&issue_id).unwrap();
        assert_eq!(
            issue.gates_status[&"manual-gate".parse().unwrap()].status,
            GateStatus::Pending,
            "a rejected bare pass must leave the gate Pending"
        );
    }

    /// Interrupt the mutation session once, at the selected moment, then let
    /// every later moment through. Shared by every gate-command durability
    /// test in this module, whatever repository state the command publishes.
    #[derive(Default)]
    struct OneFailure(std::sync::Mutex<Option<crate::storage::MutationPoint>>);

    impl crate::storage::MutationInterruptionInjector for OneFailure {
        fn check(&self, point: &crate::storage::MutationPoint) -> std::io::Result<()> {
            let mut selected = self.0.lock().unwrap();
            if selected.as_ref() == Some(point) {
                selected.take();
                return Err(std::io::Error::other("injected persistence failure"));
            }
            Ok(())
        }
    }

    /// REQ-05 (jit:7ca9a0dd): the manual attestation branch of gate evaluation
    /// publishes the attested gate status and its event as one plan through the
    /// same capture/apply path the automated branch uses, so a persistence
    /// failure reaches the caller as an error rather than a reported pass.
    #[test]
    fn test_pass_gate_manual_attestation_surfaces_persistence_failure() {
        use crate::storage::RepositoryStateStore;

        let executor = setup();
        define_manual_gate(&executor, &"manual-gate".parse().unwrap());
        let issue = crate::test_utils::fixture_issue("Test".to_string(), "Test".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .gates()
            .add_gate(&issue_id, &"manual-gate".parse().unwrap())
            .unwrap();

        // The attestation's own publication is the first this view sees: the
        // fixture above was seeded through the clean storage.
        let failures = std::sync::Arc::new(OneFailure(std::sync::Mutex::new(Some(
            crate::storage::MutationPoint::BeforeCommitCheck,
        ))));
        let injected = executor.storage().with_mutation_interruption_view(failures);
        let recovered = injected.without_mutation_interruptions();
        let layout = injected.repository_layout();
        let attesting = crate::commands::test_helpers::memory_executor(injected);

        let error = attesting
            .gates()
            .pass_gate(
                &issue_id,
                &"manual-gate".parse().unwrap(),
                Some("human:reviewer".to_string()),
                false,
            )
            .expect_err("a manual attestation whose persistence fails must not report success");
        assert!(
            format!("{error:#}").contains("injected persistence failure"),
            "the injected failure must be what surfaced: {error:#}"
        );

        drop(
            recovered
                .open_mutation_session(layout)
                .expect("recovery converges"),
        );
        assert_eq!(
            recovered.load_issue(&issue_id).unwrap().gates_status[&"manual-gate".parse().unwrap()]
                .status,
            GateStatus::Pending,
            "a failed attestation must leave no recorded pass"
        );
        assert!(
            !recovered
                .read_events()
                .unwrap()
                .iter()
                .any(|event| matches!(
                    event.body(),
                    EventBody::GatePassed { gate_key, .. } if gate_key == &"manual-gate".parse::<GateKey>().unwrap()
                )),
            "a failed attestation must log no gate-passed event"
        );
    }
}
