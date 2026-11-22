//! CLI-level tests for `jit dep add`: the reduction report, request
//! resolution, and batch rejection boundaries.

use jit::test_cli::{seed_ambiguous_prefix, JitCli};
use jit::test_taxonomy::setup_test_repo_with_taxonomy;
use serde_json::json;

/// An edge that makes an existing edge redundant exits 0 and reports the
/// removed edge as a source and target pair in JSON and human output.
#[test]
fn test_cli_dep_add_reports_each_removed_edge_in_json_and_human_output() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let [x, y, z, p, q, r] =
        ["X", "Y", "Z", "P", "Q", "R"].map(|title| cli.create_issue(["-t", title]).unwrap());
    for (from, to) in [(&x, &y), (&x, &z), (&p, &q), (&p, &r)] {
        cli.run(["dep", "add", from, to]).unwrap();
    }

    let json = cli.run_json(["dep", "add", &y, &z]).unwrap();
    assert_eq!(json["reduced"], json!([{ "from": x, "to": z }]));

    let human = cli.run(["dep", "add", &q, &r]).unwrap();
    assert!(human.contains(&format!("{p} → {r}")), "{human}");
}

/// A requested edge the graph already implies exits 0 and is reported with
/// the dependency path that implies it.
#[test]
fn test_cli_dep_add_reports_an_implied_edge_with_its_path() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let [a, b, c] = ["A", "B", "C"].map(|title| cli.create_issue(["-t", title]).unwrap());
    cli.run(["dep", "add", &a, &b]).unwrap();
    cli.run(["dep", "add", &b, &c]).unwrap();
    let path = format!("{a} → {b} → {c}");

    let json = cli.run_json(["dep", "add", &a, &c]).unwrap();
    let [skipped] = json["skipped"].as_array().unwrap().as_slice() else {
        panic!("expected one skipped edge: {json}");
    };
    assert_eq!((&skipped["from"], &skipped["to"]), (&json!(a), &json!(c)));
    assert!(
        skipped["reason"].as_str().unwrap().contains(&path),
        "{json}"
    );

    let human = cli.run(["dep", "add", &a, &c]).unwrap();
    assert!(human.contains(&path), "{human}");
}

/// A batch mixing an id naming no issue with an implied edge is rejected when
/// the CLI resolves its targets, before graph validation: it exits with the
/// not-found code (3), names only the unresolved id, and writes nothing.
#[test]
fn test_cli_dep_add_unresolved_target_rejects_batch_before_graph_validation() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let a = cli.create_issue(["-t", "A"]).unwrap();
    let b = cli.create_issue(["-t", "B"]).unwrap();
    let c = cli.create_issue(["-t", "C"]).unwrap();

    // A -> B -> C exist, so a direct A -> C is implied.
    cli.run(["dep", "add", &a, &b]).unwrap();
    cli.run(["dep", "add", &b, &c]).unwrap();

    // Text mode: the unresolved id rejects the batch.
    let out = cli
        .command(["dep", "add", &a, &c, "zzzz"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("zzzz"),
        "must name the unresolved id: {stderr}"
    );

    // JSON mode: ISSUE_NOT_FOUND at top level, only the
    // unresolved id in details.rejected.
    let out_json = cli
        .command(["dep", "add", &a, &c, "zzzz", "--json"])
        .output()
        .unwrap();
    assert!(!out_json.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out_json.stdout).unwrap();
    assert_eq!(json["error"]["code"], "ISSUE_NOT_FOUND");

    let rejected = json["error"]["details"]["rejected"].as_array().unwrap();
    let codes: Vec<&str> = rejected
        .iter()
        .map(|r| r["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, vec!["ISSUE_NOT_FOUND"], "{rejected:?}");

    // Nothing was written.
    let show = cli
        .command(["issue", "show", &a, "--json"])
        .output()
        .unwrap();
    let json_a: serde_json::Value = serde_json::from_slice(&show.stdout).unwrap();
    let deps: Vec<&str> = json_a["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap())
        .collect();
    assert_eq!(deps, vec![b.as_str()]);
}

/// A cycle among the targets rejects the batch beside an implied sibling: the
/// text and JSON forms name only the cycle edge, with its cycle.
#[test]
fn test_cli_dep_add_cycle_rejection_names_only_the_cycle_edge() {
    let cli = JitCli::with_repository(setup_test_repo_with_taxonomy().temp);
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|title| cli.create_issue(["-t", title]).unwrap());
    cli.run(["dep", "add", &a, &b]).unwrap();
    cli.run(["dep", "add", &b, &c]).unwrap();
    cli.run(["dep", "add", &d, &a]).unwrap();
    // The edge check searches from D, so the cycle A -> D closes reads D, A, D.
    let cycle_message = format!("Dependency cycle: {d} → {a} → {d}");

    let out = cli.command(["dep", "add", &a, &d, &c]).output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(&cycle_message), "{stderr}");

    let out_json = cli
        .command(["dep", "add", &a, &d, &c, "--json"])
        .output()
        .unwrap();
    assert!(!out_json.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out_json.stdout).unwrap();
    let [rejected] = json["error"]["details"]["rejected"]
        .as_array()
        .unwrap()
        .as_slice()
    else {
        panic!("only the cycle edge is rejected: {json}");
    };
    assert_eq!(rejected["to"], d);
    assert_eq!(rejected["code"], "CYCLE_DETECTED");
    assert_eq!(rejected["message"], cycle_message);
}

/// A too-short id prefix in either `dep add` position is refused as an invalid
/// prefix (human message and `INVALID_ID_PREFIX` under `--json`).
#[test]
fn test_cli_dep_add_too_short_prefix_rejected_in_both_positions() {
    let cli = JitCli::initialised().unwrap();
    let a = cli.create_issue(["--title", "A"]).unwrap();
    let b = cli.create_issue(["--title", "B"]).unwrap();

    let short_from = cli.command(["dep", "add", "ab", &b]).output().unwrap();
    assert!(!short_from.status.success());
    assert!(String::from_utf8_lossy(&short_from.stderr).contains("at least 4 characters"));

    [
        ["dep", "add", "ab", &b, "--json"],
        ["dep", "add", &a, "ab", "--json"],
    ]
    .into_iter()
    .for_each(|args| {
        let out = cli.command(args).output().unwrap();
        assert!(!out.status.success(), "{args:?}");
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["error"]["code"], "INVALID_ID_PREFIX", "{args:?}");
    });
}

/// `dep rm` validates `<from>` and `<target>` identically: a too-short prefix in
/// either position fails with the same message, not a silent no-op.
#[test]
fn test_cli_dep_rm_validates_both_positions_symmetrically() {
    let cli = JitCli::initialised().unwrap();
    let dependent = cli.create_issue(["--title", "Dependent"]).unwrap();
    let dependency = cli.create_issue(["--title", "Dependency"]).unwrap();
    cli.run(["dep", "add", &dependent, &dependency]).unwrap();

    [
        ["dep", "rm", "ab", &dependency],
        ["dep", "rm", &dependent, "ab"],
    ]
    .into_iter()
    .for_each(|args| {
        let out = cli.command(args).output().unwrap();
        assert!(!out.status.success(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("at least 4 characters"),
            "{args:?}"
        );
    });
}

/// An ambiguous id prefix in either `dep add` position is refused as
/// `AMBIGUOUS_ID` under `--json`.
#[test]
fn test_cli_dep_add_ambiguous_prefix_rejected_in_both_positions() {
    let cli = JitCli::initialised().unwrap();
    let (prefix, _) = seed_ambiguous_prefix(&cli).unwrap();
    let other = cli.create_issue(["--title", "Other"]).unwrap();

    [
        ["dep", "add", &prefix, &other, "--json"],
        ["dep", "add", &other, &prefix, "--json"],
    ]
    .into_iter()
    .for_each(|args| {
        let out = cli.command(args).output().unwrap();
        assert!(!out.status.success(), "{args:?}");
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["error"]["code"], "AMBIGUOUS_ID", "{args:?}");
    });
}
