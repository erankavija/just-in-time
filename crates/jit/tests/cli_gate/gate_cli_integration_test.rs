//! Integration tests for gate CLI commands
//!
//! These tests verify the full CLI → CommandExecutor → Storage flow

use super::{add_auto_gate_issue, define_auto_gate};
use assert_cmd::prelude::*;
use jit::test_cli::JitCli;
use predicates::prelude::*;
use std::fs;

/// Look up a single gate entry from the `gates` array of an `issue show --json`
/// response by gate key. Returns `None` when the gate is not present.
fn gate_entry<'a>(issue: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    issue["gates"].as_array()?.iter().find(|g| g["key"] == key)
}

fn enable_warn_leases(temp: &JitCli) {
    let config_path = temp.root().join(".jit").join("config.toml");
    let mut config = fs::read_to_string(&config_path).unwrap();
    config.push_str("\n[worktree]\nenforce_leases = \"warn\"\n");
    fs::write(config_path, config).unwrap();
}

#[test]
fn test_gate_status_no_prior_runs_shows_not_run_message() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    // gate status before any evaluate — should say not run yet, no mutation
    temp.command(["gate", "status", &issue_id, "test-gate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("not been run").or(predicate::str::contains("no run")));

    // Confirm non-mutating: gate status should still be pending
    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let gate = gate_entry(&json, "test-gate").expect("test-gate in gates array");
    assert_eq!(gate["status"], "pending", "Expected pending, got: {gate}");
    assert!(
        gate["last_run_at"].is_null(),
        "last_run_at must be null before any run: {gate}"
    );
    assert!(
        gate["exit_code"].is_null(),
        "exit_code must be null before any run: {gate}"
    );
}

#[test]
fn test_issue_show_errors_on_corrupt_gate_run() {
    // A corrupt run record must make `issue show --json` fail loudly, naming
    // the offending record, instead of silently omitting the run.
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    temp.run(["gate", "evaluate", &issue_id, "test-gate"])
        .unwrap();
    let issue: serde_json::Value = serde_json::from_slice(
        &fs::read(temp.root().join(format!(".jit/issues/{issue_id}.json"))).unwrap(),
    )
    .unwrap();
    let run_id =
        serde_json::from_value(issue["gates_status"]["test-gate"]["run_id"].clone()).unwrap();

    let record =
        jit::repository_state::VirtualPath::gate_run_record(&issue_id.parse().unwrap(), &run_id);
    let result_path = temp.root().join(".jit").join(record.relative().as_path());
    fs::create_dir_all(result_path.parent().unwrap()).unwrap();
    fs::write(&result_path, "{ this is not valid json").unwrap();

    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .failure()
        .get_output()
        .stdout
        .clone();

    let envelope: serde_json::Value = serde_json::from_slice(&output)
        .unwrap_or_else(|error| panic!("expected a JSON failure envelope: {error}; {output:?}"));
    let message = envelope["error"]["message"]
        .as_str()
        .expect("failure envelope carries an error message");
    assert!(
        message.contains(&record.repository_relative()),
        "expected an error naming the corrupt run record, got: {envelope}"
    );
}

#[test]
fn test_gate_status_shows_last_run_after_evaluate() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    // Execute the gate via pass
    temp.command(["gate", "evaluate", &issue_id, "test-gate"])
        .assert()
        .success();

    // gate status now shows last run
    temp.command(["gate", "status", &issue_id, "test-gate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("passed"))
        .stdout(predicate::str::contains("exit 0").or(predicate::str::contains("exit_code")));
}

#[test]
fn test_gate_status_shows_last_run_after_failure() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 1");

    // Execute (will fail)
    temp.command(["gate", "evaluate", &issue_id, "test-gate"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Gate 'test-gate' failed"))
        .stderr(predicate::str::contains("jit gate status"));

    // gate status shows the failure
    temp.command(["gate", "status", &issue_id, "test-gate"])
        .assert()
        .success()
        .stdout(predicate::str::contains("failed"));

    // Non-mutating: gate status itself didn't change status further
    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let gate = gate_entry(&json, "test-gate").expect("test-gate in gates array");
    assert_eq!(gate["status"], "failed", "Expected failed, got: {gate}");
}

#[test]
fn test_gate_evaluate_json_failure_matches_persisted_status() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(
        &temp,
        "test-gate",
        "printf checker-out && printf checker-err >&2 && exit 1",
    );

    let output = temp
        .command(["gate", "evaluate", &issue_id, "test-gate", "--json"])
        .assert()
        .failure()
        .get_output()
        .stdout
        .clone();

    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["error"]["code"], "GATE_FAILED");
    assert_eq!(json["error"]["details"]["key"], "test-gate");
    assert_eq!(
        json["error"]["details"]["status"],
        jit::domain::GateRunStatus::Failed.as_str()
    );
    assert_eq!(
        json["error"]["details"]["checker_result"]["status"],
        "failed"
    );
    assert_eq!(json["error"]["details"]["checker_result"]["exit_code"], 1);
    assert!(
        json["error"]["suggestions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|suggestion| suggestion.as_str().unwrap().contains("jit gate status")),
        "expected remediation suggestion in JSON: {json}"
    );

    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let issue: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let gate = gate_entry(&issue, "test-gate").expect("test-gate in gates array");
    assert_eq!(gate["status"], "failed");
    assert_eq!(json["error"]["details"]["status"], gate["status"]);
    // The failed run is enriched onto the gate view.
    assert_eq!(gate["exit_code"], 1);
    assert!(gate["last_run_at"].is_string());
}

// jit:62f3bebd REQ-01 — gate failure output points at the run-history view
// (`gate status <id> <gate> --all`), which mining found agents rebuilding by
// hand instead of discovering.
#[test]
fn test_gate_evaluate_json_failure_suggests_run_history_view() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 1");

    let output = temp
        .command(["gate", "evaluate", &issue_id, "test-gate", "--json"])
        .assert()
        .failure()
        .get_output()
        .stdout
        .clone();

    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["error"]["code"], "GATE_FAILED");
    assert!(
        json["error"]["suggestions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|suggestion| {
                let s = suggestion.as_str().unwrap();
                s.contains("jit gate status") && s.contains("--all")
            }),
        "expected a run-history (--all) suggestion in JSON: {json}"
    );
}

#[test]
fn test_gate_evaluate_stderr_failure_suggests_run_history_view() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 1");

    let output = temp
        .command(["gate", "evaluate", &issue_id, "test-gate"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--all"),
        "expected the non-JSON gate failure message to mention --all for run history, got: {stderr}"
    );
}

/// Commit the repository and lease `issue_id` to `agent:holder`.
fn lease_to_another_agent(temp: &JitCli, issue_id: &str) {
    temp.init_git().unwrap().commit("base").unwrap();
    temp.command_with_env(
        ["claim", "acquire", issue_id, "--ttl", "600"],
        [("JIT_AGENT_ID", "agent:holder")],
    )
    .assert()
    .success();
}

#[test]
fn test_gate_evaluate_json_failure_includes_lease_warnings() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 1");
    enable_warn_leases(&temp);
    lease_to_another_agent(&temp, &issue_id);

    let output = temp
        .command_with_env(
            ["gate", "evaluate", &issue_id, "test-gate", "--json"],
            [("JIT_AGENT_ID", "agent:evaluator")],
        )
        .assert()
        .failure()
        .get_output()
        .stdout
        .clone();

    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["error"]["code"], "GATE_FAILED");
    let warnings = json["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|warning| warning
            .as_str()
            .unwrap()
            .contains("is leased by agent:holder")),
        "expected lease warning beside the error: {json}"
    );
}

#[test]
fn test_gate_evaluate_human_failure_prints_lease_warnings() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 1");
    enable_warn_leases(&temp);
    lease_to_another_agent(&temp, &issue_id);

    temp.command_with_env(
        ["gate", "evaluate", &issue_id, "test-gate"],
        [("JIT_AGENT_ID", "agent:evaluator")],
    )
    .assert()
    .failure()
    .stderr(predicate::str::contains("Warning:"))
    .stderr(predicate::str::contains("is leased by agent:holder"))
    .stderr(predicate::str::contains("Gate 'test-gate' failed"));
}

#[test]
fn test_gate_status_is_non_mutating() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    // Two gate status calls — neither should mutate
    for _ in 0..2 {
        temp.command(["gate", "status", &issue_id, "test-gate"])
            .assert()
            .success();
    }

    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let gate = gate_entry(&json, "test-gate").expect("test-gate in gates array");
    assert_eq!(
        gate["status"], "pending",
        "Expected pending after check-only, got: {gate}"
    );
}

#[test]
fn test_gate_status_json_output() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    // Run the gate first so there's a result to show
    temp.command(["gate", "evaluate", &issue_id, "test-gate"])
        .assert()
        .success();

    let output = temp
        .command(["gate", "status", &issue_id, "test-gate", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let history = temp
        .run_json(["gate", "status", &issue_id, "test-gate", "--all"])
        .unwrap();
    assert_eq!(
        json, history,
        "latest and history share the run summary and envelope"
    );
    assert!(json["message"].is_string(), "{json}");
    assert_eq!(json["results"][0]["key"], "test-gate");
}

#[test]
fn test_gate_status_without_required_gates_returns_an_empty_envelope() {
    let temp = JitCli::initialised().unwrap();
    let id = temp.create_issue(["--title", "Ungated"]).unwrap();

    let json = temp.run_json(["gate", "status", &id]).unwrap();

    assert_eq!(json["results"], serde_json::json!([]));
}

#[test]
fn test_gate_evaluate_auto_executes_checker() {
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", "exit 0");

    temp.command(["gate", "evaluate", &issue_id, "test-gate"])
        .assert()
        .success();

    // The gate should be passed and enriched with its run.
    let output = temp
        .command(["issue", "show", &issue_id, "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let gate = gate_entry(&json, "test-gate").expect("test-gate in gates array");
    assert_eq!(gate["status"], "passed", "Expected passed, got: {gate}");
    assert_eq!(
        gate["exit_code"], 0,
        "exit_code should reflect the run: {gate}"
    );
    assert!(
        gate["last_run_at"].is_string(),
        "last_run_at should be set after a run: {gate}"
    );

    // A gate run result file should exist in .jit/gate-runs/
    let gate_runs_dir = temp.root().join(".jit").join("gate-runs");
    assert!(gate_runs_dir.exists(), ".jit/gate-runs/ should exist");
    let entries: Vec<_> = std::fs::read_dir(&gate_runs_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert!(
        !entries.is_empty(),
        "Expected at least one gate run result saved"
    );
}

#[test]
fn test_gate_status_single() {
    let temp = JitCli::initialised().unwrap();

    define_auto_gate(&temp, "quick-check", "exit 0");

    // Create an issue with the gate
    let issue_id = temp
        .create_issue(["--title", "Test issue", "--gate", "quick-check"])
        .unwrap();
    let issue_id = issue_id.as_str();

    // Run the gate first (gate evaluate executes the checker for auto gates)
    temp.command(["gate", "evaluate", issue_id, "quick-check"])
        .assert()
        .success();

    // Now inspect the last run result (gate status is inspection-only)
    temp.command(["gate", "status", issue_id, "quick-check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("passed"));
}

#[test]
fn test_gate_env_vars_passed_to_checker() {
    let temp = JitCli::initialised().unwrap();

    temp.declare_gates(
        r#"[[gates]]
key = "env-test"
title = "Env Test"
description = "Test env passing"
stage = "postcheck"
mode = "auto"

[gates.checker]
type = "exec"
command = "echo FOO=$FOO BAZ=$BAZ"
timeout_seconds = 10

[gates.checker.env]
FOO = "bar"
BAZ = "qux"
"#,
    )
    .unwrap();

    // Create issue with the gate
    let issue_id = temp
        .create_issue(["--title", "Test issue", "--gate", "env-test"])
        .unwrap();
    let issue_id = issue_id.as_str();

    // Run the gate (gate evaluate executes checker for auto gates)
    temp.command(["gate", "evaluate", issue_id, "env-test"])
        .assert()
        .success();

    // Inspect last run result — checker should have seen the env vars
    let output = temp
        .command(["gate", "status", issue_id, "env-test", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    let stdout = json["results"][0]["stdout"].as_str().unwrap();
    assert!(
        stdout.contains("FOO=bar"),
        "Expected FOO=bar in stdout: {}",
        stdout
    );
    assert!(
        stdout.contains("BAZ=qux"),
        "Expected BAZ=qux in stdout: {}",
        stdout
    );
}

#[test]
fn test_gate_status_shows_complete_report_without_truncation() {
    // Checker that produces 25 lines of stdout (more than the old 20-line truncation limit)
    let checker_cmd =
        "sh -c 'i=1; while [ $i -le 25 ]; do echo \"output-line-$i\"; i=$((i+1)); done'";
    let temp = JitCli::initialised().unwrap();
    let issue_id = add_auto_gate_issue(&temp, "test-gate", checker_cmd);

    // Run the gate to record a result with 25 lines of stdout
    temp.command(["gate", "evaluate", &issue_id, "test-gate"])
        .assert()
        .success();

    // gate status must emit the full stored report — line 21 must appear
    let output = temp
        .command(["gate", "status", &issue_id, "test-gate"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let stdout_str = String::from_utf8_lossy(&output);

    assert!(
        stdout_str.contains("output-line-21"),
        "gate status must emit the full report; line 21 was absent. Output:\n{}",
        stdout_str
    );

    assert!(
        !stdout_str.contains("Full output:"),
        "gate status must not substitute a file path for the report body. Output:\n{}",
        stdout_str
    );
}

#[test]
fn test_gate_fail_gate_not_required_is_invalid_argument() {
    let temp = JitCli::initialised().unwrap();

    let id = temp.create_issue(["--title", "No gates"]).unwrap();

    let output = temp
        .command(["gate", "fail", &id, "not-a-gate", "--json"])
        .output()
        .unwrap();

    assert!(
        !output.status.success(),
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "INVALID_ARGUMENT");
}

#[test]
fn test_issue_responses_do_not_open_unreferenced_gate_runs() {
    let cli = JitCli::initialised().unwrap();
    let child = add_auto_gate_issue(&cli, "test-gate", "exit 0");
    cli.run(["gate", "evaluate", &child, "test-gate"]).unwrap();
    let parent = cli.create_issue(["--title", "Parent"]).unwrap();
    cli.run(["dep", "add", &parent, &child]).unwrap();
    let path = cli.root().join(".jit").join(
        jit::repository_state::VirtualPath::gate_run_record(
            &child.parse().unwrap(),
            &jit::test_utils::gate_run_id(1),
        )
        .relative()
        .as_path(),
    );
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "{ corrupt unreferenced run").unwrap();

    for args in [
        vec!["issue", "show", &child],
        vec!["issue", "status", &child],
        vec!["issue", "create", "--title", "New"],
    ] {
        cli.run_json(args).unwrap();
    }
}

#[test]
fn test_gate_evaluate_outside_git_uses_selected_code_root_and_head() {
    let data = JitCli::initialised().unwrap();
    let issue = add_auto_gate_issue(&data, "code-root", "test -f code-marker");
    data.init_git().unwrap().commit("data commit").unwrap();
    let code = JitCli::initialised().unwrap();
    code.init_git().unwrap();
    fs::write(code.root().join("code-marker"), "code").unwrap();
    code.commit("code commit").unwrap();
    let head = code.git(["rev-parse", "HEAD"]).unwrap();
    let invocation = JitCli::uninitialised().unwrap();
    invocation
        .command(["gate", "evaluate", &issue, "code-root"])
        .env("JIT_DATA_DIR", data.root().join(".jit"))
        .env("JIT_WORKTREE_ROOT", code.root())
        .assert()
        .success();
    let stored: serde_json::Value = serde_json::from_slice(
        &fs::read(data.root().join(format!(".jit/issues/{issue}.json"))).unwrap(),
    )
    .unwrap();
    let run_id =
        serde_json::from_value(stored["gates_status"]["code-root"]["run_id"].clone()).unwrap();
    let run_path =
        jit::repository_state::VirtualPath::gate_run_record(&issue.parse().unwrap(), &run_id);
    let run: serde_json::Value = serde_json::from_slice(
        &fs::read(data.root().join(".jit").join(run_path.relative().as_path())).unwrap(),
    )
    .unwrap();
    assert_eq!(run["commit"], head.trim());
}

#[test]
fn test_gate_evaluate_non_git_code_does_not_inherit_data_evidence() {
    let data = JitCli::initialised().unwrap();
    let issue = add_auto_gate_issue(&data, "no-code-git", "exit 0");
    data.init_git().unwrap().commit("data commit").unwrap();
    let code = tempfile::tempdir().unwrap();
    data.command(["gate", "evaluate", &issue, "no-code-git"])
        .env("JIT_WORKTREE_ROOT", code.path())
        .assert()
        .success();
    let stored: serde_json::Value = serde_json::from_slice(
        &fs::read(data.root().join(format!(".jit/issues/{issue}.json"))).unwrap(),
    )
    .unwrap();
    let run_id =
        serde_json::from_value(stored["gates_status"]["no-code-git"]["run_id"].clone()).unwrap();
    let run_path =
        jit::repository_state::VirtualPath::gate_run_record(&issue.parse().unwrap(), &run_id);
    let run: serde_json::Value = serde_json::from_slice(
        &fs::read(data.root().join(".jit").join(run_path.relative().as_path())).unwrap(),
    )
    .unwrap();
    assert!(run["commit"].is_null());
    assert!(run["branch"].is_null());
}
