//! CLI coverage for state aggregation over repository and label buckets.

use jit::test_cli::JitCli;
use serde_json::Value;

/// `query count --by state` with no label aggregates the whole repository.
#[test]
fn test_query_count_whole_repo() {
    let temp = JitCli::initialised().unwrap();
    let a = temp
        .create_issue(["--title", "A", "--description", "Body"])
        .unwrap();
    temp.create_issue(["--title", "B", "--description", "Body"])
        .unwrap();
    temp.run(["issue", "update", &a, "--state", "done"])
        .unwrap();

    let json = temp.run_json(["query", "count", "--by", "state"]).unwrap();
    assert_eq!(json["total"], 2);
    assert_eq!(json["done"], 1);
    assert_eq!(json["percent"], 50);
    assert_eq!(json["by_state"].as_array().unwrap().len(), 7);
}

/// Multiple `--label` patterns AND together: only issues carrying every label
/// are in the bucket.
#[test]
fn test_query_count_multi_label_and() {
    let taxonomy = jit::test_taxonomy::setup_test_repo_with_taxonomy();
    let epic_label = jit::test_taxonomy::membership_label(&taxonomy.taxonomy, 2, "auth");
    let component_label = jit::test_taxonomy::membership_label(&taxonomy.taxonomy, 3, "api");
    let temp = JitCli::with_repository(taxonomy.temp);
    let both = temp
        .create_issue([
            "--title",
            "Both",
            "--description",
            "Body",
            "--label",
            epic_label.as_str(),
            "--label",
            component_label.as_str(),
        ])
        .unwrap();
    temp.create_issue([
        "--title",
        "EpicOnly",
        "--description",
        "Body",
        "--label",
        epic_label.as_str(),
    ])
    .unwrap();
    temp.create_issue([
        "--title",
        "ComponentOnly",
        "--description",
        "Body",
        "--label",
        component_label.as_str(),
    ])
    .unwrap();
    temp.run(["issue", "update", &both, "--state", "done"])
        .unwrap();

    let json = temp
        .run_json([
            "query",
            "count",
            "--by",
            "state",
            "--label",
            epic_label.as_str(),
            "--label",
            component_label.as_str(),
        ])
        .unwrap();
    // Only the issue carrying BOTH labels is counted.
    assert_eq!(json["total"], 1);
    assert_eq!(json["done"], 1);
    assert_eq!(json["percent"], 100);
}

/// Every lifecycle state appears with a zero count when the bucket does not
/// populate it (dynamic enumeration from the domain State enum).
#[test]
fn test_query_count_enumerates_all_states_with_zero() {
    let temp = JitCli::initialised().unwrap();
    temp.create_issue(["--title", "Solo", "--description", "Body"])
        .unwrap();

    let json = temp.run_json(["query", "count", "--by", "state"]).unwrap();
    let by_state = json["by_state"].as_array().unwrap();
    assert_eq!(by_state.len(), 7);
    // Fresh unblocked issue is Ready; every other state present with 0.
    let count_for = |name: &str| -> u64 {
        by_state.iter().find(|e| e["state"] == name).unwrap()["count"]
            .as_u64()
            .unwrap()
    };
    assert_eq!(count_for("ready"), 1);
    assert_eq!(count_for("done"), 0);
    assert_eq!(count_for("archived"), 0);
}

/// Text form is the two rollup lines (by-state row + done/total row).
#[test]
fn test_query_count_text_form() {
    let temp = JitCli::initialised().unwrap();
    let a = temp
        .create_issue(["--title", "A", "--description", "Body"])
        .unwrap();
    temp.run(["issue", "update", &a, "--state", "done"])
        .unwrap();

    let out = temp.run(["query", "count", "--by", "state"]).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2, "two rollup lines: {out:?}");
    assert!(lines[0].starts_with("by state: "), "{:?}", lines[0]);
    assert!(lines[0].contains("done=1"), "{:?}", lines[0]);
    assert!(lines[1].contains("done 1/1 (100%)"), "{:?}", lines[1]);
}

/// An unknown `--by` value is a clap usage error, not a silent no-op.
#[test]
fn test_query_count_invalid_dimension_rejected() {
    let temp = JitCli::initialised().unwrap();
    let out = temp
        .command(["query", "count", "--by", "bogus"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid value 'bogus'"),
        "clap usage error"
    );
}

/// Argument order and cwd independence: `--json` before or after positionals
/// and a run from a subdirectory produce the same aggregation.
#[test]
fn test_query_count_flag_order_and_cwd_independent() {
    let temp = JitCli::initialised().unwrap();
    let a = temp
        .create_issue(["--title", "A", "--description", "Body"])
        .unwrap();
    temp.run(["issue", "update", &a, "--state", "done"])
        .unwrap();
    temp.create_issue(["--title", "B", "--description", "Body"])
        .unwrap();

    let canonical = temp.run_json(["query", "count", "--by", "state"]).unwrap();

    // Flag before the subcommand args is equivalent.
    let reordered: Value = serde_json::from_str(
        &temp
            .run(["query", "count", "--json", "--by", "state"])
            .unwrap(),
    )
    .unwrap();
    assert_eq!(canonical["total"], reordered["total"]);
    assert_eq!(canonical["done"], reordered["done"]);

    // Run from a nested subdirectory (repo discovery walks up).
    let sub = temp.root().join("nested/dir");
    std::fs::create_dir_all(&sub).unwrap();
    let output = temp
        .command(["query", "count", "--by", "state", "--json"])
        .current_dir(&sub)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "command from subdirectory failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let from_sub: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(canonical["total"], from_sub["total"]);
    assert_eq!(canonical["done"], from_sub["done"]);
}
