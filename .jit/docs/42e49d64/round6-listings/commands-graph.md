# crates/jit/src/commands/graph.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Line numbers refer to `graph.rs` before this audit. Homes are final locations relative to `crates/jit/src/`. The `Issue ID`, `Issue title`, and `HierarchyNodeView` example are protected by `JsonSchema`. The `GraphTreeResponse` example contains the only assertion I found that an unscoped response serializes `root` as JSON `null`.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! Graph visualization and traversal` | keep | orientation | — |
| 18 | `/// One dependency occurrence in tree preorder.` | keep | excluded | — |
| 21 | `/// Issue ID` | keep | excluded | — |
| 23 | `/// Short ID (first 8 chars)` | keep | excluded | — |
| 25 | `/// Issue title` | keep | excluded | — |
| 27 | `/// Current state` | keep | excluded | — |
| 29 | `/// Priority` | keep | excluded | — |
| 31 | `/// Depth level in tree (1 = immediate child, 2 = grandchild, etc.)` | keep | excluded | — |
| 33 | `/// Whether this issue occurs more than once in the list.` | keep | excluded | — |
| 35 | `/// Whether this occurrence refers to the issue's one full occurrence` | keep | excluded | — |
| 36 | `/// elsewhere in the list; references are not unfolded.` | keep | excluded | — |
| 38 | `` /// Pre-archive origin state, present exactly for an `Archived` node. `` | keep | excluded | — |
| 39 | `/// Carried so dependency consumers can compute effective` | keep | excluded | — |
| 40 | `` /// terminality (`jit:45a140ae`): an `archived` node with a terminal origin `` | keep | excluded | — |
| 41 | `/// still satisfies its dependents.` | keep | excluded | — |
| 44 | `/// Index of the parent occurrence, or null for an immediate dependency.` | keep | excluded | — |
| 65 | `` /// Response for `graph deps` in tree preorder. `` | delete | duplicate | commands/graph.rs:18 |
| 66 | `///` | delete | separator | restates |
| 67 | `` /// `count` counts occurrences; `summary.total` counts unique dependencies. `` | keep | contract | — |
| 71 | `` /// Fields of [`GraphDepsTreeResponse`] beside its `nodes`. `` | keep | excluded | — |
| 75 | `/// Depth of traversal (1 = immediate, 0 = unlimited)` | keep | excluded | — |
| 77 | `/// Summary statistics` | keep | excluded | — |
| 81 | `/// Summary statistics for dependencies` | keep | excluded | — |
| 84 | `/// Total number of unique dependencies` | keep | excluded | — |
| 86 | `/// Count by state (keys are canonical snake_case state names)` | keep | excluded | — |
| 90 | `` /// One node's resolved hierarchy facts, as rendered by `graph tree`. `` | keep | excluded | — |
| 91 | `///` | keep | excluded | — |
| 92 | `` /// The `type` key is the value of the node's `type:` label (absent when it has `` | keep | excluded | — |
| 93 | `` /// none). The `parent`, `children`, `cluster`, and `rank` keys are flattened `` | keep | excluded | — |
| 94 | `` /// from [`NodeHierarchy`](crate::graph::hierarchy::NodeHierarchy), the `` | keep | excluded | — |
| 95 | `/// DAG-authoritative resolution produced by` | keep | excluded | — |
| 96 | `` /// [`resolve_hierarchy`](crate::graph::hierarchy::resolve_hierarchy). `` | keep | excluded | — |
| 97 | `///` | keep | excluded | — |
| 98 | `/// # Examples` | keep | excluded | — |
| 99 | `///` | keep | excluded | — |
| 100 | ```` /// ``` ```` | keep | excluded | — |
| 101 | `/// use jit::graph::hierarchy::NodeHierarchy;` | keep | excluded | — |
| 102 | `/// use jit::commands::HierarchyNodeView;` | keep | excluded | — |
| 103 | `///` | keep | excluded | — |
| 104 | `/// let epic_id = jit::test_utils::issue_id(0x4000_8000_0000_0000_0001_1234_5678` | keep | excluded | — |
| 105 | `/// let task_id = jit::test_utils::issue_id(0x4000_8000_0000_0000_0002_8765_4321` | keep | excluded | — |
| 106 | `/// let view = HierarchyNodeView {` | keep | excluded | — |
| 107 | `///     id: epic_id.clone(),` | keep | excluded | — |
| 108 | `///     short_id: epic_id.short_id().to_string(),` | keep | excluded | — |
| 109 | `///     title: "Auth epic".into(),` | keep | excluded | — |
| 110 | `///     type_name: Some("epic".into()),` | keep | excluded | — |
| 111 | `///     hierarchy: NodeHierarchy {` | keep | excluded | — |
| 112 | `///         parent: None,` | keep | excluded | — |
| 113 | `///         children: vec![task_id.clone()],` | keep | excluded | — |
| 114 | `///         cluster: Some(epic_id.clone()),` | keep | excluded | — |
| 115 | `///         rank: 1,` | keep | excluded | — |
| 116 | `///     },` | keep | excluded | — |
| 117 | `/// };` | keep | excluded | — |
| 118 | `/// let json = serde_json::to_value(&view).unwrap();` | keep | excluded | — |
| 119 | `` /// // `type_name` serializes under the `type` key. `` | keep | excluded | — |
| 120 | `/// assert_eq!(json["type"], "epic");` | keep | excluded | — |
| 121 | `/// // The resolution fields sit flat on the node.` | keep | excluded | — |
| 122 | `/// assert_eq!(json["children"][0], task_id.as_str());` | keep | excluded | — |
| 123 | `/// assert_eq!(json["cluster"], epic_id.as_str());` | keep | excluded | — |
| 124 | `/// assert_eq!(json["rank"], 1);` | keep | excluded | — |
| 125 | ```` /// ``` ```` | keep | excluded | — |
| 128 | `/// Full issue id.` | keep | excluded | — |
| 130 | `/// Short id (first 8 chars).` | keep | excluded | — |
| 132 | `/// Issue title.` | keep | excluded | — |
| 134 | `` /// The node's `type:` label value, if any. `` | keep | excluded | — |
| 137 | `/// DAG-resolved parent, children, cluster, and rank, flattened onto the nod` | keep | excluded | — |
| 142 | `` /// `count` is the number of entries in `nodes`. `root` echoes the optional root `` | delete | duplicate | domain/list_envelope.rs:46, commands/graph.rs:173 |
| 143 | `` /// id the view was scoped to (`null` for the whole repository). Each node `` | delete | duplicate | commands/graph.rs:173, commands/graph.rs:135 |
| 144 | `/// carries its DAG-resolved parent, children, cluster, and rank.` | delete | duplicate | commands/graph.rs:135 |
| 145 | `///` | delete | separator | restates |
| 146 | `/// # Examples` | keep | doctest | — |
| 147 | `///` | keep | doctest | — |
| 148 | ```` /// ``` ```` | keep | doctest | — |
| 149 | `/// use jit::graph::hierarchy::NodeHierarchy;` | keep | doctest | — |
| 150 | `/// use jit::commands::{GraphTreeResponse, HierarchyNodeView, TreeRoot};` | keep | doctest | — |
| 151 | `///` | keep | doctest | — |
| 152 | `/// let epic_id = jit::test_utils::issue_id(0x4000_8000_0000_0000_0001_1234_5678` | keep | doctest | — |
| 153 | `/// let task_id = jit::test_utils::issue_id(0x4000_8000_0000_0000_0002_8765_4321` | keep | doctest | — |
| 154 | `/// let response = GraphTreeResponse::with_extras(` | keep | doctest | — |
| 155 | `///     vec![HierarchyNodeView {` | keep | doctest | — |
| 156 | `///         id: task_id.clone(),` | keep | doctest | — |
| 157 | `///         short_id: task_id.short_id().to_string(),` | keep | doctest | — |
| 158 | `///         title: "A task".into(),` | keep | doctest | — |
| 159 | `///         type_name: Some("task".into()),` | keep | doctest | — |
| 160 | `///         hierarchy: NodeHierarchy {` | keep | doctest | — |
| 161 | `///             parent: Some(epic_id.clone()),` | keep | doctest | — |
| 162 | `///             children: vec![],` | keep | doctest | — |
| 163 | `///             cluster: Some(epic_id.clone()),` | keep | doctest | — |
| 164 | `///             rank: 0,` | keep | doctest | — |
| 165 | `///         },` | keep | doctest | — |
| 166 | `///     }],` | keep | doctest | — |
| 167 | `///     TreeRoot { root: None },` | keep | doctest | — |
| 168 | `/// );` | keep | doctest | — |
| 169 | `/// let json = serde_json::to_value(&response).unwrap();` | keep | doctest | — |
| 170 | `/// assert_eq!(json["count"], 1);` | keep | doctest | — |
| 171 | `/// assert_eq!(json["root"], serde_json::Value::Null);` | keep | doctest | — |
| 172 | `/// assert_eq!(json["nodes"][0]["parent"], epic_id.as_str());` | keep | doctest | — |
| 173 | ```` /// ``` ```` | keep | doctest | — |
| 176 | `` /// The scope of a [`GraphTreeResponse`]. `nodes` are ordered by ascending short `` | keep | excluded | — |
| 179 | `` /// The root id the tree was scoped to, or `null` for the whole repository. `` | keep | excluded | — |
| 183 | `` /// One reported membership-vs-DAG divergence, as rendered by `query divergence` `` | keep | excluded | — |
| 186 | `/// Full id of the issue carrying the unsupported membership label.` | keep | excluded | — |
| 188 | `/// Short id (first 8 chars).` | keep | excluded | — |
| 190 | `/// Issue title.` | keep | excluded | — |
| 192 | `` /// The full `namespace:value` membership label. `` | keep | excluded | — |
| 194 | `/// The label namespace.` | keep | excluded | — |
| 196 | `/// The label value.` | keep | excluded | — |
| 200 | `` /// Response for `query divergence` command. `` | delete | duplicate | commands/graph.rs:177 |
| 201 | `///` | delete | separator | restates |
| 202 | `` /// Each entry in `divergences` is a membership label whose claim the dependency `` | delete | duplicate | graph/hierarchy.rs:468 |
| 203 | `/// DAG does not back (the issue carries the label but is not in the closure of` | delete | duplicate | graph/hierarchy.rs:468 |
| 204 | `` /// the container that owns it), ordered by `(issue_id, label)`. `` | delete | duplicate | graph/hierarchy.rs:468, graph/hierarchy.rs:477 |
| 247 | `/// Returns preorder occurrences with parent indices` | delete | duplicate | commands/graph.rs:18, commands/graph.rs:44 |
| 248 | `/// and marks shared dependencies (diamonds in the DAG).` | delete | duplicate | commands/graph.rs:33, graph/mod.rs:713 |
| 249 | `///` | delete | separator | restates |
| 250 | `/// Every issue is loaded once up front; the unfolding itself` | keep | contract | — |
| 251 | `` /// ([`expand`](DependencyGraph::expand)) runs in memory over the graph. `` | keep | contract | — |
| 287 | `/// Show what depends on an issue with depth control.` | delete | restates signature | restates |
| 288 | `///` | delete | separator | restates |
| 289 | `` /// * `depth` - Maximum depth to traverse (1 = immediate, 0 = unlimited) `` | delete | duplicate | graph/mod.rs:382 |
| 294 | `` /// Walk the repository's dependency graph from `issue_id`, following edges  `` | delete | restates signature | restates |
| 295 | `` /// `direction` up to `depth` (0 = unlimited), and return the issues reached `` | delete | duplicate | graph/mod.rs:381 |
| 314 | `` /// Resolve the canonical hierarchy for `graph tree`, optionally scoped to a `` | delete | duplicate | commands/graph.rs:295, graph/hierarchy.rs:185 |
| 315 | `/// container's subtree.` | delete | duplicate | commands/graph.rs:296 |
| 316 | `///` | delete | separator | restates |
| 317 | `` /// With `root = None` every issue is included; with `root = Some(id)` the `` | keep | contract | — |
| 318 | `/// view is the root plus its transitive dependency closure (the DAG subtree` | keep | contract | — |
| 319 | `/// it contains). Each node still carries its repository-wide resolved` | keep | contract | — |
| 320 | `/// parent/children/cluster/rank — scoping filters which nodes are listed, n` | keep | contract | — |
| 321 | `` /// how they resolve — so a scoped node's `parent` may point at a container `` | keep | contract | — |
| 322 | `/// outside the subtree. Nodes are ordered by ascending short id. Membership` | keep through first period | contract | commands/graph.rs:300. Deleted text at commands/graph.rs:170 and graph/hierarchy.rs:178 |
| 323 | `/// follows the dependency DAG only (labels are advisory), via` | delete | duplicate | graph/hierarchy.rs:178 |
| 324 | `` /// [`resolve_hierarchy`](crate::graph::hierarchy::resolve_hierarchy). `` | delete | duplicate | graph/hierarchy.rs:178 |
| 325 | `///` | keep | doctest | — |
| 326 | `/// # Examples` | keep | doctest | — |
| 327 | `///` | keep | doctest | — |
| 328 | ```` /// ``` ```` | keep | doctest | — |
| 329 | `/// use jit::commands::CommandExecutor;` | keep | doctest | — |
| 330 | `/// use jit::domain::Priority;` | keep | doctest | — |
| 331 | `/// use jit::storage::discover_repository_layout;` | keep | doctest | — |
| 332 | `/// use jit::test_utils::setup_test_repo_with_taxonomy;` | keep | doctest | — |
| 333 | `///` | keep | doctest | — |
| 334 | `` /// // Resolution reads the hierarchy the repository's `config.toml` declare `` | keep | doctest | — |
| 335 | `/// let (repo, storage, taxonomy) = setup_test_repo_with_taxonomy().unwrap()` | keep | doctest | — |
| 336 | `/// let layout = discover_repository_layout(repo.path(), repo.path().join(".` | keep | doctest | — |
| 337 | `/// let executor = CommandExecutor::new(storage).with_layout(layout).unwrap(` | keep | doctest | — |
| 338 | `/// let new = \|title: &str, labels: Vec<String>\| {` | keep | doctest | — |
| 339 | `///     executor` | keep | doctest | — |
| 340 | `///         .issues().create_issue(title.into(), String::new(), Priority::No` | keep | doctest | — |
| 341 | `///             vec![], labels, None, None, None, false)` | keep | doctest | — |
| 342 | `///         .unwrap()` | keep | doctest | — |
| 343 | `///         .issue.id` | keep | doctest | — |
| 344 | `/// };` | keep | doctest | — |
| 345 | `///` | keep | doctest | — |
| 346 | `/// let epic = new("Epic", vec![format!("type:{}", taxonomy.type_at_level(2)` | keep | doctest | — |
| 347 | `/// let task = new("Task", vec![format!("type:{}", taxonomy.type_at_level(4)` | keep | doctest | — |
| 348 | `/// executor` | keep | doctest | — |
| 349 | `///     .graph()` | keep | doctest | — |
| 350 | `///     .add_dependencies(&epic, std::slice::from_ref(&task))` | keep | doctest | — |
| 351 | `///     .unwrap();` | keep | doctest | — |
| 352 | `///` | keep | doctest | — |
| 353 | `/// let response = executor.graph().resolve_hierarchy_tree(None).unwrap();` | keep | doctest | — |
| 354 | `/// assert_eq!(response.items.len(), 2);` | keep | doctest | — |
| 355 | `/// let epic_view = response.items.iter().find(\|n\| n.id == epic).unwrap();` | keep | doctest | — |
| 356 | `/// assert_eq!(epic_view.hierarchy.children, vec![task.clone()]);` | keep | doctest | — |
| 357 | `/// assert_eq!(epic_view.hierarchy.parent, None);` | keep | doctest | — |
| 358 | ```` /// ``` ```` | keep | doctest | — |
| 405 | `/// Report membership labels that disagree with DAG-resolved containment` | delete | duplicate | graph/hierarchy.rs:462 |
| 406 | `` /// (`query divergence`). `` | delete | duplicate | commands/graph.rs:177 |
| 407 | `///` | delete | separator | restates |
| 408 | `/// Thin orchestration over` | delete | implementation narration | restates |
| 409 | `` /// [`detect_membership_divergences`](crate::graph::hierarchy::detect_member `` | delete | implementation narration | restates |
| 410 | `/// loads every issue and the repo's type hierarchy, then projects each` | delete | implementation narration | restates |
| 411 | `/// divergence to the display shape (adding the issue's short id and title).` | delete | implementation narration | restates |
| 412 | `` /// The result is ordered by `(issue_id, label)`. `` | delete | duplicate | graph/hierarchy.rs:477 |
| 413 | `///` | delete | separator | restates |
| 414 | `/// # Examples` | keep | doctest | — |
| 415 | `///` | keep | doctest | — |
| 416 | ```` /// ``` ```` | keep | doctest | — |
| 417 | `/// use jit::commands::CommandExecutor;` | keep | doctest | — |
| 418 | `/// use jit::domain::Priority;` | keep | doctest | — |
| 419 | `/// use jit::storage::discover_repository_layout;` | keep | doctest | — |
| 420 | `/// use jit::test_utils::setup_test_repo_with_taxonomy;` | keep | doctest | — |
| 421 | `///` | keep | doctest | — |
| 422 | `/// let (repo, storage, taxonomy) = setup_test_repo_with_taxonomy().unwrap();` | keep | doctest | — |
| 423 | `/// let layout = discover_repository_layout(repo.path(), repo.path().join(".` | keep | doctest | — |
| 424 | `/// let executor = CommandExecutor::new(storage).with_layout(layout).unwrap(` | keep | doctest | — |
| 425 | `/// // An epic that contains nothing, plus a task that claims to belong to i` | keep | doctest | — |
| 426 | `/// let container_type = taxonomy.type_at_level(2);` | keep | doctest | — |
| 427 | `/// let leaf_type = taxonomy.type_at_level(4);` | keep | doctest | — |
| 428 | `/// let membership_namespace = taxonomy` | keep | doctest | — |
| 429 | `///     .label_associations` | keep | doctest | — |
| 430 | `///     .get(container_type)` | keep | doctest | — |
| 431 | `///     .expect("the test taxonomy declares container membership");` | keep | doctest | — |
| 432 | `/// let membership = format!("{membership_namespace}:auth");` | keep | doctest | — |
| 433 | `/// executor` | keep | doctest | — |
| 434 | `///     .issues().create_issue("Auth".into(), String::new(), Priority::Norma` | keep | doctest | — |
| 435 | `///         vec![format!("type:{container_type}"), membership.clone()], None` | keep | doctest | — |
| 436 | `///     .unwrap();` | keep | doctest | — |
| 437 | `/// executor` | keep | doctest | — |
| 438 | `///     .issues().create_issue("Stray".into(), String::new(), Priority::Norm` | keep | doctest | — |
| 439 | `///         vec![format!("type:{leaf_type}"), membership.clone()], None, Non` | keep | doctest | — |
| 440 | `///     .unwrap();` | keep | doctest | — |
| 441 | `///` | keep | doctest | — |
| 442 | `/// let report = executor.graph().detect_divergences().unwrap();` | keep | doctest | — |
| 443 | `/// assert_eq!(report.items.len(), 1);` | keep | doctest | — |
| 444 | `/// assert_eq!(report.items[0].label, membership);` | keep | doctest | — |
| 445 | ```` /// ``` ```` | keep | doctest | — |
| 456 | `/// Count unique dependencies by state.` | keep | contract | — |

## Part B

Old line numbers refer to `c99fc88ee`. The diff contains 52 removed comment rows, including the original text of the partially retained line 336.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 13 | `` /// Collection key of [`GraphDepsTreeResponse`]. `` | restates |
| 15 | `` /// Collection key of [`GraphTreeResponse`]. `` | restates |
| 17 | `` /// Collection key of [`DivergenceResponse`]. `` | restates |
| 52 | `/// Create from MinimalIssue` | restates |
| 69 | `` /// Response for `graph deps` in tree preorder. `` | home commands/graph.rs:18 |
| 70 | `///` | restates |
| 146 | `` /// Response for `graph tree` command. `` | restates |
| 147 | `///` | restates |
| 148 | `` /// `count` is the number of entries in `nodes`. `root` echoes the optional root `` | home domain/list_envelope.rs:46, commands/graph.rs:173 |
| 149 | `` /// id the view was scoped to (`null` for the whole repository). Each node `` | home commands/graph.rs:173, commands/graph.rs:135 |
| 150 | `/// carries its DAG-resolved parent, children, cluster, and rank.` | home commands/graph.rs:135 |
| 151 | `///` | restates |
| 206 | `` /// Response for `query divergence` command. `` | home commands/graph.rs:177 |
| 207 | `///` | restates |
| 208 | `` /// Each entry in `divergences` is a membership label whose claim the dependency `` | home graph/hierarchy.rs:468 |
| 209 | `/// DAG does not back (the issue carries the label but is not in the closure of` | home graph/hierarchy.rs:468 |
| 210 | `` /// the container that owns it), ordered by `(issue_id, label)`. `` | home graph/hierarchy.rs:468, graph/hierarchy.rs:477 |
| 242 | `` /// Graph and dependency operations of a [`CommandExecutor`]. `` | restates |
| 248 | `/// The graph family.` | restates |
| 255 | `/// Build a dependency tree with specified depth` | restates |
| 256 | `///` | restates |
| 257 | `/// Returns preorder occurrences with parent indices` | home commands/graph.rs:18, commands/graph.rs:44 |
| 258 | `/// and marks shared dependencies (diamonds in the DAG).` | home commands/graph.rs:33, graph/mod.rs:713 |
| 259 | `///` | restates |
| 274 | `// An issue occurring along several paths is a diamond in the DAG.` | home graph/mod.rs:713 |
| 298 | `/// Show what depends on an issue with depth control.` | restates |
| 299 | `///` | restates |
| 300 | `/// # Arguments` | restates |
| 301 | `///` | restates |
| 302 | `` /// * `issue_id` - Issue ID to show dependents for `` | restates |
| 303 | `` /// * `depth` - Maximum depth to traverse (1 = immediate, 0 = unlimited) `` | home graph/mod.rs:382 |
| 308 | `` /// Walk the repository's dependency graph from `issue_id`, following edges  `` | restates |
| 309 | `` /// `direction` up to `depth` (0 = unlimited), and return the issues reached `` | home graph/mod.rs:381 |
| 328 | `` /// Resolve the canonical hierarchy for `graph tree`, optionally scoped to a `` | home commands/graph.rs:295, graph/hierarchy.rs:185 |
| 329 | `/// container's subtree.` | home commands/graph.rs:296 |
| 330 | `///` | restates |
| 336 | `/// outside the subtree. Nodes are ordered by ascending short id. Membership` | home commands/graph.rs:300, commands/graph.rs:170, graph/hierarchy.rs:178 |
| 337 | `/// follows the dependency DAG only (labels are advisory), via` | home graph/hierarchy.rs:178 |
| 338 | `` /// [`resolve_hierarchy`](crate::graph::hierarchy::resolve_hierarchy). `` | home graph/hierarchy.rs:178 |
| 387 | `// When scoped to a root, keep the root plus its transitive dependency` | home commands/graph.rs:295 |
| 388 | `// closure (the DAG subtree it contains). Resolution itself stays` | home commands/graph.rs:296 |
| 389 | `// repository-wide; only the listed node set is filtered.` | home commands/graph.rs:297 |
| 422 | `/// Report membership labels that disagree with DAG-resolved containment` | home graph/hierarchy.rs:462 |
| 423 | `` /// (`query divergence`). `` | home commands/graph.rs:177 |
| 424 | `///` | restates |
| 425 | `/// Thin orchestration over` | restates |
| 426 | `` /// [`detect_membership_divergences`](crate::graph::hierarchy::detect_member `` | restates |
| 427 | `/// loads every issue and the repo's type hierarchy, then projects each` | restates |
| 428 | `/// divergence to the display shape (adding the issue's short id and title).` | restates |
| 429 | `` /// The result is ordered by `(issue_id, label)`. `` | home graph/hierarchy.rs:477 |
| 430 | `///` | restates |
| 557 | `// Same ID appearing as both a direct and nested dep should count once.` | restates |

## Edits

Only graph.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-graph/crates/jit/src/commands/graph.rs`) changed. `git diff --check` passed. Byte comparison verified the code, whitespace outside comments, six schema-derived items and their docs, four doctests, and `jit:45a140ae`. Build, test, and runtime schema checks remain with the lead.

```text
deleted L65
deleted L66
deleted L142
deleted L143
deleted L144
deleted L145
deleted L200
deleted L201
deleted L202
deleted L203
deleted L204
deleted L247
deleted L248
deleted L249
deleted L287
deleted L288
deleted L289
deleted L294
deleted L295
deleted L314
deleted L315
deleted L316
deleted L322 after “outside the subtree.”
deleted L323
deleted L324
deleted L405
deleted L406
deleted L407
deleted L408
deleted L409
deleted L410
deleted L411
deleted L412
deleted L413
kept: 176, deleted: 33, restored: 0
```

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
