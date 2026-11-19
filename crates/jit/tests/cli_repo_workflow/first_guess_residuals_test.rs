//! Integration tests for REQ-05 first-guess command/flag residuals (jit:a1623187).
//!
//! Each test pins one residual from the issue's success criteria:
//!   1. `gate define --auto` records mode=auto.
//!   2. Guessed removal/editing verbs fail with canonical-command hints.

use jit::test_cli::JitCli;

// 1. `gate define --auto` sets mode to auto.
#[test]
fn test_gate_define_auto_sets_mode_auto() {
    let cli = JitCli::initialised().unwrap();

    cli.run([
        "gate",
        "define",
        "auto-gate",
        "--title",
        "Auto Gate",
        "--description",
        "Defined via --auto",
        "--auto",
        "--checker-command",
        "true",
    ])
    .unwrap();

    let json = cli.run_json(["gate", "show", "auto-gate"]).unwrap();
    assert_eq!(json["mode"], "auto", "expected --auto to record mode=auto");
}

// 3. Transposed gate-inspection args yield an actionable did-you-mean (non-zero).
#[test]
fn test_gate_status_transposed_args_did_you_mean() {
    let cli = JitCli::initialised().unwrap();
    let id = cli.create_issue(["--title", "Gated issue"]).unwrap();
    cli.run([
        "gate",
        "define",
        "tests",
        "--title",
        "Tests",
        "--description",
        "Test gate",
    ])
    .unwrap();

    // Canonical form is `jit gate status <issue> <gate-key>`. Pass them transposed.
    let output = cli
        .command(["gate", "status", "tests", &id])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(
        stderr.contains("transposed") && stderr.contains("did you mean"),
        "expected an actionable did-you-mean about transposed args, got: {stderr}"
    );

    // The --json surface carries the same actionable suggestion and a non-zero exit.
    let json_out = cli
        .command(["gate", "status", "tests", &id, "--json"])
        .output()
        .unwrap();
    assert!(!json_out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&json_out.stdout).unwrap();
    assert_eq!(json["error"]["code"], "INVALID_ARGUMENT");
    assert_eq!(json["error"]["details"]["transposed"], true);
    let suggestions = json["error"]["suggestions"].as_array().unwrap();
    assert!(
        suggestions.iter().any(|s| s
            .as_str()
            .unwrap()
            .contains(&format!("gate status {} tests", id))),
        "expected suggestion with the corrected argument order"
    );
}

#[test]
fn test_invariant_list_rejection_mentions_item_list_route() {
    let cli = JitCli::uninitialised().unwrap();
    let output = cli.command(["invariant", "list"]).output().unwrap();
    assert!(
        !output.status.success(),
        "an unsupported invariant subcommand is rejected"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("jit item list --kind invariant"),
        "the rejected invariant list should name the canonical enumeration route, got: {stderr}"
    );
}
