//! Engine tests for graph-template application: validation, snapshotting,
//! instantiation, edge wiring, and the `move-upstream-to-role` transform.
//!
//! These exercise the real `create_issue` + gate-preset + `add_dependencies` +
//! storage path through the in-process `TestHarness` (InMemoryStorage), which is
//! fully isolated from the production `.jit/`. The template is authored in-test
//! via `TemplateRegistry::from_toml_str` and passed explicitly to
//! `apply_template_with`, so no on-disk `templates.toml` is needed (mirroring the
//! `*_with_config` split the planning scaffold uses).
//!
//! Apply wires the template's internal `depends_on` edges (B→P),
//! its `anchor_edges` (C→B), and runs `move-upstream-to-role` (the container's
//! pre-apply upstream deps move onto P), yielding the acyclic, transitively
//! reduced spine C→B→P→upstream.

use jit::commands::test_helpers::ExecutorTestAccess;
use jit::commands::DependencyEdge;
use jit::declarations::{GateChecker, GateMode};
use jit::domain::identity::IssueId;
use jit::domain::Priority;
use jit::storage::{IssueStore, JsonFileStorage};
use jit::templates::TemplatePrerequisitesUnmetError;
use jit::templates::{GraphTemplate, TemplateRegistry};
use jit::test_harness::TestHarness;
use jit::test_utils::add_reducing_edge;
use jit::test_utils::issue_id;
use jit::CommandExecutor;
use std::collections::BTreeMap;
use tempfile::TempDir;

const HIERARCHY: [&str; 3] = ["epic", "planning", "breakdown"];

/// The repo's `plan`-shaped template: a planning node `P` and a breakdown node
/// `B` with `brackets:<short-id>`, each with gate presets, doc, and seeded
/// description, plus the `repo-validate` whole-repo integrity gate on the
/// `container` anchor (REQ-13). A fresh apply wires the `depends_on` edge (B→P),
/// the `anchor_edge` (C→B), and runs the `move-upstream-to-role` transform onto P.
fn plan_template() -> GraphTemplate {
    plan_template_document("{container.dir}/plan.md")
}

/// The same `plan`-shaped template with its planning node's `doc` path
/// template supplied.
fn plan_template_document(doc: &str) -> GraphTemplate {
    let toml = r#"
[[template]]
name        = "plan"
applies_to  = ["epic"]

  [[template.anchors]]
  name  = "container"
  gates = ["repo-validate"]

  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  gates       = ["plan-review"]
  doc         = "@DOC@"
  description = "Planning node for {container.title} ({container.short_id}). Doc: {doc}. Cover: {container.criteria}."

  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  gates       = ["coverage-preview", "breakdown-review"]
  labels      = ["brackets:{container.short_id}"]
  description = "Breakdown node bracketing {container.title} ({container.short_id})."
  depends_on  = ["planning"]

  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"

  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#
    .replace("@DOC@", doc);
    TemplateRegistry::from_toml_str(&toml, &HIERARCHY)
        .unwrap()
        .get("plan")
        .unwrap()
        .clone()
}

/// Install `config` as this repository's `config.toml`, in both the captured
/// aggregate the apply engine reads and the file the query paths load.
fn declare_config(h: &TestHarness, config: &str) {
    h.storage.add_data_file("config.toml", config);
    let config_path = h
        .storage
        .repository_layout()
        .resolve(&jit::repository_state::VirtualPath::CONFIG)
        .unwrap();
    std::fs::create_dir_all(config_path.parent().unwrap()).unwrap();
    std::fs::write(config_path, config).unwrap();
}

fn type_of(issue: &jit::domain::Issue) -> Option<String> {
    jit::labels::type_label_value(&issue.labels).map(str::to_owned)
}

fn create_epic(h: &TestHarness, title: &str) -> IssueId {
    // A template's gate entries resolve against the repository's own presets
    // and its own gate registry, so the fixture declares every key the `plan`
    // template names — the `container` anchor's `repo-validate` and the bracket
    // node gates — before a template that names them is applied.
    for key in jit::test_harness::template_gate_keys(&plan_template()) {
        h.add_gate(
            &key,
            &format!("{key} gate"),
            &format!("Repository-declared {key} gate"),
            GateMode::Auto,
            Some(GateChecker::RepositoryValidation),
        );
    }
    let id = h
        .executor
        .issues()
        .create_issue(
            title.to_string(),
            "## Outcomes\n\n- [must] OUT-1: it works\n- [soft] OUT-2: nice\n".to_string(),
            Priority::Normal,
            vec![],
            vec!["type:epic".to_string(), "area:auth".to_string()],
            None,
            None,
            None,
            false,
        )
        .unwrap()
        .issue
        .id;
    id
}

fn container_binding(id: &IssueId) -> BTreeMap<String, IssueId> {
    BTreeMap::from([("container".to_string(), id.clone())])
}

#[test]
fn test_named_apply_auto_binding_comes_from_captured_template() {
    let h = TestHarness::new();
    let epic = create_epic(&h, "Captured anchor epic");
    let templates = r#"
[anchors]
container = "subject"

[[template]]
name = "plan"
applies_to = ["epic"]
  [[template.anchors]]
  name = "subject"
  [[template.nodes]]
  role = "planning"
  type = "planning"
  description = "Plan {container.title}."
  [[template.nodes]]
  role = "breakdown"
  type = "breakdown"
  labels = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  depends_on = ["planning"]
  [[template.anchor_edges]]
  from = "subject"
  to = "breakdown"
"#;
    h.storage.add_data_file("templates.toml", templates);

    let result = h
        .executor
        .templates()
        .apply_template("plan", &epic, &BTreeMap::new(), false)
        .unwrap()
        .0;

    assert_eq!(
        result.anchor_bindings,
        BTreeMap::from([("subject".to_string(), epic)])
    );
}

// === APPA-02 / APPA-04: instantiation ===

#[test]
fn test_apply_instantiates_nodes_with_interpolated_descriptions() {
    let h = TestHarness::new();
    declare_config(
        &h,
        "[item_kinds.outcome]\nsection = \"outcomes\"\nid-pattern = \"OUT-[0-9]+\"\n\
         markers = [\"[must]\"]\nlink-namespaces = []\nscope = \"issue\"\n\
         source-of-truth = \"markdown-first\"\n",
    );
    let template = plan_template();
    let epic = create_epic(&h, "Auth epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    assert_eq!(result.template, "plan");
    let planning_id = &result.created_node_ids_by_role["planning"];
    let breakdown_id = &result.created_node_ids_by_role["breakdown"];

    let planning = h.get_issue(planning_id);
    let breakdown = h.get_issue(breakdown_id);

    // Non-empty, interpolated descriptions (APPA-02).
    assert!(planning.description.contains("Auth epic"));
    assert!(!planning.description.contains("{container."));
    assert!(planning
        .description
        .ends_with("Cover: [must] OUT-1: it works."));
    assert!(breakdown.description.contains("Auth epic"));
    assert!(!breakdown.description.is_empty());

    // Correct types.
    assert_eq!(type_of(&planning).as_deref(), Some("planning"));
    assert_eq!(type_of(&breakdown).as_deref(), Some("breakdown"));

    // Inherited membership label, dropped container `type:` label, interpolated
    // node label.
    assert!(planning.labels.contains(&"area:auth".to_string()));
    assert!(!planning.labels.iter().any(|l| l == "type:epic"));
    let short = h.get_issue(&epic).short_id();
    assert!(breakdown.labels.contains(&format!("brackets:{short}")));
}

#[test]
fn test_apply_resolves_node_doc_location() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Doc epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
    // The `{doc}` token resolves into the planning node's DESCRIPTION as an
    // instruction (where to author and link the plan): the path sits inside
    // the directory `jit doc dir` reports for the container.
    let directory = h
        .executor
        .documents()
        .resolve_issue_document_directory(&epic)
        .unwrap()
        .directory;
    assert!(
        planning
            .description
            .contains(&format!("{directory}/plan.md")),
        "planning description must carry the resolved plan-doc location: {}",
        planning.description
    );
    // Apply attaches NO document reference: the plan does not exist yet, so the
    // author links it when authored. Neither node carries a plan-labeled ref.
    assert!(
        !planning
            .documents
            .iter()
            .any(|d| d.label.as_deref() == Some("plan")),
        "apply must not create a plan-labeled doc reference (no link to a missing file)"
    );
    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);
    assert!(!breakdown
        .documents
        .iter()
        .any(|d| d.label.as_deref() == Some("plan")));
}

/// REQ-01/REQ-06 (jit:0723860e): a repository missing prerequisites of several
/// kinds learns every one of them from a single failed application.
#[test]
fn test_apply_reports_every_unmet_prerequisite_in_one_failure_and_creates_nothing() {
    let h = TestHarness::new();
    // The repository declares a vocabulary of its own and none of the template's
    // types, its bracket namespace, or its gates.
    declare_config(
        &h,
        "[type_hierarchy]\ntypes = { epic = 1 }\n\
         [namespaces.type]\ndescription = \"Issue type\"\nunique = true\n\
         [namespaces.area]\ndescription = \"Area\"\nunique = false\n",
    );
    let epic = h
        .executor
        .issues()
        .create_issue(
            "Unprepared epic".to_string(),
            "## Success Criteria\n\n- [hard] REQ-01: it works\n".to_string(),
            Priority::Normal,
            vec![],
            vec!["type:epic".to_string()],
            None,
            None,
            None,
            false,
        )
        .unwrap()
        .issue
        .id;

    let before = h.all_issues().len();
    let error = h
        .executor
        .templates()
        .apply_template_with(&plan_template(), &epic, &container_binding(&epic), false)
        .unwrap_err();

    let report = error
        .downcast_ref::<TemplatePrerequisitesUnmetError>()
        .unwrap_or_else(|| panic!("expected the prerequisite report, got {error:#}"));
    let kinds = report
        .unmet()
        .iter()
        .map(std::mem::discriminant)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(kinds.len(), 3, "every unmet kind in one failure: {error}");
    assert_eq!(h.all_issues().len(), before, "no node may be created");
}

#[test]
fn test_apply_attaches_declared_gate_presets() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Gated epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);

    // APPA-04: each node carries its template-declared gate presets.
    assert!(planning
        .gates_required
        .contains(&"plan-review".parse().unwrap()));
    assert!(breakdown
        .gates_required
        .contains(&"coverage-preview".parse().unwrap()));
    assert!(breakdown
        .gates_required
        .contains(&"breakdown-review".parse().unwrap()));
}

#[test]
fn test_apply_snapshots_container_dependencies_before_mutation() {
    let h = TestHarness::new();
    let template = plan_template();
    let upstream = h.create_issue("Upstream");
    let epic = create_epic(&h, "Snapshot epic");
    // Give the container a pre-existing upstream dependency.
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();
    let upstream_full = h.get_issue(&upstream).id;

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    // The pre-apply snapshot carries the container's original upstream dep, the
    // input the edge/transform task consumes.
    assert_eq!(
        result.anchor_dependency_snapshots["container"],
        vec![upstream_full]
    );
}

// === APPA-01: validate before mutating; zero nodes on failure ===

#[test]
fn test_apply_rejects_wrong_container_type_and_creates_nothing() {
    let h = TestHarness::new();
    let template = plan_template();
    let task = h
        .executor
        .issues()
        .create_issue(
            "A task".to_string(),
            String::new(),
            Priority::Normal,
            vec![],
            vec!["type:task".to_string()],
            None,
            None,
            None,
            false,
        )
        .unwrap()
        .issue
        .id;

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &task, &container_binding(&task), false)
        .unwrap_err();
    assert!(err.to_string().contains("does not apply"));
    // APPA-01: zero nodes created.
    assert_eq!(h.all_issues().len(), before);
}

#[test]
fn test_apply_rejects_unbound_anchor_and_creates_nothing() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Unbound epic");

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &BTreeMap::new(), false)
        .unwrap_err();
    assert!(err.to_string().contains("not bound"));
    assert_eq!(h.all_issues().len(), before);
}

#[test]
fn test_apply_rejects_anchor_bound_to_missing_issue() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Missing-anchor epic");

    let before = h.all_issues().len();
    let missing_id = issue_id(1);
    let bindings = BTreeMap::from([("container".to_string(), missing_id.clone())]);
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &bindings, false)
        .unwrap_err();
    // Validation fails before any node is created.
    assert!(
        err.to_string().to_lowercase().contains("resolve") || err.to_string().contains("exist")
    );
    assert_eq!(h.all_issues().len(), before);
}

// === APPA-03: already-applied rejection + force-refresh in place ===

#[test]
fn test_apply_rejects_already_applied_without_force() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Twice epic");

    // First apply succeeds and wires C→B (the fresh-apply path), so the breakdown
    // node is among the container's deps.
    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap_err();
    assert!(err.to_string().contains("already"));
    // No duplicate nodes created on the rejected re-apply.
    assert_eq!(h.all_issues().len(), before);
}

#[test]
fn test_force_refreshes_nodes_in_place_without_duplicating() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Original title");

    let (first, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let planning_id = first.created_node_ids_by_role["planning"].clone();
    let breakdown_id = first.created_node_ids_by_role["breakdown"].clone();

    // The fresh apply already wired the applied shape: C→B and B→P.

    // Rename the container, then force-refresh.
    h.executor
        .issues()
        .update_issue(
            &epic,
            Some("Renamed title".to_string()),
            None,
            None,
            None,
            vec![],
            vec![],
            None,
            None,
            false,
        )
        .unwrap();

    let count_before = h.all_issues().len();
    let (refreshed, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), true)
        .unwrap();

    // APPA-03: no duplicate nodes — same count, same ids.
    assert_eq!(h.all_issues().len(), count_before);
    assert_eq!(
        refreshed.created_node_ids_by_role["breakdown"],
        breakdown_id
    );
    assert_eq!(refreshed.created_node_ids_by_role["planning"], planning_id);

    // Descriptions re-interpolated against the new title, in place.
    let planning = h.get_issue(&planning_id);
    let breakdown = h.get_issue(&breakdown_id);
    assert!(planning.description.contains("Renamed title"));
    assert!(breakdown.description.contains("Renamed title"));
    assert!(!planning.description.contains("Original title"));
}

/// `plan_template` with each node's `slug` set to the declaration given for
/// its role.
fn plan_template_with_slugs(slugs: &[(&str, &str)]) -> GraphTemplate {
    let mut template = plan_template();
    for node in &mut template.nodes {
        node.slug = slugs
            .iter()
            .find(|(role, _)| *role == node.role)
            .map(|(_, slug)| slug.to_string());
    }
    template
}

fn slug_of(issue: &jit::domain::Issue) -> Option<String> {
    issue.slug.as_ref().map(|slug| slug.as_str().to_owned())
}

#[test]
fn test_apply_template_stores_each_node_resolved_slug() {
    let h = TestHarness::new();
    let template = plan_template_with_slugs(&[("planning", "plan-{container.short_id}")]);
    let epic = create_epic(&h, "Slugged epic");

    let (result, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let short = h.get_issue(&epic).short_id().to_owned();
    let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);
    assert_eq!(slug_of(&planning), Some(format!("plan-{short}")));
    assert_eq!(slug_of(&breakdown), None);
}

#[test]
fn test_apply_template_rejects_an_invalid_resolved_slug_and_creates_nothing() {
    let h = TestHarness::new();
    let template = plan_template_with_slugs(&[("breakdown", "{container.title}")]);
    let epic = create_epic(&h, "Not Kebab");

    let before = h.all_issues().len();
    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap_err();
    assert_eq!(h.all_issues().len(), before);
}

/// A slug names the node's document directory, so a refresh never rewrites it,
/// even after the declaration changes.
#[test]
fn test_apply_template_force_refresh_keeps_each_node_slug() {
    let h = TestHarness::new();
    let epic = create_epic(&h, "Slugged epic");
    let (first, _) = h
        .executor
        .templates()
        .apply_template_with(
            &plan_template_with_slugs(&[("planning", "plan")]),
            &epic,
            &container_binding(&epic),
            false,
        )
        .unwrap();

    h.executor
        .templates()
        .apply_template_with(
            &plan_template_with_slugs(&[("planning", "renamed"), ("breakdown", "added")]),
            &epic,
            &container_binding(&epic),
            true,
        )
        .unwrap();

    let planning = h.get_issue(&first.created_node_ids_by_role["planning"]);
    let breakdown = h.get_issue(&first.created_node_ids_by_role["breakdown"]);
    assert_eq!(slug_of(&planning).as_deref(), Some("plan"));
    assert_eq!(slug_of(&breakdown), None);
}

#[test]
fn test_force_finds_breakdown_after_spine_reshaping_no_duplicate() {
    // After a breakdown splices the spine (C → child → … → B), transitive
    // reduction removes the direct C → B edge, so `--force` must still locate the existing
    // `B` (and `P` through it) by the unique `brackets:<C-short-id>` label — scanning only
    // `C`'s direct deps would miss it and duplicate the whole bracket.
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Spine epic");

    let (first, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let planning_id = first.created_node_ids_by_role["planning"].clone();
    let breakdown_id = first.created_node_ids_by_role["breakdown"].clone();

    // Fresh apply wired C → B directly.
    assert!(h.get_issue(&epic).dependencies.contains(&breakdown_id));

    // Simulate the breakdown splice: a child depends on B, and C depends on the
    // child. Transitive reduction then DROPS the direct C → B edge.
    let child = h.create_issue("impl child");
    add_reducing_edge(&h.executor, &child, &breakdown_id).unwrap();
    add_reducing_edge(&h.executor, &epic, &child).unwrap();
    assert!(
        !h.get_issue(&epic).dependencies.contains(&breakdown_id),
        "reduction must drop the now-redundant direct C → B edge"
    );

    let count_before = h.all_issues().len();
    let (refreshed, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), true)
        .unwrap();

    // The existing B + P are refreshed in place — no fresh-apply duplication.
    assert_eq!(
        h.all_issues().len(),
        count_before,
        "force-refresh must NOT create duplicate nodes when B is not a direct dep"
    );
    assert_eq!(
        refreshed.created_node_ids_by_role["breakdown"],
        breakdown_id
    );
    assert_eq!(refreshed.created_node_ids_by_role["planning"], planning_id);

    // Exactly one breakdown node (with brackets:<C-short-id>) and one planning node remain.
    let short_id = epic.short_id();
    let bracket_label = format!("brackets:{short_id}");
    let breakdown_count = h
        .all_issues()
        .into_iter()
        .filter(|i| type_of(i).as_deref() == Some("breakdown") && i.labels.contains(&bracket_label))
        .count();
    assert_eq!(breakdown_count, 1, "exactly one breakdown node for C");
    let planning_count = h
        .all_issues()
        .into_iter()
        .filter(|i| type_of(i).as_deref() == Some("planning"))
        .count();
    assert_eq!(planning_count, 1, "exactly one planning node");
}

// === APPA-01: gate presets validated before any mutation ===

// === REQ-13: anchor-level gate presets (jit:2614ecf2) ===

#[test]
fn test_apply_plan_template_attaches_repo_validate_to_container() {
    // REQ-13 (issue 552ff75c): applying the `plan` template attaches the
    // whole-repo integrity gate `repo-validate` to the bound container anchor,
    // via the registry-gate-key path (`repo-validate` is config-declared in
    // `.jit/gates.toml` and registered here by `create_epic`), so the container
    // cannot reach Done until whole-repo validation passes.
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Repo-validate epic");

    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let container = h.get_issue(&epic);
    assert!(
        container
            .gates_required
            .contains(&"repo-validate".parse().unwrap()),
        "bound container missing the plan template's repo-validate anchor gate: {:?}",
        container.gates_required
    );
}

#[test]
fn test_apply_attaches_registry_gate_key_not_preset() {
    // REQ-13 (issue 552ff75c): a template gate that names a REGISTRY GATE KEY
    // (declared in `.jit/gates.toml`, with no preset of that name) is attached
    // to the bound issue at apply time — the same effect as
    // `jit gate add <issue> <key>`.
    // Here the anchor and a node each name `deploy-check`, a registry-only gate.
    let h = TestHarness::new();
    h.add_gate(
        &"deploy-check".parse().unwrap(),
        "Deploy Check",
        "A config-declared gate with no preset of that name",
        GateMode::Auto,
        Some(GateChecker::RepositoryValidation),
    );
    // The harness declares no preset, so the test exercises the registry-key
    // branch and not the preset branch.

    let toml = r#"
[[template]]
name        = "registrygate"
applies_to  = ["epic"]
  [[template.anchors]]
  name  = "container"
  gates = ["deploy-check"]
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  gates       = ["deploy-check"]
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("registrygate")
        .unwrap()
        .clone();
    let epic = create_epic(&h, "Registry-gate epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    // The bound anchor (container) carries the registry gate...
    let container = h.get_issue(&epic);
    assert!(
        container
            .gates_required
            .contains(&"deploy-check".parse().unwrap()),
        "bound anchor missing its registry-key gate: {:?}",
        container.gates_required
    );
    // ...and so does the created node.
    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);
    assert!(
        breakdown
            .gates_required
            .contains(&"deploy-check".parse().unwrap()),
        "node missing its registry-key gate: {:?}",
        breakdown.gates_required
    );
}

#[test]
fn test_apply_attaches_anchor_gate_presets_to_bound_anchor() {
    let h = TestHarness::new();
    // A template whose `container` anchor declares a completion gate preset.
    let toml = r#"
[[template]]
name        = "anchored"
applies_to  = ["epic"]
  [[template.anchors]]
  name  = "container"
  gates = ["plan-review"]
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("anchored")
        .unwrap()
        .clone();
    let epic = create_epic(&h, "Anchor-gated epic");

    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    // REQ-13: the bound anchor (the container epic) carries the anchor's preset,
    // attached through the same `apply_gate_preset` path node gates use.
    let container = h.get_issue(&epic);
    assert!(
        container
            .gates_required
            .contains(&"plan-review".parse().unwrap()),
        "bound anchor missing its declared gate preset: {:?}",
        container.gates_required
    );
}

/// A template naming the preset `bundle` on its single node.
fn bundled_template() -> GraphTemplate {
    let toml = r#"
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
    TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("bundled")
        .unwrap()
        .clone()
}

/// Declare the preset `bundle` naming `keys`.
fn declare_bundle_preset(h: &TestHarness, keys: &[&str]) {
    h.storage.add_data_file(
        "config/gate-presets/bundle.toml",
        &format!("name = \"bundle\"\ndescription = \"Bundle\"\ngates = {keys:?}\n"),
    );
}

/// A template gate naming a preset attaches each registry key the preset names.
#[test]
fn test_apply_attaches_each_registry_key_a_template_preset_names() {
    let h = TestHarness::new();
    let epic = create_epic(&h, "Bundled epic");
    for key in ["lint", "review"] {
        h.add_gate(&key.parse().unwrap(), key, key, GateMode::Manual, None);
    }
    declare_bundle_preset(&h, &["lint", "review"]);

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&bundled_template(), &epic, &container_binding(&epic), false)
        .unwrap();

    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);
    assert_eq!(
        breakdown.gates_required,
        ["lint", "review"].map(|key| key.parse().unwrap())
    );
}

/// REQ-03: applying a template whose preset names a key absent from the
/// registry fails as an unmet prerequisite naming the preset and the key, and
/// creates nothing.
#[test]
fn test_apply_reports_a_template_preset_key_absent_from_the_registry_and_creates_nothing() {
    let h = TestHarness::new();
    let epic = create_epic(&h, "Unsupplied bundle epic");
    h.add_gate(
        &"lint".parse().unwrap(),
        "lint",
        "lint",
        GateMode::Manual,
        None,
    );
    declare_bundle_preset(&h, &["lint", "absent"]);
    let before = h.all_issues();

    let error = h
        .executor
        .templates()
        .apply_template_with(&bundled_template(), &epic, &container_binding(&epic), false)
        .unwrap_err();

    let report = error
        .downcast_ref::<TemplatePrerequisitesUnmetError>()
        .unwrap_or_else(|| panic!("expected the prerequisite report, got {error:#}"));
    assert_eq!(
        report.unmet(),
        [jit::templates::TemplateRequirement::PresetGate {
            preset: "bundle".parse().unwrap(),
            gate: "absent".parse().unwrap(),
        }]
    );
    assert_eq!(h.all_issues(), before, "no issue may be created or changed");
}

/// REQ-02 (jit:ff1bbada): a template gate that no preset and no registry entry
/// supplies is reported by name, whatever that name is.
///
/// The names checked are the planning bracket's own: they are the ones an
/// adopter is most likely to expect the engine to answer for, and the engine
/// answers for none of them until the repository declares them itself.
#[test]
fn test_apply_reports_a_planning_bracket_gate_no_preset_and_no_registry_entry_supplies() {
    for key in ["plan-review", "coverage-preview", "breakdown-review"] {
        // A repository declaring no preset and no gate registry at all, so the
        // name under test is supplied by neither.
        let h = TestHarness::new();
        assert!(
            !h.executor
                .config()
                .captured_declarations()
                .expect("the declarations parse")
                .gates()
                .gates
                .contains_key(&key.parse::<jit::domain::identity::GateKey>().unwrap()),
            "{key} must not be a registry gate this repository never declared"
        );

        let toml = format!(
            r#"
[[template]]
name        = "unsupplied"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  gates       = ["{key}"]
  description = "Planning node for {{container.title}}."
  [[template.anchor_edges]]
  from = "container"
  to   = "planning"
"#
        );
        let template = TemplateRegistry::from_toml_str(&toml, &HIERARCHY)
            .unwrap()
            .get("unsupplied")
            .unwrap()
            .clone();
        let epic = h
            .executor
            .issues()
            .create_issue(
                format!("Container gated by {key}"),
                "## Success Criteria\n\n- [hard] REQ-01: it works\n".to_string(),
                jit::domain::Priority::Normal,
                vec![],
                vec!["type:epic".to_string()],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        let before = h.all_issues().len();
        let error = h
            .executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), false)
            .unwrap_err();

        assert!(
            format!("{error:#}").contains(key),
            "the failure must name the gate it could not resolve: {error:#}"
        );
        assert_eq!(
            h.all_issues().len(),
            before,
            "the unresolved gate is reported before the first node is created"
        );
    }
}

// === REQ-13: malformed custom presets propagate without registry-key fallback ===

#[test]
fn test_apply_propagates_malformed_preset_error_instead_of_falling_back_to_registry_key() {
    // A malformed preset must prevent fallback to a same-named registry gate.
    let temp = TempDir::new().unwrap();
    let storage = JsonFileStorage::new(temp.path()).unwrap();
    std::fs::write(
        temp.path().join(
            jit::repository_state::VirtualPath::CONFIG
                .relative()
                .as_path(),
        ),
        "",
    )
    .unwrap();
    let layout =
        jit::storage::discover_repository_layout(temp.path().parent().unwrap(), storage.root())
            .unwrap();
    let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

    // `repo-validate` is a config-declared REGISTRY gate with no preset of that
    // name, so the registry-key fallback WOULD match it.
    std::fs::write(
        temp.path().join("gates.toml"),
        "[[gates]]\nkey = \"repo-validate\"\ntitle = \"Repo Validate\"\n\
         description = \"Whole-repository validation\"\nstage = \"postcheck\"\n\
         mode = \"auto\"\n\n[gates.checker]\ntype = \"repository_validation\"\n",
    )
    .unwrap();

    // The catalog must propagate a parse error for a same-named malformed preset.
    let presets_dir = temp.path().join("config").join("gate-presets");
    std::fs::create_dir_all(&presets_dir).unwrap();
    std::fs::write(
        presets_dir.join("repo-validate.toml"),
        "this is not valid toml",
    )
    .unwrap();

    // A template whose `container` anchor declares exactly that gate name, so apply
    // must resolve `repo-validate` — hitting the broken preset store.
    let toml = r#"
[[template]]
name        = "brokenpreset"
applies_to  = ["epic"]
  [[template.anchors]]
  name  = "container"
  gates = ["repo-validate"]
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("brokenpreset")
        .unwrap()
        .clone();

    let epic = executor
        .issues()
        .create_issue(
            "Broken-preset epic".to_string(),
            "## Success Criteria\n\n- [hard] REQ-01: it works\n".to_string(),
            Priority::Normal,
            vec![],
            vec!["type:epic".to_string()],
            None,
            None,
            None,
            false,
        )
        .unwrap()
        .issue
        .id;

    let before = executor.storage().list_issues().unwrap().len();
    let err = executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap_err();
    // The malformed-preset load error PROPAGATES rather than being swallowed as
    // "not a preset".
    assert!(
        format!("{err:#}").contains("repo-validate.toml"),
        "apply must surface the malformed-preset error: {err:#}"
    );

    // Nothing was created: no breakdown node, no spine edges — the registry-key
    // fallback never ran, and the failure is caught before any mutation.
    assert_eq!(
        executor.storage().list_issues().unwrap().len(),
        before,
        "a propagated preset-load failure must create nothing"
    );
}

#[test]
fn test_apply_rejects_invalid_node_label_before_creating_any_node() {
    let h = TestHarness::new();
    // The FIRST node is valid; the SECOND interpolates to a label that violates
    // the canonical `namespace:value` rule `create_issue` enforces. Without
    // up-front pre-validation the first node would persist before the second
    // failed — so this asserts the whole apply aborts with ZERO new nodes.
    let toml = r#"
[[template]]
name        = "badlabel"
applies_to  = ["epic"]
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."

  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  description = "Break down {container.title}."
  labels      = ["brackets:{container.short_id}", "not a valid label"]
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("badlabel")
        .unwrap()
        .clone();
    let epic = create_epic(&h, "Bad-label epic");

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap_err();
    // The error names the offending node so the misconfiguration is actionable.
    assert!(err.to_string().contains("breakdown"), "{err}");
    // APPA-01: the later node's invalid label is caught before the first create.
    assert_eq!(h.all_issues().len(), before);
}

// === APPA-02: empty/blank descriptions still produce a non-empty body ===

#[test]
fn test_apply_seeds_non_empty_description_for_blank_template() {
    let h = TestHarness::new();
    // A node whose description template is the empty string must still get a
    // non-empty body from the fallback.
    let toml = r#"
[[template]]
name        = "blankdesc"
applies_to  = ["epic"]
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = ""
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("blankdesc")
        .unwrap()
        .clone();
    let epic = create_epic(&h, "Blank-desc epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
    assert!(
        !planning.description.trim().is_empty(),
        "blank template must fall back to a non-empty description"
    );
    assert!(planning.description.contains("Blank-desc epic"));
}

// === APPA-03: force-refresh must reach every role or error (no silent partial) ===

#[test]
fn test_force_errors_when_planning_node_unreachable() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Broken bracket");

    let (first, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let breakdown_id = first.created_node_ids_by_role["breakdown"].clone();
    let planning_id = first.created_node_ids_by_role["planning"].clone();
    // The fresh apply wired C→B and B→P. Sever B→P so the planning node becomes
    // unreachable through the breakdown node's depends_on: a broken bracket the
    // --force refresh must reject rather than silently refresh only B.
    h.executor
        .graph()
        .remove_dependency(&breakdown_id, &planning_id)
        .unwrap();

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), true)
        .unwrap_err();
    // APPA-03: a broken/incomplete bracket errors rather than silently refreshing
    // only the breakdown node.
    let msg = err.to_string();
    assert!(msg.contains("planning"), "{msg}");
    // No nodes created or duplicated by the failed refresh.
    assert_eq!(h.all_issues().len(), before);
}

// === APPB-01 / APPB-02: edge wiring + move-upstream-to-role transform ===

#[test]
fn test_apply_wires_spine_and_moves_upstream_onto_planning() {
    let h = TestHarness::new();
    let template = plan_template();
    let up1 = h.create_issue("Upstream 1");
    let up2 = h.create_issue("Upstream 2");
    let epic = create_epic(&h, "Spine epic");
    add_reducing_edge(&h.executor, &epic, &up1).unwrap();
    add_reducing_edge(&h.executor, &epic, &up2).unwrap();
    let up1_full = h.get_issue(&up1).id;
    let up2_full = h.get_issue(&up2).id;

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let planning_id = result.created_node_ids_by_role["planning"].clone();
    let breakdown_id = result.created_node_ids_by_role["breakdown"].clone();

    let container = h.get_issue(&epic);
    let breakdown = h.get_issue(&breakdown_id);
    let planning = h.get_issue(&planning_id);

    // APPB-01: spine C→B→P→{originals}, transitively reduced.
    // C depends only on B now (its originals moved off, so C→up* is gone).
    assert_eq!(container.dependencies, vec![breakdown_id.clone()]);
    assert!(!container.dependencies.contains(&up1_full));
    assert!(!container.dependencies.contains(&up2_full));

    // B depends on P (internal depends_on edge).
    assert_eq!(breakdown.dependencies, vec![planning_id.clone()]);

    // P carries the container's pre-apply upstream deps (move-upstream-to-role).
    assert!(planning.dependencies.contains(&up1_full));
    assert!(planning.dependencies.contains(&up2_full));

    // Acyclic + reduced: no back-edges off the spine. In particular P does not
    // depend on B or C, and B does not depend on C.
    assert!(!planning.dependencies.contains(&breakdown_id));
    assert!(!planning.dependencies.contains(&container.id));
    assert!(!breakdown.dependencies.contains(&container.id));
}

#[test]
fn test_transform_does_not_move_freshly_created_breakdown_onto_planning() {
    // APPB-02: the transform must read the PRE-APPLY snapshot, not live deps. If
    // it read live deps it would see the freshly-wired C→B edge and move B onto P
    // (creating P→B, which conflicts with B→P). Assert no such edge exists.
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "No-upstream epic"); // C has NO upstream deps

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let planning_id = result.created_node_ids_by_role["planning"].clone();
    let breakdown_id = result.created_node_ids_by_role["breakdown"].clone();

    let planning = h.get_issue(&planning_id);
    // P must have NO dependency on the freshly-created breakdown node.
    assert!(
        !planning.dependencies.contains(&breakdown_id),
        "transform moved the scaffold breakdown node onto planning (read live deps, not snapshot)"
    );
    // With no upstream, P has no dependencies at all.
    assert!(planning.dependencies.is_empty());
    // The spine B→P is intact and not inverted.
    let breakdown = h.get_issue(&breakdown_id);
    assert_eq!(breakdown.dependencies, vec![planning_id]);
}

#[test]
fn test_apply_reports_each_dependency_moved_off_a_populated_container() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Populated epic");
    let children = ["Child 1", "Child 2", "Child 3"]
        .map(|title| {
            let child = h.create_issue(title);
            add_reducing_edge(&h.executor, &epic, &child).unwrap();
            h.get_issue(&child).id
        })
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let report = result
        .upstream_move
        .expect("a populated container reports its moved dependencies");
    let planning_id = &result.created_node_ids_by_role["planning"];
    assert_eq!(report.container, h.get_issue(&epic).id);
    let moved: std::collections::BTreeSet<_> =
        report.moves.iter().map(|m| m.dependency.clone()).collect();
    assert_eq!(report.moves.len(), children.len());
    assert_eq!(moved, children);
    assert!(report
        .moves
        .iter()
        .all(|m| m.role == "planning" && &m.node == planning_id));
    // Each reported edge is one the receiving node now carries.
    let planning = h.get_issue(planning_id);
    assert!(moved.iter().all(|dep| planning.dependencies.contains(dep)));
}

#[test]
fn test_apply_reports_no_upstream_move_for_an_empty_container() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Empty epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    assert_eq!(result.upstream_move, None);
}

#[test]
fn test_template_registry_rejects_unknown_transform_kind_at_load() {
    // The kind is a static config error: `jit` fails at registry load, naming the
    // template and the offending kind, so `jit apply` never sees it.
    let toml = r#"
[[template]]
name        = "weird"
applies_to  = ["epic"]
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  [[template.transforms]]
  kind = "teleport"
  role = "planning"
"#;
    let err = TemplateRegistry::from_toml_str(toml, &HIERARCHY).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("weird"), "{msg}");
    assert!(msg.contains("teleport"), "{msg}");
}

// === APPLY-04: a prospective cycle is caught before any mutation ===

#[test]
fn test_apply_rejects_prospective_cycle_and_creates_nothing() {
    let h = TestHarness::new();
    // A multi-anchor template that, given C→U pre-existing, forms a cycle once
    // applied: anchor edge U→B (U depends on the breakdown node), B→P (internal),
    // and move-upstream-to-role planning moves C's snapshot dep U onto P (P→U).
    // The resulting U→B→P→U is a cycle. It must be caught BEFORE any node is
    // created (validate-before-mutate / "simulate edges for acyclicity").
    let toml = r#"
[[template]]
name        = "cyclic"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.anchors]]
  name = "upstream"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  description = "Break down {container.title}."
  labels      = ["brackets:{container.short_id}"]
  depends_on  = ["planning"]
  [[template.anchor_edges]]
  from = "upstream"
  to   = "breakdown"
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("cyclic")
        .unwrap()
        .clone();

    let upstream = h.create_issue("Upstream U");
    let epic = create_epic(&h, "Cyclic epic");
    // C → U pre-existing.
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();

    let bindings = BTreeMap::from([
        ("container".to_string(), epic.clone()),
        ("upstream".to_string(), upstream.clone()),
    ]);

    let before = h.all_issues().len();
    let err = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &bindings, false)
        .unwrap_err();
    assert!(err.to_string().contains("cycle"), "{err}");
    // The guard (not the commit-phase per-edge check) produced this: its message
    // states nothing was created. If the prevalidate guard is removed, the cycle
    // instead surfaces mid-commit with a different phrasing, so this assertion
    // fails — binding the test to the guard's presence (REQ-03).
    assert!(
        err.to_string().contains("no nodes were created"),
        "expected the prevalidate guard's message, got: {err}"
    );
    // The rejection carries the typed `GraphError::CycleDetected`, so it
    // classifies as a validation failure (exit 4) rather than a generic error
    // (exit 1). This binds the test to the typed error's exit code, not just the guard.
    assert!(
        matches!(
            err.downcast_ref::<jit::graph::GraphError<jit::commands::DeltaEndpoint>>(),
            Some(jit::graph::GraphError::CycleDetected { .. })
        ),
        "prospective-cycle rejection must be a typed CycleDetected (exit 4), got: {err}"
    );
    // APPLY-04: the prospective cycle is caught before mutation — ZERO new issues.
    assert_eq!(h.all_issues().len(), before);
}

// === Readiness coherence across the wired edges (jit:533da2df) ===

/// REQ-01: every node the apply leaves carrying an unmet dependency is stored in
/// `Backlog`, so the stored state never contradicts the graph the same apply
/// wired. The spine is `C → B → P`, so both `C` and `B` gain a dependency on a
/// non-terminal node and must be demoted out of the `Ready` their creation gave
/// them; `P` keeps its own derived state.
#[test]
fn test_apply_template_leaves_no_node_ready_while_it_carries_an_unmet_dependency() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Coherence epic");

    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let issues = h.all_issues();
    let resolved = jit::domain::queries::build_issue_map(&issues);
    let incoherent: Vec<&str> = issues
        .iter()
        .filter(|issue| issue.state == jit::domain::State::Ready && issue.is_blocked(&resolved))
        .map(|issue| issue.title.as_str())
        .collect();
    assert!(
        incoherent.is_empty(),
        "apply left blocked issue(s) stored as Ready: {incoherent:?}"
    );
    // The demotion is a real state change, not an artifact of nothing having
    // been wired: both dependents do carry the spine edge that blocks them.
    let container = h.get_issue(&epic);
    assert_eq!(container.state, jit::domain::State::Backlog);
    assert!(!container.dependencies.is_empty());
}

/// REQ-01: the demotion the apply performs on the container it wires is
/// auditable: it appends its own `Ready → Backlog` state-change event.
#[test]
fn test_apply_template_appends_a_state_change_event_for_the_container_it_demotes() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Demotion event epic");

    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    assert!(
        h.storage
            .read_events()
            .unwrap()
            .iter()
            .any(|event| matches!(
                event.body(),
                jit::domain::EventBody::IssueStateChanged { issue_id, from, to, .. }
                    if *issue_id == epic
                        && *from == jit::domain::State::Ready
                        && *to == jit::domain::State::Backlog
            )),
        "no Ready → Backlog event recorded for the demoted container"
    );
}

/// A rule refusing a `Ready` node of `node_type` that carries no `req:` label.
fn ready_node_needs_req(node_type: &str) -> String {
    format!(
        r#"
[[rules]]
name = "ready-node-needs-req"
when = {{ type = "{node_type}", state = "ready" }}
severity = "error"
enforce = true
assert = {{ require-label = {{ label = "req:*", min = 1 }} }}
"#
    )
}

/// A node blocked by another node of the same application is created `Backlog`
/// and validated as `Backlog`: it is never `Ready`, so it records no demotion
/// and no `first_ready_at`, while the node with no dependency is created `Ready`.
#[test]
fn test_apply_template_creates_a_node_blocked_inside_the_application_in_backlog() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Blocked node epic");
    h.storage
        .add_data_file("rules.toml", &ready_node_needs_req("breakdown"));

    let (result, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .expect("the breakdown node is validated as Backlog, which the rule ignores");

    let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
    let breakdown = h.get_issue(&result.created_node_ids_by_role["breakdown"]);
    assert_eq!(planning.state, jit::domain::State::Ready);
    assert_eq!(breakdown.state, jit::domain::State::Backlog);
    assert!(breakdown.first_ready_at.is_none());
    assert!(
        !h.storage.read_events().unwrap().iter().any(|event| matches!(
            event.body(),
            jit::domain::EventBody::IssueStateChanged { issue_id, .. } if *issue_id == breakdown.id
        )),
        "the breakdown node records no state change"
    );
}

/// A rule keyed on `Ready` sees the created state of a node nothing blocks.
#[test]
fn test_apply_template_validates_an_unblocked_node_as_ready() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Ready rule epic");
    h.storage
        .add_data_file("rules.toml", &ready_node_needs_req("planning"));
    let before = h.all_issues().len();

    h.executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .expect_err("the planning node is validated as Ready, which the rule refuses");

    assert_eq!(h.all_issues().len(), before);
}

/// A node moved onto the container's upstream dependencies is created `Ready`
/// when they are all terminal and `Backlog` when one is open.
#[test]
fn test_apply_template_derives_a_node_state_from_the_upstreams_moved_onto_it() {
    let template = TemplateRegistry::from_toml_str(
        r#"
[[template]]
name        = "move"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#,
        &HIERARCHY,
    )
    .unwrap()
    .get("move")
    .unwrap()
    .clone();
    for (upstream_state, expected) in [
        (jit::domain::State::Done, jit::domain::State::Ready),
        (jit::domain::State::Rejected, jit::domain::State::Ready),
        (jit::domain::State::InProgress, jit::domain::State::Backlog),
    ] {
        let h = TestHarness::new();
        let epic = create_epic(&h, "Moved upstream epic");
        let upstream = h.create_issue("Upstream");
        add_reducing_edge(&h.executor, &epic, &upstream).unwrap();
        let mut closed = h.get_issue(&upstream);
        closed.state = upstream_state;
        jit::test_harness::seed_memory_issue(&h.storage, &closed);

        let (result, _) = h
            .executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), false)
            .unwrap();

        let planning = h.get_issue(&result.created_node_ids_by_role["planning"]);
        assert_eq!(planning.dependencies, [upstream]);
        assert_eq!(planning.state, expected, "upstream {upstream_state:?}");
    }
}

/// REQ-03: every edge the apply wires appends its own dependency-add event,
/// including the internal `B → P` edge, which introduces no transitive
/// redundancy and so leaves the dependent's reduced dependency set unchanged.
#[test]
fn test_apply_template_appends_a_dependency_add_event_for_every_wired_edge() {
    let h = TestHarness::new();
    let template = plan_template();
    let epic = create_epic(&h, "Edge event epic");

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();
    let breakdown_id = result.created_node_ids_by_role["breakdown"].clone();
    let container_id = h.get_issue(&epic).id;

    let events = h.storage.read_events().unwrap();
    for dependent in [&container_id, &breakdown_id] {
        assert!(
            events.iter().any(|event| matches!(
                event.body(),
                jit::domain::EventBody::IssueUpdated { issue_id, updated_by, .. }
                    if issue_id == dependent && updated_by == "dependency-add"
            )),
            "no dependency-add event recorded for the dependent {dependent}"
        );
    }
}

/// The demotion the wired edge demands lands in the same mutation as the edge:
/// the container's `Ready → Backlog` event and its dependency-add event carry
/// one timestamp.
#[test]
fn test_apply_template_publishes_the_dependent_demotion_with_its_edge() {
    let h = TestHarness::new();
    let epic = create_epic(&h, "Same session epic");

    h.executor
        .templates()
        .apply_template_with(&plan_template(), &epic, &container_binding(&epic), false)
        .unwrap();

    let events = h.storage.read_events().unwrap();
    let timestamp_of = |matches: &dyn Fn(&jit::domain::EventBody) -> bool| {
        events
            .iter()
            .find(|event| matches(event.body()))
            .map(|event| serde_json::to_value(event).unwrap()["timestamp"].clone())
            .expect("the apply records the event")
    };
    let demoted = timestamp_of(&|body| {
        matches!(body, jit::domain::EventBody::IssueStateChanged { issue_id, to, .. }
            if *issue_id == epic && *to == jit::domain::State::Backlog)
    });
    let wired = timestamp_of(&|body| {
        matches!(body, jit::domain::EventBody::IssueUpdated { issue_id, updated_by, .. }
            if *issue_id == epic && updated_by == "dependency-add")
    });
    assert_eq!(demoted, wired);
}

/// Removing a template edge promotes its dependent through graph rules: a rule
/// refusing the container's `Ready` keeps it in `Backlog`, records the refusal,
/// and reports it after the apply commits.
#[test]
fn test_apply_template_edge_removal_promotion_refused_by_graph_rule_stays_backlog() {
    let h = TestHarness::new();
    let template = TemplateRegistry::from_toml_str(
        r#"
[[template]]
name        = "move"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#,
        &HIERARCHY,
    )
    .unwrap()
    .get("move")
    .unwrap()
    .clone();
    let epic = create_epic(&h, "Refused epic");
    let upstream = h.create_issue("Upstream");
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();
    h.storage.add_data_file(
        "rules.toml",
        r#"
[[rules]]
name = "ready-epic-needs-breakdown"
when = { type = "epic", state = "ready" }
severity = "error"
enforce = true
assert = { dependency-shape = { target = { type = "breakdown" }, mode = "must" } }
"#,
    );

    let error = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .expect_err("the graph rule refuses the container's promotion");

    assert!(error.is::<jit::errors::TransitionBlockedError>(), "{error}");
    let container = h.get_issue(&epic);
    assert!(container.dependencies.is_empty());
    assert_eq!(container.state, jit::domain::State::Backlog);
    assert!(h
        .storage
        .read_events()
        .unwrap()
        .iter()
        .any(|event| matches!(
            event.body(),
            jit::domain::EventBody::TransitionBlocked { issue_id, .. } if *issue_id == epic
        )));
}

#[test]
fn test_apply_template_returns_created_issues_by_role() {
    let h = TestHarness::new();
    let mut template = plan_template();
    let epic = create_epic(&h, "Returned issues");
    let upstream = h.create_issue("Upstream");
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();

    for force in [false, true, true] {
        let (result, _) = h
            .executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), force)
            .unwrap();

        assert_eq!(result.created_issues.len(), template.nodes.len());
        for node in &template.nodes {
            let issue = &result.created_issues[&node.role];
            assert_eq!(issue.id, result.created_node_ids_by_role[&node.role]);
            assert_eq!(*issue, h.get_issue(&issue.id));
        }
        template.nodes[0].description = Some("Refreshed description".to_string());
    }
}

/// Template edge writes go through the shared dependency-add derivation: an
/// implied template edge is reported with its path, and an existing edge a
/// template edge makes redundant is reported as removed.
#[test]
fn test_apply_template_reports_implied_and_reduced_edges() {
    let toml = r#"
[[template]]
name        = "chain"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  depends_on  = ["planning"]
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
  [[template.anchor_edges]]
  from = "container"
  to   = "planning"
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("chain")
        .unwrap()
        .clone();
    let h = TestHarness::new();
    let upstream = h.create_issue("Upstream");
    let epic = create_epic(&h, "Chain epic");
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();

    let (result, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let planning = result.created_node_ids_by_role["planning"].clone();
    let breakdown = result.created_node_ids_by_role["breakdown"].clone();
    let [implied] = result.implied.as_slice() else {
        panic!("expected one implied edge: {:?}", result.implied);
    };
    assert_eq!((&implied.edge.from, &implied.edge.to), (&epic, &planning));
    assert_eq!(implied.path, [epic.clone(), breakdown.clone(), planning]);
    assert_eq!(
        result.reduced,
        [DependencyEdge {
            from: epic.clone(),
            to: upstream
        }]
    );
    assert_eq!(h.get_issue(&epic).dependencies, [breakdown]);
}

#[test]
fn test_apply_template_implied_edge_preserves_unsorted_source_and_events() {
    let template = TemplateRegistry::from_toml_str(
        r#"
[[template]]
name        = "implied-anchor"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.anchors]]
  name = "upstream"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  depends_on  = ["planning"]
  [[template.anchor_edges]]
  from = "upstream"
  to   = "planning"
  [[template.anchor_edges]]
  from = "container"
  to   = "planning"
"#,
        &HIERARCHY,
    )
    .unwrap()
    .get("implied-anchor")
    .unwrap()
    .clone();
    let h = TestHarness::new();
    let container = create_epic(&h, "Implied anchor epic");
    let upstream = h.create_issue("Upstream");
    let other = h.create_issue("Other upstream");
    add_reducing_edge(&h.executor, &container, &upstream).unwrap();
    add_reducing_edge(&h.executor, &container, &other).unwrap();

    let mut unsorted_source = h.get_issue(&container);
    unsorted_source.dependencies.sort();
    unsorted_source.dependencies.reverse();
    assert!(!unsorted_source.dependencies.is_sorted());
    jit::test_harness::seed_memory_issue(&h.storage, &unsorted_source);

    let source_before = h.get_issue(&container);
    let source_events_before: Vec<_> = h
        .storage
        .read_events()
        .unwrap()
        .into_iter()
        .filter(|event| event.issue_id() == Some(&container))
        .collect();
    let bindings = BTreeMap::from([
        ("container".to_string(), container.clone()),
        ("upstream".to_string(), upstream.clone()),
    ]);

    let (result, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &container, &bindings, false)
        .unwrap();

    let planning = result.created_node_ids_by_role["planning"].clone();
    assert!(result.implied.iter().any(|implied| {
        implied.edge.from == container
            && implied.edge.to == planning
            && implied.path == [container.clone(), upstream.clone(), planning.clone()]
    }));
    let source_after = h.get_issue(&container);
    let source_events_after: Vec<_> = h
        .storage
        .read_events()
        .unwrap()
        .into_iter()
        .filter(|event| event.issue_id() == Some(&container))
        .collect();
    assert_eq!(
        (source_after, source_events_after),
        (source_before, source_events_before)
    );
}

/// The report states the published graph: with internal edges `R → B → P` and
/// anchor edges `C → B`, `C → P`, `C → R`, the skipped `C → P` is witnessed by
/// `C → R → B → P`, and the template's own `C → B`, which the later `C → R`
/// removes, is not reported as removed.
#[test]
fn test_apply_template_reports_paths_and_removals_over_the_published_graph() {
    let toml = r#"
[[template]]
name        = "spine"
applies_to  = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "plan"
  type        = "planning"
  description = "Plan {container.title}."
  [[template.nodes]]
  role        = "break"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  description = "Break down {container.title}."
  depends_on  = ["plan"]
  [[template.nodes]]
  role        = "review"
  type        = "planning"
  description = "Review {container.title}."
  depends_on  = ["break"]
  [[template.anchor_edges]]
  from = "container"
  to   = "break"
  [[template.anchor_edges]]
  from = "container"
  to   = "plan"
  [[template.anchor_edges]]
  from = "container"
  to   = "review"
"#;
    let template = TemplateRegistry::from_toml_str(toml, &HIERARCHY)
        .unwrap()
        .get("spine")
        .unwrap()
        .clone();
    let h = TestHarness::new();
    let epic = create_epic(&h, "Spine epic");

    let (result, _) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let role = |name: &str| result.created_node_ids_by_role[name].clone();
    let [implied] = result.implied.as_slice() else {
        panic!("expected one implied edge: {:?}", result.implied);
    };
    assert_eq!(
        (&implied.edge.from, &implied.edge.to),
        (&epic, &role("plan"))
    );
    assert_eq!(
        implied.path,
        [epic.clone(), role("review"), role("break"), role("plan")]
    );
    assert!(implied
        .path
        .windows(2)
        .all(|step| h.get_issue(&step[0]).dependencies.contains(&step[1])));
    assert!(result.reduced.is_empty(), "{:?}", result.reduced);
}

// === TSTA-02: the JSON apply-result output ===

#[test]
fn test_apply_result_serializes_to_expected_json_shape() {
    // The `TemplateApplyResult` is what `jit apply --json` serializes. Pin its
    // serialized contract directly (the CLI subprocess test in apply_cli_tests.rs
    // covers the wired path; this pins the struct's own `Serialize` shape in an
    // isolated in-process repo): the template name, the resolved anchor bindings,
    // the role→id map, and the pre-apply snapshot must all round-trip with their
    // exact field names and values.
    let h = TestHarness::new();
    let template = plan_template();
    let upstream = h.create_issue("Upstream");
    let epic = create_epic(&h, "JSON epic");
    add_reducing_edge(&h.executor, &epic, &upstream).unwrap();
    let upstream_full = h.get_issue(&upstream).id;
    let epic_full = h.get_issue(&epic).id;

    let (result, _w) = h
        .executor
        .templates()
        .apply_template_with(&template, &epic, &container_binding(&epic), false)
        .unwrap();

    let json = serde_json::to_value(&result).unwrap();

    // Top-level fields are present under their documented names.
    assert_eq!(json["template"], "plan");
    assert_eq!(json["anchor_bindings"]["container"], epic_full.as_str());

    // The role→id map names both roles with the ids the result reports.
    let planning_id = &result.created_node_ids_by_role["planning"];
    let breakdown_id = &result.created_node_ids_by_role["breakdown"];
    assert_eq!(
        json["created_node_ids_by_role"]["planning"],
        planning_id.as_str()
    );
    assert_eq!(
        json["created_node_ids_by_role"]["breakdown"],
        breakdown_id.as_str()
    );

    // The pre-apply snapshot is serialized as the container's ORIGINAL upstream
    // deps (the input the move-upstream transform consumed), not its post-apply
    // deps.
    assert_eq!(
        json["anchor_dependency_snapshots"]["container"],
        serde_json::json!([upstream_full])
    );

    // The advisory move report names the container and each moved edge with the
    // role and node that received it.
    assert_eq!(
        json["upstream_move"],
        serde_json::json!({
            "container": epic_full,
            "moves": [{
                "dependency": upstream_full,
                "role": "planning",
                "node": planning_id,
            }],
        })
    );

    // The serialized shape has exactly the documented top-level keys — no
    // stray or missing field leaks into the machine-readable contract.
    let obj = json
        .as_object()
        .expect("result serializes to a JSON object");
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![
            "anchor_bindings",
            "anchor_dependency_snapshots",
            "created_node_ids_by_role",
            "implied",
            "reduced",
            "template",
            "upstream_move",
        ]
    );
}

// === TSTA-02: property-based engine invariants (proptest) ===
//
// These complement the example-based tests above by exercising the apply engine
// over a RANDOMIZED input space: a fixed, valid `plan` template applied to a
// container carrying an arbitrary set of pre-existing upstream dependencies (the
// move-upstream transform's input). Each case runs in its own isolated
// `TestHarness` (InMemoryStorage), so the production `.jit/` is never touched.
// They pin invariants the single-shape examples cannot: acyclicity and
// transitive-reduction must hold for ANY upstream arrangement, and a `--force`
// refresh must be idempotent on the resulting node/edge set regardless of it.

use proptest::prelude::*;

/// Each apply case builds a fresh in-memory repo and does several real (in-memory)
/// writes, so cap the case count well under the per-test time budget while still
/// covering a wide range of upstream arrangements.
fn engine_config() -> ProptestConfig {
    ProptestConfig::with_cases(48)
}

/// Build an isolated harness with an `epic` container that has `upstream_count`
/// pre-existing upstream dependencies. Returns the harness, the container id,
/// and its upstream dependency ids (the move-upstream transform's snapshot input).
fn harness_with_upstreams(
    title: &str,
    upstream_count: usize,
) -> (TestHarness, IssueId, Vec<IssueId>) {
    let h = TestHarness::new();
    let epic = create_epic(&h, title);
    let upstreams: Vec<IssueId> = (0..upstream_count)
        .map(|i| {
            let up = h.create_issue(&format!("Upstream {i}"));
            add_reducing_edge(&h.executor, &epic, &up).unwrap();
            h.get_issue(&up).id
        })
        .collect();
    (h, epic, upstreams)
}

/// True iff the whole store is acyclic, checked through the same `DependencyGraph`
/// the engine uses (`Issue` implements `GraphNode`).
fn store_is_acyclic(h: &TestHarness) -> bool {
    let issues = h.all_issues();
    let refs: Vec<&jit::domain::Issue> = issues.iter().collect();
    jit::graph::DependencyGraph::new(&refs)
        .validate_dag()
        .is_ok()
}

/// True iff the store's dependency graph carries no transitively-redundant DIRECT
/// edge: for every edge `from -> to`, `to` must NOT be reachable from `from`
/// through any OTHER direct dependency. Dependency addition's eager transitive
/// reduction must leave the result in this reduced form.
fn store_is_transitively_reduced(h: &TestHarness) -> bool {
    let issues = h.all_issues();
    let deps_by_id: BTreeMap<IssueId, Vec<IssueId>> = issues
        .iter()
        .map(|i| (i.id.clone(), i.dependencies.clone()))
        .collect();

    // Reachability from `start` to `target` over the dependency edges, optionally
    // ignoring a single direct edge `(start -> skip)` so we can ask "is `target`
    // reachable WITHOUT the direct edge under test".
    fn reachable(
        deps_by_id: &BTreeMap<IssueId, Vec<IssueId>>,
        start: &IssueId,
        target: &IssueId,
        skip: (&IssueId, &IssueId),
    ) -> bool {
        let mut stack = vec![start.clone()];
        let mut seen = std::collections::HashSet::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node.clone()) {
                continue;
            }
            if let Some(deps) = deps_by_id.get(&node) {
                for dep in deps {
                    if &node == skip.0 && dep == skip.1 {
                        continue; // ignore the direct edge under test
                    }
                    if dep == target {
                        return true;
                    }
                    stack.push(dep.clone());
                }
            }
        }
        false
    }

    deps_by_id.iter().all(|(from, deps)| {
        deps.iter().all(|to| {
            // The direct edge `from -> to` is redundant iff `to` is still reachable
            // from `from` after removing that edge. A reduced graph has none.
            !reachable(&deps_by_id, from, to, (from, to))
        })
    })
}

/// The set of `(issue_id, sorted dependency_ids)` pairs across the whole store —
/// the canonical "node + edge set" fingerprint used to compare two graph states.
fn edge_fingerprint(h: &TestHarness) -> BTreeMap<IssueId, Vec<IssueId>> {
    h.all_issues()
        .into_iter()
        .map(|i| {
            let mut deps = i.dependencies.clone();
            deps.sort();
            (i.id, deps)
        })
        .collect()
}

proptest! {
    #![proptest_config(engine_config())]

    /// Invariant: the post-apply graph is transitively reduced — no direct edge is
    /// redundant — regardless of the upstream arrangement. The example tests pin
    /// this for one shape (the dropped direct `C → B` after a splice); this asserts
    /// it as a global property over every edge in the store.
    #[test]
    fn prop_apply_yields_transitively_reduced_graph(upstream_count in 0usize..6usize) {
        let template = plan_template();
        let (h, epic, _ups) = harness_with_upstreams("Reduced prop", upstream_count);

        h.executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), false)
            .unwrap();

        prop_assert!(
            store_is_transitively_reduced(&h),
            "apply with {upstream_count} upstream dep(s) must leave the store transitively reduced"
        );
    }

    /// Invariant: apply, then apply `--force`, is idempotent on the graph — the same
    /// node set and the same edge set, with NO duplicate nodes — for any upstream
    /// arrangement. A `--force` refresh only re-seeds prose; it must not create,
    /// drop, or rewire any node or edge.
    #[test]
    fn prop_force_refresh_is_idempotent_on_node_and_edge_set(upstream_count in 0usize..6usize) {
        let template = plan_template();
        let (h, epic, _ups) = harness_with_upstreams("Idempotent prop", upstream_count);

        let (first, _) = h
            .executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), false)
            .unwrap();
        let fingerprint_before = edge_fingerprint(&h);
        let count_before = h.all_issues().len();

        let (refreshed, _) = h
            .executor
            .templates()
            .apply_template_with(&template, &epic, &container_binding(&epic), true)
            .unwrap();

        // No duplicate nodes, and the role→id map is stable across the refresh.
        prop_assert_eq!(
            h.all_issues().len(),
            count_before,
            "force-refresh must not create or drop any node"
        );
        prop_assert_eq!(
            &refreshed.created_node_ids_by_role,
            &first.created_node_ids_by_role,
            "force-refresh must map each role to the same id"
        );

        // The full node + edge set is byte-for-byte stable across the refresh.
        prop_assert_eq!(
            edge_fingerprint(&h),
            fingerprint_before,
            "force-refresh must leave the node/edge set unchanged"
        );

        // And the refreshed graph is still an acyclic DAG.
        prop_assert!(store_is_acyclic(&h), "force-refresh must keep the store acyclic");
    }
}
