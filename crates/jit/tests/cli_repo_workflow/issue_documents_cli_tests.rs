//! Integration tests for the documents an issue owns: the files in the
//! directory `jit doc dir` resolves, listed beside its external references.
//! Each directory comes from the sibling `doc_show_tests` fixtures, so no
//! expectation here restates the naming rule.

use super::doc_show_tests::{create_issue, document_directory};
use super::linked_checkout_write_policy_tests::store_bytes;
use jit::test_cli::JitCli;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Write `content` at `path`, creating its parents.
fn write_file(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().expect("a file sits in a directory")).unwrap();
    fs::write(path, content).unwrap();
}

/// Run `args` with `--json` and parse stdout, whatever the exit status.
fn json_output(cli: &JitCli, args: &[&str]) -> Value {
    let args = args.iter().copied().chain(["--json"]).collect::<Vec<_>>();
    let output = cli.command(&args).output().unwrap();
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "jit {args:?} prints JSON ({error}): {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// The `(path, origin)` of each entry `doc list --json` reports for `id`.
fn listed(cli: &JitCli, id: &str) -> Vec<(String, String)> {
    let listing = json_output(cli, &["doc", "list", id]);
    let documents = listing["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("doc list wraps a documents collection: {listing}"));
    assert_eq!(listing["count"], documents.len(), "{listing}");
    documents
        .iter()
        .map(|document| {
            (
                document["path"].as_str().unwrap().to_string(),
                document["origin"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn test_doc_list_labels_owned_files_and_external_references_in_one_envelope() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Owner", Some("owner"));
    let (directory, path) = document_directory(&cli, issue.short_id());
    write_file(&path.join("plan.md"), "# plan\n");
    write_file(&path.join("notes/sketch.txt"), "sketch\n");
    write_file(&cli.root().join("docs/design.md"), "# design\n");
    write_file(&cli.root().join(".jit/docs/elsewhere/x.md"), "x\n");
    cli.run(["doc", "add", issue.short_id(), "docs/design.md"])
        .unwrap();

    let entries = listed(&cli, issue.short_id());

    let owned = |file: &str| (format!("{directory}/{file}"), "owned".to_string());
    assert_eq!(
        entries,
        vec![
            owned("notes/sketch.txt"),
            owned("plan.md"),
            ("docs/design.md".to_string(), "external".to_string()),
        ]
    );
}

#[test]
fn test_doc_list_of_an_issue_with_neither_is_an_empty_envelope() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Nothing", None);
    assert!(listed(&cli, issue.short_id()).is_empty());
}

#[test]
fn test_doc_add_refuses_a_path_inside_the_issue_directory_and_writes_nothing() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Owner", Some("owner"));
    let (directory, path) = document_directory(&cli, issue.short_id());
    write_file(&path.join("plan.md"), "# plan\n");
    let before = store_bytes(cli.root());

    let refused = json_output(
        &cli,
        &[
            "doc",
            "add",
            issue.short_id(),
            &format!("{directory}/plan.md"),
        ],
    );

    assert!(
        refused["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains(&directory)),
        "the refusal names the directory: {refused}"
    );
    assert_eq!(
        store_bytes(cli.root()),
        before,
        "the refusal writes nothing"
    );
}

#[test]
fn test_doc_check_links_checks_an_owned_document() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Owner", None);
    let (directory, path) = document_directory(&cli, issue.short_id());
    write_file(
        &path.join("plan.md"),
        "[design](design.md)\n[gone](missing.md)\n",
    );
    write_file(&path.join("design.md"), "# design\n");

    let scope = format!("issue:{}", issue.short_id());
    // A broken link makes the command fail, carrying the report as `error.details`.
    let envelope = json_output(&cli, &["doc", "check-links", "--scope", &scope]);
    let report = envelope
        .pointer("/error/details")
        .cloned()
        .unwrap_or(envelope);
    let plan = format!("{directory}/plan.md");
    assert!(
        report["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|error| error["document"] == plan.as_str() && error["link"] == "missing.md"),
        "the owned document's links are checked: {report}"
    );
}

#[test]
fn test_doc_show_displays_an_owned_document() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Owner", None);
    let (directory, path) = document_directory(&cli, issue.short_id());
    write_file(&path.join("plan.md"), "owned plan body\n");

    let output = cli
        .command([
            "doc",
            "show",
            issue.short_id(),
            &format!("{directory}/plan.md"),
        ])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("owned plan body"));
}

#[test]
fn test_doc_list_includes_documents_merged_from_a_linked_worktree_without_a_tracker_write() {
    let (primary, linked) = JitCli::linked_checkouts().unwrap();
    let issue = create_issue(&primary, "Owner of merged documents", Some("merged"));
    let (directory, _) = document_directory(&primary, issue.short_id());
    let document = format!("{directory}/report.md");

    write_file(&linked.root().join(&document), "# worker report\n");
    linked.git(["add", document.as_str()]).unwrap();
    linked.git(["commit", "-qm", "worker document"]).unwrap();
    let branch = linked.git(["branch", "--show-current"]).unwrap();

    let owned = (document, "owned".to_string());
    assert!(!listed(&primary, issue.short_id()).contains(&owned));
    let store_before_merge = store_bytes(primary.root());
    primary
        .git(["merge", "-q", "--ff-only", branch.trim()])
        .unwrap();

    assert!(listed(&primary, issue.short_id()).contains(&owned));
    let mut store_after_merge = store_bytes(primary.root());
    store_after_merge.retain(|path, _| !path.starts_with(Path::new("docs")));
    assert_eq!(
        store_after_merge, store_before_merge,
        "listing the merged document writes nothing to the tracker"
    );
}

#[test]
fn test_reading_an_issue_and_running_its_gate_store_no_owned_document() {
    let cli = JitCli::initialised().unwrap();
    let issue = create_issue(&cli, "Owner", None);
    let id = issue.short_id();
    let (directory, path) = document_directory(&cli, id);
    let owned = format!("{directory}/plan.md");
    write_file(&path.join("plan.md"), "# owned\n");
    cli.run([
        "gate",
        "define",
        "docs-gate",
        "--title",
        "Docs",
        "--description",
        "Passes",
        "--mode",
        "auto",
        "--checker-command",
        "true",
    ])
    .unwrap();
    cli.run(["gate", "add", id, "docs-gate"]).unwrap();

    let shown = json_output(&cli, &["issue", "show", id]);
    cli.run(["gate", "evaluate", id, "docs-gate"]).unwrap();

    assert!(
        shown["documents"]
            .as_array()
            .unwrap()
            .iter()
            .any(|document| {
                document["path"] == owned.as_str() && document["origin"] == "owned"
            }),
        "issue show reports the owned document: {shown}"
    );
    assert!(
        store_bytes(cli.root())
            .iter()
            .filter(|(path, _)| path.starts_with("issues"))
            .all(|(_, bytes)| !String::from_utf8_lossy(bytes).contains(&owned)),
        "no issue record names the owned document"
    );
}

#[test]
fn test_validate_recover_and_the_data_ignore_file_accept_a_populated_docs_directory() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap().commit("base").unwrap();
    let issue = create_issue(&cli, "Owner", Some("owner"));
    let (directory, path) = document_directory(&cli, issue.short_id());
    write_file(&path.join("plan.md"), "# plan\n");
    write_file(&path.join("assets/diagram.svg"), "<svg/>\n");

    for command in [["validate"], ["recover"]] {
        let output = cli.command(command).output().unwrap();
        assert!(output.status.success(), "jit {command:?}: {output:?}");
    }
    let ignored = cli
        .program_command(
            "git",
            ["check-ignore", "-q", &format!("{directory}/plan.md")],
        )
        .status()
        .unwrap();
    assert_eq!(
        ignored.code(),
        Some(1),
        "version control carries the document"
    );
}
