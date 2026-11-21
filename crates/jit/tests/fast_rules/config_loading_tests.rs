use jit::config::JitConfig;
use jit::storage::configuration_store::load_configuration;
use jit::storage::{IssueStore, JsonFileStorage};
use jit::CommandExecutor;
use tempfile::TempDir;

#[test]
fn test_parse_valid_config() {
    let config_toml = r#"
[type_hierarchy]
types = { milestone = 1, epic = 2, story = 3, task = 4 }

[type_hierarchy.label_associations]
epic = "epic"
milestone = "milestone"

[validation]
strictness = "loose"
default_type = "task"
"#;

    let config: JitConfig = toml::from_str(config_toml).unwrap();

    let hierarchy = config.type_hierarchy.unwrap();
    assert_eq!(hierarchy.types.get("milestone"), Some(&1));
    assert_eq!(hierarchy.types.get("epic"), Some(&2));
    assert_eq!(hierarchy.types.get("story"), Some(&3));
    assert_eq!(hierarchy.types.get("task"), Some(&4));

    let associations = hierarchy.label_associations.unwrap();
    assert_eq!(associations.get("epic"), Some(&"epic".to_string()));
    assert_eq!(
        associations.get("milestone"),
        Some(&"milestone".to_string())
    );

    let validation = config.validation.unwrap();
    assert_eq!(
        validation.strictness,
        Some(jit::validation::Strictness::Loose)
    );
    assert_eq!(validation.default_type, Some("task".to_string()));
}

#[test]
fn test_handle_missing_config_file() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

    // Config file doesn't exist - should fall back to defaults
    let config = load_configuration(
        &jit::test_utils::repository_layout_for_data_root(storage.root()),
        &Default::default(),
    )
    .unwrap();

    // Should be None (uses defaults)
    assert!(config.type_hierarchy.is_none());
    assert!(config.validation.is_none());
}

#[test]
fn test_config_with_custom_hierarchy() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

    // Write custom config
    let config_toml = r#"
[type_hierarchy]
types = { theme = 1, feature = 2, task = 3 }

[type_hierarchy.label_associations]
theme = "epic"
feature = "epic"
"#;
    std::fs::write(storage.root().join("config.toml"), config_toml).unwrap();

    // Load config
    let config = load_configuration(
        &jit::test_utils::repository_layout_for_data_root(storage.root()),
        &Default::default(),
    )
    .unwrap();
    let hierarchy = config.type_hierarchy.unwrap();

    assert_eq!(hierarchy.types.get("theme"), Some(&1));
    assert_eq!(hierarchy.types.get("feature"), Some(&2));
    assert_eq!(hierarchy.types.get("task"), Some(&3));
    assert!(!hierarchy.types.contains_key("milestone"));
    assert!(!hierarchy.types.contains_key("epic"));
}

#[test]
fn test_default_ruleset_does_not_emit_workflow_graph_warnings() {
    let (temp_dir, storage, taxonomy) = jit::test_utils::setup_test_repo_with_taxonomy().unwrap();

    // Remove only rules.toml so the command derives the in-memory defaults from
    // an otherwise canonically initialized repository.
    std::fs::remove_file(storage.root().join("rules.toml")).unwrap();

    let layout = jit::storage::discover_repository_layout(temp_dir.path(), storage.root()).unwrap();
    let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

    // Create a task without parent labels (orphaned at a leaf level).
    let created = executor
        .issues()
        .create_issue(
            "Orphaned task".to_string(),
            "No parent labels".to_string(),
            jit::domain::Priority::Normal,
            Vec::new(),
            vec![format!("type:{}", taxonomy.default_type)],
            None,
            None,
            None,
            false,
        )
        .unwrap();

    let warnings: Vec<_> = created
        .findings
        .into_iter()
        .filter(|finding| finding.issue_id.as_ref() == Some(&created.issue.id))
        .collect();
    assert!(
        warnings.is_empty(),
        "workflow graph warnings must come from an applied profile, not default rules: {warnings:?}"
    );
}

#[test]
fn test_malformed_config_returns_error() {
    let temp_dir = TempDir::new().unwrap();
    let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

    // Write malformed TOML
    let bad_toml = r#"
[type_hierarchy
types = { broken syntax
"#;
    std::fs::write(storage.root().join("config.toml"), bad_toml).unwrap();

    // Should return error
    let result = load_configuration(
        &jit::test_utils::repository_layout_for_data_root(storage.root()),
        &Default::default(),
    );
    assert!(result.is_err());
}
