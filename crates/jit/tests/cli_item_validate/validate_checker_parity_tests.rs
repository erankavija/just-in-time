//! The built-in validation checkers report the folded findings `jit validate`
//! reports, because both read the one validation computation.

use jit::test_cli::JitCli;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The rules folded into validation from removed commands.
const FOLDED_RULES: [&str; 2] = ["document-link", "gate-preset"];

const CHECKER_GATES: &str = r#"[[gates]]
key = "repository-check"
title = "Repository validation"
description = "Validate the whole repository"
stage = "postcheck"
mode = "auto"

[gates.checker]
type = "repository_validation"

[[gates]]
key = "issue-check"
title = "Issue validation"
description = "Validate the gated issue"
stage = "postcheck"
mode = "auto"

[gates.checker]
type = "issue_validation"
"#;

/// `[rule] message` of each folded finding of a failed `jit validate` run.
fn validate_findings(cli: &JitCli, args: &[&str]) -> BTreeSet<String> {
    let output = cli.command(args).output().unwrap();
    assert_eq!(output.status.code(), Some(4), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let details = &report["error"]["details"];
    details["rule_findings"]
        .as_array()
        .or_else(|| details["findings"].as_array())
        .unwrap_or_else(|| panic!("no findings in {report}"))
        .iter()
        .filter(|finding| FOLDED_RULES.contains(&finding["rule"].as_str().unwrap()))
        .map(|finding| {
            format!(
                "[{}] {}",
                finding["rule"].as_str().unwrap(),
                finding["message"].as_str().unwrap()
            )
        })
        .collect()
}

/// The folded finding summaries of a gate's latest run, which must have failed.
fn checker_findings(cli: &JitCli, id: &str, gate: &str) -> BTreeSet<String> {
    cli.command(["gate", "evaluate", id, gate, "--force"])
        .output()
        .unwrap();
    let status = cli.run_json(["gate", "status", id, gate]).unwrap();
    let status = &status["results"][0];
    assert_eq!(status["status"], "failed", "{status}");
    status["findings"]["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings in {status}"))
        .iter()
        .filter_map(|finding| finding["summary"].as_str())
        .filter(|summary| {
            FOLDED_RULES
                .iter()
                .any(|rule| summary.starts_with(&format!("[{rule}]")))
        })
        .map(str::to_owned)
        .collect()
}

/// A broken link in an issue's document and a malformed preset file fail the
/// repository checker with the findings `jit validate` reports, and the issue
/// checker with those `jit validate <id>` reports.
#[test]
fn test_validation_checkers_report_the_folded_findings_validate_reports() {
    let cli = JitCli::initialised().unwrap();
    cli.declare_gates(CHECKER_GATES).unwrap();
    let id = cli
        .create_issue([
            "--title",
            "Documented",
            "--slug",
            "documented",
            "--gate",
            "repository-check",
            "--gate",
            "issue-check",
        ])
        .unwrap();
    let owned_dir = cli.run(["doc", "dir", &id]).unwrap();
    let owned = Path::new(owned_dir.trim());
    fs::create_dir_all(owned).unwrap();
    fs::write(owned.join("plan.md"), "# Plan\n\n[gone](absent.md)\n").unwrap();
    let presets = cli.root().join(".jit/config/gate-presets");
    fs::create_dir_all(&presets).unwrap();
    fs::write(presets.join("broken.toml"), "gates = [").unwrap();

    let whole = validate_findings(&cli, &["validate", "--json"]);
    let scoped = validate_findings(&cli, &["validate", &id, "--json"]);

    for rule in FOLDED_RULES {
        assert!(
            whole
                .iter()
                .any(|finding| finding.starts_with(&format!("[{rule}]"))),
            "validate reports no {rule} finding: {whole:?}"
        );
    }
    assert!(!scoped.is_empty(), "{scoped:?}");
    assert_eq!(checker_findings(&cli, &id, "repository-check"), whole);
    assert_eq!(checker_findings(&cli, &id, "issue-check"), scoped);
}
