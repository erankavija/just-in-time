//! Repeated label filters intersect on issue listings and query subsets.

use jit::test_cli::JitCli;
use jit::test_taxonomy::setup_test_repo_with_taxonomy;
use serde_json::Value;

/// Create an issue with the given labels, returning its id.
fn create_labeled_issue<L: AsRef<str>>(cli: &JitCli, title: &str, labels: &[L]) -> String {
    let description = format!("Description for {title}");
    let args = ["--title", title, "--description", &description]
        .into_iter()
        .chain(labels.iter().flat_map(|label| ["--label", label.as_ref()]));
    cli.create_issue(args).unwrap()
}

fn ids(json: &Value) -> Vec<String> {
    json["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect()
}

// ── jit query available ──────────────────────────────────────────────────

#[test]
fn test_query_available_repeatable_label_ands() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let both = create_labeled_issue(&cli, "Both", &["epic:auth", "component:api"]);
    create_labeled_issue(&cli, "EpicOnly", &["epic:auth"]);

    let json = cli
        .run_json([
            "query",
            "available",
            "--label",
            "epic:auth",
            "--label",
            "component:api",
        ])
        .unwrap();
    assert_eq!(ids(&json), vec![both]);
}

// ── jit query blocked ─────────────────────────────────────────────────────

#[test]
fn test_query_blocked_repeatable_label_ands() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let parent = create_labeled_issue(&cli, "Parent", &[] as &[&str]);

    let both = create_labeled_issue(&cli, "Both", &["epic:auth", "component:api"]);
    cli.run(["dep", "add", &both, &parent]).unwrap();

    let epic_only = create_labeled_issue(&cli, "EpicOnly", &["epic:auth"]);
    cli.run(["dep", "add", &epic_only, &parent]).unwrap();

    let json = cli
        .run_json([
            "query",
            "blocked",
            "--label",
            "epic:auth",
            "--label",
            "component:api",
        ])
        .unwrap();
    assert_eq!(ids(&json), vec![both]);
}

// ── jit issue list ───────────────────────────────────────────────────────

#[test]
fn test_issue_list_repeatable_label_ands() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let both = create_labeled_issue(&cli, "Both", &["epic:auth", "component:api"]);
    create_labeled_issue(&cli, "EpicOnly", &["epic:auth"]);

    let json = cli
        .run_json([
            "issue",
            "list",
            "--label",
            "epic:auth",
            "--label",
            "component:api",
        ])
        .unwrap();
    assert_eq!(ids(&json), vec![both]);
}

#[test]
fn test_query_available_added_filters_intersect_available_work() {
    let cli = JitCli::initialised().unwrap();
    let ready = create_labeled_issue(&cli, "Ready", &[] as &[&str]);
    let assigned = create_labeled_issue(&cli, "Assigned", &[] as &[&str]);
    cli.run(["issue", "update", &assigned, "--assignee", "agent:worker"])
        .unwrap();
    let blocked = create_labeled_issue(&cli, "Blocked", &[] as &[&str]);
    cli.run(["dep", "add", &blocked, &ready]).unwrap();
    let matching = cli
        .run_json(["query", "available", "--state", "ready"])
        .unwrap();
    assert_eq!(ids(&matching), vec![ready]);
    for filter in [["--state", "backlog"], ["--assignee", "agent:worker"]] {
        let narrowed = cli
            .run_json(["query", "available", filter[0], filter[1]])
            .unwrap();
        assert!(ids(&narrowed).is_empty());
    }
}

#[test]
fn test_issue_filter_commands_preserve_json_failure_envelopes() {
    let cli = JitCli::initialised().unwrap();
    for command in [
        vec!["issue", "list"],
        vec!["issue", "search"],
        vec!["query", "available"],
        vec!["query", "blocked"],
        vec!["query", "count", "--by", "state"],
    ] {
        for (flag, value, code) in [
            ("--state", "invalid", "INVALID_ARGUMENT"),
            ("--priority", "invalid", "INVALID_ARGUMENT"),
            ("--label", "type:", "INVALID_LABEL_PATTERN"),
        ] {
            // Existing search, invalid-state, and label-query tests own these cases.
            if (command == ["issue", "search"] && flag == "--label")
                || (command == ["issue", "list"] && flag != "--priority")
            {
                continue;
            }
            let output = cli
                .command(command.iter().copied().chain([flag, value, "--json"]))
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{command:?} {flag}");
            let json: Value = serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|_| panic!("missing envelope: {command:?} {flag}: {output:?}"));
            assert_eq!(json["error"]["code"], code, "{command:?} {flag}");
        }
    }
}
