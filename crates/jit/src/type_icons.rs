//! Resolve type icons from hierarchy levels, with optional per-type overrides.

use std::collections::HashMap;

/// Default icons by hierarchy level (domain-agnostic).
const DEFAULT_ICONS_BY_LEVEL: &[(u8, &str)] = &[
    (1, "⭐"), // Level 1: Strategic/goal
    (2, "📦"), // Level 2: Container/grouping
    (3, "📝"), // Level 3: Work unit
    (4, "☑️"), // Level 4+: Atomic action
];

/// Fallback icon for levels >= 4.
const LEAF_ICON: &str = "☑️";

#[derive(Debug, Clone, Default)]
pub struct IconConfig {
    pub custom: Option<HashMap<String, String>>,
}

impl IconConfig {
    pub fn new(custom: Option<HashMap<String, String>>) -> Self {
        Self { custom }
    }
}

/// Resolve the custom icon, then the level default, then the leaf fallback for levels >= 4;
/// return `None` if all are absent.
pub fn get_icon_for_type(type_name: &str, level: u8, config: &IconConfig) -> Option<String> {
    if let Some(custom_icons) = &config.custom {
        if let Some(icon) = custom_icons.get(type_name) {
            return Some(icon.clone());
        }
    }

    if let Some((_, icon)) = DEFAULT_ICONS_BY_LEVEL.iter().find(|(lvl, _)| *lvl == level) {
        return Some(icon.to_string());
    }

    if level >= 4 {
        return Some(LEAF_ICON.to_string());
    }

    None
}

/// Resolve each type, omitting types with no configured or fallback icon.
pub fn resolve_icons_for_hierarchy(
    types: &HashMap<String, u8>,
    config: &IconConfig,
) -> HashMap<String, String> {
    types
        .iter()
        .filter_map(|(type_name, level)| {
            get_icon_for_type(type_name, *level, config).map(|icon| (type_name.clone(), icon))
        })
        .collect()
}

/// Icons for every type `config`'s `[type_hierarchy]` declares, from its
/// levels and its custom per-type icons.
pub fn hierarchy_icons(config: &crate::config::JitConfig) -> HashMap<String, String> {
    config
        .type_hierarchy
        .as_ref()
        .map(|hierarchy| {
            resolve_icons_for_hierarchy(
                &hierarchy.types,
                &hierarchy
                    .icons
                    .as_ref()
                    .map(|icons| IconConfig::new(icons.custom.clone()))
                    .unwrap_or_default(),
            )
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_type(level: u8) -> String {
        crate::test_taxonomy::test_taxonomy()
            .type_at_level(level)
            .to_string()
    }

    #[test]
    fn test_get_icon_default_level_mapping() {
        let config = IconConfig::default();

        assert_eq!(
            get_icon_for_type(&test_type(1), 1, &config),
            Some("⭐".to_string())
        );
        assert_eq!(
            get_icon_for_type(&test_type(2), 2, &config),
            Some("📦".to_string())
        );
        assert_eq!(
            get_icon_for_type(&test_type(3), 3, &config),
            Some("📝".to_string())
        );
        assert_eq!(
            get_icon_for_type(&test_type(4), 4, &config),
            Some("☑️".to_string())
        );
    }

    #[test]
    fn test_get_icon_leaf_fallback() {
        let config = IconConfig::default();

        // Levels >= 4 should get leaf icon
        assert_eq!(
            get_icon_for_type("subtask", 5, &config),
            Some("☑️".to_string())
        );
        assert_eq!(
            get_icon_for_type(&test_type(4), 10, &config),
            Some("☑️".to_string())
        );
    }

    #[test]
    fn test_get_icon_from_custom() {
        let mut custom = HashMap::new();
        custom.insert(test_type(2), "🚀".to_string());
        custom.insert("bug".to_string(), "🐛".to_string());

        let config = IconConfig::new(Some(custom));

        // Custom overrides
        assert_eq!(
            get_icon_for_type(&test_type(2), 2, &config),
            Some("🚀".to_string())
        );
        assert_eq!(get_icon_for_type("bug", 4, &config), Some("🐛".to_string()));

        // Falls back to default for non-custom types
        assert_eq!(
            get_icon_for_type(&test_type(4), 4, &config),
            Some("☑️".to_string())
        );
    }

    #[test]
    fn test_get_icon_partial_override() {
        let mut custom = HashMap::new();
        custom.insert("bug".to_string(), "🐛".to_string());

        let config = IconConfig::new(Some(custom));

        // Custom override wins
        assert_eq!(get_icon_for_type("bug", 4, &config), Some("🐛".to_string()));

        // Level default used for others
        assert_eq!(
            get_icon_for_type(&test_type(2), 2, &config),
            Some("📦".to_string())
        );
        assert_eq!(
            get_icon_for_type(&test_type(4), 4, &config),
            Some("☑️".to_string())
        );
    }

    #[test]
    fn test_resolve_icons_for_hierarchy() {
        let types = crate::test_taxonomy::test_taxonomy().hierarchy;

        let config = IconConfig::default();
        let icons = resolve_icons_for_hierarchy(&types, &config);

        assert_eq!(icons.len(), 4);
        assert_eq!(icons.get(&test_type(1)), Some(&"⭐".to_string()));
        assert_eq!(icons.get(&test_type(2)), Some(&"📦".to_string()));
        assert_eq!(icons.get(&test_type(3)), Some(&"📝".to_string()));
        assert_eq!(icons.get(&test_type(4)), Some(&"☑️".to_string()));
    }

    #[test]
    fn test_resolve_icons_with_custom_names() {
        let types = crate::test_taxonomy::test_taxonomy().hierarchy;

        let config = IconConfig::default();
        let icons = resolve_icons_for_hierarchy(&types, &config);

        // Icons assigned by level, not name
        assert_eq!(icons.get(&test_type(1)), Some(&"⭐".to_string()));
        assert_eq!(icons.get(&test_type(2)), Some(&"📦".to_string()));
        assert_eq!(icons.get(&test_type(3)), Some(&"📝".to_string()));
        assert_eq!(icons.get(&test_type(4)), Some(&"☑️".to_string()));
    }

    fn icons_of(extra: &str) -> HashMap<String, String> {
        let toml = format!(
            "{}\n{extra}",
            crate::test_taxonomy::test_taxonomy().config_fragment()
        );
        hierarchy_icons(
            &crate::declarations::assemble_configuration(Some(toml.as_bytes()), None, None)
                .unwrap(),
        )
    }

    #[test]
    fn test_hierarchy_icons_uses_level_defaults_without_icons() {
        let icons = icons_of("");

        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let level_icon = |level: u8| get_icon_for_type("", level, &IconConfig::default());
        for level in 1..=4 {
            assert_eq!(
                icons.get(taxonomy.type_at_level(level)).cloned(),
                level_icon(level)
            );
        }
    }

    #[test]
    fn test_hierarchy_icons_preserves_custom_values() {
        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let icons = icons_of(&format!(
            "[type_hierarchy.icons.custom]\n{} = \"🎯\"\n{} = \"🛠️\"\n",
            taxonomy.type_at_level(1),
            taxonomy.type_at_level(4)
        ));

        assert_eq!(
            icons.get(taxonomy.type_at_level(1)),
            Some(&"🎯".to_string())
        );
        assert_eq!(
            icons.get(taxonomy.type_at_level(4)),
            Some(&"🛠️".to_string())
        );
    }
}
