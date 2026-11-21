//! Configuration read commands (`jit config show` / `jit config get`).
//!
//! `jit config get` (see [`ConfigOps::get_config`]): a dotted-key
//! accessor covering the WHOLE configuration surface (jit:043ae624), built by
//! walking [`EffectiveConfig::full_snapshot`]'s generic JSON snapshot with
//! [`resolve_dotted_key`] rather than hand-mapping each recognised key —
//! adding a field to a config section needs no change here, only to that
//! section's own `Serialize` derive.
//!
//! Before `jit validate` opens a repository, [`configuration_error`] reports
//! the configuration assembly failure that would refuse the open.

use super::*;
use crate::config::EffectiveConfig;
use crate::errors::InvalidArgumentError;
use schemars::JsonSchema;

/// Result of a `jit config get` lookup, carrying what the CLI needs to print.
///
/// Returned by [`ConfigOps::get_config`]. `value` is the raw
/// [`serde_json::Value`] resolved at `key` — a scalar for a leaf, or an
/// object/array for an intermediate key (`jit config get documentation`
/// returns the whole section).
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigGetOutcome {
    /// The dotted key that was resolved.
    pub key: String,
    /// The resolved value.
    pub value: serde_json::Value,
}

/// The configuration assembly error of the data root `invocation` selects,
/// if any: the one finding class `jit validate` reports from configuration
/// that refuses a repository open, so it is judged before the open.
///
/// # Errors
///
/// An unusable worktree root (explicit or configured), a pending redo record,
/// or a data root that is not initialized: failures, not findings.
pub(crate) fn configuration_error(
    invocation: &super::RepositoryInvocation,
) -> Result<Option<crate::declarations::ConfigurationAssemblyError>> {
    use crate::errors::WorktreeRootSource;
    use crate::storage::repository_state_store::ConfigurationObservation;
    let selected = super::bootstrap::select_data_root(invocation)?;
    let data_root = &selected.data_root;
    (|| {
        let observation = ConfigurationObservation::capture_initialized(
            data_root,
            &crate::declarations::DeclarationMemo::default(),
        )?;
        if let Some(root) = invocation.worktree_root_override.as_deref() {
            super::bootstrap::validate_worktree_root(
                data_root,
                WorktreeRootSource::Environment,
                root,
            )?;
        } else if let Ok(worktree) = observation.worktree(true, false) {
            if let Some(root) = worktree.root {
                super::bootstrap::validate_worktree_root(
                    data_root,
                    WorktreeRootSource::Configuration,
                    &root,
                )?;
            }
        }
        Ok(observation.assemble().err())
    })()
    .map_err(|error| selected.explain_missing(error))
}

/// Error resolving a dotted `jit config get` key against an assembled
/// configuration JSON snapshot ([`resolve_dotted_key`]).
///
/// Kept independent of IO and of [`anyhow::Error`] so [`resolve_dotted_key`]
/// stays a pure, directly unit-tested function. [`ConfigOps::get_config`]
/// converts either variant's message into the shared
/// [`InvalidArgumentError`] (exit 2) — the same family every other CLI usage
/// error in this codebase uses — rather than introducing a parallel
/// classification path.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigKeyError {
    /// The first (top-level) path segment is not a section of the
    /// configuration surface. `sections` lists what IS valid, computed from
    /// the snapshot itself (never a separately hand-maintained list, so it
    /// can't drift out of sync with it), sorted for determinism.
    #[error("unknown config key '{key}'; valid top-level sections: {sections}")]
    UnknownSection {
        /// The full dotted key the caller asked for.
        key: String,
        /// Comma-separated, sorted list of valid top-level section names.
        sections: String,
    },
    /// A later path segment does not exist under its parent — whether the
    /// parent is a config section's field or a user-declared map (e.g. a
    /// namespace or item-kind name) — or the parent is a scalar/array with
    /// nothing further to descend into.
    #[error("unknown config key '{key}': no '{segment}' under '{parent}'")]
    UnknownField {
        /// The full dotted key the caller asked for.
        key: String,
        /// The dotted path of the parent that was successfully resolved.
        parent: String,
        /// The segment that does not exist under `parent`.
        segment: String,
    },
}

/// Walk a dotted key path (e.g. `documentation.root`,
/// `type_hierarchy.types.epic`, `namespaces.type.unique`) against an
/// already-assembled configuration JSON snapshot, returning the resolved
/// value.
///
/// Pure and total over any [`serde_json::Value`] object tree — no IO, no
/// knowledge of [`crate::config::JitConfig`]'s actual shape — so it
/// is unit-tested directly against hand-built snapshots, decoupled from
/// [`EffectiveConfig::full_snapshot`]'s IO-heavy assembly. An intermediate key
/// (fewer segments than the value's depth) returns the WHOLE subtree at that
/// point, not an error.
///
/// # Examples
///
/// ```
/// use jit::commands::resolve_dotted_key;
/// use serde_json::json;
///
/// let snapshot = json!({
///     "documentation": {"root": "dev"},
///     "type_hierarchy": {"types": {"epic": 2}},
/// });
///
/// assert_eq!(
///     resolve_dotted_key(&snapshot, "documentation.root").unwrap(),
///     json!("dev")
/// );
/// // An intermediate key returns the whole subtree, not an error.
/// assert_eq!(
///     resolve_dotted_key(&snapshot, "documentation").unwrap(),
///     json!({"root": "dev"})
/// );
/// // An unknown top-level key lists the sections that ARE valid.
/// let err = resolve_dotted_key(&snapshot, "bogus").unwrap_err();
/// assert!(err.to_string().contains("documentation, type_hierarchy"));
/// ```
pub fn resolve_dotted_key(
    snapshot: &serde_json::Value,
    key: &str,
) -> std::result::Result<serde_json::Value, ConfigKeyError> {
    let mut segments = key.split('.');
    let first = segments.next().unwrap_or("");
    let Some(mut current) = snapshot.get(first) else {
        let mut sections: Vec<&str> = snapshot
            .as_object()
            .map(|obj| obj.keys().map(String::as_str).collect())
            .unwrap_or_default();
        sections.sort_unstable();
        return Err(ConfigKeyError::UnknownSection {
            key: key.to_string(),
            sections: sections.join(", "),
        });
    };
    let mut resolved_path = first.to_string();
    for segment in segments {
        let Some(next) = current.get(segment) else {
            return Err(ConfigKeyError::UnknownField {
                key: key.to_string(),
                parent: resolved_path,
                segment: segment.to_string(),
            });
        };
        current = next;
        resolved_path.push('.');
        resolved_path.push_str(segment);
    }
    Ok(current.clone())
}

/// Configuration operations of a [`CommandExecutor`].
pub struct ConfigOps<'a, S: IssueStore> {
    exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// The configuration family.
    pub fn config(&self) -> ConfigOps<'_, S> {
        ConfigOps { exec: self }
    }
}

impl<S: IssueStore> ConfigOps<'_, S> {
    /// The explicit layout selected when the executor was constructed.
    pub fn repository_layout(&self) -> Result<&crate::repository_state::RepositoryLayout> {
        self.exec.repository_layout()
    }

    /// The effective-configuration snapshot behind both `jit config get` and
    /// `jit config show`.
    ///
    /// Declaration reads are owned by [`crate::storage::configuration_store`].
    pub fn effective_config_snapshot(&self) -> Result<serde_json::Value>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let config = crate::storage::configuration_store::load_configuration(
            self.exec.repository_layout()?,
            self.exec.storage().declaration_memo(),
        )?;
        EffectiveConfig::new(config).full_snapshot()
    }

    /// The repository's declaration files, and the rule schemas `rules.toml`
    /// names, captured in one read-driver snapshot and parsed once.
    pub fn captured_declarations(
        &self,
    ) -> Result<crate::repository_state::CapturedRepositoryDeclarations>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.exec.captured_declarations()
    }

    /// Resolve a dotted `section[.field[.subfield...]]` key against the WHOLE
    /// configuration surface (REQ-01 of jit:043ae624), returning the value the
    /// CLI needs to print.
    ///
    /// Loads the same snapshot as `jit config show` through
    /// [`Self::effective_config_snapshot`], then walks `key` with
    /// [`resolve_dotted_key`]. An unknown key (top-level or
    /// nested) surfaces as the shared [`InvalidArgumentError`] (exit 2) —
    /// naming the valid top-level sections for an unknown top-level key —
    /// rather than a bare `anyhow!` string, so `--json` callers get a
    /// machine-readable `INVALID_ARGUMENT` error and plain callers get exit
    /// code 2. A load/parse failure (e.g. a malformed `config.toml`) is left
    /// unconverted, so it is classified the same way every other config-load
    /// failure in this codebase is, not misreported as a bad argument.
    pub fn get_config(&self, key: &str) -> Result<ConfigGetOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let snapshot = self.effective_config_snapshot()?;
        let value = resolve_dotted_key(&snapshot, key)
            .map_err(|e| anyhow::Error::from(InvalidArgumentError::new(e.to_string())))?;

        Ok(ConfigGetOutcome {
            key: key.to_string(),
            value,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::ConfigurationAssemblyError;

    #[test]
    fn test_resolve_dotted_key_scalar_leaf() {
        let snapshot = serde_json::json!({
            "documentation": {"root": "dev"},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "documentation.root").unwrap(),
            serde_json::json!("dev")
        );
    }

    #[test]
    fn test_resolve_dotted_key_array_leaf() {
        let snapshot = serde_json::json!({
            "type_hierarchy": {"strategic_types": ["milestone", "epic"]},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "type_hierarchy.strategic_types").unwrap(),
            serde_json::json!(["milestone", "epic"])
        );
    }

    #[test]
    fn test_resolve_dotted_key_deeply_nested_map_entry() {
        let snapshot = serde_json::json!({
            "namespaces": {"type": {"description": "Issue type", "unique": true}},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "namespaces.type.unique").unwrap(),
            serde_json::json!(true)
        );
    }

    #[test]
    fn test_resolve_dotted_key_intermediate_returns_whole_subtree() {
        let snapshot = serde_json::json!({
            "documentation": {"root": "notes"},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "documentation").unwrap(),
            serde_json::json!({"root": "notes"})
        );
    }

    #[test]
    fn test_resolve_dotted_key_unknown_top_level_lists_sections() {
        let snapshot = serde_json::json!({"documentation": {}, "validation": {}});
        let err = resolve_dotted_key(&snapshot, "bogus").unwrap_err();
        assert_eq!(
            err,
            ConfigKeyError::UnknownSection {
                key: "bogus".to_string(),
                sections: "documentation, validation".to_string(),
            }
        );
        assert!(err.to_string().contains("documentation, validation"));
    }

    #[test]
    fn test_resolve_dotted_key_unknown_nested_field() {
        let snapshot = serde_json::json!({"documentation": {"root": "dev"}});
        let err = resolve_dotted_key(&snapshot, "documentation.bogus").unwrap_err();
        assert_eq!(
            err,
            ConfigKeyError::UnknownField {
                key: "documentation.bogus".to_string(),
                parent: "documentation".to_string(),
                segment: "bogus".to_string(),
            }
        );
    }

    #[test]
    fn test_resolve_dotted_key_cannot_descend_past_scalar() {
        let snapshot = serde_json::json!({"version": {"schema": 1}});
        let err = resolve_dotted_key(&snapshot, "version.schema.extra").unwrap_err();
        assert_eq!(
            err,
            ConfigKeyError::UnknownField {
                key: "version.schema.extra".to_string(),
                parent: "version.schema".to_string(),
                segment: "extra".to_string(),
            }
        );
    }

    #[test]
    fn test_get_config_covers_whole_surface_on_fresh_repo() {
        let dir = tempfile::TempDir::new().unwrap();
        let storage = crate::storage::JsonFileStorage::new(dir.path()).unwrap();
        let executor = CommandExecutor::new(storage)
            .with_layout(crate::test_utils::repository_layout_for_data_root(
                dir.path(),
            ))
            .unwrap();

        // No config.toml at all: every top-level section still resolves
        // (empty object), it's just not an unknown key.
        for section in [
            "version",
            "project",
            "type_hierarchy",
            "validation",
            "documentation",
            "namespaces",
            "item_kinds",
            "projection",
            "worktree",
            "coordination",
            "storage",
        ] {
            let outcome = executor.config().get_config(section).unwrap();
            assert!(
                outcome.value.is_object(),
                "section {section} did not resolve to an object: {:?}",
                outcome.value
            );
        }

        // A defaulted coordination leaf still resolves without any config.toml.
        let cap = executor
            .config()
            .get_config("coordination.max_indefinite_leases_per_agent")
            .unwrap();
        assert_eq!(
            cap.value,
            serde_json::json!(crate::runtime_defaults::MAX_INDEFINITE_LEASES_PER_AGENT)
        );
    }

    #[test]
    fn test_get_config_reads_whole_surface_from_repo_config_toml() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join(
                crate::repository_state::VirtualPath::CONFIG
                    .relative()
                    .as_path(),
            ),
            r#"
[type_hierarchy]
types = { milestone = 1, epic = 2, story = 3, task = 4 }
strategic_types = ["milestone", "epic"]

[type_hierarchy.label_associations]
epic = "epic"

[documentation]
root = "dev"

[namespaces.type]
description = "Issue type"
unique = true

[validation]
strictness = "loose"
default_type = "task"

[version]
schema = 1
"#,
        )
        .unwrap();
        let storage = crate::storage::JsonFileStorage::new(dir.path()).unwrap();
        let executor = CommandExecutor::new(storage)
            .with_layout(crate::test_utils::repository_layout_for_data_root(
                dir.path(),
            ))
            .unwrap();

        assert_eq!(
            executor
                .config()
                .get_config("type_hierarchy.strategic_types")
                .unwrap()
                .value,
            serde_json::json!(["milestone", "epic"])
        );
        assert_eq!(
            executor
                .config()
                .get_config("type_hierarchy.types.epic")
                .unwrap()
                .value,
            serde_json::json!(2)
        );
        assert_eq!(
            executor
                .config()
                .get_config("documentation.root")
                .unwrap()
                .value,
            serde_json::json!("dev")
        );
        assert_eq!(
            executor
                .config()
                .get_config("namespaces.type.unique")
                .unwrap()
                .value,
            serde_json::json!(true)
        );
        assert_eq!(
            executor
                .config()
                .get_config("validation.strictness")
                .unwrap()
                .value,
            serde_json::json!("loose")
        );
        assert_eq!(
            executor
                .config()
                .get_config("version.schema")
                .unwrap()
                .value,
            serde_json::json!(1)
        );
    }

    #[test]
    fn test_get_config_unknown_top_level_key_is_invalid_argument() {
        let dir = tempfile::TempDir::new().unwrap();
        let storage = crate::storage::JsonFileStorage::new(dir.path()).unwrap();
        let executor = CommandExecutor::new(storage)
            .with_layout(crate::test_utils::repository_layout_for_data_root(
                dir.path(),
            ))
            .unwrap();

        let err = executor.config().get_config("bogus_section").unwrap_err();
        assert!(err.downcast_ref::<InvalidArgumentError>().is_some());
        assert!(err.to_string().contains("valid top-level sections"));
    }

    /// The configuration error `jit validate` reports for an initialized
    /// repository whose data-root `file` holds `bytes`.
    fn configuration_error_with(
        file: &str,
        bytes: &[u8],
    ) -> crate::declarations::ConfigurationAssemblyError {
        let dir = tempfile::TempDir::new().unwrap();
        let data = dir.path().join(".jit");
        std::fs::create_dir(&data).unwrap();
        let layout = crate::storage::discover_repository_layout(dir.path(), &data).unwrap();
        CommandExecutor::new(crate::storage::JsonFileStorage::new(&data).unwrap())
            .with_layout(layout)
            .unwrap()
            .profiles()
            .initialize_fresh_repository(dir.path(), None)
            .unwrap();
        std::fs::write(data.join(file), bytes).unwrap();
        configuration_error(&crate::commands::RepositoryInvocation {
            current_dir: dir.path().to_path_buf(),
            data_dir_override: Some(data),
            worktree_root_override: None,
            is_init: false,
            opens_mutation_session: false,
            coordinates_claims_first: false,
            is_validation_exempt: false,
            is_recover: false,
            write_override: None,
        })
        .unwrap()
        .expect("the configuration fails to assemble")
    }

    #[test]
    fn test_configuration_error_reports_config_toml_that_is_not_utf8() {
        let error = configuration_error_with("config.toml", b"name = \"\xff\"\n");
        assert!(matches!(error, ConfigurationAssemblyError::ConfigUtf8(_)));
        assert!(error.to_string().contains("config.toml"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_a_config_toml_value_it_rejects() {
        let error = configuration_error_with("config.toml", b"[project]\nname = \"Bad_Name\"\n");
        assert!(matches!(error, ConfigurationAssemblyError::Config(_)));
        assert!(error.to_string().contains("config.toml"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_malformed_item_kinds() {
        let error =
            configuration_error_with("config.toml", b"[item_kinds.custom]\nsection = \"Items\"\n");
        assert!(matches!(error, ConfigurationAssemblyError::ItemKinds(_)));
        assert!(error.to_string().contains("[item_kinds]"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_templates_toml_that_is_not_utf8() {
        let error = configuration_error_with("templates.toml", b"\xff");
        assert!(matches!(
            error,
            ConfigurationAssemblyError::TemplatesUtf8(_)
        ));
        assert!(error.to_string().contains("templates.toml"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_an_invalid_templates_toml() {
        let error = configuration_error_with("templates.toml", b"not = valid = toml");
        assert!(matches!(error, ConfigurationAssemblyError::Templates(_)));
        assert!(error.to_string().contains("templates.toml"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_invariants_toml_that_is_not_utf8() {
        let error = configuration_error_with("invariants.toml", b"\xff");
        assert!(matches!(
            error,
            ConfigurationAssemblyError::InvariantsUtf8(_)
        ));
        assert!(error.to_string().contains("invariants.toml"), "{error}");
    }

    #[test]
    fn test_configuration_error_reports_an_invalid_invariants_toml() {
        let error = configuration_error_with("invariants.toml", b"not = valid = toml");
        assert!(matches!(error, ConfigurationAssemblyError::Invariants(_)));
        assert!(error.to_string().contains("invariants.toml"), "{error}");
    }
}
