//! `jit validate` reports a document reference naming a directory as an
//! unsupported artifact type, in the working tree and at a pinned commit.

use jit::test_cli::JitCli;
use std::fs;

#[test]
fn test_validate_reports_direct_directory_reference_as_unsupported_artifact_type() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().run(["init"]).unwrap();

    let issue_id = cli
        .create_issue([
            "--title",
            "Directory reference",
            "--description",
            "Description",
        ])
        .unwrap();
    fs::create_dir_all(cli.root().join("dev/studies")).unwrap();

    cli.run(["doc", "add", &issue_id, "dev/studies"]).unwrap();

    let output = cli.command(["validate"]).output().unwrap();
    assert!(!output.status.success());
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("unsupported artifact type"));
    assert!(report.contains("dev/studies"));
    assert!(!report.contains("not found"));
}

#[test]
fn test_pinned_directory_reference_is_unsupported_at_its_commit() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().run(["init"]).unwrap();

    let issue_id = cli
        .create_issue([
            "--title",
            "Pinned directory reference",
            "--description",
            "Description",
        ])
        .unwrap();
    fs::create_dir_all(cli.root().join("dev/studies")).unwrap();
    fs::write(cli.root().join("dev/studies/.keep"), "tracked directory\n").unwrap();
    cli.commit("add pinned directory reference").unwrap();
    let pin = cli.git(["rev-parse", "HEAD"]).unwrap().trim().to_owned();

    cli.run(["doc", "add", &issue_id, "dev/studies", "--commit", &pin])
        .unwrap();

    fs::remove_dir_all(cli.root().join("dev/studies")).unwrap();
    fs::write(cli.root().join("dev/studies"), "now a file\n").unwrap();
    cli.commit("replace pinned directory reference").unwrap();

    let output = cli.command(["validate"]).output().unwrap();
    assert!(!output.status.success());
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("unsupported artifact type"));
    assert!(report.contains("dev/studies"));
    assert!(!report.contains("not found"));
}
