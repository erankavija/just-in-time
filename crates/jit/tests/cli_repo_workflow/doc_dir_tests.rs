//! Integration tests for `jit doc dir`, the issue document directory resolver.
//!
//! The issue and directory fixtures below are crate-visible: the sibling
//! `issue_documents_cli_tests` module resolves directories through the same
//! `doc dir` run (`@/invariant/shared-test-contracts`).
use jit::domain::identity::IssueId;
use jit::test_cli::JitCli;
use std::fs;
use std::path::PathBuf;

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
