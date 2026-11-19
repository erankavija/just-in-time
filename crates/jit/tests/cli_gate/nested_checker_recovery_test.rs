//! Regression for jit:46657f6f: a gate checker spawned by `jit gate evaluate`
//! can run a *mutating* nested `jit` command against the same repository
//! without deadlocking on the recovery boundary the evaluator holds.
//!
//! The universal mutation recovery boundary (jit:eceffc17) makes every
//! mutating CLI command hold the bootstrap → repository write locks for its
//! whole execution. `jit gate evaluate` is mutating (it records gate runs), so
//! it keeps those locks while the checker runs. A checker that shells out to a
//! nested mutating `jit` (this repo's `docs-mechanical` gate runs `jit
//! project render`) would block on those exact locks and die at its lock
//! timeout — the gate becomes unpassable via `jit gate evaluate`.
//!
//! The fix suspends the evaluator's startup recovery session while the external
//! checker runs. Nested and unrelated `jit` processes therefore acquire the
//! ordinary bootstrap → repository lock chain themselves. The evaluator
//! reacquires that chain and runs recovery before persisting the checker result.
//! These tests exercise the end-to-end CLI path where the recovery session is
//! genuinely held, which an in-process command harness cannot reproduce.

use assert_cmd::prelude::*;
use jit::test_cli::JitCli;
use std::time::Duration;

/// Titles of every issue currently in the repository.
fn issue_titles(cli: &JitCli) -> Vec<String> {
    cli.run_json(["issue", "list"]).unwrap()["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["title"].as_str().map(str::to_string))
        .collect()
}

/// REQ-02: an unrelated process still takes the real bootstrap lock. There is
/// no environment-variable or descendant bypass that can turn the lock into an
/// in-process-only guard.
#[test]
fn test_unrelated_process_still_respects_bootstrap_lock() {
    let cli = JitCli::initialised().unwrap();
    let lock = jit::storage::RepoWriteLock::for_lock_path(
        cli.root().join(".jit-bootstrap.lock"),
        Duration::from_secs(1),
    );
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
