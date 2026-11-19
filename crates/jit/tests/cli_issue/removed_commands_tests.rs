//! Commands that wrapped `git`, `cat`, `tail` or `jq` no longer exist.

use jit::test_cli::JitCli;

/// Each removed invocation with the subcommand name clap rejects.
const REMOVED: &[(&[&str], &str)] = &[
    (&["doc", "show", "deadbeef", "a.md"], "show"),
    (&["doc", "history", "deadbeef", "a.md"], "history"),
    (
        &["doc", "diff", "deadbeef", "a.md", "--from", "HEAD"],
        "diff",
    ),
    (&["doc", "assets", "list", "deadbeef", "a.md"], "assets"),
    (&["snapshot", "export"], "snapshot"),
    (&["events", "tail"], "events"),
    (&["events", "query"], "events"),
    (&["worktree", "list"], "list"),
    (&["graph", "export"], "export"),
    (&["label", "namespaces"], "label"),
    (&["label", "values", "type"], "label"),
    (&["search", "needle"], "search"),
];

#[test]
fn test_removed_commands_fail_as_unrecognized_subcommands() {
    let cli = JitCli::initialised().unwrap();

    for (args, rejected) in REMOVED {
        let output = cli.command(*args).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.contains(&format!("unrecognized subcommand '{rejected}'")),
            "{args:?}: {stderr}"
        );
    }
}
