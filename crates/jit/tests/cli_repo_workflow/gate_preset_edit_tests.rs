//! A gate preset is a hand-edited TOML file: an edit takes effect on the next
//! command, and `jit validate` reports a malformed or inconsistent preset naming
//! the file and the entry.

use jit::test_cli::JitCli;
use serde_json::Value;
use std::fs;

/// A template whose single node names the preset `bundle`.
const BUNDLED_TEMPLATE: &str = r#"
[[template]]
name        = "bundled"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  gates       = ["bundle"]
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
"#;

/// A repository declaring the `lint` and `review` gates and the bundled template.
fn repository() -> JitCli {
    let cli = JitCli::with_repository(
        jit::test_utils::setup_test_repo_with_config(super::apply_cli_tests::CONFIG_TOML)
            .unwrap()
            .0,
    );
    fs::write(cli.root().join(".jit/templates.toml"), BUNDLED_TEMPLATE).unwrap();
    for key in ["lint", "review"] {
        cli.declare_gates(&format!(
            "[[gates]]\nkey = \"{key}\"\ntitle = \"{key}\"\ndescription = \"{key}\"\n\
             stage = \"postcheck\"\nmode = \"manual\"\n"
        ))
        .unwrap();
    }
    cli
}

/// Write `.jit/config/gate-presets/bundle.toml` naming `gates`.
fn write_bundle(cli: &JitCli, gates: &[&str]) {
    let presets = cli.root().join(".jit/config/gate-presets");
    fs::create_dir_all(&presets).unwrap();
    fs::write(
        presets.join("bundle.toml"),
        format!("name = \"bundle\"\ndescription = \"Bundle\"\ngates = {gates:?}\n"),
    )
    .unwrap();
}

/// The gates `jit apply bundled` attaches to a fresh epic's breakdown node.
fn applied_gates(cli: &JitCli) -> Vec<String> {
    let epic = super::create_epic(cli, "Bundled epic");
    let applied = cli.run_json(["apply", "bundled", &epic]).unwrap();
    let data = applied.get("data").unwrap_or(&applied);
    let breakdown = data["created_node_ids_by_role"]["breakdown"]
        .as_str()
        .unwrap()
        .to_owned();
    let issue = cli.run_json(["issue", "show", &breakdown]).unwrap();
    let issue = issue.get("data").unwrap_or(&issue);
    issue["gates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|gate| gate["key"].as_str().unwrap().to_owned())
        .collect()
}

/// Adding, changing and removing the preset file each change what the next
/// `jit apply` attaches.
#[test]
fn test_apply_follows_each_edit_of_a_preset_file() {
    let cli = repository();

    write_bundle(&cli, &["lint"]);
    assert_eq!(applied_gates(&cli), ["lint"]);

    write_bundle(&cli, &["lint", "review"]);
    assert_eq!(applied_gates(&cli), ["lint", "review"]);

    fs::remove_file(cli.root().join(".jit/config/gate-presets/bundle.toml")).unwrap();
    let epic = super::create_epic(&cli, "Unbundled epic");
    let refused = cli
        .command(["apply", "bundled", &epic, "--json"])
        .output()
        .unwrap();
    assert!(!refused.status.success(), "{refused:?}");
    let report: Value = serde_json::from_slice(&refused.stdout).unwrap();
    assert!(report.to_string().contains("bundle"), "{report}");
}

/// A preset file that does not parse, and one naming a gate the registry
/// lacks, fail validation with a finding naming the file and the entry.
#[test]
fn test_validate_names_file_and_entry_of_a_malformed_or_inconsistent_preset() {
    let cli = repository();
    let presets = cli.root().join(".jit/config/gate-presets");
    fs::create_dir_all(&presets).unwrap();
    for (content, entry) in [
        ("name = \"bundle\"\ngates = [\n", "bundle.toml"),
        (
            "name = \"bundle\"\ndescription = \"Bundle\"\ngates = [\"lint\", \"ghost\"]\n",
            "ghost",
        ),
    ] {
        fs::write(presets.join("bundle.toml"), content).unwrap();

        let output = cli.command(["validate"]).output().unwrap();

        assert_eq!(output.status.code(), Some(4), "{output:?}");
        let printed = String::from_utf8_lossy(&output.stdout);
        assert!(
            printed.contains(".jit/config/gate-presets/bundle.toml") && printed.contains(entry),
            "{printed}"
        );
    }
}
