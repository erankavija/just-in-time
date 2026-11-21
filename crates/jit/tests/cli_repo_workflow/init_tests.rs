//! Integration tests for `jit init`

use jit::repository_state::{
    VirtualPath, CONTROL_DIR, EVENTS_LOCK_FILE, INDEX_LOCK_FILE, RECORD_SCRATCH_DIR,
    REPO_WRITE_LOCK_FILE,
};
use jit::storage::worktree_paths::WorktreePaths;
use jit::test_cli::JitCli;
use jit::test_lease_store::history_path;
use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use tempfile::TempDir;

// ---------------------------------------------------------------------------
// Basic init
// ---------------------------------------------------------------------------

#[test]
fn test_init_excludes_machine_local_state_from_git_staging() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().commit("base").unwrap();
    cli.run(["init"]).unwrap();
    cli.create_issue(["--title", "Tracked issue"]).unwrap();

    let data = cli.root().join(".jit");
    for name in [REPO_WRITE_LOCK_FILE, EVENTS_LOCK_FILE] {
        assert!(data.join(name).is_file(), "mutation created {name}");
    }
    assert!(cli
        .root()
        .join(VirtualPath::WORKTREE_IDENTITY.repository_relative())
        .is_file());
    let local_files = [REPO_WRITE_LOCK_FILE, INDEX_LOCK_FILE, EVENTS_LOCK_FILE]
        .into_iter()
        .map(str::to_owned)
        .chain(
            [
                VirtualPath::WORKTREE_IDENTITY,
                VirtualPath::SERVER_PID,
                VirtualPath::SERVER_LOG,
            ]
            .into_iter()
            .map(|path| path.relative().as_path().to_str().unwrap().to_owned()),
        )
        .collect::<Vec<_>>();
    for name in &local_files {
        if !data.join(name).exists() {
            fs::write(data.join(name), "machine-local state\n").unwrap();
        }
    }
    for dir in [RECORD_SCRATCH_DIR, CONTROL_DIR] {
        fs::create_dir_all(data.join(dir)).unwrap();
        fs::write(data.join(dir).join("local-state"), "machine-local state\n").unwrap();
    }

    cli.git(["add", ".jit/"]).unwrap();
    let staged = cli.git(["diff", "--cached", "--name-only"]).unwrap();
    let staged = staged.lines().collect::<BTreeSet<_>>();
    assert!(staged.contains(VirtualPath::DATA_IGNORE.repository_relative().as_str()));
    assert!(staged.contains(VirtualPath::EVENTS.repository_relative().as_str()));
    let issues_prefix = format!("{}/", VirtualPath::ISSUES.repository_relative());
    assert!(staged.iter().any(|path| path.starts_with(&issues_prefix)));
    for name in local_files {
        let path = VirtualPath::data(name).unwrap().repository_relative();
        assert!(
            !staged.contains(path.as_str()),
            "machine-local path staged: {path}"
        );
    }
    for dir in [RECORD_SCRATCH_DIR, CONTROL_DIR] {
        let prefix = format!(".jit/{dir}/");
        assert!(
            !staged.iter().any(|path| path.starts_with(&prefix)),
            "machine-local directory staged: {prefix}"
        );
    }
    assert!(!cli.root().join(".gitignore").exists());
}

#[test]
fn test_init_and_validate_fix_preserve_existing_ignore_files_without_duplication() {
    use jit::config::RecordResidence;
    use jit::repository_state::render_data_root_ignore;

    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().commit("base").unwrap();
    let root_ignore = b"# adopter policy\r\n/build/\r\n";
    fs::write(cli.root().join(".gitignore"), root_ignore).unwrap();
    let ignore_path = cli
        .root()
        .join(VirtualPath::DATA_IGNORE.repository_relative());
    fs::create_dir_all(ignore_path.parent().unwrap()).unwrap();
    let mut existing = render_data_root_ignore(
        b"# authored prefix\r\n/local-notes/\r\n",
        RecordResidence::Repository,
    )
    .unwrap();
    existing.extend_from_slice(b"# authored suffix\r\n/private/\r\n");
    let stale = String::from_utf8(existing.clone())
        .unwrap()
        .replace(&format!("/{REPO_WRITE_LOCK_FILE}\n"), "");

    for args in [vec!["init"], vec!["validate", "--fix"]] {
        fs::write(&ignore_path, &stale).unwrap();
        for _ in 0..2 {
            cli.run(&args).unwrap();
            let actual = fs::read(&ignore_path).unwrap();
            assert_eq!(actual, existing);
            let entries = std::str::from_utf8(&actual)
                .unwrap()
                .lines()
                .filter(|line| line.starts_with('/'))
                .collect::<Vec<_>>();
            assert_eq!(entries.iter().collect::<BTreeSet<_>>().len(), entries.len());
            assert_eq!(
                fs::read(cli.root().join(".gitignore")).unwrap(),
                root_ignore
            );
        }
    }
}

#[test]
fn test_init_creates_config_toml_carrying_only_repository_derived_declarations() {
    let cli = JitCli::uninitialised().unwrap();
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success(), "jit init failed: {:?}", out);

    let config = cli.root().join(".jit/config.toml");
    assert!(
        config.exists(),
        ".jit/config.toml should be created by init"
    );

    let content = fs::read_to_string(&config).unwrap();
    let parsed: jit::config::JitConfig =
        toml::from_str(&content).expect("the scaffolded config.toml should parse");
    // What the engine derives from the repository: the schema version, and the
    // project name slugged from the directory it was created in.
    assert!(parsed.version.is_some(), "the schema version is declared");
    assert_eq!(
        parsed
            .project
            .as_ref()
            .and_then(|project| project.name.as_ref())
            .map(|name| name.as_str().to_string()),
        cli.root()
            .file_name()
            .and_then(|name| name.to_str())
            .map(jit::config::slugify_project_name),
        "the project name is the slugged directory name"
    );

    // A vocabulary is a declaration, and this repository made none: no types,
    // no namespaces, no item kinds, no validation defaults, no area
    // classification reaches it until it applies a package that declares them.
    assert!(parsed.type_hierarchy.is_none(), "no type hierarchy");
    assert!(parsed.namespaces.is_none(), "no namespace registry");
    assert!(parsed.item_kinds.is_none(), "no item kinds");
    assert!(parsed.validation.is_none(), "no validation defaults");
    assert!(parsed.documentation.is_none(), "no area classification");
}

#[test]
fn test_init_writes_the_rule_set_the_declared_registry_supports() {
    // REQ-01: the rule set is derived from the repository's own registry, so a
    // repository declaring none receives the label grammar alone — the one rule
    // whose assertion names no namespace and no type — and exactly the
    // projection that rule references.
    let cli = JitCli::uninitialised().unwrap();
    assert!(cli.command(["init"]).output().unwrap().status.success());

    let rules: toml::Value =
        toml::from_str(&fs::read_to_string(cli.root().join(".jit/rules.toml")).unwrap()).unwrap();
    let rules = rules["rules"].as_array().unwrap();
    let references = rules
        .iter()
        .filter_map(|rule| {
            let reference = rule["assert"].get("json-schema")?.as_str()?;
            Some(reference.rsplit('/').next().unwrap().to_string())
        })
        .collect::<BTreeSet<_>>();
    let published = fs::read_dir(cli.root().join(".jit/schemas"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<BTreeSet<_>>();

    assert_eq!(
        rules
            .iter()
            .map(|rule| rule["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["label-format"],
    );
    assert_eq!(
        published, references,
        "every published projection is one an emitted rule references"
    );

    // The scaffold is a usable repository even so: it validates, and an issue
    // can be created in it.
    let validate = cli.command(["validate", "--json"]).output().unwrap();
    assert!(
        validate.status.success(),
        "a repository declaring no vocabulary validates: {validate:?}"
    );
    let created = cli
        .command(["issue", "create", "--title", "First", "--json"])
        .output()
        .unwrap();
    assert!(
        created.status.success(),
        "a repository declaring no vocabulary accepts an issue: {created:?}"
    );
}

#[test]
fn test_init_creates_required_files() {
    let cli = JitCli::uninitialised().unwrap();
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success());

    let jit = cli.root().join(".jit");
    assert!(jit.join("index.json").exists(), "index.json missing");
    assert!(jit.join("gates.toml").exists(), "gates.toml missing");
    assert!(jit.join("events.jsonl").exists(), "events.jsonl missing");
    assert!(jit.join("config.toml").exists(), "config.toml missing");
}

#[test]
fn test_init_outside_git_scaffolds_rules_without_creating_dot_git() {
    // `jit init` in a directory that is NOT a git repo must still scaffold the
    // default rules.toml, but it must NOT create a bogus `.git` control plane:
    // the scaffold write lock (.git/jit/locks/rules.lock) is git-only, and the
    // non-git path is intentionally lockless. Successful layout discovery alone
    // does not imply Git authority for the scaffold lock.
    // Hermetic by construction: the control plane (and thus the scaffold lock) is
    // derived from the working tree that owns this `.jit` -- i.e. whether
    // `<temp>/.git` exists -- not from the ambient cwd. A fresh TempDir has no
    // `.git` of its own, so the non-git lockless path is taken even when $TMPDIR
    // itself lives inside an unrelated git worktree (as in some CI sandboxes).
    let cli = JitCli::uninitialised().unwrap();
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success(), "jit init failed: {:?}", out);

    assert!(
        cli.root().join(".jit/rules.toml").exists(),
        "init should scaffold .jit/rules.toml even outside a git repo"
    );
    assert!(
        !cli.root().join(".git").exists(),
        "init outside a git repo must not create a .git directory"
    );
}

// ---------------------------------------------------------------------------
// Idempotency
// ---------------------------------------------------------------------------

#[test]
fn test_init_idempotent_does_not_overwrite_config() {
    let cli = JitCli::uninitialised().unwrap();

    // First init
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success());

    // Mark the scaffolded config with a sentinel, keeping its declarations: a
    // second init must leave the whole authored file alone.
    let config = cli.root().join(".jit/config.toml");
    let authored = format!(
        "# CUSTOM SENTINEL\n{}",
        fs::read_to_string(&config).unwrap()
    );
    fs::write(&config, &authored).unwrap();

    // Second init — should succeed and leave config untouched
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success(), "second jit init failed");

    let content = fs::read_to_string(&config).unwrap();
    assert!(
        content.contains("CUSTOM SENTINEL"),
        "init should not overwrite existing config.toml"
    );
}

#[test]
fn test_init_idempotent_does_not_overwrite_index() {
    let cli = JitCli::uninitialised().unwrap();
    cli.command(["init"]).output().unwrap();

    // Create an issue so the store has real data
    cli.command(["issue", "create", "-t", "My issue"])
        .output()
        .unwrap();

    let index_before = fs::read_to_string(cli.root().join(".jit/index.json")).unwrap();

    // Second init
    let out = cli.command(["init"]).output().unwrap();
    assert!(out.status.success());

    let index_after = fs::read_to_string(cli.root().join(".jit/index.json")).unwrap();
    assert_eq!(
        index_before, index_after,
        "second init should not reset index.json"
    );
}

#[test]
fn test_init_json_reports_repository_id_and_created_paths_outside_git() {
    let cli = JitCli::uninitialised().unwrap();
    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "jit init --json failed: {:?}", out);

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "repository_root": cli.root().to_string_lossy(),
            "data_dir": cli.root().join(".jit").to_string_lossy(),
            "repository_id": null,
            "gitattributes_status": "not_applicable",
            "created_paths": [
                ".jit/index.json",
                ".jit/gates.toml",
                ".jit/invariants.toml",
                ".jit/events.jsonl",
                ".jit/config.toml",
                ".jit/rules.toml"
            ],
            "modified_paths": [],
            "profile": null,
            "message": "Initialized jit repository"
        })
    );
}

#[test]
fn test_init_json_reports_repository_id_inside_git() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();
    cli.commit("seed").unwrap();

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "jit init --json failed: {:?}", out);

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let repository_id = json["repository_id"]
        .as_str()
        .expect("repository_id should be a string inside a git repository");
    assert!(
        repository_id.starts_with("wt:"),
        "repository_id should be a worktree id, got: {repository_id}"
    );
}

#[test]
fn test_init_json_inside_git_reports_gitattributes_created() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "jit init --json failed: {:?}", out);

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["gitattributes_status"], "created");
    let created: Vec<&str> = json["created_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        created.contains(&".gitattributes"),
        "created_paths should report .gitattributes on a fresh init inside git, got: {created:?}"
    );
    let modified = json["modified_paths"]
        .as_array()
        .expect("modified_paths should be an array");
    assert!(
        modified.is_empty(),
        "a fresh .gitattributes is created, not modified, got: {modified:?}"
    );

    let content = fs::read_to_string(cli.root().join(".gitattributes")).unwrap();
    assert!(content.contains("# JIT merge drivers"));
}

#[test]
fn test_init_nested_glob_data_dir_claims_only_literal_events_path() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    let data_dir = r#""lead space/glob*query?[set]"#;
    fs::create_dir(cli.root().join(r#""lead space"#)).unwrap();
    let out = cli
        .command_with_env(["init"], [("JIT_DATA_DIR", data_dir)])
        .output()
        .unwrap();
    assert!(out.status.success(), "jit init failed: {out:?}");

    let attributes = fs::read_to_string(cli.root().join(".gitattributes")).unwrap();
    assert!(
        attributes.contains(
            "\"\\\"lead space/glob\\\\*query\\\\?\\\\[set\\\\]/events.jsonl\" merge=union"
        ),
        "the literal nested data root must be Git-escaped: {attributes:?}"
    );

    let literal = Command::new("git")
        .args(["check-attr", "merge", "--"])
        .arg(format!("{data_dir}/events.jsonl"))
        .current_dir(cli.root())
        .output()
        .unwrap();
    assert!(literal.status.success());
    assert!(String::from_utf8(literal.stdout)
        .unwrap()
        .ends_with("merge: union\n"));

    let wildcard_neighbor = Command::new("git")
        .args(["check-attr", "merge", "--"])
        .arg(r#""lead space/glob-neighborqueryXs/events.jsonl"#)
        .current_dir(cli.root())
        .output()
        .unwrap();
    assert!(wildcard_neighbor.status.success());
    assert!(String::from_utf8(wildcard_neighbor.stdout)
        .unwrap()
        .ends_with("merge: unspecified\n"));
}

// The claim log lives under `.git/jit/`, outside the versioned `.jit/` paths
// covered by `.gitattributes`.
#[test]
fn test_init_json_gitattributes_has_no_stale_claims_jsonl_entry() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "jit init --json failed: {:?}", out);

    let content = fs::read_to_string(cli.root().join(".gitattributes")).unwrap();
    let paths = WorktreePaths::detect_for_data_root(&cli.root().join(".jit"), cli.root()).unwrap();
    let history = history_path(&paths.shared_jit);
    assert!(
        !content.contains(history.file_name().unwrap().to_str().unwrap()),
        "claim coordination writes its log under .git/jit/, not .jit/, so \
         .gitattributes should have no merge-driver entry for the claims log, got: {content:?}"
    );
    // Positive control: the events.jsonl entry stays — events.jsonl is
    // actually persisted under the versioned .jit/ data plane.
    assert!(
        content.contains(".jit/events.jsonl merge=union"),
        "the events.jsonl merge-driver entry should still be present, got: {content:?}"
    );
}

// Re-init reports an existing merge-driver claim as unchanged and excludes
// `.gitattributes` from both created and modified paths.
#[test]
fn test_init_json_reinit_reports_gitattributes_absent_from_created_paths() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    let first = cli.command(["init", "--json"]).output().unwrap();
    assert!(first.status.success());

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success());

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["gitattributes_status"], "unchanged");
    let created: Vec<&str> = json["created_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let modified: Vec<&str> = json["modified_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        !created.contains(&".gitattributes"),
        "an already-configured .gitattributes should not be reported as created, got: {created:?}"
    );
    assert!(
        !modified.contains(&".gitattributes"),
        "an already-configured .gitattributes should not be reported as modified, got: {modified:?}"
    );
}

// Plain re-init restores a deleted `.gitattributes` merge-driver claim.
#[test]
fn test_init_json_reinit_reclaims_deleted_gitattributes() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    let first = cli.command(["init", "--json"]).output().unwrap();
    assert!(first.status.success());
    let gitattributes = cli.root().join(".gitattributes");
    assert!(gitattributes.is_file(), "fresh init creates .gitattributes");
    fs::remove_file(&gitattributes).unwrap();

    // A plain re-init (no template, no profile) over the existing root.
    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "re-init failed: {out:?}");

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["gitattributes_status"], "created");
    let created: Vec<&str> = json["created_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        created.contains(&".gitattributes"),
        "a plain re-init must re-create the deleted .gitattributes, got: {created:?}"
    );
    let content = fs::read_to_string(&gitattributes).unwrap();
    assert!(
        content.contains(".jit/events.jsonl merge=union"),
        "the re-created .gitattributes carries the events.jsonl merge driver, got: {content:?}"
    );
}

#[test]
fn test_init_json_appends_to_existing_gitattributes_reports_modified() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();

    // Pre-existing .gitattributes without the jit merge-driver block.
    fs::write(cli.root().join(".gitattributes"), "*.txt text\n").unwrap();

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "jit init --json failed: {:?}", out);

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["gitattributes_status"], "modified");
    let created: Vec<&str> = json["created_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let modified: Vec<&str> = json["modified_paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        !created.contains(&".gitattributes"),
        "an appended .gitattributes should not be reported as created, got: {created:?}"
    );
    assert!(
        modified.contains(&".gitattributes"),
        "an appended .gitattributes should be reported as modified, got: {modified:?}"
    );

    let content = fs::read_to_string(cli.root().join(".gitattributes")).unwrap();
    assert!(content.contains("*.txt text"), "original content preserved");
    assert!(
        content.contains("# JIT merge drivers"),
        "jit block appended"
    );

    // Atomic-write regression: no stray temp sibling left behind.
    let stray: Vec<_> = fs::read_dir(cli.root())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".gitattributes.") && name.ends_with(".tmp"))
        .collect();
    assert!(
        stray.is_empty(),
        "no .gitattributes.*.tmp sibling should remain, got: {stray:?}"
    );
}

#[test]
fn test_init_json_idempotent_reports_empty_created_paths() {
    let cli = JitCli::uninitialised().unwrap();
    let first = cli.command(["init", "--json"]).output().unwrap();
    assert!(first.status.success());

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(
        out.status.success(),
        "second jit init --json failed: {:?}",
        out
    );

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["created_paths"], serde_json::json!([]));
    assert_eq!(json["modified_paths"], serde_json::json!([]));
}

#[test]
fn test_init_json_disjoint_data_root_reports_canonical_plan_paths() {
    let cli = JitCli::uninitialised().unwrap();
    let external = TempDir::new().unwrap();
    let data_dir = external.path().join("repository-data");
    cli.init_git().unwrap();

    let out = cli
        .command_with_env(["init", "--json"], [("JIT_DATA_DIR", &data_dir)])
        .output()
        .unwrap();
    assert!(out.status.success(), "disjoint init failed: {out:?}");

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["data_dir"], data_dir.to_string_lossy().as_ref());
    assert_eq!(json["gitattributes_status"], "not_applicable");
    assert_eq!(
        json["created_paths"],
        serde_json::json!([
            ".jit/index.json",
            ".jit/gates.toml",
            ".jit/invariants.toml",
            ".jit/events.jsonl",
            ".jit/config.toml",
            ".jit/rules.toml"
        ])
    );
    assert!(!cli.root().join(".gitattributes").exists());
    assert!(json["modified_paths"].as_array().unwrap().is_empty());
}

#[test]
fn test_init_json_reinit_reports_only_file_restored_by_plan() {
    let cli = JitCli::uninitialised().unwrap();
    let first = cli.command(["init", "--json"]).output().unwrap();
    assert!(first.status.success());
    fs::remove_file(cli.root().join(".jit/gates.toml")).unwrap();

    let out = cli.command(["init", "--json"]).output().unwrap();
    assert!(out.status.success(), "re-init failed: {out:?}");

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json["created_paths"],
        serde_json::json!([".jit/gates.toml"])
    );
    assert_eq!(json["modified_paths"], serde_json::json!([]));
}

// ---------------------------------------------------------------------------
// Generated config is valid TOML
// ---------------------------------------------------------------------------

#[test]
fn test_init_config_is_valid_toml() {
    let cli = JitCli::uninitialised().unwrap();
    cli.command(["init"]).output().unwrap();

    let content = fs::read_to_string(cli.root().join(".jit/config.toml")).unwrap();
    // toml crate can parse it — use the library directly
    let parsed: Result<toml::Value, _> = toml::from_str(&content);
    assert!(
        parsed.is_ok(),
        "generated config.toml is not valid TOML: {:?}",
        parsed.err()
    );
}

/// Init's ignore rules hide scratch content left by a mutation, including an
/// explicitly populated commit point.
#[test]
fn test_init_inside_git_leaves_no_untracked_scratch_content_after_a_mutation() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap();
    assert!(cli.command(["init"]).output().unwrap().status.success());

    let created = cli
        .command(["issue", "create", "A mutation"])
        .output()
        .unwrap();
    assert!(
        created.status.success(),
        "jit issue create failed: {created:?}"
    );

    let scratch = format!(".jit/{}/", jit::repository_state::RECORD_SCRATCH_DIR);
    let untracked_scratch = |label: &str| {
        let status = Command::new("git")
            .args(["status", "--porcelain", "-uall"])
            .current_dir(cli.root())
            .output()
            .unwrap();
        let rendered = String::from_utf8(status.stdout).unwrap();
        assert!(
            !rendered.contains(&scratch),
            "{label}: version-control status names scratch content under {scratch}: {rendered}"
        );
    };
    untracked_scratch("after a mutation");

    fs::create_dir_all(
        cli.root()
            .join(".jit")
            .join(jit::repository_state::RECORD_SCRATCH_DIR),
    )
    .unwrap();
    fs::write(
        cli.root()
            .join(".jit")
            .join(jit::repository_state::RECORD_SCRATCH_DIR)
            .join("redo.record"),
        b"a commit point",
    )
    .unwrap();
    untracked_scratch("with a commit point under the scratch directory");
}

// ---------------------------------------------------------------------------
// Nothing outside the data root
// ---------------------------------------------------------------------------

/// Paths `git status` reports in `cli`'s checkout, untracked ones listed
/// individually, after initialization and one mutation and one read.
fn status_after_mutation_and_read(cli: &JitCli) -> Vec<String> {
    cli.create_issue(["--title", "A mutation"]).unwrap();
    cli.run(["issue", "list"]).unwrap();
    cli.git(["status", "--porcelain", "--untracked-files=all"])
        .unwrap()
        .lines()
        .map(|line| line[3..].to_owned())
        .collect()
}

/// The data root as the adopter-facing spelling of a path below it names it.
fn data_root_prefix() -> String {
    let ignore = VirtualPath::DATA_IGNORE.repository_relative();
    let root = std::path::Path::new(&ignore).parent().unwrap();
    format!("{}/", root.display())
}

/// A nested data root leaves only the versioned `.gitattributes` beside it.
#[test]
fn test_init_nested_data_root_leaves_only_gitattributes_outside_it() {
    let cli = JitCli::uninitialised().unwrap();
    cli.init_git().unwrap().commit("base").unwrap();
    cli.run(["init"]).unwrap();

    let data = data_root_prefix();
    let gitattributes = VirtualPath::GITATTRIBUTES.repository_relative();
    let outside = status_after_mutation_and_read(&cli)
        .into_iter()
        .filter(|path| !path.starts_with(&data) && *path != gitattributes)
        .collect::<Vec<_>>();
    assert!(outside.is_empty(), "jit created {outside:?}");
}

/// A store that is its own Git repository at the checkout's `.jit`
/// (`@/charter/D-28`) leaves nothing in the checkout beyond what the checkout
/// already ignores.
#[test]
fn test_init_store_repository_leaves_nothing_in_the_checkout() {
    let (primary, _linked, _store) = JitCli::linked_checkouts_over_store_repository().unwrap();

    let status = status_after_mutation_and_read(&primary);
    assert!(status.is_empty(), "jit created {status:?}");
}

/// A data root outside every repository adds no entry to its parent or to the
/// checkout that uses it.
#[test]
fn test_init_external_data_root_leaves_nothing_in_its_parent_or_the_checkout() {
    let (primary, linked, store) = JitCli::linked_checkouts_over_external_store().unwrap();
    let parent = store.parent().unwrap();

    let created = primary
        .command_with_env(
            ["issue", "create", "A mutation"],
            [("JIT_DATA_DIR", &store)],
        )
        .output()
        .unwrap();
    assert!(created.status.success(), "{created:?}");
    let read = primary
        .command_with_env(["issue", "list"], [("JIT_DATA_DIR", &store)])
        .output()
        .unwrap();
    assert!(read.status.success(), "{read:?}");

    let entries = fs::read_dir(parent)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<BTreeSet<_>>();
    let expected = [primary.root(), linked.root(), store.as_path()]
        .map(std::path::Path::to_path_buf)
        .into_iter()
        .collect::<BTreeSet<_>>();
    assert_eq!(entries, expected);
    let checkout = primary
        .git(["status", "--porcelain", "--untracked-files=all"])
        .unwrap();
    assert!(checkout.is_empty(), "jit created {checkout}");
}
