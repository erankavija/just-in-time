//! The gate registry is a hand-edited file: an edit takes effect on the next
//! command, and `jit validate` reports a malformed or inconsistent edit naming
//! the file and the entry.

use jit::test_cli::JitCli;
use serde_json::Value;
use std::fs;

const REVIEW_GATE: &str = "[[gates]]\nkey = \"review\"\ntitle = \"Review\"\n\
                           description = \"Review\"\nstage = \"postcheck\"\nmode = \"manual\"\n";

/// A gate appended to the `.jit/gates.toml` that `jit init` wrote is
/// requirable on the next command; removing it makes the next requirement
/// fail as not found.
#[test]
fn test_gate_add_follows_each_edit_of_gates_toml() {
    let cli = JitCli::initialised().unwrap();
    let gates = cli.root().join(".jit/gates.toml");
    let initialised = fs::read_to_string(&gates).unwrap();
    let id = cli.create_issue(["--title", "Gated"]).unwrap();

    fs::write(&gates, format!("{initialised}\n{REVIEW_GATE}")).unwrap();
    cli.run(["gate", "add", &id, "review"]).unwrap();

    fs::write(&gates, &initialised).unwrap();
    let other = cli.create_issue(["--title", "Other"]).unwrap();
    let refused = cli
        .command(["gate", "add", &other, "review", "--json"])
        .output()
        .unwrap();
    let report: Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert_eq!(report["error"]["code"], "GATE_NOT_FOUND", "{report}");
}

/// A malformed entry and a mode/checker conflict each fail validation with a
/// message naming the registry file and the gate.
#[test]
fn test_validate_names_file_and_entry_of_a_malformed_or_inconsistent_gate() {
    let cli = JitCli::initialised().unwrap();
    let gates = cli.root().join(".jit/gates.toml");
    for (edit, entry) in [
        (REVIEW_GATE.replace("title", "titel"), "gate 'review'"),
        (REVIEW_GATE.replace("manual", "auto"), "gate 'review'"),
    ] {
        fs::write(&gates, edit).unwrap();

        let output = cli.command(["validate"]).output().unwrap();

        assert_eq!(output.status.code(), Some(4), "{output:?}");
        let printed = String::from_utf8_lossy(&output.stdout);
        assert!(
            printed.contains(".jit/gates.toml") && printed.contains(entry),
            "{printed}"
        );
    }
}
