//! `jit --version` and `jit version` report package identity and build metadata.

use jit::test_cli::JitCli;

#[test]
fn test_global_version_flag_reports_package_version_and_profile() {
    let cli = JitCli::uninitialised().unwrap();

    let stdout = cli.run(["--version"]).unwrap();

    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
    assert!(stdout.contains("profile"));
}

#[test]
fn test_version_command_reports_human_readable_metadata_without_repo() {
    let cli = JitCli::uninitialised().unwrap();

    let stdout = cli
        .run(["version"])
        .expect("version command should not require .jit");

    assert!(stdout.contains("Version:"));
    assert!(stdout.contains("Profile:"));
    assert!(stdout.contains("Target:"));
}

#[test]
fn test_version_command_reports_json_metadata_without_repo() {
    let cli = JitCli::uninitialised().unwrap();

    let json = cli
        .run_json(["version"])
        .expect("version --json should not require .jit and emit JSON");
    assert_eq!(json["package"].as_str(), Some("jit"));
    assert_eq!(json["version"].as_str(), Some(env!("CARGO_PKG_VERSION")));
    assert!(json.get("build_profile").is_some());
    assert!(json.get("target").is_some());
}
