//! Integration tests for the read-only `jit doc` commands
//!
//! Tests for:
//! - doc show without git
//! - doc show with git
//! - doc show with --at commit
//! - doc dir, the issue document directory resolver
//!
//! The issue and directory fixtures below are crate-visible: the sibling
//! `issue_documents_cli_tests` module resolves directories through the same
//! `doc dir` run (`@/invariant/shared-test-contracts`).
use jit::domain::identity::IssueId;
use jit::test_cli::JitCli;
use std::fs;
use std::path::PathBuf;

#[test]
fn test_doc_show_without_git() {
    let cli = JitCli::initialised().unwrap();
    let issue_id = cli
        .create_issue(["--title", "Test Issue"])
        .unwrap()
        .parse::<IssueId>()
        .unwrap();
    let short_id = issue_id.short_id();
    fs::write(
        cli.root().join("design.md"),
        "# Design Document\n\nThis is a test document.",
    )
    .unwrap();
    cli.run([
        "doc",
        "add",
        short_id,
        "design.md",
        "--label",
        "Design Doc",
        "--doc-type",
        "design",
    ])
    .unwrap();

    let document = cli
        .run_json(["doc", "show", short_id, "design.md"])
        .unwrap();
    assert!(document["content"]
        .as_str()
        .unwrap()
        .contains("# Design Document"));
    assert_eq!(document["commit"], "working-tree");

    cli.run([
        "doc",
        "add",
        short_id,
        "design.md",
        "--commit",
        "HEAD",
        "--skip-scan",
    ])
    .unwrap();
    let output = cli
        .command(["doc", "show", short_id, "design.md"])
        .output()
        .unwrap();
    assert!(!output.status.success(), "a pinned read requires git");
}

#[test]
fn test_doc_show_with_git() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap();
    let issue_id = cli
        .create_issue(["--title", "Test Issue"])
        .unwrap()
        .parse::<IssueId>()
        .unwrap();
    let short_id = issue_id.short_id();
    fs::write(
        cli.root().join("design.md"),
        "# Design Document\n\nCommitted content.",
    )
    .unwrap();
    cli.git(["add", "design.md"]).unwrap();
    cli.git(["commit", "-q", "-m", "Add design doc"]).unwrap();
    cli.run(["doc", "add", short_id, "design.md"]).unwrap();

    let output = cli
        .command(["doc", "show", short_id, "design.md"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("# Design Document"));
    assert!(stdout.contains("Committed content"));
}

/// Every string leaf in `payload`, so a rejection can be asserted to carry a
/// diagnostic naming the offending input without pinning the envelope's member
/// names.
fn string_leaves(payload: &serde_json::Value) -> Vec<&str> {
    match payload {
        serde_json::Value::String(text) => vec![text.as_str()],
        serde_json::Value::Array(items) => items.iter().flat_map(string_leaves).collect(),
        serde_json::Value::Object(members) => members.values().flat_map(string_leaves).collect(),
        _ => Vec::new(),
    }
}

/// Create an issue titled `title`, with `slug` when given, answering its id.
pub(crate) fn create_issue(cli: &JitCli, title: &str, slug: Option<&str>) -> IssueId {
    let mut args = vec!["--title", title];
    args.extend(slug.iter().flat_map(|slug| ["--slug", *slug]));
    cli.create_issue(args).unwrap().parse().unwrap()
}

/// `doc dir --json` for `id`: the repository-relative directory and the
/// absolute path.
pub(crate) fn document_directory(cli: &JitCli, id: &str) -> (String, PathBuf) {
    let resolved = cli.run_json(["doc", "dir", id]).unwrap();
    (
        resolved["directory"].as_str().unwrap().to_string(),
        PathBuf::from(resolved["path"].as_str().unwrap()),
    )
}

#[test]
fn test_doc_dir_names_the_short_id_and_slug_directory_in_the_data_root() {
    let cli = JitCli::initialised().unwrap();
    let named = create_issue(&cli, "Named", Some("stable-docs"));
    let bare = create_issue(&cli, "Bare", None);
    let docs = cli.root().join(".jit/docs");

    for (issue, name) in [
        (&named, format!("{}-stable-docs", named.short_id())),
        (&bare, bare.short_id().to_string()),
    ] {
        let (directory, path) = document_directory(&cli, issue.short_id());
        assert_eq!(directory, format!(".jit/docs/{name}"));
        assert_eq!(path, docs.join(&name));
        let printed = cli.run(["doc", "dir", issue.short_id()]).unwrap();
        assert_eq!(
            printed.trim(),
            path.to_str().unwrap(),
            "human output is the bare path"
        );
    }
    assert!(
        !docs.exists(),
        "doc dir names the directory and creates nothing"
    );
}

#[test]
fn test_doc_dir_resolves_the_same_path_once_the_directory_exists() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Existing", Some("existing"));
    let before = document_directory(&cli, issue.short_id());
    fs::create_dir_all(&before.1).unwrap();
    fs::write(before.1.join("plan.md"), "# plan\n").unwrap();

    assert_eq!(document_directory(&cli, issue.short_id()), before);
}

#[test]
fn test_doc_dir_resolves_in_the_docs_directory_of_a_relocated_data_root() {
    let (primary, _linked, store) = JitCli::linked_checkouts_over_external_store().unwrap();
    let env = [("JIT_DATA_DIR", &store)];
    let created = primary
        .command_with_env(
            ["issue", "create", "Relocated", "--slug", "moved", "--json"],
            env,
        )
        .output()
        .unwrap();
    assert!(created.status.success(), "{created:?}");
    let created: serde_json::Value = serde_json::from_slice(&created.stdout).unwrap();
    let short_id = created["short_id"].as_str().unwrap();

    let resolved = primary
        .command_with_env(["doc", "dir", short_id, "--json"], env)
        .output()
        .unwrap();
    assert!(resolved.status.success(), "{resolved:?}");
    let resolved: serde_json::Value = serde_json::from_slice(&resolved.stdout).unwrap();
    assert_eq!(
        PathBuf::from(resolved["path"].as_str().unwrap()),
        store.join("docs").join(format!("{short_id}-moved"))
    );
}

#[test]
fn test_doc_dir_resolves_under_the_configured_documents_root() {
    let cli = JitCli::initialised().unwrap();
    let config = cli.root().join(".jit/config.toml");
    let declared = fs::read_to_string(&config).unwrap();
    fs::write(
        &config,
        format!("{declared}\n[documentation]\nroot = \"notes/issues\"\n"),
    )
    .unwrap();
    let issue = create_issue(&cli, "Relocated documents", Some("kept"));

    let (directory, path) = document_directory(&cli, issue.short_id());
    let name = format!("{}-kept", issue.short_id());
    assert_eq!(directory, format!("notes/issues/{name}"));
    assert_eq!(path, cli.root().join("notes/issues").join(name));
}

#[test]
fn test_doc_dir_takes_the_issue_alone() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "One argument", None);

    let output = cli
        .command(["doc", "dir", issue.short_id(), "dev/active"])
        .output()
        .unwrap();
    assert!(!output.status.success(), "an area argument is not accepted");
}

#[test]
fn test_doc_dir_rejects_an_unknown_issue_identifier() {
    let cli = JitCli::initialised().unwrap();
    let unknown = "deadbeef";

    let output = cli
        .command(["doc", "dir", unknown, "--json"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        string_leaves(&payload)
            .iter()
            .any(|text| text.contains(unknown)),
        "the rejection names the identifier: {payload}"
    );
}

fn failure_of(output: &std::process::Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).expect("failure envelope on stdout")
}

#[test]
fn test_doc_show_missing_document_reports_document_not_found() {
    let cli = JitCli::initialised().unwrap();
    let issue_id = cli.create_issue(["--title", "Test"]).unwrap();

    let output = cli
        .command([
            "doc",
            "show",
            issue_id.as_str(),
            "docs/missing.md",
            "--json",
        ])
        .output()
        .unwrap();

    let code = jit::output::ErrorCode::DocumentNotFound;
    assert_eq!(failure_of(&output)["error"]["code"], code.as_str());
    assert_eq!(output.status.code(), Some(code.exit_code() as i32));
}

#[cfg(unix)]
#[test]
fn test_doc_show_document_outside_repository_reports_invalid_argument() {
    let cli = JitCli::initialised().unwrap();
    let issue_id = cli.create_issue(["--title", "Test"]).unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secret.md"), "# outside").unwrap();
    let link = cli.root().join("escape");
    fs::create_dir(&link).unwrap();
    fs::write(link.join("secret.md"), "# inside").unwrap();
    cli.run(["doc", "add", issue_id.as_str(), "escape/secret.md"])
        .unwrap();
    fs::remove_dir_all(&link).unwrap();
    std::os::unix::fs::symlink(outside.path(), &link).unwrap();

    let output = cli
        .command([
            "doc",
            "show",
            issue_id.as_str(),
            "escape/secret.md",
            "--json",
        ])
        .output()
        .unwrap();

    let code = jit::output::ErrorCode::InvalidArgument;
    assert_eq!(failure_of(&output)["error"]["code"], code.as_str());
    assert_eq!(output.status.code(), Some(code.exit_code() as i32));
}
