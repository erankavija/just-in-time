//! Pure expansion of a graph template into a [`TemplateDelta`].
//!
//! [`expand_template`] takes a template, a CONTAINER SNAPSHOT, the resolved
//! anchor bindings, and each bound anchor's pre-apply dependency snapshot, and
//! returns the complete set of writes an apply would perform: the issues to
//! create, the edges to add, the edges to remove, and the gates to attach to
//! bound anchors. It performs no storage access, so the whole shape of an apply
//! is computable, testable, and checkable (see [`validate_delta_acyclic`])
//! before the first mutation.
//!
//! The executor ([`apply_template_with`](crate::commands::TemplateOps::apply_template_with))
//! is the only layer that touches storage: it validates the delta, then commits
//! it under one repository lock.
//!
//! # Domain-agnostic
//!
//! Node types, gates, doc locations, descriptions, and labels all come from the
//! template. The only interpretation this module applies is the fixed `{token}`
//! substitution of `InterpolationContext`, whose `{container.dir}` value is
//! the document directory the container owns, resolved by the caller.

use crate::domain::identity::GateKey;
use std::collections::BTreeMap;

use anyhow::{anyhow, Result};

use crate::domain::identity::IssueId;
use crate::domain::{Issue, Priority};
use crate::labels as label_utils;
use crate::templates::{GraphTemplate, InterpolationContext, TemplateNode, TransformKind};

/// One endpoint of a [`DeltaEdge`]: a node the delta creates (named by its
/// template role), or an issue that already exists (named by its full id).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeltaEndpoint {
    /// A node the delta creates, identified by its template role.
    CreatedRole(String),
    /// An issue already in the store, identified by its full id.
    ExistingIssue(IssueId),
}

impl std::fmt::Display for DeltaEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeltaEndpoint::CreatedRole(role) => write!(f, "new {role}"),
            DeltaEndpoint::ExistingIssue(id) => write!(f, "{id}"),
        }
    }
}

/// A dependency edge in a [`TemplateDelta`]: `dependent` depends on `dependency`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaEdge {
    /// The dependent side (`C` in `C → B`).
    pub dependent: DeltaEndpoint,
    /// The dependency side (`B` in `C → B`).
    pub dependency: DeltaEndpoint,
}

/// An issue the delta creates: the FINAL shape a template node instantiates to,
/// with every `{token}` already resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedNode {
    /// The template role this issue is created for.
    pub role: String,
    /// Title of the created issue.
    pub title: String,
    /// Interpolated, guaranteed non-empty description.
    pub description: String,
    /// Final label set (inherited membership labels + own `type:` + interpolated).
    pub labels: Vec<String>,
    /// Gate names to attach (each a gate preset OR a registry gate key).
    pub gates: Vec<GateKey>,
    /// Priority inherited from the container.
    pub priority: Priority,
}

/// The gates a template anchor declares, bound to the anchor's issue id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorGates {
    /// Full id of the issue bound to the anchor.
    pub anchor_issue_id: IssueId,
    /// Gate names to attach to it.
    pub gates: Vec<GateKey>,
}

/// One container dependency a transform moves onto the node of `role`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedUpstreamMove {
    /// The created node's template role that receives the dependency.
    pub role: String,
    /// The moved dependency's full id.
    pub dependency: IssueId,
}

/// The complete, storage-free description of what applying a template does.
///
/// Produced by [`expand_template`] and committed by the apply executor in this
/// order: `creates`, `add_edges`, `remove_edges`, `anchor_gates`. Adding the
/// transform's new edges before removing the old ones is what keeps transitive
/// reduction from stranding an edge mid-operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateDelta {
    /// Issues to create, in template-node order.
    pub creates: Vec<PlannedNode>,
    /// Edges to add: the internal `depends_on` edges, then the `anchor_edges`,
    /// then each transform's new edges.
    pub add_edges: Vec<DeltaEdge>,
    /// Edges to remove: each transform's removals.
    pub remove_edges: Vec<DeltaEdge>,
    /// Gates to attach to bound anchor issues.
    pub anchor_gates: Vec<AnchorGates>,
    /// The container dependencies the transforms move, one per moved edge pair
    /// in `add_edges`/`remove_edges`.
    pub upstream_moves: Vec<PlannedUpstreamMove>,
}

/// Expand `template` over a container snapshot into the delta an apply commits.
/// PURE: no storage access, no clock, no I/O.
///
/// `resolved_bindings` maps each anchor name to the full id it is bound to, and
/// `anchor_dependency_snapshots` maps each anchor name to that anchor's
/// dependencies as read BEFORE any mutation. The `move-upstream-to-role`
/// transform reads the container anchor's snapshot, so it can only ever move the
/// container's ORIGINAL upstream deps, never the scaffold edges the same delta
/// adds.
///
/// `container_dir` is the repository-relative document directory the
/// container owns, the value of `{container.dir}`.
///
/// # Errors
///
/// Returns an error when the template references an unbound anchor or a role
/// no node declares
/// (the registry loader rejects both, so this is the defensive gate for
/// hand-built templates).
///
/// # Examples
///
/// ```
/// use jit::commands::expand_template;
/// use jit::domain::Issue;
/// use jit::templates::TemplateRegistry;
/// use std::collections::BTreeMap;
///
/// let toml = r#"
/// [[template]]
/// name = "plan"
/// applies_to = ["epic"]
/// [[template.anchors]]
/// name = "container"
/// [[template.nodes]]
/// role = "planning"
/// type = "planning"
/// description = "Plan {container.title}."
/// [[template.anchor_edges]]
/// from = "container"
/// to   = "planning"
/// "#;
/// let registry = TemplateRegistry::from_toml_str(toml, &["epic", "planning"]).unwrap();
/// let template = registry.get("plan").unwrap();
///
/// let id = jit::test_utils::issue_id(1);
/// let mut container = Issue::draft(id, "Auth epic".to_string(), String::new());
/// container.labels = vec!["type:epic".to_string()];
/// let bindings = BTreeMap::from([("container".to_string(), container.id.clone())]);
/// let snapshots = BTreeMap::from([("container".to_string(), vec![])]);
///
/// let delta = expand_template(
///     template,
///     &container,
///     &bindings,
///     &snapshots,
///     ".jit/docs/00000000",
/// )
/// .unwrap();
/// assert_eq!(delta.creates.len(), 1);
/// assert_eq!(delta.creates[0].description, "Plan Auth epic.");
/// assert_eq!(delta.add_edges.len(), 1);
/// ```
pub fn expand_template(
    template: &GraphTemplate,
    container: &Issue,
    resolved_bindings: &BTreeMap<String, IssueId>,
    anchor_dependency_snapshots: &BTreeMap<String, Vec<IssueId>>,
    container_dir: &str,
) -> Result<TemplateDelta> {
    let inherited = inherited_membership_labels(container);

    let creates: Vec<PlannedNode> = template
        .nodes
        .iter()
        .map(|node| {
            let node_context = InterpolationContext::for_node(container, node, container_dir);
            PlannedNode {
                role: node.role.clone(),
                title: node_title(node, container),
                description: node_description(node, &node_context),
                labels: node_labels(node, &inherited, &node_context),
                gates: node.gates.clone(),
                priority: container.priority,
            }
        })
        .collect();

    let declared_role = |role: &str| template.nodes.iter().any(|n| n.role == role);

    // 1. Internal `depends_on` edges (node → dep-role node).
    let mut add_edges: Vec<DeltaEdge> = Vec::new();
    for node in &template.nodes {
        for dep_role in &node.depends_on {
            if !declared_role(dep_role) {
                return Err(anyhow!(
                    "template '{}' node '{}' depends_on role '{dep_role}', which no node declares",
                    template.name,
                    node.role
                ));
            }
            add_edges.push(DeltaEdge {
                dependent: DeltaEndpoint::CreatedRole(node.role.clone()),
                dependency: DeltaEndpoint::CreatedRole(dep_role.clone()),
            });
        }
    }

    // 2. Anchor edges (bound anchor → created node): "anchor depends on node".
    for edge in &template.anchor_edges {
        let anchor_id = binding(resolved_bindings, template, &edge.from)?;
        if !declared_role(&edge.to) {
            return Err(anyhow!(
                "template '{}' anchor_edge points to role '{}', which no node declares",
                template.name,
                edge.to
            ));
        }
        add_edges.push(DeltaEdge {
            dependent: DeltaEndpoint::ExistingIssue(anchor_id.clone()),
            dependency: DeltaEndpoint::CreatedRole(edge.to.clone()),
        });
    }

    // 3. Transforms, dispatched by kind. `move-upstream-to-role` moves the
    //    container's PRE-APPLY upstream deps onto the target role's node: the
    //    role node gains each dep, the container loses it.
    let mut remove_edges: Vec<DeltaEdge> = Vec::new();
    let mut upstream_moves: Vec<PlannedUpstreamMove> = Vec::new();
    let container_anchor = resolved_bindings
        .iter()
        .find(|(_, id)| *id == &container.id)
        .map(|(name, _)| name.as_str());
    for transform in &template.transforms {
        if !declared_role(&transform.role) {
            return Err(anyhow!(
                "template '{}' transform targets role '{}', which no node declares",
                template.name,
                transform.role
            ));
        }
        match transform.kind {
            TransformKind::MoveUpstreamToRole => {
                let upstream = container_anchor
                    .and_then(|name| anchor_dependency_snapshots.get(name))
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                for dep_id in upstream {
                    add_edges.push(DeltaEdge {
                        dependent: DeltaEndpoint::CreatedRole(transform.role.clone()),
                        dependency: DeltaEndpoint::ExistingIssue(dep_id.clone()),
                    });
                    remove_edges.push(DeltaEdge {
                        dependent: DeltaEndpoint::ExistingIssue(container.id.clone()),
                        dependency: DeltaEndpoint::ExistingIssue(dep_id.clone()),
                    });
                    upstream_moves.push(PlannedUpstreamMove {
                        role: transform.role.clone(),
                        dependency: dep_id.clone(),
                    });
                }
            }
        }
    }

    // 4. Anchor gates, attached to each bound anchor issue.
    let anchor_gates: Vec<AnchorGates> = template
        .anchors
        .iter()
        .filter(|anchor| !anchor.gates.is_empty())
        .map(|anchor| {
            Ok(AnchorGates {
                anchor_issue_id: binding(resolved_bindings, template, &anchor.name)?.clone(),
                gates: anchor.gates.clone(),
            })
        })
        .collect::<Result<_>>()?;

    Ok(TemplateDelta {
        creates,
        add_edges,
        remove_edges,
        anchor_gates,
        upstream_moves,
    })
}

/// The repository-relative document path `node` declares for `container`, or
/// `None` when the node declares no [`doc`](TemplateNode::doc).
///
/// This is the path an apply writes into the node's `{doc}` token: it resolves
/// the same per-node context ([`InterpolationContext::for_node`]), so a
/// derivation that pre-declares or reconciles the document names the file the
/// apply produces instead of substituting the declaration a second time.
pub(super) fn node_document_path(
    node: &TemplateNode,
    container: &Issue,
    container_dir: &str,
) -> Option<String> {
    node.doc.is_some().then(|| {
        InterpolationContext::for_node(container, node, container_dir)
            .doc
            .unwrap_or_default()
    })
}

/// The full id bound to `anchor_name`, or an error naming the unbound anchor.
fn binding<'a>(
    resolved_bindings: &'a BTreeMap<String, IssueId>,
    template: &GraphTemplate,
    anchor_name: &str,
) -> Result<&'a IssueId> {
    resolved_bindings.get(anchor_name).ok_or_else(|| {
        anyhow!(
            "template '{}' references anchor '{anchor_name}', which has no resolved binding",
            template.name
        )
    })
}

/// Verify that committing `delta` over a store whose edges are `store_deps`
/// (issue id → its dependency ids) leaves an acyclic graph. PURE: no storage
/// access.
///
/// The executor commits edges one at a time, so a cycle formed by a LATER edge
/// would surface only after earlier writes landed. Simulating the whole
/// prospective graph up front lets the precondition phase be the complete gate:
/// the created nodes enter as placeholder ids, the transform's removals are
/// modeled (so a cycle the removal actually breaks is not falsely flagged), and
/// [`DependencyGraph::validate_dag`](crate::graph::DependencyGraph::validate_dag)
/// checks the result once.
///
/// The simulated edge set is a superset of what the executor persists (eager
/// transitive reduction only DROPS edges), so an acyclic simulation guarantees an
/// acyclic result.
pub fn validate_delta_acyclic(
    delta: &TemplateDelta,
    store_deps: BTreeMap<IssueId, Vec<IssueId>>,
) -> Result<()> {
    let mut deps_by_id = store_deps
        .into_iter()
        .map(|(id, deps)| {
            (
                DeltaEndpoint::ExistingIssue(id),
                deps.into_iter()
                    .map(DeltaEndpoint::ExistingIssue)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();

    // Every created node enters the graph under a placeholder id, with no deps
    // until `add_edges` supplies them.
    for planned in &delta.creates {
        deps_by_id.insert(DeltaEndpoint::CreatedRole(planned.role.clone()), Vec::new());
    }
    for edge in &delta.add_edges {
        deps_by_id
            .entry(edge.dependent.clone())
            .or_default()
            .push(edge.dependency.clone());
    }
    for edge in &delta.remove_edges {
        let dependency = &edge.dependency;
        if let Some(deps) = deps_by_id.get_mut(&edge.dependent) {
            deps.retain(|d| d != dependency);
        }
    }

    // A dep naming an id outside the node set simply has no outgoing edges during
    // traversal, so every structure that matters for cycle detection is present.
    let nodes: Vec<ProspectiveNode> = deps_by_id
        .into_iter()
        .map(|(id, dependencies)| ProspectiveNode { id, dependencies })
        .collect();
    let refs: Vec<&ProspectiveNode> = nodes.iter().collect();
    Ok(crate::graph::DependencyGraph::new(&refs).validate_dag()?)
}

/// A synthetic graph node for the prospective-cycle simulation: an id and its
/// dependency ids, so the prospective post-apply graph (store issues + created
/// placeholders) can be checked with the existing
/// [`DependencyGraph`](crate::graph::DependencyGraph) without mutating any
/// stored issue.
struct ProspectiveNode {
    id: DeltaEndpoint,
    dependencies: Vec<DeltaEndpoint>,
}

impl crate::graph::GraphNode for ProspectiveNode {
    type Id = DeltaEndpoint;

    fn id(&self) -> &DeltaEndpoint {
        &self.id
    }

    fn dependencies(&self) -> impl Iterator<Item = &DeltaEndpoint> + '_ {
        self.dependencies.iter()
    }
}

/// The container membership labels every created node inherits: all of the
/// container's labels EXCEPT its own `type:` label (which each node replaces with
/// its own).
fn inherited_membership_labels(container: &Issue) -> Vec<String> {
    container
        .labels
        .iter()
        .filter(|l| !label_utils::is_type_label(l))
        .cloned()
        .collect()
}

/// The FINAL label set a node's created issue carries: the inherited container
/// membership labels, the node's own `type:<node.type>`, and its interpolated
/// `labels`.
fn node_labels(
    node: &TemplateNode,
    inherited: &[String],
    node_context: &InterpolationContext,
) -> Vec<String> {
    let mut labels = inherited.to_vec();
    labels.push(label_utils::type_label(&node.type_name));
    labels.extend(node.labels.iter().map(|l| node_context.interpolate(l)));
    labels
}

/// The title a node's created issue carries (`<role>: <container title>`).
fn node_title(node: &TemplateNode, container: &Issue) -> String {
    format!("{}: {}", node.role, container.title)
}

/// Compute a template node's final, GUARANTEED non-empty interpolated description.
///
/// A node with an explicit `description` template has its `{...}` tokens
/// resolved; a node with none, or whose template is absent/blank or interpolates
/// to whitespace-only, falls back to a generic role/title line so the created
/// issue is never seeded with an empty body (APPA-02).
pub(super) fn node_description(node: &TemplateNode, context: &InterpolationContext) -> String {
    let interpolated = node
        .description
        .as_deref()
        .map(|template| context.interpolate(template))
        .unwrap_or_default();
    if interpolated.trim().is_empty() {
        format!("{} node for {}.", node.role, context.title)
    } else {
        interpolated
    }
}

/// The declarations shared by the tests of every derivation that resolves a
/// template document declaration: the apply engine here, and the capture-path
/// and refresh derivations in [`super::template`].
///
/// One container, its document directory, and one bracket template for all
/// of them, so a test comparing two derivations compares their answers to
/// the same declaration rather than to a copied string
/// (`@/inv/shared-test-contracts`).
#[cfg(test)]
pub(crate) mod test_declarations {
    use super::*;
    use crate::templates::TemplateRegistry;

    /// The type vocabulary the shared templates are loaded against.
    pub(crate) const HIERARCHY: [&str; 3] = ["epic", "planning", "breakdown"];

    /// The document directory `container` owns under the default
    /// configuration, the `{container.dir}` every shared expansion resolves.
    pub(crate) fn container_dir(container: &Issue) -> String {
        super::super::document::issue_document_directory(
            container,
            &crate::config::JitConfig::default(),
        )
        .unwrap()
        .repository_relative()
    }

    /// The container every derivation resolves its declarations for.
    pub(crate) fn container(id: &IssueId) -> Issue {
        let mut issue = crate::test_utils::fixture_issue(
            "Auth epic".to_string(),
            "- [hard] REQ-01: x".to_string(),
        );
        issue.labels = vec!["type:epic".to_string(), "area:auth".to_string()];
        issue.id = id.clone();
        issue
    }

    /// The named template of `toml`, loaded against [`HIERARCHY`].
    pub(crate) fn template_from(toml: &str, name: &str) -> GraphTemplate {
        TemplateRegistry::from_toml_str(toml, &HIERARCHY)
            .unwrap()
            .get(name)
            .unwrap()
            .clone()
    }

    /// A bracket template whose planning node declares `doc` and whose
    /// description is exactly its interpolated document path, so a delta reports
    /// the path the declaration produces ([`planned_document`]).
    ///
    /// The breakdown node carries its declared container label, which locates an
    /// applied bracket, so the same template drives a fresh apply and a refresh.
    pub(crate) fn document_template(doc: &str) -> GraphTemplate {
        let toml = r#"
[[template]]
name       = "doc"
applies_to = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  doc         = "@DOC@"
  description = "{doc}"
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  depends_on  = ["planning"]
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
"#
        .replace("@DOC@", doc);
        template_from(&toml, "doc")
    }

    /// The document path the planning node of a [`document_template`] resolved.
    pub(crate) fn planned_document(delta: &TemplateDelta) -> &str {
        &delta
            .creates
            .iter()
            .find(|planned| planned.role == "planning")
            .expect("the shared template declares a planning node")
            .description
    }

    /// The anchor bindings a shared template is expanded under.
    pub(crate) fn bindings(container_id: &IssueId) -> BTreeMap<String, IssueId> {
        BTreeMap::from([("container".to_string(), container_id.clone())])
    }

    /// The container anchor's pre-apply dependency snapshot.
    pub(crate) fn snapshots(container_deps: &[IssueId]) -> BTreeMap<String, Vec<IssueId>> {
        BTreeMap::from([("container".to_string(), container_deps.to_vec())])
    }

    /// Expand `template` against these declarations.
    pub(crate) fn expand(
        template: &GraphTemplate,
        container: &Issue,
        resolved_bindings: &BTreeMap<String, IssueId>,
        anchor_dependency_snapshots: &BTreeMap<String, Vec<IssueId>>,
    ) -> Result<TemplateDelta> {
        expand_template(
            template,
            container,
            resolved_bindings,
            anchor_dependency_snapshots,
            &container_dir(container),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::test_declarations::*;
    use super::*;

    fn plan_template() -> GraphTemplate {
        template_from(
            r#"
[[template]]
name       = "plan"
applies_to = ["epic"]
  [[template.anchors]]
  name  = "container"
  gates = ["repo-validate"]
  [[template.nodes]]
  role        = "planning"
  type        = "planning"
  gates       = ["plan-review"]
  doc         = "dev/active/{container.id}-plan.md"
  description = "Plan {container.title}. Doc: {doc}."
  [[template.nodes]]
  role        = "breakdown"
  type        = "breakdown"
  labels      = ["brackets:{container.short_id}"]
  depends_on  = ["planning"]
  [[template.anchor_edges]]
  from = "container"
  to   = "breakdown"
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#,
            "plan",
        )
    }

    #[test]
    fn test_expand_template_produces_creates_edges_and_removals() {
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let delta = expand(
            &plan_template(),
            &container,
            &bindings(&crate::test_utils::issue_id(
                0x9129512fbefc1e8508dc79631590ce6c,
            )),
            &snapshots(&[crate::test_utils::issue_id(
                0xe43d5fd0be09872b0a8d7d56be970bc3,
            )]),
        )
        .unwrap();

        // Two nodes, in template order, with interpolated prose and labels.
        assert_eq!(delta.creates.len(), 2);
        assert_eq!(delta.creates[0].role, "planning");
        assert_eq!(
            delta.creates[0].description,
            format!("Plan Auth epic. Doc: dev/active/{}-plan.md.", container.id)
        );
        assert_eq!(
            delta.creates[0].gates,
            vec!["plan-review".parse::<GateKey>().unwrap()]
        );
        assert!(delta.creates[1]
            .labels
            .contains(&format!("brackets:{}", container.short_id())));

        // Internal B→P, anchor C→B, transform P→u1.
        assert_eq!(
            delta.add_edges,
            vec![
                DeltaEdge {
                    dependent: DeltaEndpoint::CreatedRole("breakdown".to_string()),
                    dependency: DeltaEndpoint::CreatedRole("planning".to_string()),
                },
                DeltaEdge {
                    dependent: DeltaEndpoint::ExistingIssue(crate::test_utils::issue_id(
                        0x9129512fbefc1e8508dc79631590ce6c
                    )),
                    dependency: DeltaEndpoint::CreatedRole("breakdown".to_string()),
                },
                DeltaEdge {
                    dependent: DeltaEndpoint::CreatedRole("planning".to_string()),
                    dependency: DeltaEndpoint::ExistingIssue(crate::test_utils::issue_id(
                        0xe43d5fd0be09872b0a8d7d56be970bc3
                    )),
                },
            ]
        );

        // The container loses the upstream dep the transform moved.
        assert_eq!(
            delta.remove_edges,
            vec![DeltaEdge {
                dependent: DeltaEndpoint::ExistingIssue(crate::test_utils::issue_id(
                    0x9129512fbefc1e8508dc79631590ce6c
                )),
                dependency: DeltaEndpoint::ExistingIssue(crate::test_utils::issue_id(
                    0xe43d5fd0be09872b0a8d7d56be970bc3
                )),
            }]
        );

        // The anchor's gates ride along, bound to the container's id.
        assert_eq!(
            delta.anchor_gates,
            vec![AnchorGates {
                anchor_issue_id: crate::test_utils::issue_id(
                    0x9129_512f_befc_1e85_08dc_7963_1590_ce6c
                ),
                gates: vec!["repo-validate".parse().unwrap()],
            }]
        );
    }

    #[test]
    fn test_expand_template_moves_only_pre_apply_upstream_deps() {
        // The transform reads the SNAPSHOT, so an id absent from it is never
        // moved even when the same delta wires an edge to it (APPB-02).
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let delta = expand(
            &plan_template(),
            &container,
            &bindings(&crate::test_utils::issue_id(
                0x9129512fbefc1e8508dc79631590ce6c,
            )),
            &snapshots(&[]),
        )
        .unwrap();
        assert!(delta.remove_edges.is_empty());
        assert!(!delta
            .add_edges
            .iter()
            .any(|e| e.dependent == DeltaEndpoint::CreatedRole("planning".to_string())));
    }

    #[test]
    fn test_expand_template_uses_declared_breakdown_label_namespace() {
        let mut template = plan_template();
        template
            .nodes
            .iter_mut()
            .find(|node| node.role == "breakdown")
            .expect("plan template declares a breakdown node")
            .labels = vec!["custom-anchor:{container.short_id}".to_string()];

        let container = container(&crate::test_utils::issue_id(
            0x345600000000000000000000abcdef12,
        ));
        let delta = expand(
            &template,
            &container,
            &bindings(&container.id),
            &snapshots(&[]),
        )
        .unwrap();
        let breakdown = delta
            .creates
            .iter()
            .find(|node| node.role == "breakdown")
            .expect("plan template creates a breakdown node");

        assert!(breakdown
            .labels
            .contains(&format!("custom-anchor:{}", container.short_id())));
    }

    #[test]
    fn test_expand_template_rejects_unbound_anchor() {
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let err = expand(
            &plan_template(),
            &container,
            &BTreeMap::new(),
            &snapshots(&[]),
        )
        .unwrap_err();
        assert!(err.to_string().contains("container"), "{err}");
    }

    #[test]
    fn test_expand_template_resolves_container_dir_into_the_document_path() {
        let id = crate::test_utils::issue_id(0x9129512fbefc1e8508dc79631590ce6c);
        let container = container(&id);
        let delta = expand(
            &document_template("{container.dir}/plan.md"),
            &container,
            &bindings(&id),
            &snapshots(&[]),
        )
        .unwrap();
        assert_eq!(
            planned_document(&delta),
            format!("{}/plan.md", container_dir(&container))
        );
    }

    #[test]
    fn test_validate_delta_acyclic_accepts_the_plan_spine() {
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let delta = expand(
            &plan_template(),
            &container,
            &bindings(&crate::test_utils::issue_id(
                0x9129512fbefc1e8508dc79631590ce6c,
            )),
            &snapshots(&[crate::test_utils::issue_id(
                0xe43d5fd0be09872b0a8d7d56be970bc3,
            )]),
        )
        .unwrap();
        let store = BTreeMap::from([
            (
                crate::test_utils::issue_id(0x9129_512f_befc_1e85_08dc_7963_1590_ce6c),
                vec![crate::test_utils::issue_id(
                    0xe43d5fd0be09872b0a8d7d56be970bc3,
                )],
            ),
            (
                crate::test_utils::issue_id(0xe43d_5fd0_be09_872b_0a8d_7d56_be97_0bc3),
                vec![],
            ),
        ]);
        assert!(validate_delta_acyclic(&delta, store).is_ok());
    }

    #[test]
    fn test_validate_delta_acyclic_rejects_a_prospective_cycle() {
        // `u1` depends on the breakdown node, B→P (internal), and the transform
        // moves C's snapshot dep `u1` onto P: u1→B→P→u1.
        let template = template_from(
            r#"
[[template]]
name       = "cyclic"
applies_to = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.anchors]]
  name = "upstream"
  [[template.nodes]]
  role = "planning"
  type = "planning"
  [[template.nodes]]
  role       = "breakdown"
  type       = "breakdown"
  depends_on = ["planning"]
  [[template.anchor_edges]]
  from = "upstream"
  to   = "breakdown"
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#,
            "cyclic",
        );
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let bindings = BTreeMap::from([
            (
                "container".to_string(),
                crate::test_utils::issue_id(0x9129_512f_befc_1e85_08dc_7963_1590_ce6c),
            ),
            (
                "upstream".to_string(),
                crate::test_utils::issue_id(0xe43d_5fd0_be09_872b_0a8d_7d56_be97_0bc3),
            ),
        ]);
        let delta = expand(
            &template,
            &container,
            &bindings,
            &snapshots(&[crate::test_utils::issue_id(
                0xe43d5fd0be09872b0a8d7d56be970bc3,
            )]),
        )
        .unwrap();
        let store = BTreeMap::from([
            (
                crate::test_utils::issue_id(0x9129_512f_befc_1e85_08dc_7963_1590_ce6c),
                vec![crate::test_utils::issue_id(
                    0xe43d5fd0be09872b0a8d7d56be970bc3,
                )],
            ),
            (
                crate::test_utils::issue_id(0xe43d_5fd0_be09_872b_0a8d_7d56_be97_0bc3),
                vec![],
            ),
        ]);
        let err = validate_delta_acyclic(&delta, store).unwrap_err();
        assert!(err.to_string().contains("cycle"), "{err}");
    }

    #[test]
    fn test_validate_delta_acyclic_models_transform_removals() {
        // C→u1 exists and the transform moves it onto P, so the prospective graph
        // is C→B→P→u1. Without modeling the REMOVAL of C→u1 this is still acyclic,
        // so assert the positive case: a graph whose only cycle the removal breaks.
        let template = template_from(
            r#"
[[template]]
name       = "mover"
applies_to = ["epic"]
  [[template.anchors]]
  name = "container"
  [[template.nodes]]
  role = "planning"
  type = "planning"
  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"
"#,
            "mover",
        );
        let container = container(&crate::test_utils::issue_id(
            0x9129512fbefc1e8508dc79631590ce6c,
        ));
        let delta = expand(
            &template,
            &container,
            &bindings(&crate::test_utils::issue_id(
                0x9129512fbefc1e8508dc79631590ce6c,
            )),
            &snapshots(&[crate::test_utils::issue_id(
                0xe43d5fd0be09872b0a8d7d56be970bc3,
            )]),
        )
        .unwrap();
        // u1 depends on c1, and c1 depends on u1: the store is already cyclic
        // EXCEPT that the transform removes c1→u1, leaving u1→c1 and P→u1.
        let store = BTreeMap::from([
            (
                crate::test_utils::issue_id(0x9129_512f_befc_1e85_08dc_7963_1590_ce6c),
                vec![crate::test_utils::issue_id(
                    0xe43d5fd0be09872b0a8d7d56be970bc3,
                )],
            ),
            (
                crate::test_utils::issue_id(0xe43d_5fd0_be09_872b_0a8d_7d56_be97_0bc3),
                vec![crate::test_utils::issue_id(
                    0x9129512fbefc1e8508dc79631590ce6c,
                )],
            ),
        ]);
        assert!(validate_delta_acyclic(&delta, store).is_ok());
    }

    #[test]
    fn test_node_description_falls_back_when_absent() {
        let issue = crate::test_utils::fixture_issue("Epic X".to_string(), String::new());
        let node = TemplateNode {
            role: "breakdown".to_string(),
            type_name: "breakdown".to_string(),
            gates: vec![],
            doc: None,
            description: None,
            labels: vec![],
            depends_on: vec![],
        };
        let ctx = InterpolationContext::for_node(&issue, &node, &container_dir(&issue));
        let rendered = node_description(&node, &ctx);
        assert!(!rendered.is_empty());
        assert!(rendered.contains("Epic X"));
    }

    #[test]
    fn test_node_description_falls_back_when_blank_or_whitespace() {
        let issue = crate::test_utils::fixture_issue("Epic Y".to_string(), String::new());
        // An explicitly empty template and a whitespace-only one must both fall
        // back to the non-empty role/title line (APPA-02).
        for desc in ["", "   \n\t "] {
            let node = TemplateNode {
                role: "planning".to_string(),
                type_name: "planning".to_string(),
                gates: vec![],
                doc: None,
                description: Some(desc.to_string()),
                labels: vec![],
                depends_on: vec![],
            };
            let ctx = InterpolationContext::for_node(&issue, &node, &container_dir(&issue));
            let rendered = node_description(&node, &ctx);
            assert!(!rendered.trim().is_empty(), "desc {desc:?} yielded empty");
            assert!(rendered.contains("Epic Y"));
        }
    }

    #[test]
    fn test_node_labels_interpolates_and_replaces_container_type_label() {
        // The final label set a created node carries: inherited container
        // membership labels (NOT the container's own `type:`), the node's own
        // `type:<node.type>`, and its interpolated `labels`. The `{container.short_id}`
        // token in a node label must resolve to the container's short id.
        let container = container(&crate::test_utils::issue_id(
            0xf45600000000000000000000abc123de,
        ));
        let short = container.short_id();

        let node = TemplateNode {
            role: "breakdown".to_string(),
            type_name: "breakdown".to_string(),
            gates: vec![],
            doc: None,
            description: None,
            labels: vec!["brackets:{container.short_id}".to_string()],
            depends_on: vec![],
        };
        let inherited = inherited_membership_labels(&container);
        let ctx = InterpolationContext::for_node(&container, &node, &container_dir(&container));
        let labels = node_labels(&node, &inherited, &ctx);

        // Inherited non-type label is carried; the container's `type:epic` is not.
        assert!(labels.contains(&"area:auth".to_string()));
        assert!(!labels.iter().any(|l| l == "type:epic"));
        // The node's own type label is present.
        assert!(labels.contains(&"type:breakdown".to_string()));
        // The node label's `{container.short_id}` token resolved.
        assert!(labels.contains(&format!("brackets:{short}")));
        assert!(!labels.iter().any(|l| l.contains("{container.")));
    }
}
