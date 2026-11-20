//! Typed gate requirement, evaluation and status responses and human rendering.

use super::{
    render_gate_run_status, GateEvaluateManyResponse, GateFindingsResponse, GateFlatReportResponse,
    GateRunHistoryResponse, GateRunLine, GateRunSummary, HumanRender, OutputMode,
};
use crate::domain::identity::{GateKey, GateRunId, IssueId};
use crate::domain::{GateStatus, GateVerdictOrigin};
use schemars::gen::SchemaGenerator;
use schemars::schema::Schema;
use schemars::JsonSchema;
use serde::{Serialize, Serializer};
use std::fmt::Write;

#[derive(Serialize, JsonSchema)]
pub struct GateAddResponse {
    issue_id: String,
    added: Vec<GateKey>,
    already_exist: Vec<GateKey>,
    message: String,
}

impl GateAddResponse {
    pub fn new(issue_id: String, added: Vec<GateKey>, already_exist: Vec<GateKey>) -> Self {
        Self {
            message: format!("Added {} gate(s) to issue {}", added.len(), issue_id),
            issue_id,
            added,
            already_exist,
        }
    }
}

impl HumanRender for GateAddResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        let mut text = String::new();
        if !self.added.is_empty() {
            if !mode.quiet {
                let _ = writeln!(text, "{}:", self.message);
            }
            for key in &self.added {
                let _ = writeln!(text, "  • {key}");
            }
        }
        if !self.already_exist.is_empty() {
            let _ = writeln!(
                text,
                "Already required ({} gate(s)):",
                self.already_exist.len()
            );
            for key in &self.already_exist {
                let _ = writeln!(text, "  • {key}");
            }
        }
        text
    }
}

const PASS_VERDICT: &str = "pass";

/// One line per non-quiet message.
fn render_line(message: &str, mode: OutputMode) -> String {
    if mode.quiet {
        String::new()
    } else {
        format!("{message}\n")
    }
}

/// Response of `jit gate evaluate`: the gate passed.
#[derive(Serialize, JsonSchema)]
pub struct GateEvaluateResponse {
    issue_id: String,
    key: GateKey,
    status: GateStatus,
    verdict: &'static str,
    message: String,
}

impl GateEvaluateResponse {
    pub fn new(issue_id: String, key: GateKey) -> Self {
        Self {
            message: render_gate_run_status(GateRunLine::Passed, &key, &issue_id),
            issue_id,
            key,
            status: GateStatus::Passed,
            verdict: PASS_VERDICT,
        }
    }
}

impl HumanRender for GateEvaluateResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        render_line(&self.message, mode)
    }
}

/// One passed gate of `jit gate evaluate-all`.
#[derive(Serialize, JsonSchema)]
pub struct GatePassedEntry {
    key: GateKey,
    status: GateStatus,
    verdict: &'static str,
}

/// Response of `jit gate evaluate-all`: every required gate passed, in order.
#[derive(Serialize, JsonSchema)]
pub struct GateEvaluateAllResponse {
    issue_id: String,
    status: GateStatus,
    verdict: &'static str,
    gates: Vec<GatePassedEntry>,
    message: String,
}

impl GateEvaluateAllResponse {
    pub fn new(issue_id: String, keys: Vec<GateKey>) -> Self {
        Self {
            message: format!(
                "Passed {} required gate(s) for issue {issue_id}",
                keys.len()
            ),
            issue_id,
            status: GateStatus::Passed,
            verdict: PASS_VERDICT,
            gates: keys
                .into_iter()
                .map(|key| GatePassedEntry {
                    key,
                    status: GateStatus::Passed,
                    verdict: PASS_VERDICT,
                })
                .collect(),
        }
    }
}

impl HumanRender for GateEvaluateAllResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        if self.gates.is_empty() {
            return render_line(
                &format!("No required gates for issue {}", self.issue_id),
                mode,
            );
        }
        self.gates
            .iter()
            .map(|gate| {
                render_line(
                    &render_gate_run_status(GateRunLine::Passed, &gate.key, &self.issue_id),
                    mode,
                )
            })
            .collect()
    }
}

impl HumanRender for GateEvaluateManyResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        self.items
            .iter()
            .map(|result| match &result.error {
                None => render_line(
                    &render_gate_run_status(
                        GateRunLine::Passed,
                        &result.key,
                        result.target.as_str(),
                    ),
                    mode,
                ),
                Some(error) => format!(
                    "Failed gate '{}' for issue {}: {}\n",
                    result.key,
                    result.target.as_str(),
                    error["message"].as_str().unwrap_or_default()
                ),
            })
            .collect()
    }
}

/// Response of `jit gate fail`: the gate was recorded as failed.
#[derive(Serialize, JsonSchema)]
pub struct GateFailResponse {
    issue_id: String,
    key: GateKey,
    status: GateStatus,
    message: String,
}

impl GateFailResponse {
    pub fn new(issue_id: String, key: GateKey) -> Self {
        Self {
            message: format!("Failed gate '{key}' for issue {issue_id}"),
            issue_id,
            key,
            status: GateStatus::Failed,
        }
    }
}

impl HumanRender for GateFailResponse {
    fn render_human(&self, mode: OutputMode) -> String {
        render_line(&self.message, mode)
    }
}

/// A response beside the issue its human rendering names; it serializes and
/// publishes its schema as `T`.
pub struct ForIssue<T> {
    pub issue_id: IssueId,
    pub response: T,
}

impl<T: Serialize> Serialize for ForIssue<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.response.serialize(serializer)
    }
}

impl<T: JsonSchema> JsonSchema for ForIssue<T> {
    fn schema_name() -> String {
        T::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        T::json_schema(generator)
    }
}

/// Payload of `jit gate status` when the selected gate has no recorded run.
#[derive(Serialize, JsonSchema)]
pub struct GateNeverRun {
    pub key: GateKey,
    pub issue_id: IssueId,
}

impl GateNeverRun {
    /// The one-line explanation, as the `--json` message and the human text.
    pub fn text(&self) -> String {
        render_gate_run_status(GateRunLine::NeverRun, &self.key, &self.issue_id)
    }
}

impl HumanRender for GateNeverRun {
    fn render_human(&self, _: OutputMode) -> String {
        format!("{}\n", self.text())
    }
}

/// Payload of `jit gate status` when the gate's state names a run whose record
/// is absent: the recorded verdict and that run.
#[derive(Serialize, JsonSchema)]
pub struct GateRunAbsent {
    pub key: GateKey,
    pub issue_id: IssueId,
    pub status: GateStatus,
    pub absent_run_id: GateRunId,
}

impl GateRunAbsent {
    /// The one-line explanation, as the `--json` message and the human text.
    pub fn text(&self) -> String {
        format!(
            "Gate '{}' status: {} (run {}: record absent)",
            self.key, self.status, self.absent_run_id
        )
    }
}

impl HumanRender for GateRunAbsent {
    fn render_human(&self, _: OutputMode) -> String {
        format!("{}\n", self.text())
    }
}

/// Response of `jit gate status`: the shape follows the selected view.
#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub enum GateStatusOutput {
    Latest(Box<GateRunSummary>),
    History(ForIssue<GateRunHistoryResponse>),
    Report(GateFlatReportResponse),
    Findings(GateFindingsResponse),
    NeverRun(GateNeverRun),
    Absent(GateRunAbsent),
}

impl HumanRender for GateStatusOutput {
    fn render_human(&self, mode: OutputMode) -> String {
        match self {
            Self::Latest(run) => render_run_details(run),
            Self::History(history) => history.render_human(mode),
            Self::Report(report) => report.render_human(mode),
            Self::Findings(findings) => findings.render_human(mode),
            Self::NeverRun(never_run) => never_run.render_human(mode),
            Self::Absent(absent) => absent.render_human(mode),
        }
    }
}

fn render_run_details(run: &GateRunSummary) -> String {
    let mut text = format!(
        "Gate '{}' last run: {} (exit code: {})\n",
        run.key,
        run.status,
        run.exit_code
            .map_or_else(|| "n/a".to_owned(), |code| code.to_string())
    );
    let mut line = |label: &str, value: Option<String>| {
        if let Some(value) = value {
            let _ = writeln!(text, "  {label}: {value}");
        }
    };
    line(
        "Terminated",
        run.termination.map(|termination| termination.to_string()),
    );
    line("Duration", run.duration_ms.map(|ms| format!("{ms}ms")));
    line(
        "Command",
        Some(run.command.clone()).filter(|command| !command.is_empty()),
    );
    line("Branch", run.branch.clone());
    line("Commit", run.commit.clone());
    match &run.origin {
        GateVerdictOrigin::Reused {
            source_issue,
            source_run,
        } => {
            let _ = writeln!(
                text,
                "  Verdict: taken from issue {source_issue}, run {source_run} over the same declared inputs"
            );
        }
        GateVerdictOrigin::Attested => {
            let _ = writeln!(
                text,
                "  Attested by {} at {}",
                run.by
                    .as_ref()
                    .map_or_else(|| "an unnamed attestor".to_owned(), ToString::to_string),
                run.started_at
            );
        }
        _ => {}
    }
    if let Some(findings) = &run.findings {
        let _ = writeln!(
            text,
            "  Findings: {} (verdict: {})",
            findings.findings.len(),
            or_placeholder(&findings.verdict, "unknown")
        );
    }
    for (stream, output) in [("stdout", &run.stdout), ("stderr", &run.stderr)] {
        if let Some(output) = output.as_deref().filter(|output| !output.is_empty()) {
            let _ = writeln!(
                text,
                "  {stream}:\n    {}",
                output.lines().collect::<Vec<_>>().join("\n    ")
            );
        }
    }
    text
}

fn or_placeholder<'a>(value: &'a str, placeholder: &'a str) -> &'a str {
    if value.is_empty() {
        placeholder
    } else {
        value
    }
}

impl HumanRender for ForIssue<GateRunHistoryResponse> {
    fn render_human(&self, mode: OutputMode) -> String {
        let (issue, runs) = (&self.issue_id, &self.response.items);
        let heading = match (mode.quiet, runs.is_empty()) {
            (true, _) => String::new(),
            (false, true) => format!("No matching gate runs for issue {issue}\n"),
            (false, false) => format!("Gate run history for issue {issue}:\n"),
        };
        runs.iter()
            .fold(heading, |text, run| text + &render_run_details(run))
    }
}

impl HumanRender for GateFlatReportResponse {
    fn render_human(&self, _: OutputMode) -> String {
        [&self.stdout, &self.stderr]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect()
    }
}

impl HumanRender for GateFindingsResponse {
    fn render_human(&self, _: OutputMode) -> String {
        if !self.has_findings {
            return format!(
                "{} verdict: n/a findings: 0 (no machine-readable findings block)\n",
                self.key
            );
        }
        let mut text = format!(
            "{} verdict: {} summary: {} findings: {}\n",
            self.key,
            or_placeholder(self.verdict.as_deref().unwrap_or_default(), "unknown"),
            or_placeholder(self.summary.as_deref().unwrap_or_default(), "-"),
            self.findings.len(),
        );
        for finding in &self.findings {
            let classifications = [finding.disposition.as_deref(), finding.origin.as_deref()]
                .into_iter()
                .flatten()
                .map(|value| format!(" [{value}]"))
                .collect::<String>();
            let locator = match (&finding.file, finding.line) {
                (Some(file), Some(line)) => format!(" ({file}:{line})"),
                (Some(file), None) => format!(" ({file})"),
                _ => String::new(),
            };
            // JSON encoding keeps arbitrary reference strings unambiguous.
            let references = if finding.references.is_empty() {
                String::new()
            } else {
                let encoded = serde_json::to_string(&finding.references)
                    .expect("serializing a string array cannot fail");
                format!(" references: {encoded}")
            };
            let _ = writeln!(
                text,
                "{} [{}]{classifications} {}{locator}{references}",
                or_placeholder(&finding.id, "-"),
                or_placeholder(&finding.severity, "-"),
                finding.summary
            );
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_gate_run_absent_render_human_names_the_status_and_absent_run() {
        let absent = GateRunAbsent {
            key: "tests".parse().unwrap(),
            issue_id: crate::test_utils::issue_id(1),
            status: GateStatus::Failed,
            absent_run_id: crate::test_utils::gate_run_id(1),
        };

        let text = GateStatusOutput::Absent(absent).render_human(OutputMode {
            json: false,
            quiet: false,
        });

        assert_eq!(
            text,
            format!(
                "Gate 'tests' status: {} (run {}: record absent)\n",
                GateStatus::Failed,
                crate::test_utils::gate_run_id(1)
            )
        );
    }

    mod findings_text {
        use super::super::*;
        use crate::declarations::GateStage;
        use crate::domain::gate_findings::{GateFinding, GateFindings};
        use crate::domain::{GateRunResult, GateRunStatus, GATE_RUN_SCHEMA_VERSION};

        fn render(references: Vec<String>) -> String {
            let run = GateRunResult {
                schema_version: GATE_RUN_SCHEMA_VERSION,
                run_id: crate::test_utils::gate_run_id(1),
                gate_key: "review".parse().unwrap(),
                stage: GateStage::Postcheck,
                issue_id: crate::test_utils::issue_id(7),
                commit: None,
                branch: None,
                status: GateRunStatus::Failed,
                started_at: chrono::Utc::now(),
                completed_at: None,
                duration_ms: None,
                exit_code: Some(1),
                termination: None,
                stdout: String::new(),
                stderr: String::new(),
                command: "review".to_string(),
                by: None,
                message: None,
                findings: Some(GateFindings {
                    verdict: "fail".to_string(),
                    summary: "one defect".to_string(),
                    findings: vec![GateFinding {
                        id: "F1".to_string(),
                        severity: "high".to_string(),
                        disposition: Some("blocking".to_string()),
                        origin: Some("issue-impact".to_string()),
                        summary: "unsafe write".to_string(),
                        file: Some("src/storage.rs".to_string()),
                        line: Some(12),
                        references,
                    }],
                }),
                inputs_digest: None,
                origin: crate::domain::GateVerdictOrigin::Executed,
                evaluation_stability: crate::domain::GateEvaluationStability::Stable,
            };
            GateFindingsResponse::of_run(&run).render_human(OutputMode::default())
        }

        #[test]
        fn test_render_gate_findings_text_exposes_references_exactly() {
            let rendered = render(vec![
                "@/inv/atomic-writes".to_string(),
                "checker:opaque value".to_string(),
            ]);

            assert!(
                rendered.contains(r#"references: ["@/inv/atomic-writes","checker:opaque value"]"#)
            );
        }

        #[test]
        fn test_render_gate_findings_text_json_encoding_distinguishes_collisions() {
            let comma_value = render(vec!["a, b".to_string()]);
            let two_values = render(vec!["a".to_string(), "b".to_string()]);
            let empty_value = render(vec![String::new()]);

            assert!(comma_value.contains(r#"references: ["a, b"]"#));
            assert!(two_values.contains(r#"references: ["a","b"]"#));
            assert!(empty_value.contains(r#"references: [""]"#));
            assert_ne!(comma_value, two_values);
            assert_ne!(empty_value, render(Vec::new()));
        }

        #[test]
        fn test_render_gate_findings_text_omits_empty_references() {
            assert!(!render(Vec::new()).contains("references:"));
        }
    }

    #[test]
    fn test_gate_never_run_payload_names_gate_and_issue_not_a_bare_null() {
        let never_run = GateNeverRun {
            key: "tests".parse().unwrap(),
            issue_id: crate::test_utils::issue_id(7),
        };

        let payload = serde_json::to_value(GateStatusOutput::NeverRun(never_run)).unwrap();

        assert_eq!(
            payload,
            json!({
                "key": "tests",
                "issue_id": crate::test_utils::issue_id(7).to_string(),
            })
        );
    }

    #[test]
    fn test_render_run_details_attestation_line_carries_rfc3339_started_at() {
        use crate::domain::{GateEvaluationStability, GateRunResult, GateRunStatus};
        use chrono::TimeZone;
        let started_at = chrono::Utc
            .with_ymd_and_hms(2026, 11, 4, 12, 30, 5)
            .unwrap();
        let run = GateRunResult {
            schema_version: crate::domain::GATE_RUN_SCHEMA_VERSION,
            run_id: crate::test_utils::gate_run_id(1),
            gate_key: "review".parse().unwrap(),
            stage: crate::declarations::GateStage::Postcheck,
            issue_id: crate::test_utils::issue_id(7),
            commit: None,
            branch: None,
            status: GateRunStatus::Passed,
            started_at,
            completed_at: None,
            duration_ms: None,
            exit_code: None,
            termination: None,
            stdout: String::new(),
            stderr: String::new(),
            command: String::new(),
            by: Some("human:alice".parse().unwrap()),
            message: None,
            findings: None,
            inputs_digest: None,
            origin: GateVerdictOrigin::Attested,
            evaluation_stability: GateEvaluationStability::Stable,
        };

        let text = render_run_details(&GateRunSummary::full(&run));

        assert!(text.contains(&format!(
            "  Attested by human:alice at {}\n",
            started_at.to_rfc3339()
        )));
        assert!(text.contains("at 2026-11-04T12:30:05+00:00\n"));
    }

    /// A run that jit ended at its timeout.
    fn timed_out_run(timeout_seconds: u64) -> crate::domain::GateRunResult {
        crate::domain::GateRunResult {
            status: crate::domain::GateRunStatus::Error,
            origin: GateVerdictOrigin::Executed,
            termination: Some(crate::domain::GateRunTermination::Timeout { timeout_seconds }),
            ..crate::domain::GateRunResult::attestation(
                &crate::test_utils::gate_run_id(1),
                &crate::test_utils::issue_id(7),
                &"build".parse().unwrap(),
                crate::declarations::GateStage::Postcheck,
                crate::domain::GateStatus::Failed,
                None,
            )
        }
    }

    #[test]
    fn test_render_run_details_names_the_timeout_that_ended_the_checker() {
        let text = render_run_details(&GateRunSummary::full(&timed_out_run(900)));

        let line = text
            .lines()
            .find(|line| line.contains("timeout"))
            .expect("a line states the timeout ended the checker");
        assert!(line.contains("900"), "{line}");
    }

    #[test]
    fn test_gate_run_summary_json_carries_the_termination_of_a_timed_out_run() {
        let run = timed_out_run(900);

        let json = serde_json::to_value(GateRunSummary::full(&run)).unwrap();

        let termination: crate::domain::GateRunTermination =
            serde_json::from_value(json["termination"].clone()).unwrap();
        assert_eq!(Some(termination), run.termination);
        let exited = crate::domain::GateRunResult {
            termination: None,
            ..run
        };
        let json = serde_json::to_value(GateRunSummary::full(&exited)).unwrap();
        assert!(json.get("termination").is_none());
    }
}
