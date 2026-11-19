use jit::test_cli::JitCli;
use jit::test_taxonomy::setup_test_repo_with_taxonomy;

#[test]
fn test_query_blocked_wiring() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let parent_id = cli.create_issue(["-t", "Parent"]).unwrap();
    let child_id = cli.create_issue(["-t", "Child"]).unwrap();
    cli.run(["dep", "add", &child_id, &parent_id]).unwrap();

    let json = cli.run_json(["query", "blocked"]).unwrap();

    assert_eq!(json["issues"][0]["id"], child_id);
}

#[test]
fn test_query_available_wiring() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let id = cli.create_issue(["-t", "Available"]).unwrap();
    let assigned = cli.create_issue(["-t", "Assigned"]).unwrap();
    cli.run(["issue", "update", &assigned, "--assignee", "agent:worker-1"])
        .unwrap();

    let json = cli.run_json(["query", "available"]).unwrap();

    assert_eq!(json["issues"].as_array().unwrap().len(), 1);
    assert_eq!(json["issues"][0]["id"], id);
}

/// `--json` is global, so placing it before a query subcommand selects JSON
/// rendering rather than tripping the misplaced-parent-filter guard.
#[test]
fn test_query_accepts_global_json_before_subcommand() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let id = cli.create_issue(["-t", "Task"]).unwrap();

    let leading = cli
        .run(["query", "--json", "available"])
        .expect("`jit query --json available` must succeed");
    let envelope: serde_json::Value = serde_json::from_str(&leading).unwrap();
    assert_eq!(envelope["issues"][0]["id"], id);

    let trailing = cli.run(["query", "available", "--json"]).unwrap();
    assert_eq!(leading, trailing);
}
