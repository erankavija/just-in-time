//! Project-defined bundles of quality gates applied to issues together.
//! [`GatePresetCatalog`] lists and looks up presets from captured repository
//! files; a preset names registry gate keys, and every definition belongs to
//! the project's gate registry (`@/inv/domain-agnostic`, `@/charter/D-2`).

mod catalog;
#[cfg(any(test, feature = "test-support"))]
pub mod reference;

pub use catalog::GatePresetCatalog;
#[cfg(any(test, feature = "test-support"))]
pub use reference::render_reference_markdown;

use crate::declarations::{GateDefinition, GateRegistry};
use crate::domain::identity::GateKey;
use crate::storage::GateNotFoundError;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A named list of gate keys declared in the repository's gate registry
/// (`.jit/gates.toml`), which is the sole source of each gate definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatePresetDefinition {
    /// Unique preset name
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Registry gate keys, in application order
    pub gates: Vec<GateKey>,
}

/// A preset with each key resolved to its current registry definition.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedGatePreset {
    /// Preset name
    pub name: String,
    /// Description
    pub description: String,
    /// Registry definitions, in preset order
    pub gates: Vec<GateDefinition>,
}

impl GatePresetDefinition {
    /// Validate preset structure
    pub fn validate(&self) -> Result<()> {
        validate_preset_name(&self.name)?;

        if self.description.is_empty() {
            return Err(anyhow!("Preset description cannot be empty"));
        }

        if self.gates.is_empty() {
            return Err(anyhow!("Preset must contain at least one gate"));
        }

        let mut keys = std::collections::HashSet::new();
        if let Some(duplicate) = self.gates.iter().find(|key| !keys.insert(*key)) {
            return Err(anyhow!("Duplicate gate key: {duplicate}"));
        }

        Ok(())
    }

    /// The preset's keys `registry` does not declare, in preset order.
    pub fn absent_keys(&self, registry: &GateRegistry) -> Vec<GateKey> {
        self.gates
            .iter()
            .filter(|key| !registry.gates.contains_key(*key))
            .cloned()
            .collect()
    }

    /// Resolve every key against `registry`.
    ///
    /// # Errors
    ///
    /// [`GateNotFoundError::InPreset`] naming the preset and every absent key.
    pub fn resolve(
        &self,
        registry: &GateRegistry,
    ) -> Result<ResolvedGatePreset, GateNotFoundError> {
        let absent = self.absent_keys(registry);
        if !absent.is_empty() {
            return Err(GateNotFoundError::in_preset(&self.name, absent));
        }
        Ok(ResolvedGatePreset {
            name: self.name.clone(),
            description: self.description.clone(),
            gates: self
                .gates
                .iter()
                .filter_map(|key| registry.gates.get(key).cloned())
                .collect(),
        })
    }
}

/// Validate the canonical, path-safe spelling of a gate preset name.
///
/// Preset names are lowercase kebab case: they start with a lowercase ASCII
/// letter and contain lowercase letters, digits, and single separating hyphens.
/// This same spelling is used as the custom preset filename stem.
pub fn validate_preset_name(name: &str) -> Result<()> {
    let mut bytes = name.bytes();
    if !bytes.next().is_some_and(|byte| byte.is_ascii_lowercase()) {
        return Err(anyhow!(
            "Preset name must be lowercase kebab case (for example 'ci-checks')"
        ));
    }
    let mut previous_hyphen = false;
    for byte in bytes {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' => previous_hyphen = false,
            b'-' if !previous_hyphen => previous_hyphen = true,
            _ => {
                return Err(anyhow!(
                    "Preset name must be lowercase kebab case (for example 'ci-checks')"
                ))
            }
        }
    }
    if previous_hyphen {
        return Err(anyhow!(
            "Preset name must be lowercase kebab case (for example 'ci-checks')"
        ));
    }
    Ok(())
}

/// Parse one preset file's TOML bytes.
fn parse_preset(bytes: &[u8]) -> Result<GatePresetDefinition> {
    Ok(toml::from_str(std::str::from_utf8(bytes)?)?)
}

/// Parse a captured set of a project's preset TOML files.
///
/// Enforces canonical names, filename/name agreement, and deterministic
/// file-order diagnostics for the catalog.
fn load_presets_from_custom_files(
    mut files: Vec<(String, Vec<u8>)>,
) -> Result<HashMap<String, GatePresetDefinition>> {
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut presets = HashMap::new();
    for (filename, bytes) in files {
        let preset = parse_preset(&bytes)
            .with_context(|| format!("Failed to parse custom gate preset file '{filename}'"))?;
        preset.validate().map_err(|_| {
            crate::errors::InvalidArgumentError::new(format!("Invalid preset in file: {filename}"))
        })?;
        let basename = filename.rsplit('/').next().unwrap_or_default();
        let stem = basename.strip_suffix(".toml").ok_or_else(|| {
            crate::errors::InvalidArgumentError::new(format!(
                "Custom preset file '{filename}' must have a .toml extension"
            ))
        })?;
        if stem != preset.name {
            return Err(crate::errors::InvalidArgumentError::new(format!(
                "Custom preset filename stem '{}' must match embedded name '{}'",
                stem, preset.name
            ))
            .into());
        }
        presets.insert(preset.name.clone(), preset);
    }
    Ok(presets)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A misspelled table and a misspelled field each fail the load, naming
    /// what was misspelled.
    #[test]
    fn test_parse_preset_rejects_a_misspelled_table_and_field() {
        for (toml, misspelled) in [
            (
                "name = \"ci\"\ndescription = \"D\"\ngates = []\n[gate]\nkey = \"x\"\n",
                "gate",
            ),
            (
                "name = \"ci\"\ndescripton = \"D\"\ngates = []\n",
                "descripton",
            ),
        ] {
            let error = parse_preset(toml.as_bytes()).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains(&format!("unknown field `{misspelled}`")),
                "{error}"
            );
        }
    }

    fn preset(keys: &[&str]) -> GatePresetDefinition {
        GatePresetDefinition {
            name: "test-preset".to_string(),
            description: "A test preset".to_string(),
            gates: keys.iter().map(|key| key.parse().unwrap()).collect(),
        }
    }

    #[test]
    fn test_preset_validation_success() {
        assert!(preset(&["test-gate"]).validate().is_ok());
    }

    #[test]
    fn test_preset_validation_empty_name() {
        let preset = GatePresetDefinition {
            name: "".to_string(),
            ..preset(&["test-gate"])
        };
        assert!(preset.validate().is_err());
    }

    #[test]
    fn test_preset_validation_rejects_path_and_non_kebab_names() {
        for name in ["../escape", "Upper", "two--hyphens", "trailing-"] {
            assert!(validate_preset_name(name).is_err(), "accepted {name}");
        }
        assert!(validate_preset_name("ci-checks-2").is_ok());
    }

    #[test]
    fn test_preset_validation_empty_description() {
        let preset = GatePresetDefinition {
            description: "".to_string(),
            ..preset(&["test-gate"])
        };
        assert!(preset.validate().is_err());
    }

    #[test]
    fn test_preset_validation_no_gates() {
        assert!(preset(&[]).validate().is_err());
    }

    #[test]
    fn test_preset_validation_duplicate_keys() {
        let error = preset(&["gate1", "gate1"]).validate().unwrap_err();
        assert!(error.to_string().contains("Duplicate gate key"));
    }

    /// REQ-01: a preset's `gates` is a list of registry gate keys.
    #[test]
    fn test_preset_deserialization_of_a_key_list() {
        let parsed = parse_preset(
            b"name = \"test-preset\"\ndescription = \"A test preset\"\n\
              gates = [\"tests\", \"review\"]\n",
        )
        .unwrap();
        assert_eq!(parsed, preset(&["tests", "review"]));
    }

    /// REQ-04: a preset carrying an embedded gate definition is rejected.
    #[test]
    fn test_preset_deserialization_rejects_embedded_gate_definitions() {
        let embedded = b"name = \"test-preset\"\ndescription = \"A test preset\"\n\
              [[gates]]\nkey = \"tests\"\ntitle = \"Tests\"\ndescription = \"Run tests\"\n\
              stage = \"postcheck\"\nmode = \"manual\"\n";
        assert!(parse_preset(embedded).is_err());
    }

    /// REQ-02: resolution reads each definition from the registry it is given,
    /// so a changed registry definition is the one a preset resolves to.
    #[test]
    fn test_preset_resolve_returns_current_registry_definitions_in_preset_order() {
        let mut registry = crate::test_harness::manual_gate_registry(
            &["review", "tests"].map(|key| key.parse().unwrap()),
        );
        let changed = registry
            .gates
            .get_mut(&"tests".parse::<GateKey>().unwrap())
            .unwrap();
        changed.title = "Changed title".to_string();
        let changed = changed.clone();

        let resolved = preset(&["tests", "review"]).resolve(&registry).unwrap();

        let keys = resolved
            .gates
            .iter()
            .map(|gate| gate.key.as_str())
            .collect::<Vec<_>>();
        assert_eq!(keys, ["tests", "review"]);
        assert_eq!(resolved.gates[0], changed);
    }

    /// REQ-03: resolution names the preset and every key the registry lacks.
    #[test]
    fn test_preset_resolve_names_the_preset_and_every_absent_key() {
        let registry = crate::test_harness::manual_gate_registry(&["present".parse().unwrap()]);

        let error = preset(&["absent-a", "present", "absent-b"])
            .resolve(&registry)
            .unwrap_err();

        assert_eq!(
            error,
            GateNotFoundError::in_preset(
                "test-preset",
                vec!["absent-a".parse().unwrap(), "absent-b".parse().unwrap()]
            )
        );
        let message = error.to_string();
        assert!(
            ["test-preset", "absent-a", "absent-b"]
                .iter()
                .all(|name| message.contains(name)),
            "{message}"
        );
    }
}
