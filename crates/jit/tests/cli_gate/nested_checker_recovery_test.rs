//! A checker spawned by `jit gate evaluate` can run a mutating nested `jit`
//! command against the same repository without deadlocking. The evaluator
//! releases its startup recovery session while the checker runs, then reacquires
//! the lock chain and performs recovery before recording the result.

use assert_cmd::prelude::*;
use jit::test_cli::{jit_binary, JitCli};
use std::time::Duration;

fn define_gate_and_issue(cli: &JitCli, gate: &str, checker_command: &str) -> String {
    cli.declare_gates(&format!(
        "[[gates]]\nkey = \"{gate}\"\ntitle = \"{gate}\"\ndescription = \"nested-checker regression gate\"\nstage = \"postcheck\"\nmode = \"auto\"\n\n[gates.checker]\ntype = \"exec\"\ncommand = {checker_command:?}\ntimeout_seconds = 30\n"
    ))
    .unwrap();
    cli.create_issue(["--title", "carrier", "--gate", gate])
        .unwrap()
}

/// Titles of every issue currently in the repository.
fn issue_titles(cli: &JitCli) -> Vec<String> {
    cli.run_json(["issue", "list"]).unwrap()["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["title"].as_str().map(str::to_string))
        .collect()
}

/// REQ-01: a checker that invokes a nested mutating `jit` against the same
/// repository runs to completion and the gate records a pass.
#[test]
fn test_gate_evaluate_allows_nested_mutating_jit() {
    let cli = JitCli::initialised().unwrap();
    let jit = jit_binary();
    // The checker creates a fresh issue in the SAME repository through a nested
    // `jit` invocation — a mutating command that takes the repository write
    // lock the evaluator is holding.
    let checker = format!("\"{}\" issue create --title nested-mutation", jit.display());
    let issue_id = define_gate_and_issue(&cli, "nested-mut", &checker);

    cli.command(["gate", "evaluate", &issue_id, "nested-mut"])
        .assert()
        .success();

    // The nested mutation actually landed: proof the child acquired the locks
    // rather than timing out and exiting nonzero.
    let titles = issue_titles(&cli);
    assert!(
        titles.iter().any(|t| t == "nested-mutation"),
        "nested `jit issue create` must have created its issue; titles: {titles:?}"
    );

    // And the gate is recorded as passed.
    let json = cli
        .run_json(["gate", "status", &issue_id, "nested-mut"])
        .unwrap();
    assert_eq!(
        json["results"][0]["status"], "passed",
        "gate must be recorded as passed: {json}"
    );
}

/// REQ-02: an unrelated process still takes the real bootstrap lock. There is
/// no environment-variable or descendant bypass that can turn the lock into an
/// in-process-only guard.
#[test]
fn test_unrelated_process_still_respects_bootstrap_lock() {
    let cli = JitCli::initialised().unwrap();
    let lock = jit::storage::RepoWriteLock::for_directory(cli.root(), Duration::from_secs(1));
    let _guard = lock.acquire().unwrap();

    cli.command_with_env(
        ["issue", "create", "--title", "unrelated-write"],
        [("JIT_LOCK_TIMEOUT", "1")],
    )
    .assert()
    .failure();

    let titles = issue_titles(&cli);
    assert!(
        !titles.iter().any(|t| t == "unrelated-write"),
        "an unrelated process must not mutate while the bootstrap lock is held; titles: {titles:?}"
    );
}
