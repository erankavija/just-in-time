//! Pure materialization producers driven from a captured [`RepositoryImage`].
//!
//! Every expected materialization derives from declared authority: the configured
//! projections and the registries the producers read are taken from the captured
//! declaration bytes in the image, and existing target bytes are read from the same
//! image (never from the live filesystem). Shared targets are composed by the ONE
//! [`managed_document`](super::managed_document) primitive, so two projections into
//! one file compose deterministically rather than last-writer-wins. The result is a
//! set of exact [`RepositoryAction`]s for every target whose bytes differ from the
//! captured occupant; an unchanged target contributes no action.

use super::rules_document::rewrite_default_assertions;
use super::{
    compose_managed_documents, default_ruleset, parse_rule_identities, render_projection_body,
    render_rule_block, serialize_ruleset, splice_default_membership, AmbiguousOwnershipError,
    ExpectedPreimage, FileMode, ManagedDocumentClaim, ProducerError, ProjectionInputs,
    RegionPlacement, RepositoryAction, RepositoryActionOwner, RepositoryDeclarations,
    RepositoryEntry, RepositoryImage, RepositoryStateError, VirtualPath, CONTROL_DIR,
    RECORD_SCRATCH_DIR,
};
use crate::config::{JitConfig, ProjectionMode};
use crate::domain::identity::IssueId;
use crate::repository_state::default_rule_membership_diff_from_identities;
use std::collections::BTreeMap;

pub(super) fn serialized_default_ruleset(
    config: &JitConfig,
) -> Result<super::SerializedRuleSet, super::RepositoryLayoutError> {
    let namespaces = crate::config_manager::namespaces_from_config(config);
    serialize_ruleset(&default_ruleset(&namespaces))
}

/// The schema files the default rules `config` derives are written to.
pub(crate) fn default_schema_paths(
    config: &JitConfig,
) -> Result<Vec<VirtualPath>, super::RepositoryLayoutError> {
    serialized_default_ruleset(config)?
        .schema_files
        .iter()
        .map(|schema| VirtualPath::schema(&schema.name))
        .collect()
}

/// Exact configured-projection actions and report counts from one render pass.
pub(crate) struct ConfiguredProjections {
    pub(crate) actions: Vec<RepositoryAction>,
    pub(crate) counts: BTreeMap<String, usize>,
}

/// Map a repo-relative producer path onto its canonical [`VirtualPath`].
///
/// The projection producers address the engine registries and worktree targets by
/// their logical `.jit/...` / worktree-relative spellings; a `.jit/`-prefixed path
/// is a `Data(...)` target and every other repo-relative path is `Worktree(...)`.
fn image_path(image: &RepositoryImage, repo_relative: &str) -> Result<VirtualPath, ProducerError> {
    Ok(image.layout().classify_repository_relative(repo_relative)?)
}

/// Read a repo-relative path as UTF-8 text from the captured image.
///
/// `Ok(None)` when the captured entry is absent; a producer requesting a path the
/// image never captured fails with `UndiscoveredRepositoryPath`, never silent
/// absence.
fn read_text(
    image: &RepositoryImage,
    repo_relative: &str,
) -> Result<Option<String>, ProducerError> {
    let vpath = image_path(image, repo_relative)?;
    read_text_at(image, &vpath)
}

fn read_text_at(
    image: &RepositoryImage,
    path: &VirtualPath,
) -> Result<Option<String>, ProducerError> {
    match image.file_bytes(path)? {
        Some(bytes) => Ok(Some(String::from_utf8(bytes.to_vec())?)),
        None => Ok(None),
    }
}

/// Assemble the repository configuration from the image's captured declaration
/// bytes.
pub fn assemble_config(image: &RepositoryImage) -> Result<JitConfig, ProducerError> {
    Ok(configuration_of(image)?.assemble()?)
}

/// The parse of the image's captured configuration sources, from the image's
/// declaration memo.
///
/// `config.toml` must lie in the captured closure; a `templates.toml` or
/// `invariants.toml` outside it is absent, matching the on-disk load boundary.
pub(crate) fn configuration_of(
    image: &RepositoryImage,
) -> Result<std::sync::Arc<crate::declarations::ParsedConfiguration>, ProducerError> {
    configuration_overlaid(image, |_| None)
}

/// [`configuration_of`] with overridden sources: where `override_of` answers
/// `Some(bytes)`, `bytes` replace the captured source, `None` being absent.
pub(crate) fn configuration_overlaid<'a>(
    image: &'a RepositoryImage,
    override_of: impl Fn(&VirtualPath) -> Option<Option<&'a [u8]>>,
) -> Result<std::sync::Arc<crate::declarations::ParsedConfiguration>, ProducerError> {
    let source = |path: &VirtualPath| -> Result<Option<&'a [u8]>, ProducerError> {
        match override_of(path) {
            Some(bytes) => Ok(bytes),
            None if path == &VirtualPath::CONFIG || image.capture_spec().contains_path(path) => {
                Ok(image.file_bytes(path)?)
            }
            None => Ok(None),
        }
    };
    Ok(image.declaration_memo().configuration([
        source(&VirtualPath::CONFIG)?,
        source(&VirtualPath::TEMPLATES)?,
        source(&VirtualPath::INVARIANTS)?,
    ]))
}

/// The schema requests of `rules`, `rules.toml` content read from `image`,
/// from the image's declaration memo.
pub(crate) fn schema_requests_of(
    image: &RepositoryImage,
    rules: Option<&[u8]>,
) -> Result<Option<Vec<crate::declarations::rules::SchemaRequest>>, ProducerError> {
    Ok(rules
        .map(|bytes| {
            image
                .declaration_memo()
                .rules(bytes)
                .schema_requests()
                .map(<[_]>::to_vec)
        })
        .transpose()?)
}

/// Enumerate the capture closure for `jit project render`.
///
/// Given the captured configuration and the selected projection names (an empty
/// slice selects every declared projection), this returns every additional
/// canonical path the render must capture so it reads only image-projected
/// content: the four engine registries (`config.toml`, `invariants.toml`,
/// `rules.toml`, `gates.toml`), each selected projection's documentation target
/// (read for region-mode splicing), each projected kind's declared source, and —
/// when the captured `rules.toml` schema requests are supplied — the schema files the
/// effective rule set references (needed to parse the effective rules the
/// full-style rule/gate view renders). The caller feeds these to
/// [`CaptureSpec::discover_paths`](super::CaptureSpec::discover_paths) once the
/// registries are read; the resulting closure is what `derive_project_render` reads from.
///
/// This planner enumerates exactly the paths
/// `compose_configured_projections` and the effective-rule assembly read, so a
/// selective `jit project render <name>` captures its own projection's sources and
/// target without pulling in a sibling projection's closure. An unknown selected
/// name or a projection referencing an unknown kind is an error; the command
/// validates names first, so this is a defensive guard rather than the primary
/// diagnostic.
pub fn render_capture_closure(
    layout: &super::RepositoryLayout,
    config: &JitConfig,
    selected: &[String],
    schema_requests: Option<&[crate::declarations::rules::SchemaRequest]>,
) -> Result<Vec<VirtualPath>, ProducerError> {
    use crate::config::SourceOfTruth;
    use crate::domain::item::resolve_item_kinds;

    let mut paths = vec![
        VirtualPath::CONFIG,
        VirtualPath::INVARIANTS,
        VirtualPath::RULES,
        VirtualPath::GATES,
    ];
    let registry = config.projection.clone().unwrap_or_default();
    let all_kinds = resolve_item_kinds(config.item_kinds.as_ref())?;
    let names: Vec<String> = if selected.is_empty() {
        registry.keys().cloned().collect()
    } else {
        selected.to_vec()
    };
    for name in &names {
        let projection = registry
            .get(name)
            .ok_or_else(|| ProducerError::UnknownProjection(name.clone()))?;
        paths.push(layout.classify_repository_relative(super::require_target(projection, name)?)?);
        for kind_name in projection.kinds() {
            let kind = all_kinds
                .iter()
                .find(|k| k.name() == kind_name)
                .ok_or_else(|| ProducerError::UnknownKind {
                    projection: name.clone(),
                    kind: kind_name.clone(),
                })?;
            match kind.source_of_truth() {
                SourceOfTruth::MarkdownFirst => {
                    if let Some(source) = kind.source() {
                        paths.push(layout.classify_repository_relative(source)?);
                    }
                }
                SourceOfTruth::RegistryFirst => {
                    if let Some(descriptor) = kind.toml_source() {
                        paths.push(layout.classify_repository_relative(&descriptor.toml)?);
                    }
                }
            }
        }
    }
    for request in schema_requests.unwrap_or_default() {
        paths.push(VirtualPath::schema_reference(&request.reference)?);
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// The complete capture closure for whole-repository validation.
///
/// The exact bounded set the validation pipeline reads from the captured image,
/// so validation touches no live filesystem path outside the closure. [`paths`](ValidationCaptureClosure::paths) enumerates
/// exact files; [`listings`](ValidationCaptureClosure::listings) enumerates the
/// complete directory listings validation derives issue membership from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationCaptureClosure {
    /// Every exact `.jit/...` or worktree file validation reads.
    pub paths: Vec<VirtualPath>,
    /// Every complete directory listing validation reads (the issue files).
    pub listings: Vec<VirtualPath>,
}

/// Enumerate the validation closure from the captured declarations.
///
/// Given the captured configuration, the issue ids the listing states, and (when present)
/// the captured `rules.toml` bytes, this returns every additional canonical path
/// and listing whole-repository validation reads so it consumes only
/// image-projected content: the engine registries (`config.toml`,
/// `invariants.toml`, `rules.toml`, `gates.toml`, `templates.toml`), the
/// repository index and the data root's ignore file, every
/// ordinary issue record plus the complete
/// `issues` listing, the schema files the effective rules reference and
/// `default_schemas`, the ones the current configuration derives, every declared
/// projection's documentation target and projected-kind sources, and every
/// project-scope item-kind source the item-link pass indexes. The caller feeds
/// [`paths`](ValidationCaptureClosure::paths) to
/// [`CaptureSpec::discover_paths`](super::CaptureSpec::discover_paths) and each
/// [`listings`](ValidationCaptureClosure::listings) entry to
/// [`CaptureSpec::discover_listing`](super::CaptureSpec::discover_listing). Per-issue
/// document, pinned-document, and derived plan-document evidence is enumerated by
/// the command boundary from the captured issue records (a later capture phase),
/// which owns the planning-node resolution the closure cannot express purely.
pub fn validate_capture_closure(
    layout: &super::RepositoryLayout,
    config: &JitConfig,
    issue_ids: &[IssueId],
    schema_requests: Option<&[crate::declarations::rules::SchemaRequest]>,
    default_schemas: &[VirtualPath],
) -> Result<ValidationCaptureClosure, ProducerError> {
    use crate::config::SourceOfTruth;
    use crate::domain::item::resolve_item_kinds;

    let mut paths = vec![
        VirtualPath::CONFIG,
        VirtualPath::INVARIANTS,
        VirtualPath::RULES,
        VirtualPath::GATES,
        VirtualPath::TEMPLATES,
        VirtualPath::INDEX,
        // The data root's ignore file, so derived-state repair sees the target
        // its producer composes rather than treating it as uncaptured.
        VirtualPath::DATA_IGNORE,
    ];
    // Every issue record the listing states, plus that listing.
    for id in issue_ids {
        paths.push(VirtualPath::issue_record(id));
    }
    let listings = vec![VirtualPath::ISSUES];

    // Every declared projection's target and projected-kind sources: the
    // projections pass re-renders each projection from these and compares.
    let registry = config.projection.clone().unwrap_or_default();
    let all_kinds = resolve_item_kinds(config.item_kinds.as_ref())?;
    for (name, projection) in &registry {
        paths.push(layout.classify_repository_relative(super::require_target(projection, name)?)?);
        for kind_name in projection.kinds() {
            let kind = all_kinds
                .iter()
                .find(|k| k.name() == kind_name)
                .ok_or_else(|| ProducerError::UnknownKind {
                    projection: name.clone(),
                    kind: kind_name.clone(),
                })?;
            match kind.source_of_truth() {
                SourceOfTruth::MarkdownFirst => {
                    if let Some(source) = kind.source() {
                        paths.push(layout.classify_repository_relative(source)?);
                    }
                }
                SourceOfTruth::RegistryFirst => {
                    if let Some(descriptor) = kind.toml_source() {
                        paths.push(layout.classify_repository_relative(&descriptor.toml)?);
                    }
                }
            }
        }
    }

    // Every project-scope item-kind source the item-link pass indexes to build the
    // addressable-item set (issue-scope kinds parse from the captured issue bytes).
    for kind in all_kinds
        .iter()
        .filter(|kind| kind.kind_scope().is_project())
    {
        if let Some(descriptor) = kind.toml_source() {
            paths.push(layout.classify_repository_relative(&descriptor.toml)?);
        } else if let Some(source) = kind.source() {
            paths.push(layout.classify_repository_relative(source)?);
        }
    }

    for request in schema_requests.unwrap_or_default() {
        paths.push(VirtualPath::schema_reference(&request.reference)?);
    }
    // Every schema the CURRENT configuration derives, whether or not the authored
    // file references it yet: a newly-declared table adds a default rule whose
    // projection must be publishable in the same pass that adds its row.
    paths.extend(default_schemas.iter().cloned());
    paths.sort();
    paths.dedup();
    Ok(ValidationCaptureClosure { paths, listings })
}

/// Compose every configured projection into exact target actions.
///
/// Each projection's body is rendered by the single relocated
/// [`render_projection_body`] producer, and its target claim is composed through the
/// one [`managed_document`](super::managed_document) engine: a separate-file
/// projection is a whole-file base claim, a region projection a delimited region
/// claim, and several projections sharing a target collapse to one deterministic
/// composition. A composed target whose bytes match the captured occupant yields no
/// action.
pub(crate) fn compose_configured_projections(
    image: &RepositoryImage,
    declarations: &RepositoryDeclarations<'_>,
    selected: Option<&std::collections::BTreeSet<String>>,
) -> Result<ConfiguredProjections, ProducerError> {
    let config = declarations.config;
    let Some(projections) = config.projection.as_ref() else {
        return Ok(ConfiguredProjections {
            actions: Vec::new(),
            counts: BTreeMap::new(),
        });
    };

    // Phase one: render every in-scope projection body and build its
    // managed-document claim. Iterating the name-ordered projection registry keeps
    // claim order deterministic. `selected` scopes WHICH declared projections
    // participate; an out-of-scope projection contributes no claim, so its target
    // is left untouched.
    let mut claims: Vec<(VirtualPath, ManagedDocumentClaim)> = Vec::new();
    let mut counts = BTreeMap::new();
    for (name, projection) in projections {
        if selected.is_some_and(|names| !names.contains(name)) {
            continue;
        }
        let inputs = ProjectionInputs {
            kinds: declarations
                .item_kinds
                .as_deref()
                .map_err(std::sync::Arc::clone)?,
            config,
            rules: declarations.rules,
            gates: declarations.gates,
        };
        let mut read = |path: &str| read_text(image, path);
        let (body, count) = render_projection_body(projection, &inputs, &mut read)?;
        counts.insert(name.clone(), count);
        let target = super::require_target(projection, name)?;
        let vpath = image_path(image, &target)?;
        let owner = format!("projection:{name}");
        let claim = match projection.mode() {
            ProjectionMode::SeparateFile => ManagedDocumentClaim::Base {
                owner,
                bytes: body.into_bytes(),
            },
            ProjectionMode::Region => ManagedDocumentClaim::Region {
                owner,
                region_id: name.clone(),
                begin: projection.region_begin(name).into_bytes(),
                end: projection.region_end(name).into_bytes(),
                content: body.into_bytes(),
                placement: RegionPlacement::RequireExisting,
            },
        };
        claims.push((vpath, claim));
    }

    // Phase two: compose all claims per target once (deterministic, never
    // last-writer-wins), then emit an action only where the composed bytes differ
    // from the captured occupant.
    let composed = compose_managed_documents(image, claims)?;
    let mut actions = Vec::new();
    for (vpath, expected_bytes) in composed {
        let entry = image.entry(&vpath)?;
        if let RepositoryEntry::File { content, mode } = entry {
            if content.bytes() == expected_bytes.as_slice() && *mode == FileMode::Regular {
                continue;
            }
        }
        actions.push(RepositoryAction::WriteFile {
            path: vpath.clone(),
            owner: RepositoryActionOwner::ConfiguredProjection,
            expected: ExpectedPreimage::of(entry),
            bytes: expected_bytes,
            mode: FileMode::Regular,
        });
    }
    Ok(ConfiguredProjections { actions, counts })
}

/// Stable region identity of the engine's block inside that file; its
/// delimiters are this identity in the file's own comment syntax.
const DATA_ROOT_IGNORE_REGION: &str = "data-root-ignore";

/// The engine-owned region claim over the data root's ignore file: the scratch
/// and control directories this engine reserves and, when `gate_runs` makes
/// them machine-local, the gate run records, delimited by the region identity
/// in the file's own comment syntax.
fn data_root_ignore_claim(gate_runs: crate::config::RecordResidence) -> ManagedDocumentClaim {
    let local_runs = (gate_runs == crate::config::RecordResidence::MachineLocal)
        .then(|| format!("/{}/\n", VirtualPath::GATE_RUNS.relative().as_str()));
    ManagedDocumentClaim::Region {
        owner: RepositoryActionOwner::DataRootIgnore.to_string(),
        region_id: DATA_ROOT_IGNORE_REGION.to_string(),
        begin: format!("# jit:{DATA_ROOT_IGNORE_REGION}:begin").into_bytes(),
        end: format!("# jit:{DATA_ROOT_IGNORE_REGION}:end").into_bytes(),
        content: [RECORD_SCRATCH_DIR, CONTROL_DIR]
            .iter()
            .map(|dir| format!("/{dir}/\n"))
            .chain(local_runs)
            .collect::<String>()
            .into_bytes(),
        placement: RegionPlacement::AppendIfAbsent,
    }
}

/// The data root's ignore file as `compose_data_root_ignore` composes it over
/// `existing` for a repository whose gate run records are `gate_runs`, without
/// an image to capture it from.
///
/// A repository fixture seeds the bytes the producer would publish through this
/// rendering rather than a hand-maintained copy of them
/// (`@/inv/single-source-prose`).
pub fn render_data_root_ignore(
    existing: &[u8],
    gate_runs: crate::config::RecordResidence,
) -> Result<Vec<u8>, super::ManagedDocumentError> {
    super::render_managed_document(existing, &[data_root_ignore_claim(gate_runs)])
}

/// Materialize the data root's ignore file, whose engine-owned region names the
/// scratch directory holding a mutation's commit point.
///
/// Keeping that directory out of version control is a correctness property: a
/// committed commit point would be applied on a checkout that never performed
/// the mutation, and a merge would collide over it. The file is composed from
/// what the repository itself states: its path is the data root the repository
/// declared, its body is the scratch and control directories that data root
/// reserves ([`RECORD_SCRATCH_DIR`], [`CONTROL_DIR`]) plus the gate run records when `gate_runs` makes
/// them machine-local, and the lines it keeps are the ones the captured file
/// already holds. Nothing here is a vocabulary a repository has to declare,
/// so one that declares none still gets the file.
///
/// The region composes through the ONE managed-document primitive, so every
/// authored line outside the delimiters survives unconditionally and a boundary
/// the engine cannot prove — a half-delimited, duplicated, or reversed pair —
/// refuses before any action is emitted. A target outside the captured closure
/// is not an owned materialization and contributes nothing, exactly as the
/// default-rule family treats an uncaptured `rules.toml`.
///
/// The adopter's own root ignore file is not a target here: what the engine
/// writes it owns, and the worktree's ignore file is authored.
pub(crate) fn compose_data_root_ignore(
    image: &RepositoryImage,
    gate_runs: crate::config::RecordResidence,
) -> Result<Vec<RepositoryAction>, super::ManagedDocumentError> {
    let path = VirtualPath::DATA_IGNORE;
    if !image.capture_spec().contains_path(&path) {
        return Ok(Vec::new());
    }
    compose_managed_documents(image, [(path.clone(), data_root_ignore_claim(gate_runs))])?
        .into_iter()
        .map(|(path, expected)| {
            let entry = image.entry(&path)?;
            let unchanged = matches!(
                entry,
                RepositoryEntry::File { content, mode }
                    if content.bytes() == expected.as_slice() && *mode == FileMode::Regular
            );
            Ok((!unchanged).then(|| RepositoryAction::WriteFile {
                path: path.clone(),
                owner: RepositoryActionOwner::DataRootIgnore,
                expected: ExpectedPreimage::of(entry),
                bytes: expected,
                mode: FileMode::Regular,
            }))
        })
        .collect::<Result<Vec<_>, super::ManagedDocumentError>>()
        .map(|actions| actions.into_iter().flatten().collect())
}

/// Materialize the default-rule family (`rules.toml`) and its baked schema files
/// from the captured registry, obeying the rules.toml ownership matrix.
///
/// `rules.toml` is the authored file: the default-family membership (the rows
/// the registry generates) and each default assertion
/// are spliced in place — via the span-level [`splice_default_membership`] and
/// [`rewrite_default_assertions`] primitives — while the authored header, custom
/// rows, comments, block order, and editable policy fields of default rules are
/// preserved unconditionally. Config owns the default schema CONTENT
/// (`schemas/default-*.json`), whose expected bytes are written to each captured
/// target. An absent `rules.toml` is the in-memory-defaults case: nothing is
/// materialized (the read path builds the defaults without writing), so this
/// contributes no action.
///
/// Ownership throughout this pass is keyed by rule NAME — the membership diff, the
/// span drop, and the schema-generation classification all identify a default rule
/// by its name. A `rules.toml` carrying two rules of the same name is invalid and
/// makes that key non-injective, so no name can be proven to belong to the default
/// family or to a custom rule. The entire rules/schema pass is therefore poisoned
/// (not merely the colliding boundary) and returns
/// [`AmbiguousOwnership`](RepositoryStateError::AmbiguousOwnership) before emitting
/// any action, so repair never rewrites or deletes an authored boundary it cannot
/// prove (ownership matrix: "if exact ownership/spans cannot be proven, return
/// non-repairable before publication").
pub(crate) fn compose_default_ruleset(
    image: &RepositoryImage,
    config: &JitConfig,
) -> Result<Vec<RepositoryAction>, RepositoryStateError> {
    // A ruleset outside the captured closure (or captured absent) is not an owned
    // materialization: defaults live only in memory, nothing on disk to keep
    // coherent, so no rules/schema targets are owned.
    let rules_path = VirtualPath::RULES;
    if !image.capture_spec().contains_path(&rules_path) {
        return Ok(Vec::new());
    }
    let Some(rules_bytes) = image.file_bytes(&rules_path).map_err(ProducerError::from)? else {
        return Ok(Vec::new());
    };
    let parsed_rules = image.declaration_memo().rules(rules_bytes);
    let current_rules = parsed_rules.text().map_err(ProducerError::from)?;
    let namespaces = crate::config_manager::namespaces_from_config(config);
    let mut actions = Vec::new();

    // Name-keyed ownership requires unique rule names; a duplicate makes ownership
    // unprovable across the whole pass, so refuse before any add/drop/delete.
    let identities = parse_rule_identities(current_rules).map_err(ProducerError::RulesDocument)?;
    if let Some(dup) = first_duplicate_rule_name(&identities) {
        return Err(AmbiguousOwnershipError::DuplicateRuleName(dup.to_string()).into());
    }

    // rules.toml: splice only the generated default-family membership + assertions,
    // preserving every authored byte outside those proven-generated spans.
    let diff = default_rule_membership_diff_from_identities(&identities, &namespaces)
        .map_err(ProducerError::from)?;
    let rendered_add: Vec<String> = diff
        .to_add
        .iter()
        .map(render_rule_block)
        .collect::<Result<_, _>>()?;
    let spliced = splice_default_membership(current_rules, &rendered_add, &diff.to_drop)
        .map_err(ProducerError::RulesDocument)?;
    let serialized = serialized_default_ruleset(config)?;
    let expected_rules = rewrite_default_assertions(&spliced, &serialized.rules_toml)
        .map_err(ProducerError::RulesDocument)?;
    if expected_rules != *current_rules {
        actions.push(RepositoryAction::WriteFile {
            path: rules_path.clone(),
            owner: RepositoryActionOwner::DefaultRuleMembership,
            expected: ExpectedPreimage::of(entry(image, &rules_path)?),
            bytes: expected_rules.into_bytes(),
            mode: FileMode::Regular,
        });
    }

    // schemas/default-*.json: config/default-rule generator owns the content.
    // Write each expected target the image actually captured (a target outside
    // the closure is not owned here and never fabricated).
    let expected_names: std::collections::BTreeSet<&str> = serialized
        .schema_files
        .iter()
        .map(|f| f.name.as_str())
        .collect();
    for schema in &serialized.schema_files {
        let vpath = VirtualPath::schema(&schema.name)?;
        if !image.capture_spec().contains_path(&vpath) {
            continue;
        }
        let occupant = entry(image, &vpath)?;
        if let RepositoryEntry::File { content, mode } = occupant {
            if content.bytes() == schema.content.as_bytes() && *mode == FileMode::Regular {
                continue;
            }
        }
        actions.push(RepositoryAction::WriteFile {
            path: vpath.clone(),
            owner: RepositoryActionOwner::DefaultSchema,
            expected: ExpectedPreimage::of(occupant),
            bytes: schema.content.clone().into_bytes(),
            mode: FileMode::Regular,
        });
    }

    // Obsolete generated schemas: delete a captured schemas/*.json ONLY when a
    // persisted default-origin rule proves it was generated (its reference in the
    // current rules.toml) AND it is no longer an expected target. Filename
    // convention alone never authorizes deletion (ownership matrix, schema row).
    //
    // Rule names are unique here (checked above), so name->origin is injective. A
    // schema REFERENCE, however, is not a unique key: a default rule and a custom
    // rule may both reference one schema path. Such a shared reference is not
    // exclusively default-owned, so deleting it would break the custom rule — it is
    // therefore never deleted. Deletion requires a reference owned SOLELY by
    // default-origin rules.
    let origins: std::collections::HashMap<&str, Option<&str>> = identities
        .iter()
        .map(|(name, origin)| (name.as_str(), origin.as_deref()))
        .collect();
    let mut default_refs = std::collections::BTreeSet::new();
    let mut foreign_refs = std::collections::BTreeSet::new();
    for req in parsed_rules
        .schema_requests()
        .map_err(ProducerError::from)?
        .iter()
    {
        let schema_path = VirtualPath::schema_reference(&req.reference)?;
        if origins.get(req.rule.as_str()).copied().flatten()
            == Some(crate::declarations::rules::DEFAULT_ORIGIN)
        {
            default_refs.insert(schema_path);
        } else {
            foreign_refs.insert(schema_path);
        }
    }
    for (vpath, occupant) in image.entries() {
        let RepositoryEntry::File { .. } = occupant else {
            continue;
        };
        let Some(schema_path) = schema_file_path(vpath) else {
            continue;
        };
        let Some(name) = schema_path
            .relative()
            .as_path()
            .file_name()
            .and_then(|name| name.to_str())
        else {
            continue;
        };
        // Proven generated (referenced ONLY by default rules), not shared with any
        // custom rule, and no longer an expected target.
        if default_refs.contains(&schema_path)
            && !foreign_refs.contains(&schema_path)
            && !expected_names.contains(name)
        {
            actions.push(RepositoryAction::DeleteFile {
                path: vpath.clone(),
                owner: RepositoryActionOwner::DefaultSchema,
                expected: ExpectedPreimage::of(occupant),
            });
        }
    }
    Ok(actions)
}

/// The first rule name that appears more than once in `identities`, in encounter
/// order, or `None` when every rule name is unique. Duplicate names make the
/// name-keyed default-rule/schema ownership non-injective and are treated as
/// ambiguous ownership.
fn first_duplicate_rule_name(identities: &[(String, Option<String>)]) -> Option<&str> {
    let mut seen = std::collections::HashSet::new();
    identities
        .iter()
        .find(|(name, _)| !seen.insert(name.as_str()))
        .map(|(name, _)| name.as_str())
}

/// Look up a captured entry, mapping an uncaptured path to the typed producer error.
fn entry<'a>(
    image: &'a RepositoryImage,
    path: &VirtualPath,
) -> Result<&'a RepositoryEntry, RepositoryStateError> {
    image
        .entry(path)
        .map_err(|error| ProducerError::from(error).into())
}

/// Parse a schema entry's relative spelling through the shared reference parser.
fn schema_file_path(path: &VirtualPath) -> Option<VirtualPath> {
    if path.root_class() != crate::repository_state::RepositoryRootClass::Data {
        return None;
    }
    match path.relative() {
        crate::domain::relative_path::RootRelativePath::Descendant(rel) => {
            let schema_path = VirtualPath::schema_reference(rel.as_ref()).ok()?;
            schema_path.eq(path).then_some(schema_path)
        }
        crate::domain::relative_path::RootRelativePath::Root => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ProjectName;
    use crate::declarations::rules::RuleSet;
    use crate::declarations::GateRegistry;
    use crate::domain::identity::ProfileId;
    use crate::repository_state::{
        compare_materializations, derive_materialization, repair_target_paths,
        InitializationScaffold, MaterializationDriftKind, MaterializationPlan,
        MaterializationRequest, MutationContext, ProfileApplicationInput, ProfileClaims,
        RepositoryAction, RepositoryImage,
    };
    use crate::test_harness::image::{synthetic_layout, ImageBuilder};

    static CONFIG: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        format!(
            "[project]\nname = \"materialize-test\"\n\n{}\n\
             [projection.invariants]\nkind = \"invariant\"\nmode = \"region\"\n\
             target = \"AGENTS.md\"\nstyle = \"id-anchor\"\n",
            crate::test_utils::shipped_item_kind_tables(&["invariant"])
        )
    });

    const INVARIANTS: &str = r#"
[[invariants]]
id = "sample-invariant"
statement = "Every dependency edge stays acyclic."
kind = "enforced"

[[invariants]]
id = "second-invariant"
statement = "Issues prefer functional style."
kind = "advisory"
"#;

    const EXPECTED_ROWS: &str = "- **sample-invariant** — Every dependency edge stays acyclic.\n\
         - **second-invariant** — Issues prefer functional style.\n";

    fn rules() -> RuleSet {
        RuleSet::default()
    }
    fn gates() -> GateRegistry {
        GateRegistry::default()
    }

    #[test]
    fn test_read_text_propagates_a_non_regular_projection_source_error() {
        use crate::repository_state::{CaptureError, EntryIdentity};

        let path = VirtualPath::worktree("items.toml").unwrap();
        let image = ImageBuilder::new()
            .entry(
                path.clone(),
                RepositoryEntry::Directory {
                    identity: EntryIdentity::for_bytes("directory", b"").unwrap(),
                    mode: FileMode::Regular,
                },
            )
            .build();

        assert!(matches!(
            read_text(&image, "items.toml"),
            Err(ProducerError::Capture(CaptureError::UnsafeCapturedOccupant(found)))
                if found == path
        ));
    }

    #[test]
    fn test_render_capture_closure_enumerates_registries_sources_and_target() {
        let config: JitConfig = toml::from_str(&CONFIG).unwrap();
        // Selecting the single declared projection captures the four engine
        // registries, its region target, and its registry-first kind source.
        let paths = render_capture_closure(
            &synthetic_layout(),
            &config,
            &["invariants".to_string()],
            None,
        )
        .unwrap();
        let expected: std::collections::BTreeSet<VirtualPath> = [
            VirtualPath::data("config.toml").unwrap(),
            VirtualPath::data("invariants.toml").unwrap(),
            VirtualPath::data("rules.toml").unwrap(),
            VirtualPath::data("gates.toml").unwrap(),
            VirtualPath::worktree("AGENTS.md").unwrap(),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            paths.into_iter().collect::<std::collections::BTreeSet<_>>(),
            expected
        );
        // An empty selection enumerates the same closure (one projection declared).
        let all = render_capture_closure(&synthetic_layout(), &config, &[], None).unwrap();
        assert!(all.contains(&VirtualPath::worktree("AGENTS.md").unwrap()));
        // An unknown selected name is a defensive error.
        assert!(matches!(
            render_capture_closure(&synthetic_layout(), &config, &["nope".to_string()], None),
            Err(ProducerError::UnknownProjection(name)) if name == "nope"
        ));
    }

    #[test]
    fn test_assemble_config_absent_config_is_empty_configuration() {
        let image = ImageBuilder::new()
            .files(&[(".jit/config.toml", None)])
            .build();

        let config = assemble_config(&image).unwrap();
        assert!(config.type_hierarchy.is_none());
        assert!(config.item_kinds.is_none());
        assert!(config.projection.is_none());
    }

    #[test]
    fn test_validate_capture_closure_covers_registries_records_and_projections() {
        use std::collections::BTreeSet;
        let config: JitConfig = toml::from_str(&CONFIG).unwrap();
        let id = crate::test_utils::issue_id(1);
        let closure = validate_capture_closure(
            &synthetic_layout(),
            &config,
            std::slice::from_ref(&id),
            None,
            &default_schema_paths(&config).unwrap(),
        )
        .unwrap();
        let paths: BTreeSet<VirtualPath> = closure.paths.into_iter().collect();
        for expected in [
            VirtualPath::data("config.toml").unwrap(),
            VirtualPath::data("invariants.toml").unwrap(),
            VirtualPath::data("rules.toml").unwrap(),
            VirtualPath::data("gates.toml").unwrap(),
            VirtualPath::data("templates.toml").unwrap(),
            VirtualPath::data("index.json").unwrap(),
            VirtualPath::issue_record(&id),
            VirtualPath::worktree("AGENTS.md").unwrap(),
        ] {
            assert!(paths.contains(&expected), "closure missing {expected:?}");
        }
        // The complete issues listing states the issue ids.
        assert_eq!(closure.listings, vec![VirtualPath::data("issues").unwrap()]);
        // A referenced rule schema enters the closure when its request is supplied.
        let rules = crate::declarations::rules::RuleSet::schema_requests(
            "[[rules]]\nname = \"shape\"\n\
             assert = { json-schema = \"schemas/custom.json\" }\n",
        )
        .unwrap();
        let with_schema =
            validate_capture_closure(&synthetic_layout(), &config, &[], Some(&rules), &[]).unwrap();
        assert!(with_schema
            .paths
            .contains(&VirtualPath::data("schemas/custom.json").unwrap()));
    }

    #[test]
    fn test_render_capture_closure_adds_referenced_rule_schemas() {
        let config: JitConfig = toml::from_str(&CONFIG).unwrap();
        // A rules.toml that references a json-schema pulls that schema into the
        // closure, so the effective-rule parse reads image-projected bytes.
        let rules = crate::declarations::rules::RuleSet::schema_requests(
            "[[rules]]\nname = \"shape\"\n\
             assert = { json-schema = \"schemas/custom.json\" }\n",
        )
        .unwrap();
        let paths =
            render_capture_closure(&synthetic_layout(), &config, &[], Some(&rules)).unwrap();
        assert!(paths.contains(&VirtualPath::data("schemas/custom.json").unwrap()));
    }

    #[test]
    fn test_render_selection_scopes_to_named_projection() {
        use std::collections::BTreeSet;
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let image = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (
                    "AGENTS.md",
                    Some(&agents_with_region("invariants", "STALE")),
                ),
            ])
            .build();
        // Selecting the declared projection renders it (stale region → write).
        let in_scope: BTreeSet<String> = ["invariants".to_string()].into_iter().collect();
        let plan = derive_declared(
            &image,
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections {
                selected: Some(in_scope),
            },
        )
        .unwrap();
        assert!(
            !plan.delta().actions().is_empty(),
            "the selected projection must render"
        );
        // A selection naming only an out-of-scope projection renders nothing, so a
        // sibling projection's target is left untouched.
        let out_of_scope: BTreeSet<String> = ["absent".to_string()].into_iter().collect();
        let plan2 = derive_declared(
            &image,
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections {
                selected: Some(out_of_scope),
            },
        )
        .unwrap();
        assert!(
            plan2.delta().actions().is_empty(),
            "an out-of-scope selection must touch no target"
        );
    }

    fn declarations<'a>(
        config: &'a JitConfig,
        gates: &'a GateRegistry,
        rules: &'a RuleSet,
    ) -> RepositoryDeclarations<'a> {
        RepositoryDeclarations {
            item_kinds: crate::repository_state::resolved_item_kinds(config),
            config,
            gates,
            rules,
        }
    }

    enum TestIntent {
        SemanticMutation,
        RenderConfiguredProjections {
            selected: Option<std::collections::BTreeSet<String>>,
        },
        RepairDerivedState,
    }

    fn derive_declared(
        image: &RepositoryImage,
        declarations: RepositoryDeclarations<'_>,
        intent: TestIntent,
    ) -> Result<MaterializationPlan, RepositoryStateError> {
        derive_materialization(
            image,
            &MutationContext::preview(),
            match intent {
                TestIntent::SemanticMutation => {
                    MaterializationRequest::SemanticMutation { declarations }
                }
                TestIntent::RenderConfiguredProjections { selected } => {
                    MaterializationRequest::RenderConfiguredProjections {
                        declarations,
                        selected,
                    }
                }
                TestIntent::RepairDerivedState => {
                    MaterializationRequest::RepairDerivedState { declarations }
                }
            },
        )
    }

    /// `config` assembled with the fixture invariant registry the images carry.
    fn config_decls(config: &str) -> JitConfig {
        crate::declarations::assemble_configuration(
            Some(config.as_bytes()),
            None,
            Some(INVARIANTS.as_bytes()),
        )
        .unwrap()
    }

    fn agents_with_region(region: &str, inner: &str) -> String {
        format!("# Doc\n\nintro\n\n<!-- jit:{region}:begin -->\n{inner}\n<!-- jit:{region}:end -->\n\ntrailing\n")
    }

    #[test]
    fn test_derive_materialization_closes_over_its_image_for_every_request_variant() {
        let config = config_decls(&CONFIG);
        let (gate_registry, rule_set) = (gates(), rules());
        let declared_image = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (
                    "AGENTS.md",
                    Some(&agents_with_region("invariants", "STALE")),
                ),
            ])
            .build();
        let semantic = derive_materialization(
            &declared_image,
            &MutationContext::preview(),
            MaterializationRequest::SemanticMutation {
                declarations: declarations(&config, &gate_registry, &rule_set),
            },
        )
        .unwrap();
        let render = derive_materialization(
            &declared_image,
            &MutationContext::preview(),
            MaterializationRequest::RenderConfiguredProjections {
                declarations: declarations(&config, &gate_registry, &rule_set),
                selected: None,
            },
        )
        .unwrap();
        let repair = derive_materialization(
            &declared_image,
            &MutationContext::preview(),
            MaterializationRequest::RepairDerivedState {
                declarations: declarations(&config, &gate_registry, &rule_set),
            },
        )
        .unwrap();

        let scaffold = InitializationScaffold::render(
            "",
            "identity-test".parse::<ProjectName>().unwrap(),
            None,
            &Default::default(),
        )
        .unwrap();
        let initialization_image = scaffold
            .delta_paths()
            .unwrap()
            .into_iter()
            .fold(ImageBuilder::new(), |builder, path| {
                builder.entry(path, RepositoryEntry::Absent)
            })
            .build();
        let initialize = derive_materialization(
            &initialization_image,
            &MutationContext::preview(),
            MaterializationRequest::Initialize {
                scaffold: &scaffold,
            },
        )
        .unwrap();

        let profile = ProfileApplicationInput {
            id: "identity-test"
                .try_into()
                .expect("test profile id is canonical"),
            version: semver::Version::new(1, 0, 0),
            variables: crate::profile::ResolvedVariables::default(),
            targets: Default::default(),
            claims: ProfileClaims {
                package_id: ProfileId::try_from("identity-test").unwrap(),
                contributions: Vec::new(),
                assets: Vec::new(),
                regions: Vec::new(),
            },
            contribution_context: Vec::new(),
        };
        let profile_image = ImageBuilder::new()
            .files(&[
                (
                    ".jit/config.toml",
                    Some("[project]\nname = \"identity-test\"\n"),
                ),
                (".jit/gates.toml", None),
                (".jit/rules.toml", None),
                (".jit/events.jsonl", None),
            ])
            .build();
        let apply_profile = derive_materialization(
            &profile_image,
            &MutationContext::preview(),
            MaterializationRequest::ApplyProfileSelection {
                profiles: std::slice::from_ref(&profile),
                operation: crate::domain::ProfileLifecycleOperation::Apply,
            },
        )
        .unwrap();

        for (variant, plan, input) in [
            ("SemanticMutation", semantic, &declared_image),
            ("RenderConfiguredProjections", render, &declared_image),
            ("RepairDerivedState", repair, &declared_image),
            ("Initialize", initialize, &initialization_image),
            ("ApplyProfileSelection", apply_profile, &profile_image),
        ] {
            assert_eq!(plan.image(), input, "{variant} must close over its image");
        }
    }

    #[test]
    fn test_derive_project_render_emits_write_for_stale_region() {
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let decls = declarations(&cfg, &g, &r);
        let image = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (
                    "AGENTS.md",
                    Some(&agents_with_region("invariants", "STALE")),
                ),
            ])
            .build();
        let plan = derive_declared(
            &image,
            decls,
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        let actions = plan.delta().actions();
        assert_eq!(actions.len(), 1, "one stale target write");
        let RepositoryAction::WriteFile { path, bytes, .. } = &actions[0] else {
            panic!("expected WriteFile, got {:?}", actions[0]);
        };
        assert_eq!(path, &VirtualPath::worktree("AGENTS.md").unwrap());
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.contains(EXPECTED_ROWS.trim_end()));
        // Byte-for-byte: prose outside the region is preserved.
        assert!(text.starts_with("# Doc\n\nintro\n\n"));
        assert!(text.ends_with("\n\ntrailing\n"));
        assert!(!text.contains("STALE"));
    }

    #[test]
    fn test_derive_project_render_fresh_region_emits_no_action() {
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let decls = declarations(&cfg, &g, &r);
        // First derive against a stale doc to obtain the exact fresh bytes.
        let stale = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (
                    "AGENTS.md",
                    Some(&agents_with_region("invariants", "STALE")),
                ),
            ])
            .build();
        let plan = derive_declared(
            &stale,
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        let RepositoryAction::WriteFile { bytes, .. } = &plan.delta().actions()[0] else {
            panic!("expected write");
        };
        let fresh_text = String::from_utf8(bytes.clone()).unwrap();
        // Re-derive against a doc that already holds the fresh bytes → no drift.
        let fresh = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                ("AGENTS.md", Some(&fresh_text)),
            ])
            .build();
        let plan2 = derive_declared(
            &fresh,
            decls,
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        assert!(
            plan2.delta().actions().is_empty(),
            "fresh target contributes no action"
        );
    }

    #[test]
    fn test_derive_shared_target_composes_both_regions_deterministically() {
        // Two region projections into ONE target compose deterministically.
        // CONFIG already declares the `invariants` projection; append a second.
        let config = format!(
            "{}\n[projection.extra]\nkind = \"invariant\"\nmode = \"region\"\ntarget = \"AGENTS.md\"\nstyle = \"id-anchor\"\n",
            *CONFIG
        );
        let agents = "# Doc\n\n<!-- jit:invariants:begin -->\nOLD-A\n<!-- jit:invariants:end -->\n\nmiddle\n\n<!-- jit:extra:begin -->\nOLD-B\n<!-- jit:extra:end -->\n".to_string();
        let build = || {
            ImageBuilder::new()
                .files(&[
                    (".jit/config.toml", Some(&config)),
                    (".jit/invariants.toml", Some(INVARIANTS)),
                    ("AGENTS.md", Some(&agents)),
                ])
                .build()
        };
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let plan_a = derive_declared(
            &build(),
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        let plan_b = derive_declared(
            &build(),
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        // Determinism: identical plan across runs.
        assert_eq!(plan_a.delta(), plan_b.delta());
        assert_eq!(plan_a.image(), plan_b.image());
        let RepositoryAction::WriteFile { bytes, .. } = &plan_a.delta().actions()[0] else {
            panic!("expected single composed write");
        };
        assert_eq!(plan_a.delta().actions().len(), 1, "one composed target");
        let text = String::from_utf8(bytes.clone()).unwrap();
        // BOTH regions were replaced with the rendered rows; neither clobbered the
        // other, and the unmanaged "middle" prose is preserved.
        assert!(!text.contains("OLD-A") && !text.contains("OLD-B"));
        assert!(text.contains("middle"));
        assert_eq!(text.matches("sample-invariant").count(), 2);
    }

    #[test]
    fn test_derive_then_compare_reports_stale_drift() {
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let stale = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (
                    "AGENTS.md",
                    Some(&agents_with_region("invariants", "STALE")),
                ),
            ])
            .build();
        let plan = derive_declared(
            &stale,
            declarations(&cfg, &g, &r),
            TestIntent::RenderConfiguredProjections { selected: None },
        )
        .unwrap();
        // Comparing the expected plan against the same stale image reports the
        // target as stale derived state.
        let drift = compare_materializations(&stale, &plan).unwrap();
        assert_eq!(drift.len(), 1);
        assert_eq!(drift[0].kind, MaterializationDriftKind::Stale);
        assert_eq!(drift[0].path, VirtualPath::worktree("AGENTS.md").unwrap());
    }

    #[test]
    fn test_repair_preserves_authored_bytes_outside_the_region() {
        // Repair of a region projection splices ONLY the managed region; every
        // authored byte outside the markers is preserved unconditionally (ownership
        // matrix: configured region projection).
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let authored_prefix =
            "# Hand-authored heading\n\nAuthored intro the tool must never touch.\n\n";
        let authored_suffix = "\n\n## Authored trailing section\n\nMore authored prose.\n";
        let agents = format!(
            "{authored_prefix}<!-- jit:invariants:begin -->\nMANUALLY EDITED DERIVED CONTENT\n<!-- jit:invariants:end -->{authored_suffix}"
        );
        let image = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                ("AGENTS.md", Some(&agents)),
            ])
            .build();
        let plan = derive_declared(
            &image,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
        .unwrap();
        let RepositoryAction::WriteFile { bytes, .. } = &plan.delta().actions()[0] else {
            panic!("expected a repair write");
        };
        let repaired = String::from_utf8(bytes.clone()).unwrap();
        // Authored prefix and suffix are byte-for-byte preserved; only the region
        // interior was replaced with the derived rows.
        assert!(repaired.starts_with(authored_prefix));
        assert!(repaired.ends_with(authored_suffix));
        assert!(!repaired.contains("MANUALLY EDITED"));
        assert!(repaired.contains(EXPECTED_ROWS.trim_end()));
    }

    fn ns_config(namespaces: &[&str]) -> String {
        let mut out = String::from("[project]\nname = \"ruleset-test\"\n");
        for ns in namespaces {
            out.push_str(&format!(
                "[namespaces.{ns}]\ndescription = \"{ns}\"\nunique = true\n"
            ));
        }
        out
    }

    /// A coherent scaffolded ruleset (config and rules.toml agree) derives no
    /// rules/schema action.
    #[test]
    fn test_derive_default_ruleset_coherent_scaffold_emits_no_action() {
        let config = ns_config(&["component", "team"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();

        let schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/rules.toml", Some(&scaffold.rules_toml)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::SemanticMutation,
        )
        .unwrap();
        assert!(
            plan.delta().actions().is_empty(),
            "a coherent scaffold has no drift: {:?}",
            plan.delta().actions()
        );
    }

    /// A newly-declared unique namespace drifts the on-disk ruleset: derive adds
    /// exactly the missing `namespace-unique-*` membership row (preserving authored
    /// custom rows and comments) and rewrites the namespace-registry schema.
    #[test]
    fn test_derive_default_ruleset_adds_membership_and_schema_preserving_authored() {
        let config_full = ns_config(&["component", "team", "squad"]);
        let config_partial = ns_config(&["component", "team"]);
        let jc_partial: JitConfig = toml::from_str(&config_partial).unwrap();
        let ns_partial = crate::config_manager::namespaces_from_config(&jc_partial);
        let scaffold = serialize_ruleset(&default_ruleset(&ns_partial)).unwrap();
        // Authored content the repair must preserve unconditionally.
        let authored_rules = format!(
            "{}\n[[rules]]\nname = \"custom-shape\"\n# hand-authored comment\nseverity = \"warn\"\nassert = {{ require-section = {{ heading = \"Goals\" }} }}\n",
            scaffold.rules_toml
        );
        let schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config_full)),
            (".jit/rules.toml", Some(&authored_rules)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config_full);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::SemanticMutation,
        )
        .unwrap();

        let rules_write = plan
            .delta()
            .actions()
            .iter()
            .find_map(|a| match a {
                RepositoryAction::WriteFile { path, bytes, .. }
                    if path == &VirtualPath::data("rules.toml").unwrap() =>
                {
                    Some(String::from_utf8(bytes.clone()).unwrap())
                }
                _ => None,
            })
            .expect("rules.toml membership add");
        assert!(
            rules_write.contains("namespace-unique-squad"),
            "squad added"
        );
        assert!(
            rules_write.contains("name = \"custom-shape\"")
                && rules_write.contains("# hand-authored comment"),
            "authored custom rule and comment preserved:\n{rules_write}"
        );
        // The namespace-registry schema (its enum of registered namespaces) drifts
        // with the new namespace, so its target is rewritten too.
        assert!(
            plan.delta().actions().iter().any(|a| matches!(
                a,
                RepositoryAction::WriteFile { path, .. }
                    if path == &VirtualPath::data("schemas/default-namespace-registry.json").unwrap()
            )),
            "namespace-registry schema rewritten: {:?}",
            plan.delta().actions()
        );
    }

    #[test]
    fn test_derive_default_schema_delete_requires_proven_ownership_not_filename() {
        // A captured schemas/default-orphan.json referenced by NO rule is NOT
        // deleted: filename convention alone never authorizes deletion.
        let config = ns_config(&["component", "team"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();
        let mut schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        // An unreferenced, jit-named-looking stale schema.
        schema_paths.push((
            ".jit/schemas/default-orphan.json".to_string(),
            "{}".to_string(),
        ));
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/rules.toml", Some(&scaffold.rules_toml)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
        .unwrap();
        assert!(
            !plan
                .delta()
                .actions()
                .iter()
                .any(|a| matches!(a, RepositoryAction::DeleteFile { .. })),
            "an unreferenced schema is not deleted on filename alone: {:?}",
            plan.delta().actions()
        );
    }

    #[test]
    fn test_derive_default_schema_deletes_obsolete_target_under_proven_ownership() {
        // A default-origin rule proves generation of schemas/default-obsolete.json,
        // which is no longer an expected target: repair deletes exactly it.
        let config = ns_config(&["component", "team"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();
        let rules_toml = format!(
            "{}\n[[rules]]\nname = \"obsolete-default\"\norigin = \"default\"\nassert = {{ json-schema = \"schemas/default-obsolete.json\" }}\n",
            scaffold.rules_toml
        );
        let mut schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        schema_paths.push((
            ".jit/schemas/default-obsolete.json".to_string(),
            "{}".to_string(),
        ));
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/rules.toml", Some(&rules_toml)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
        .unwrap();
        let deletes: Vec<&VirtualPath> = plan
            .delta()
            .actions()
            .iter()
            .filter_map(|a| match a {
                RepositoryAction::DeleteFile { path, .. } => Some(path),
                _ => None,
            })
            .collect();
        assert_eq!(
            deletes,
            vec![&VirtualPath::data("schemas/default-obsolete.json").unwrap()],
            "exactly the proven-obsolete schema is deleted"
        );
    }

    /// Build an image whose rules.toml has a custom `namespace-registry` rule
    /// (referencing schemas/custom-namespace.json) either before or after the
    /// scaffolded default `namespace-registry` rule, then repair over it. Both a
    /// custom-before-default and default-before-custom collision must be a typed
    /// non-repairable ambiguity — never a DeleteFile of the custom schema.
    fn assert_duplicate_name_is_non_repairable(custom_first: bool) {
        let config = ns_config(&["component", "team"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();
        let custom = "[[rules]]\nname = \"namespace-registry\"\nseverity = \"warn\"\nassert = { json-schema = \"schemas/custom-namespace.json\" }\n";
        let rules_toml = if custom_first {
            format!("{custom}\n{}", scaffold.rules_toml)
        } else {
            format!("{}\n{custom}", scaffold.rules_toml)
        };
        let mut schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        // The authored custom schema the buggy classifier would have deleted.
        schema_paths.push((
            ".jit/schemas/custom-namespace.json".to_string(),
            "{\"type\":\"object\"}".to_string(),
        ));
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/rules.toml", Some(&rules_toml)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let result = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        );
        let err = result.expect_err("duplicate rule names must be non-repairable");
        assert!(
            matches!(err, RepositoryStateError::AmbiguousOwnership(_)),
            "expected a typed ambiguity error (custom_first={custom_first}), got {err:?}"
        );
    }

    #[test]
    fn test_obsolete_schema_shared_with_custom_rule_is_not_deleted() {
        // schemas/default-shared.json is referenced by BOTH a default-origin rule
        // and a custom rule. Even though a default reference "proves generation",
        // the shared reference is not exclusively default-owned, so deleting it
        // would break the custom rule — it must be preserved.
        let config = ns_config(&["component", "team"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();
        let rules_toml = format!(
            "{}\n[[rules]]\nname = \"obsolete-default\"\norigin = \"default\"\nassert = {{ json-schema = \"schemas/default-shared.json\" }}\n\
             [[rules]]\nname = \"custom-consumer\"\nseverity = \"warn\"\nassert = {{ json-schema = \"schemas/default-shared.json\" }}\n",
            scaffold.rules_toml
        );
        let mut schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        schema_paths.push((
            ".jit/schemas/default-shared.json".to_string(),
            "{}".to_string(),
        ));
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/rules.toml", Some(&rules_toml)),
        ];
        for (p, c) in &schema_paths {
            files.push((p, Some(c)));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
        .unwrap();
        assert!(
            !plan
                .delta()
                .actions()
                .iter()
                .any(|a| matches!(a, RepositoryAction::DeleteFile { .. })),
            "a schema shared with a custom rule is not deleted: {:?}",
            plan.delta().actions()
        );
    }

    #[test]
    fn test_duplicate_rule_name_custom_before_default_is_non_repairable() {
        assert_duplicate_name_is_non_repairable(true);
    }

    #[test]
    fn test_duplicate_rule_name_default_before_custom_is_non_repairable() {
        assert_duplicate_name_is_non_repairable(false);
    }

    #[test]
    fn test_repair_ambiguous_markers_are_non_repairable_not_whole_file_rewrite() {
        // A region-projection target carrying DUPLICATE begin markers has ambiguous
        // ownership: repair fails before publication rather than serializing a
        // whole-file fallback (ownership matrix: ambiguous ownership is non-repairable).
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        let ambiguous = "# Doc\n\n<!-- jit:invariants:begin -->\nA\n<!-- jit:invariants:begin -->\nB\n<!-- jit:invariants:end -->\n";
        let image = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                ("AGENTS.md", Some(ambiguous)),
            ])
            .build();
        let result = derive_declared(
            &image,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        );
        let err = result.expect_err("ambiguous markers must be non-repairable");
        assert!(
            matches!(err, RepositoryStateError::Producer(_)),
            "expected a typed non-repairable producer error, got {err:?}"
        );
    }

    /// A config declaring both namespaces and a region projection, so a fixture can
    /// drift both the default-ruleset family (a missing namespace-unique row) and
    /// the configured-projection family (a stale region) in one image.
    fn ns_and_projection_config(namespaces: &[&str]) -> String {
        let mut out = format!(
            "[project]\nname = \"repair-target-paths-test\"\n\n{}\n\
             [projection.invariants]\nkind = \"invariant\"\nmode = \"region\"\ntarget = \"AGENTS.md\"\nstyle = \"id-anchor\"\n\n",
            crate::test_utils::shipped_item_kind_tables(&["invariant"])
        );
        for ns in namespaces {
            out.push_str(&format!(
                "[namespaces.{ns}]\ndescription = \"{ns}\"\nunique = true\n"
            ));
        }
        out
    }

    /// `repair_target_paths` is the coverage authority for `derive_repair`'s own
    /// action targets (@/charter/D-20 pattern: bind coverage to the planner's own
    /// declaration, never a hand-written mirror). A fixture drifting the
    /// default-ruleset family (missing "team" membership + its schema) AND the
    /// configured-projection family (stale AGENTS.md region) in one image exercises
    /// both families in a single `derive_repair` call; every non-delete action
    /// target it emits must be a member of `repair_target_paths` computed over the
    /// same image and declarations.
    #[test]
    fn test_repair_target_paths_covers_every_derive_repair_action_target() {
        let config_partial = ns_and_projection_config(&["component"]);
        let config_full = ns_and_projection_config(&["component", "team"]);
        let jc_partial: JitConfig = toml::from_str(&config_partial).unwrap();
        let ns_partial = crate::config_manager::namespaces_from_config(&jc_partial);
        let scaffold = serialize_ruleset(&default_ruleset(&ns_partial)).unwrap();
        let schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| (format!(".jit/schemas/{}", f.name), f.content.clone()))
            .collect();
        let stale_agents = agents_with_region("invariants", "STALE");
        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config_full)),
            (".jit/rules.toml", Some(&scaffold.rules_toml)),
            (".jit/invariants.toml", Some(INVARIANTS)),
            ("AGENTS.md", Some(&stale_agents)),
        ];
        for (p, c) in &schema_paths {
            files.push((p.as_str(), Some(c.as_str())));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config_full);
        let (g, r) = (gates(), rules());
        let plan = derive_declared(
            &img,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
        .unwrap();
        let non_delete: Vec<&RepositoryAction> = plan
            .delta()
            .actions()
            .iter()
            .filter(|action| !matches!(action, RepositoryAction::DeleteFile { .. }))
            .collect();
        assert!(
            non_delete.len() >= 2,
            "fixture must drift across both the default-ruleset and \
             configured-projection families: {:?}",
            plan.delta().actions()
        );

        let allowed = repair_target_paths(&img, declarations(&cfg, &g, &r)).unwrap();
        for action in non_delete {
            assert!(
                allowed.contains(action.path()),
                "derive_repair action target {:?} is missing from repair_target_paths: {allowed:?}",
                action.path()
            );
        }
    }

    /// Full-drift coverage: every family `repair_target_paths` enumerates (default
    /// ruleset and configured projection) is seeded stale in one image, so `derive_repair` emits a write for every
    /// member. The delta's write/set-mode target set must then equal
    /// `repair_target_paths(...)` exactly — not merely a subset (REQ-02's
    /// authority direction), but the complete space with nothing left over.
    #[test]
    fn test_repair_full_drift_write_and_set_mode_targets_equal_repair_target_paths() {
        const RULE_ASSERTION: &str =
            "assert = { json-schema = \"schemas/default-label-format.json\" }";
        const STALE_RULE_ASSERTION: &str =
            "assert = { require-label = { label = \"authored:*\", min = 99 } }";

        let config = ns_and_projection_config(&["component"]);
        let jc: JitConfig = toml::from_str(&config).unwrap();
        let ns = crate::config_manager::namespaces_from_config(&jc);
        let scaffold = serialize_ruleset(&default_ruleset(&ns)).unwrap();

        // Default-ruleset family: a syntax-preserving targeted swap of one baked
        // assertion (rules.toml must stay parseable — the producer needs to splice
        // it, not merely detect it as opaque bytes).
        assert!(
            scaffold.rules_toml.contains(RULE_ASSERTION),
            "fixture assumption: the scaffold references the label-format schema"
        );
        let stale_rules = scaffold
            .rules_toml
            .replacen(RULE_ASSERTION, STALE_RULE_ASSERTION, 1);
        // Schema bytes are never re-parsed by declaration loading (only compared or
        // regenerated), so raw corruption is safe and drifts every baked schema.
        let stale_schema_paths: Vec<(String, String)> = scaffold
            .schema_files
            .iter()
            .map(|f| {
                (
                    format!(".jit/schemas/{}", f.name),
                    format!("{} stale", f.content),
                )
            })
            .collect();

        // Configured-projection family: a stale region interior.
        let stale_agents = agents_with_region("invariants", "STALE");

        let mut files: Vec<(&str, Option<&str>)> = vec![
            (".jit/config.toml", Some(&config)),
            (".jit/gates.toml", None),
            (".jit/rules.toml", Some(&stale_rules)),
            (".jit/invariants.toml", Some(INVARIANTS)),
            ("AGENTS.md", Some(&stale_agents)),
        ];
        for (p, c) in &stale_schema_paths {
            files.push((p.as_str(), Some(c.as_str())));
        }
        let img = ImageBuilder::new().files(&files).build();
        let cfg = config_decls(&config);
        let (g, r) = (gates(), rules());

        let plan = derive_materialization(
            &img,
            &MutationContext::preview(),
            MaterializationRequest::RepairDerivedState {
                declarations: declarations(&cfg, &g, &r),
            },
        )
        .unwrap();

        let actual: std::collections::BTreeSet<VirtualPath> = plan
            .delta()
            .actions()
            .iter()
            .filter_map(|action| match action {
                RepositoryAction::WriteFile { path, .. }
                | RepositoryAction::SetMode { path, .. } => Some(path.clone()),
                RepositoryAction::CreateDirectory { .. }
                | RepositoryAction::DeleteFile { .. }
                | RepositoryAction::AppendEvents { .. } => None,
            })
            .collect();
        let expected = repair_target_paths(&img, declarations(&cfg, &g, &r)).unwrap();

        assert_eq!(
            actual, expected,
            "the full-drift write/set-mode target set must equal repair_target_paths exactly"
        );
        // Not a degenerate empty comparison: every family the fixture drifted is
        // represented (default-ruleset rules.toml and its baked schemas, and the
        // configured-projection region).
        for path in [
            VirtualPath::data("rules.toml").unwrap(),
            VirtualPath::worktree("AGENTS.md").unwrap(),
        ] {
            assert!(actual.contains(&path), "expected {path:?} in {actual:?}");
        }
        for schema in &scaffold.schema_files {
            let path = VirtualPath::data(format!("schemas/{}", schema.name)).unwrap();
            assert!(actual.contains(&path), "expected {path:?} in {actual:?}");
        }
    }

    // -----------------------------------------------------------------------
    // The data root's ignore file
    // -----------------------------------------------------------------------
    /// The scratch-directory entry the composed region carries, spelled as the
    /// ignore file's own directory addresses it.
    fn scratch_entry() -> String {
        format!("/{RECORD_SCRATCH_DIR}/")
    }

    /// The control-directory entry the composed region carries in every layout.
    fn control_entry() -> String {
        format!("/{CONTROL_DIR}/")
    }

    /// The bytes `plan` publishes at `path`, or `None` when it writes nothing there.
    fn written(plan: &MaterializationPlan, path: &VirtualPath) -> Option<String> {
        plan.delta()
            .actions()
            .iter()
            .find_map(|action| match action {
                RepositoryAction::WriteFile {
                    path: at, bytes, ..
                } if at == path => Some(String::from_utf8(bytes.clone()).unwrap()),
                _ => None,
            })
    }

    /// A repository whose ignore file holds `ignore` (absent when `None`), with
    /// no `rules.toml` so the default-rule family contributes nothing.
    fn image_with_ignore(ignore: Option<&str>) -> RepositoryImage {
        let agents = agents_with_region("invariants", EXPECTED_ROWS.trim_end());
        ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (".jit/rules.toml", None),
                ("AGENTS.md", Some(&agents)),
                (".jit/.gitignore", ignore),
            ])
            .build()
    }

    fn repair(image: &RepositoryImage) -> Result<MaterializationPlan, RepositoryStateError> {
        let cfg = config_decls(&CONFIG);
        let (g, r) = (gates(), rules());
        derive_declared(
            image,
            declarations(&cfg, &g, &r),
            TestIntent::RepairDerivedState,
        )
    }

    /// REQ-01 (initialization half): a fresh repository's ignore file is one of
    /// the data-root targets initialization publishes, and it names the scratch
    /// directory that holds a mutation's commit point and the control directory.
    #[test]
    fn test_initialization_publishes_a_data_root_ignore_file_naming_the_scratch_and_control_directories(
    ) {
        let scaffold = InitializationScaffold::render(
            "",
            "ignore-test".parse::<ProjectName>().unwrap(),
            None,
            &Default::default(),
        )
        .unwrap();
        let image = scaffold
            .delta_paths()
            .unwrap()
            .into_iter()
            .fold(ImageBuilder::new(), |builder, path| {
                builder.entry(path, RepositoryEntry::Absent)
            })
            .build();
        let plan = derive_materialization(
            &image,
            &MutationContext::preview(),
            MaterializationRequest::Initialize {
                scaffold: &scaffold,
            },
        )
        .unwrap();

        let composed = written(&plan, &VirtualPath::DATA_IGNORE)
            .expect("initialization publishes the data root's ignore file");
        assert!(
            [scratch_entry(), control_entry()]
                .iter()
                .all(|entry| composed.lines().any(|line| line == entry)),
            "the composed ignore file must name the scratch and control directories, got: {composed:?}"
        );
    }

    #[test]
    fn test_initialization_lists_the_run_record_directory_its_configuration_declares_machine_local()
    {
        let scaffold = InitializationScaffold::render(
            "",
            "ignore-test".parse::<ProjectName>().unwrap(),
            None,
            &Default::default(),
        )
        .unwrap();
        let config = config_with_gate_runs(crate::config::RecordResidence::MachineLocal);
        let image = scaffold
            .delta_paths()
            .unwrap()
            .into_iter()
            .fold(ImageBuilder::new(), |builder, path| {
                builder.entry(path, RepositoryEntry::Absent)
            })
            .files(&[(".jit/config.toml", Some(config.as_str()))])
            .build();
        let plan = derive_materialization(
            &image,
            &MutationContext::preview(),
            MaterializationRequest::Initialize {
                scaffold: &scaffold,
            },
        )
        .unwrap();

        let composed = written(&plan, &VirtualPath::DATA_IGNORE)
            .expect("initialization publishes the data root's ignore file");
        assert!(
            engine_region_lines(&composed).contains(&gate_runs_entry().as_str()),
            "{composed:?}"
        );
    }

    /// REQ-01 (repair half) and REQ-02: repair of a data root lacking the file
    /// produces it, and a second repair over the produced content acts again.
    #[test]
    fn test_repair_produces_an_absent_data_root_ignore_file_and_then_derives_no_action() {
        let composed = written(
            &repair(&image_with_ignore(None)).unwrap(),
            &VirtualPath::DATA_IGNORE,
        )
        .expect("repair produces the data root's ignore file when it is absent");
        assert!(
            composed.lines().any(|line| line == scratch_entry()),
            "the produced ignore file must name the scratch directory, got: {composed:?}"
        );

        assert_eq!(
            written(
                &repair(&image_with_ignore(Some(&composed))).unwrap(),
                &VirtualPath::DATA_IGNORE
            ),
            None,
            "repairing a repository that already carries the composed file must act again"
        );
    }

    /// The run-record directory entry, spelled as the ignore file's own
    /// directory addresses it.
    fn gate_runs_entry() -> String {
        format!("/{}/", VirtualPath::GATE_RUNS.relative().as_str())
    }

    /// The lines inside the engine-owned region of `ignore`.
    fn engine_region_lines(ignore: &str) -> Vec<&str> {
        ignore
            .lines()
            .skip_while(|line| !line.ends_with(":begin"))
            .skip(1)
            .take_while(|line| !line.ends_with(":end"))
            .collect()
    }

    /// `CONFIG` declaring its gate run records `residence`.
    fn config_with_gate_runs(residence: crate::config::RecordResidence) -> String {
        format!(
            "{}\n[storage]\ngate_run_records = \"{residence}\"\n",
            CONFIG.as_str()
        )
    }

    #[test]
    fn test_repair_restores_the_run_record_directory_to_the_ignore_region_only_when_run_records_are_machine_local(
    ) {
        use crate::config::RecordResidence;
        let (g, r) = (gates(), rules());
        let without_runs =
            String::from_utf8(render_data_root_ignore(b"", RecordResidence::Repository).unwrap())
                .unwrap();
        let repaired = |residence| {
            let cfg = config_decls(&config_with_gate_runs(residence));
            derive_declared(
                &image_with_ignore(Some(&without_runs)),
                declarations(&cfg, &g, &r),
                TestIntent::RepairDerivedState,
            )
            .map(|plan| written(&plan, &VirtualPath::DATA_IGNORE))
            .unwrap()
        };

        let restored = repaired(RecordResidence::MachineLocal)
            .expect("repair restores the region a machine-local declaration extends");
        assert_eq!(
            engine_region_lines(&restored),
            [scratch_entry(), control_entry(), gate_runs_entry()],
            "{restored:?}"
        );
        assert_eq!(
            repaired(RecordResidence::Repository),
            None,
            "repository-data run records leave the region without them"
        );
    }

    /// REQ-03: an ignore file carrying authored lines keeps every one of them,
    /// and the engine's own entry joins them in its delimited region.
    #[test]
    fn test_repair_keeps_authored_lines_beside_the_engine_region_of_the_ignore_file() {
        let authored = "# authored by hand\nlocal-notes/\n";
        let composed = written(
            &repair(&image_with_ignore(Some(authored))).unwrap(),
            &VirtualPath::DATA_IGNORE,
        )
        .expect("repair adds the engine's region to an authored ignore file");

        assert!(
            composed.starts_with(authored),
            "every authored byte must survive, got: {composed:?}"
        );
        assert!(
            composed.lines().any(|line| line == scratch_entry()),
            "the engine's entry must join the authored lines, got: {composed:?}"
        );
    }

    /// REQ-03 (ownership proof): a file whose engine region carries only one of
    /// its two delimiters is a boundary the engine cannot prove, so the whole
    /// derivation fails before any action is composed.
    #[test]
    fn test_repair_refuses_an_ignore_file_whose_engine_region_boundary_is_unprovable() {
        let composed = written(
            &repair(&image_with_ignore(None)).unwrap(),
            &VirtualPath::DATA_IGNORE,
        )
        .unwrap();
        let opening = composed
            .lines()
            .find(|line| line.ends_with(":begin"))
            .expect("the composed region opens with a delimiter")
            .to_string();

        let outcome = repair(&image_with_ignore(Some(&format!("{opening}\n"))));
        assert!(
            matches!(
                outcome,
                Err(RepositoryStateError::ManagedDocument(
                    crate::repository_state::ManagedDocumentError::PartialRegion(_)
                ))
            ),
            "a half-delimited region must refuse before any write, got: {outcome:?}"
        );
    }

    /// The composer emits nothing when its target sits outside the captured
    /// closure, which is how a producer in this family stays ownership-safe: a
    /// path the image never captured is not an owned materialization.
    #[test]
    fn test_data_root_ignore_is_not_composed_when_its_target_is_outside_the_capture_closure() {
        let agents = agents_with_region("invariants", EXPECTED_ROWS.trim_end());
        let uncaptured = ImageBuilder::new()
            .files(&[
                (".jit/config.toml", Some(CONFIG.as_str())),
                (".jit/invariants.toml", Some(INVARIANTS)),
                (".jit/rules.toml", None),
                ("AGENTS.md", Some(&agents)),
            ])
            .build();

        assert_eq!(
            written(&repair(&uncaptured).unwrap(), &VirtualPath::DATA_IGNORE),
            None,
            "an uncaptured ignore target must contribute no action"
        );
    }

    /// REQ-04: the adopter's own root ignore file is neither read nor written —
    /// it is absent from the capture closure repair reads and from every path
    /// initialization captures or publishes.
    #[test]
    fn test_the_worktree_root_ignore_file_is_neither_captured_nor_written() {
        let worktree_ignore = VirtualPath::worktree(".gitignore").unwrap();
        let config: JitConfig = toml::from_str(&CONFIG).unwrap();

        let closure = validate_capture_closure(
            &synthetic_layout(),
            &config,
            &[],
            None,
            &default_schema_paths(&config).unwrap(),
        )
        .unwrap();
        assert!(
            !closure.paths.contains(&worktree_ignore),
            "derived-state repair must not read the adopter's root ignore file"
        );

        let scaffold = InitializationScaffold::render(
            "",
            "ignore-test".parse::<ProjectName>().unwrap(),
            None,
            &Default::default(),
        )
        .unwrap();
        let captured = scaffold.delta_paths().unwrap();
        assert!(
            !captured.contains(&worktree_ignore),
            "initialization must not capture the adopter's root ignore file"
        );
        let plan = derive_materialization(
            &captured
                .into_iter()
                .fold(ImageBuilder::new(), |builder, path| {
                    builder.entry(path, RepositoryEntry::Absent)
                })
                .build(),
            &MutationContext::preview(),
            MaterializationRequest::Initialize {
                scaffold: &scaffold,
            },
        )
        .unwrap();
        assert!(
            plan.delta()
                .actions()
                .iter()
                .all(|action| action.path() != &worktree_ignore),
            "initialization must not write the adopter's root ignore file"
        );
    }
}
