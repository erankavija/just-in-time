use super::{load_presets_from_custom_files, GatePresetDefinition};
use crate::domain::identity::GateKey;
use crate::repository_state::{CaptureError, RepositoryEntry, RepositoryImage, VirtualPath};
use anyhow::Result;
use std::collections::HashMap;

/// A project's gate presets parsed from one captured repository image.
#[derive(Debug)]
pub struct GatePresetCatalog {
    presets: HashMap<GateKey, GatePresetDefinition>,
}

impl GatePresetCatalog {
    /// TOML paths named by the captured preset-directory listing, for capture discovery.
    pub fn paths(image: &RepositoryImage) -> Result<Vec<VirtualPath>> {
        image
            .listed_toml_files(&VirtualPath::GATE_PRESETS)
            .map_err(|error| match error {
                CaptureError::NotADirectory(directory) => {
                    crate::errors::InvalidArgumentError::new(format!(
                        "Custom preset root '{}' must be an ordinary directory",
                        directory.repository_relative()
                    ))
                    .into()
                }
                error => error.into(),
            })
    }

    /// Parse every listed TOML file; refuse absent files and non-file occupants.
    pub fn from_image(image: &RepositoryImage) -> Result<Self> {
        let files = Self::paths(image)?
            .into_iter()
            .map(|path| match image.entry(&path)? {
                RepositoryEntry::File { content, .. } => {
                    Ok((path.repository_relative(), content.bytes().to_vec()))
                }
                _ => Err(crate::errors::InvalidArgumentError::new(format!(
                    "Custom preset file '{}' must be an ordinary file",
                    path.repository_relative()
                ))
                .into()),
            })
            .collect::<Result<Vec<_>>>()?;
        let presets = load_presets_from_custom_files(files)?
            .into_iter()
            .map(|(name, preset)| Ok((name.parse()?, preset)))
            .collect::<Result<_>>()?;
        Ok(Self { presets })
    }

    /// The preset named `name`, if the catalog holds one.
    pub fn get(&self, name: &str) -> Option<&GatePresetDefinition> {
        name.parse::<GateKey>()
            .ok()
            .and_then(|key| self.presets.get(&key))
    }

    pub(crate) fn definitions(&self) -> &HashMap<GateKey, GatePresetDefinition> {
        &self.presets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate_presets::GatePresetDefinition;
    use crate::repository_state::{
        CaptureBudget, CaptureSpec, CapturedBytes, DirectoryListing, EntryIdentity, FileMode,
        RepositoryEntry, RepositoryImage, RepositoryLayout, RepositoryRootEvidence, VirtualPath,
    };
    use std::collections::BTreeMap;

    fn directory() -> RepositoryEntry {
        RepositoryEntry::Directory {
            identity: EntryIdentity::for_bytes("directory", b"").unwrap(),
            mode: FileMode::Regular,
        }
    }

    fn file(bytes: Vec<u8>) -> RepositoryEntry {
        RepositoryEntry::File {
            content: CapturedBytes::new("file", bytes).unwrap(),
            mode: FileMode::Regular,
        }
    }

    fn preset(name: &str, count: usize) -> GatePresetDefinition {
        GatePresetDefinition {
            name: name.into(),
            description: format!("{name} checks"),
            gates: (0..count)
                .map(|index| format!("check-{index}").parse().unwrap())
                .collect(),
        }
    }

    fn toml_bytes(preset: &GatePresetDefinition) -> Vec<u8> {
        toml::to_string(preset).unwrap().into_bytes()
    }

    fn image(root: RepositoryEntry, files: Vec<(&str, RepositoryEntry)>) -> RepositoryImage {
        let layout = RepositoryLayout::new(
            RepositoryRootEvidence::new("/repo", "worktree", true),
            RepositoryRootEvidence::new("/repo/.jit", "data", true),
        )
        .unwrap();
        let dir = VirtualPath::GATE_PRESETS;
        let listing =
            DirectoryListing::new(files.iter().map(|(name, _)| name.to_string())).unwrap();
        let entries = std::iter::once((dir.clone(), root))
            .chain(files.into_iter().map(|(name, entry)| {
                (
                    VirtualPath::data(format!("{}/{name}", dir.relative().as_str())).unwrap(),
                    entry,
                )
            }))
            .collect::<BTreeMap<_, _>>();
        let mut spec = CaptureSpec::new(
            entries.keys().cloned(),
            CaptureBudget {
                max_listings: 1,
                max_bytes: 65536,
                max_depth: 8,
            },
        )
        .unwrap();
        spec.discover_listings([dir.clone()]).unwrap();
        RepositoryImage::close(
            layout,
            spec,
            entries,
            BTreeMap::from([(dir, listing)]),
            BTreeMap::new(),
            &Default::default(),
        )
        .unwrap()
    }

    #[test]
    fn test_catalog_missing_directory_lists_no_presets() {
        let catalog =
            GatePresetCatalog::from_image(&image(RepositoryEntry::Absent, vec![])).unwrap();
        assert!(catalog.definitions().is_empty());
    }

    #[test]
    fn test_catalog_loads_every_listed_preset_by_name() {
        let presets = [preset("zeta", 2), preset("alpha", 1)];
        let captured = image(
            directory(),
            vec![
                ("zeta.toml", file(toml_bytes(&presets[0]))),
                ("alpha.toml", file(toml_bytes(&presets[1]))),
                ("not-a-preset.json", file(b"{}".to_vec())),
                ("notes.txt", file(b"not a preset".to_vec())),
            ],
        );
        let catalog = GatePresetCatalog::from_image(&captured).unwrap();
        assert_eq!(catalog.definitions().len(), presets.len());
        for preset in &presets {
            assert_eq!(catalog.get(&preset.name), Some(preset));
        }
    }

    #[test]
    fn test_catalog_rejects_non_file_toml_occupants() {
        let occupants = [
            directory(),
            RepositoryEntry::Symlink {
                target: CapturedBytes::new("link", b"elsewhere.toml".to_vec()).unwrap(),
                mode: FileMode::Regular,
            },
            RepositoryEntry::Unsupported {
                identity: EntryIdentity::for_bytes("special", b"").unwrap(),
                reason: "special file".into(),
                mode: FileMode::Regular,
            },
        ];
        for occupant in occupants {
            let captured = image(directory(), vec![("unsafe.toml", occupant)]);
            let error = GatePresetCatalog::from_image(&captured).unwrap_err();
            assert!(error.to_string().contains("must be an ordinary file"));
        }
    }

    #[test]
    fn test_catalog_rejects_non_directory_preset_root() {
        let captured = image(file(vec![]), vec![]);
        let error = GatePresetCatalog::from_image(&captured).unwrap_err();
        assert!(error.to_string().contains("must be an ordinary directory"));
    }

    #[test]
    fn test_catalog_reports_invalid_toml_in_filename_order() {
        let captured = image(
            directory(),
            vec![
                ("zeta.toml", file(b"invalid".to_vec())),
                ("alpha.toml", file(b"invalid".to_vec())),
            ],
        );
        let error = GatePresetCatalog::from_image(&captured).unwrap_err();
        assert!(error
            .to_string()
            .contains("Failed to parse custom gate preset file"));
        assert!(error.to_string().contains("alpha.toml"));
    }

    #[test]
    fn test_catalog_rejects_filename_stem_different_from_embedded_name() {
        let captured = image(
            directory(),
            vec![("different.toml", file(toml_bytes(&preset("embedded", 1))))],
        );
        let error = GatePresetCatalog::from_image(&captured).unwrap_err();
        assert!(error.to_string().contains("must match embedded name"));
    }
}
