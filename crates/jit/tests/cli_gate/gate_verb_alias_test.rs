//! The canonical gate verbs and the `eval` alias of `evaluate` run after the
//! legacy aliases `pass`/`pass-all`/`check`/`check-all` were removed.

use super::{create_issue_requiring, define_auto_gate, define_manual_gate};
use assert_cmd::prelude::*;
use jit::test_cli::JitCli;
use predicates::prelude::*;

#[test]
fn test_eval_alias_runs_checker_like_evaluate() {
    let temp = JitCli::initialised().unwrap();
    define_auto_gate(&temp, "gate-b", "exit 0");
    let id = create_issue_requiring(&temp, &["gate-b"]);

    temp.command(["gate", "eval", &id, "gate-b", "--json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"verdict\": \"pass\""));
}

#[test]
fn test_canonical_verbs_still_work_after_alias_removal() {
    let temp = JitCli::initialised().unwrap();
    define_auto_gate(&temp, "gate-c", "exit 0");
    define_manual_gate(&temp, "gate-d");
    let id = create_issue_requiring(&temp, &["gate-c", "gate-d"]);

    // `evaluate` (formerly aliased as `pass`) still runs the checker.
    let out = temp
        .command(["gate", "evaluate", &id, "gate-c", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let json: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(json["verdict"], "pass");

    // `status` (formerly aliased as `check`) still inspects a single gate,
    // non-strictly: a pending manual gate exits 0.
    temp.command(["gate", "status", &id, "gate-d"])
        .assert()
        .success();

    // `evaluate-all` (formerly aliased as `pass-all`) still evaluates every
    // required gate.
    temp.command(["gate", "evaluate-all", &id, "--by", "human:reviewer"])
        .assert()
        .success();
}
