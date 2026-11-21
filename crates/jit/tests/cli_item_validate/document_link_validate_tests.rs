//! `jit validate` reports the broken links and missing assets of the documents
//! an issue owns or references, naming the document and the target.

use jit::test_cli::JitCli;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// The `document-link` finding messages of a failed `jit validate --json` run.
fn document_link_findings(cli: &JitCli, args: &[&str]) -> Vec<String> {
    let output = cli.command(args).output().unwrap();
    assert_eq!(output.status.code(), Some(4), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let details = &report["error"]["details"];
    details["rule_findings"]
        .as_array()
        .or_else(|| details["findings"].as_array())
        .unwrap_or_else(|| panic!("no findings in {report}"))
        .iter()
        .filter(|finding| finding["rule"] == "document-link")
        .map(|finding| finding["message"].as_str().unwrap().to_owned())
        .collect()
}

/// A Markdown document linking to `target` and embedding `asset`.
fn write_document(path: &Path, target: &str, asset: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!("# Notes\n\nSee [the target]({target}).\n\n![diagram]({asset})\n"),
    )
    .unwrap();
}

/// A finding names its document and target, for the issue's owned and
/// referenced documents, in whole-repository and issue-scoped validation.
#[test]
fn test_validate_names_document_and_target_of_broken_links_and_missing_assets() {
    let cli = JitCli::initialised().unwrap();
    let id = cli
        .create_issue(["--title", "Documented", "--slug", "documented"])
        .unwrap();
    let owned_dir = cli.run(["doc", "dir", &id]).unwrap();
    write_document(
        &Path::new(owned_dir.trim()).join("plan.md"),
        "absent-owned.md",
        "owned.png",
    );
    write_document(
        &cli.root().join("docs/ref.md"),
        "absent-referenced.md",
        "referenced.png",
    );
    cli.run(["doc", "add", &id, "docs/ref.md"]).unwrap();

    for args in [&["validate", "--json"][..], &["validate", &id, "--json"]] {
        let findings = document_link_findings(&cli, args);
        for (document, target) in [
            ("/plan.md'", "absent-owned.md"),
            ("/plan.md'", "owned.png"),
            ("docs/ref.md'", "absent-referenced.md"),
            ("docs/ref.md'", "referenced.png"),
        ] {
            assert!(
                findings
                    .iter()
                    .any(|message| message.contains(document) && message.contains(target)),
                "{args:?}: no finding names {document} and {target}: {findings:?}"
            );
        }
    }
}

/// A document in a store kept in its own repository links into the code
/// checkout through the document-location mapping: a present code file
/// resolves and an absent one is reported.
#[test]
fn test_validate_resolves_a_store_document_link_into_the_code_checkout() {
    let (_primary, linked, _store) = JitCli::linked_checkouts_over_store_repository().unwrap();
    let id = linked
        .create_issue(["--title", "Stored", "--slug", "stored"])
        .unwrap();
    fs::write(linked.root().join("present.md"), "# Present\n").unwrap();
    let owned_dir = linked.run(["doc", "dir", &id]).unwrap();
    let owned = Path::new(owned_dir.trim());
    fs::create_dir_all(owned).unwrap();
    fs::write(
        owned.join("plan.md"),
        "# Plan\n\n[present](../../../present.md) and [absent](../../../absent.md)\n",
    )
    .unwrap();

    let findings = document_link_findings(&linked, &["validate", &id, "--json"]);

    assert!(
        findings
            .iter()
            .any(|message| message.contains("/plan.md'") && message.contains("absent.md")),
        "{findings:?}"
    );
    assert!(
        findings
            .iter()
            .all(|message| !message.contains("present.md")),
        "{findings:?}"
    );
}

/// A pinned reference's assets are discovered from its content at the commit
/// and judged there: an image absent at that commit is reported even when the
/// working tree now holds it.
#[test]
fn test_validate_reports_a_missing_image_in_a_pinned_document_at_its_commit() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap();
    let id = cli.create_issue(["--title", "Pinned"]).unwrap();
    fs::create_dir_all(cli.root().join("docs")).unwrap();
    fs::write(
        cli.root().join("docs/pinned.md"),
        "# Pinned\n\n![diagram](missing.png)\n",
    )
    .unwrap();
    cli.commit("pinned document").unwrap();
    cli.run(["doc", "add", &id, "docs/pinned.md", "--commit", "HEAD"])
        .unwrap();
    fs::write(cli.root().join("docs/missing.png"), b"png").unwrap();

    let findings = document_link_findings(&cli, &["validate", "--json"]);

    assert!(
        findings
            .iter()
            .any(|message| message.contains("docs/pinned.md'") && message.contains("missing.png")),
        "{findings:?}"
    );
}

/// An asset target that escapes the repository is reported, and every other
/// asset of the document is still checked.
#[test]
fn test_validate_reports_an_escaping_asset_beside_a_missing_one() {
    let cli = JitCli::initialised().unwrap();
    let id = cli.create_issue(["--title", "Documented"]).unwrap();
    fs::create_dir_all(cli.root().join("docs")).unwrap();
    fs::write(
        cli.root().join("docs/ref.md"),
        "# Notes\n\n![escape](../../outside.png)\n\n![missing](missing.png)\n",
    )
    .unwrap();
    cli.run(["doc", "add", &id, "docs/ref.md"]).unwrap();

    let findings = document_link_findings(&cli, &["validate", "--json"]);

    for target in ["../../outside.png", "missing.png"] {
        assert!(
            findings
                .iter()
                .any(|message| message.contains("docs/ref.md'") && message.contains(target)),
            "no finding names docs/ref.md and {target}: {findings:?}"
        );
    }
}

/// An unpinned reference whose working-tree file is gone resolves at `HEAD`,
/// and its assets are discovered from and judged at that version.
#[test]
fn test_validate_reports_a_missing_image_in_a_document_resolved_at_head() {
    let cli = JitCli::initialised().unwrap();
    cli.init_git().unwrap();
    let id = cli.create_issue(["--title", "Committed"]).unwrap();
    let document = cli.root().join("docs/committed.md");
    fs::create_dir_all(document.parent().unwrap()).unwrap();
    fs::write(&document, "# Committed\n\n![diagram](missing.png)\n").unwrap();
    cli.run(["doc", "add", &id, "docs/committed.md"]).unwrap();
    cli.commit("committed document").unwrap();
    fs::remove_file(&document).unwrap();

    let findings = document_link_findings(&cli, &["validate", "--json"]);

    assert!(
        findings.iter().any(
            |message| message.contains("docs/committed.md'") && message.contains("missing.png")
        ),
        "{findings:?}"
    );
}
