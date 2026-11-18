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

/// Run `args --json` in `cli` over the store at `store`, parsing stdout.
fn json_over_store(cli: &JitCli, store: &Path, args: &[&str]) -> Value {
    let args = args.iter().copied().chain(["--json"]).collect::<Vec<_>>();
    let output = cli
        .command_with_env(&args, [("JIT_DATA_DIR", store)])
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("jit {args:?} prints JSON ({error}): {output:?}"))
}

#[test]
fn test_doc_check_links_reads_an_owned_document_of_a_relocated_store() {
    let (primary, _linked, store) = JitCli::linked_checkouts_over_external_store().unwrap();
    let created = json_over_store(&primary, &store, &["issue", "create", "Owner"]);
    let id = created["short_id"].as_str().unwrap();
    let resolved = json_over_store(&primary, &store, &["doc", "dir", id]);
    let path = Path::new(resolved["path"].as_str().unwrap());
    write_file(&path.join("plan.md"), "[gone](missing.md)\n");

    let scope = format!("issue:{id}");
    let envelope = json_over_store(&primary, &store, &["doc", "check-links", "--scope", &scope]);
    let plan = format!("{}/plan.md", resolved["directory"].as_str().unwrap());
    assert!(
        envelope["error"]["details"]["errors"]
            .as_array()
            .is_some_and(|errors| errors
                .iter()
                .any(|error| error["document"] == plan.as_str() && error["link"] == "missing.md")),
        "the owned document is read where the store keeps it: {envelope}"
    );
}

#[test]
fn test_doc_add_references_another_issues_owned_document() {
    let cli = JitCli::initialised().unwrap();
    let container = create_issue(&cli, "Container", Some("container"));
    let planning = create_issue(&cli, "Planning", None);
    let (directory, path) = document_directory(&cli, container.short_id());
    write_file(&path.join("plan.md"), "# plan\n");
    let plan = format!("{directory}/plan.md");

    cli.run(["doc", "add", planning.short_id(), &plan]).unwrap();

    assert!(listed(&cli, planning.short_id()).contains(&(plan, "external".to_string())));
}

#[test]
fn test_doc_add_pins_another_issues_owned_document_with_its_local_asset() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap();
    let container = create_issue(&cli, "Container", Some("container"));
    let planning = create_issue(&cli, "Planning", None);
    let (directory, path) = document_directory(&cli, container.short_id());
    write_file(&path.join("plan.md"), "![figure](figure.svg)\n");
    write_file(&path.join("figure.svg"), "<svg/>\n");
    cli.commit("plan").unwrap();
    let plan = format!("{directory}/plan.md");

    let added = json_output(
        &cli,
        &["doc", "add", planning.short_id(), &plan, "--commit", "HEAD"],
    );

    let assets = added["document"]["assets"]
        .as_array()
        .unwrap_or_else(|| panic!("the pinned reference records its asset: {added}"));
    assert_eq!(
        assets[0]["resolved_path"],
        format!("{directory}/figure.svg")
    );
    assert_eq!(assets[0]["asset_type"], "local", "{added}");
}

#[test]
fn test_document_history_reads_an_owned_document_from_its_store_repository() {
    let (primary, _linked, store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let issue = create_issue(&primary, "Owner", None);
    let (directory, path) = document_directory(&primary, issue.short_id());
    write_file(&path.join("plan.md"), "first\n");
    let git = |args: &[&str]| {
        let status = primary
            .program_command("git", args)
            .current_dir(&store)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    };
    git(&["add", "-A"]);
    git(&["commit", "-qm", "plan"]);
    let plan = format!("{directory}/plan.md");

    let history = json_output(&primary, &["doc", "history", issue.short_id(), &plan]);
    assert_eq!(
        history["commits"].as_array().map(Vec::len),
        Some(1),
        "{history}"
    );
    let shown = json_output(
        &primary,
        &["doc", "show", issue.short_id(), &plan, "--at", "HEAD"],
    );
    assert_eq!(shown["content"], "first\n", "{shown}");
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
