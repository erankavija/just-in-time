//! Config accessor and mutation commands (`jit config get` / `jit config set`).
//!
//! `jit config set` (see [`ConfigOps::set_config`]): key parsing,
//! per-type value dispatch, and parsing the edited document as configuration,
//! so an edit that would not load never reaches the file. Edits publish through
//! a repository-state mutation session.
//!
//! `jit config get` (see [`ConfigOps::get_config`]): a dotted-key
//! accessor covering the WHOLE configuration surface (jit:043ae624), built by
//! walking [`EffectiveConfig::full_snapshot`]'s generic JSON snapshot with
//! [`resolve_dotted_key`] rather than hand-mapping each recognised key —
//! adding a field to a config section needs no change here, only to that
//! section's own `Serialize` derive.
//!
//! The CLI layer only parses args and formats the returned
//! [`ConfigSetOutcome`] / [`ConfigGetOutcome`].

use super::*;
use crate::config::EffectiveConfig;
use crate::errors::InvalidArgumentError;
use schemars::JsonSchema;
use std::path::PathBuf;

/// Result of a `jit config set` write, carrying what the CLI needs to print.
///
/// Returned by [`ConfigOps::set_config`]. `file` is the config file that
/// was written.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigSetOutcome {
    /// The `section.field` key that was set.
    pub key: String,
    /// The value as written (the raw string the user supplied).
    pub value: String,
    /// The config file that was written, rendered as its display text so a
    /// non-UTF-8 path serializes as the same lossy string the human output prints.
    #[serde(serialize_with = "serialize_path_display")]
    #[schemars(with = "String")]
    pub file: PathBuf,
}

/// Serialize a path as its [`Path::display`](std::path::Path::display) text.
fn serialize_path_display<S: serde::Serializer>(
    path: &std::path::Path,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_str(&path.display())
}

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

/// Result of `jit config validate`: one message per invalid configuration
/// source. Valid when no source failed.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ConfigValidationReport {
    /// Whether every configuration source loaded with valid values.
    pub valid: bool,
    /// One message per failing source, in check order.
    pub errors: Vec<String>,
}

impl ConfigValidationReport {
    /// The report of an invocation that opens no repository, whose one
    /// observation parses through the invocation's own memo.
    pub(crate) fn for_invocation(invocation: &super::RepositoryInvocation) -> Result<Self> {
        let selected = super::bootstrap::select_data_root(invocation);
        Self::at_data_root(
            &selected.data_root,
            invocation.worktree_root_override.as_deref(),
            &crate::declarations::DeclarationMemo::default(),
        )
        .map_err(|error| selected.explain_missing(error))
    }

    fn at_data_root(
        data_root: &std::path::Path,
        root_override: Option<&std::path::Path>,
        memo: &crate::declarations::DeclarationMemo,
    ) -> Result<Self> {
        use crate::errors::WorktreeRootSource;
        use crate::storage::repository_state_store::ConfigurationObservation;
        let observation = ConfigurationObservation::capture_initialized(data_root, memo)?;
        if let Some(root) = root_override {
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
        // Projection errors are authored errors in the same document's full view.
        let errors = observation
            .assemble()
            .err()
            .map(|error| format!("repo config: {error}"))
            .into_iter()
            .collect();
        Ok(Self::new(errors))
    }

    /// Build the report from the failing sources' messages.
    pub fn new(errors: Vec<String>) -> Self {
        Self {
            valid: errors.is_empty(),
            errors,
        }
    }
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

/// Walk a dotted key path (e.g. `documentation.development_root`,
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
///     "documentation": {"development_root": "dev"},
///     "type_hierarchy": {"types": {"epic": 2}},
/// });
///
/// assert_eq!(
///     resolve_dotted_key(&snapshot, "documentation.development_root").unwrap(),
///     json!("dev")
/// );
/// // An intermediate key returns the whole subtree, not an error.
/// assert_eq!(
///     resolve_dotted_key(&snapshot, "documentation").unwrap(),
///     json!({"development_root": "dev"})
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

/// Apply one `section.field = value` edit to a config `DocumentMut`, typing the
/// value.
///
/// The edit is preservation-safe (toml_edit keeps every unrelated byte, comment,
/// and ordering); nothing is mutated on disk until the caller persists the
/// edited document.
fn edit_config_document(doc: &mut toml_edit::DocumentMut, key: &str, value: &str) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 2 {
        anyhow::bail!(
            "Config key must be in format 'section.field' (e.g., coordination.max_indefinite_leases_per_agent)"
        );
    }
    let (section, field) = (parts[0], parts[1]);

    if doc.get(section).is_none() {
        doc[section] = toml_edit::Item::Table(toml_edit::Table::new());
    }

    let parsed_value: toml_edit::Item = match key {
        k if k.ends_with("_secs") || k.ends_with("_pct") || k.contains("max_") => {
            let num: i64 = value
                .parse()
                .map_err(|_| anyhow!("Expected numeric value for {}", key))?;
            toml_edit::value(num)
        }
        _ => toml_edit::value(value),
    };

    doc[section][field] = parsed_value;
    Ok(())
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

    /// Set a `section.field` key in the repository `config.toml`, returning
    /// what the CLI needs to print.
    ///
    /// Edits a formatting-preserving TOML document and publishes it through the
    /// mutation session. The edited configuration is assembled BEFORE the write,
    /// so an edit that would not load is rejected as an invalid argument and the
    /// file is left untouched; assembling the POST-edit document makes a valid
    /// replacement the repair path for an invalid value or unknown key. Numeric
    /// (`*_secs`/`*_pct`/`max_*`) keys are parsed into TOML integers; any other
    /// key is stored as a string.
    pub fn set_config(&self, key: &str, value: &str) -> Result<ConfigSetOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let layout = self.exec.require_layout()?;
        let config_path = layout.resolve(&crate::repository_state::VirtualPath::CONFIG)?;
        self.set_repo_config(key, value)?;
        Ok(ConfigSetOutcome {
            key: key.to_string(),
            value: value.to_string(),
            file: config_path,
        })
    }

    /// Publish a repo `config.toml` edit plus its coupled derived state through one
    /// mutation session, in one redo record.
    ///
    /// The edited, preservation-safe `config.toml` bytes are produced with
    /// toml_edit over the captured document, then
    /// [`finalize_config_edit`](crate::repository_state::finalize_config_edit)
    /// composes them with the COMPLETE producer set — default rules and schemas
    /// re-derive and every configured projection regenerates from the edited
    /// configuration in the same delta, so `@/rule/<name>` addressability and the
    /// `schemas/default-*.json` projections never lag a registry edit. The proposal
    /// is validated by overlaying the finalized delta before it is applied.
    fn set_repo_config(&self, key: &str, value: &str) -> Result<()>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{
            apply_overlay, finalize_config_edit, CaptureSpec, VirtualPath,
        };
        let layout = self.exec.require_layout()?;
        let config_vpath = VirtualPath::CONFIG;
        let context = super::production_mutation_context();
        with_mutation_session(self.exec.storage(), &layout, "config set", |session| {
            // Read the current config for a preservation-safe edit from the closed
            // image, so a concurrent edit is caught by the apply-time preimage check.
            let Some(config_image) = capture_or_retry(session.capture(CaptureSpec::new(
                [config_vpath.clone()],
                super::validate::MUTATION_CAPTURE_BUDGET,
            )?))?
            else {
                return Ok(SessionStep::Retry);
            };
            let current = super::image_virtual_bytes(&config_image, &VirtualPath::CONFIG)?
                .unwrap_or_default();
            let mut doc = String::from_utf8(current)
                .context("existing .jit/config.toml is not UTF-8")?
                .parse::<toml_edit::DocumentMut>()
                .context("existing .jit/config.toml is not valid TOML")?;
            edit_config_document(&mut doc, key, value)?;
            let edited_bytes = doc.to_string().into_bytes();

            // Grow the same round to the whole-repository closure over the EDITED
            // config (so a new projection source/target enters the closure), then
            // finalize, validate the finalized-delta overlay, and publish under one
            // held session.
            let overrides =
                std::iter::once((config_vpath.clone(), Some(edited_bytes.clone()))).collect();
            let Some((base, edited_config)) =
                self.exec
                    .capture_proposed_base(session, &overrides, &[], Some(config_image))?
            else {
                return Ok(SessionStep::Retry);
            };
            // Declarations are read from the config-overlaid image so the effective
            // ruleset and projection inputs reflect the EDITED configuration (the
            // base may not carry config.toml yet on a first-time creation); the
            // discovery overlaid the same edit, so its assembly is the edited one.
            let edited_config = match edited_config {
                Err(crate::repository_state::ProducerError::Configuration(error)) => {
                    return Err(InvalidArgumentError::new(error.to_string()).into());
                }
                edited_config => edited_config,
            };
            let overlaid = apply_overlay(&base, overrides)?;
            let declarations =
                crate::repository_state::declarations_with_config(&overlaid, edited_config)?;
            let plan =
                finalize_config_edit(&base, &context, &edited_bytes, declarations.borrowed())?;
            let proposed = apply_overlay(
                &base,
                crate::repository_state::action_overrides(plan.delta().actions()),
            )?;
            let validation = crate::validation::report(
                &crate::validation::CapturedValidation::from_image(&proposed),
                &crate::validation::ReportInputs {
                    document_references: Vec::new(),
                    gate_run_references: Vec::new(),
                    now: chrono::Utc::now(),
                    history: None,
                },
            );
            let (failure, rule_report) = validation.into_parts();
            if let Some(error) = failure {
                return Err(error);
            }
            if rule_report.has_errors() {
                anyhow::bail!(
                    "config set would leave {} validation error finding(s)",
                    rule_report.error_count()
                );
            }
            Ok(SessionStep::Apply(plan, ()))
        })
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

    /// Diagnose all admitted repository declarations; storage and input failures remain errors.
    pub fn validate(&self) -> Result<ConfigValidationReport>
    where
        S: crate::storage::RepositoryStateStore,
    {
        crate::config_manager::invocation_write_override(
            std::env::var(crate::config_manager::LINKED_CHECKOUT_WRITE_STANCE_ENV)
                .ok()
                .as_deref(),
        )?;
        let root_override = std::env::var_os("JIT_WORKTREE_ROOT").map(PathBuf::from);
        let layout = self.exec.storage().repository_layout()?;
        ConfigValidationReport::at_data_root(
            layout.data_root(),
            root_override.as_deref(),
            self.exec.storage().declaration_memo(),
        )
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

    /// The type hierarchy declared by the repository's namespace configuration.
    pub fn declared_type_hierarchy(&self) -> Result<std::collections::HashMap<String, u8>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        Ok(self
            .exec
            .captured_declarations()?
            .namespaces()
            .declared_type_hierarchy())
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

    #[test]
    fn test_resolve_dotted_key_scalar_leaf() {
        let snapshot = serde_json::json!({
            "documentation": {"development_root": "dev"},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "documentation.development_root").unwrap(),
            serde_json::json!("dev")
        );
    }

    #[test]
    fn test_resolve_dotted_key_array_leaf() {
        let snapshot = serde_json::json!({
            "documentation": {"managed_paths": ["dev/active", "dev/studies"]},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "documentation.managed_paths").unwrap(),
            serde_json::json!(["dev/active", "dev/studies"])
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
            "documentation": {"development_root": "dev", "archive_root": "dev/archive"},
        });
        assert_eq!(
            resolve_dotted_key(&snapshot, "documentation").unwrap(),
            serde_json::json!({"development_root": "dev", "archive_root": "dev/archive"})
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
        let snapshot = serde_json::json!({"documentation": {"development_root": "dev"}});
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
        let storage = crate::storage::JsonFileStorage::new(dir.path());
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
development_root = "dev"
managed_paths = ["dev/active"]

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
        let storage = crate::storage::JsonFileStorage::new(dir.path());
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
                .get_config("documentation.development_root")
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
    fn test_set_config_rejects_invalid_strictness() {
        // F1: `jit config set validation.strictness <invalid>` must be rejected
        // eagerly, and must not overwrite a previously-valid persisted value.
        let dir = tempfile::TempDir::new().unwrap();
        // A repo `config set` publishes through the mutation session and validates
        // the proposed repository, so it needs an initialized, layout-backed repo.
        let taxonomy = crate::test_taxonomy::test_taxonomy();
        std::fs::write(dir.path().join("config.toml"), taxonomy.config_fragment()).unwrap();
        let storage = crate::storage::JsonFileStorage::new(dir.path());
        let layout =
            crate::storage::discover_repository_layout(dir.path().parent().unwrap(), dir.path())
                .unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
        executor
            .profiles()
            .initialize_fresh_repository(dir.path().parent().unwrap(), None)
            .unwrap();

        // A recognized level is accepted and persisted.
        executor
            .config()
            .set_config("validation.strictness", "strict")
            .unwrap();
        assert_eq!(
            executor
                .config()
                .get_config("validation.strictness")
                .unwrap()
                .value,
            serde_json::json!("strict")
        );

        // An unrecognized level is rejected with a message naming the bad value.
        let err = executor
            .config()
            .set_config("validation.strictness", "banana")
            .unwrap_err();
        assert!(err.to_string().contains("banana"), "{err}");

        // The rejected set persisted nothing: the good value survives on disk.
        assert_eq!(
            executor
                .config()
                .get_config("validation.strictness")
                .unwrap()
                .value,
            serde_json::json!("strict")
        );
    }

    #[test]
    fn test_get_config_unknown_top_level_key_is_invalid_argument() {
        let dir = tempfile::TempDir::new().unwrap();
        let storage = crate::storage::JsonFileStorage::new(dir.path());
        let executor = CommandExecutor::new(storage)
            .with_layout(crate::test_utils::repository_layout_for_data_root(
                dir.path(),
            ))
            .unwrap();

        let err = executor.config().get_config("bogus_section").unwrap_err();
        assert!(err.downcast_ref::<InvalidArgumentError>().is_some());
        assert!(err.to_string().contains("valid top-level sections"));
    }

    #[test]
    fn test_config_set_outcome_serializes_file_as_display_text_for_non_utf8_path() {
        use std::os::unix::ffi::OsStringExt;

        let path = PathBuf::from(std::ffi::OsString::from_vec(b"config-\xff.toml".to_vec()));
        let outcome = ConfigSetOutcome {
            key: "project.name".to_string(),
            value: "demo".to_string(),
            file: path.clone(),
        };

        let serialized = serde_json::to_value(&outcome).unwrap();

        assert_eq!(serialized["file"], path.display().to_string());
    }
}
