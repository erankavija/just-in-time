# crates/jit/src/graph/hierarchy.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

The `line` column uses the file at dispatch. The `home` column refers to the edited file or to `graph/mod.rs`. The fixed overview, fixed resolver rustdoc, and schema-protected `NodeHierarchy` rustdoc were verified byte-for-byte.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! Canonical hierarchy resolution over the dependency DAG. Each node's `parent` | keep | orientation | — |
| 2 | //! nearest dominating container, `children` is the inverse of `parent`, `cluste | keep | orientation | — |
| 3 | //! topmost container of its parent chain, and `rank` is its longest dependency | keep | orientation | — |
| 4 | //! sink. [`resolve_hierarchy`] states the full rules and edge cases. | keep | orientation | — |
| 14 | /// A [`GraphNode`] with a *type name*, the value of its `type:` label, which | delete | Type-label interpretation duplicated | hierarchy.rs:15 |
| 15 | /// the [`HierarchyConfig`] maps to a level. | delete | Configured levels documented by resolver | hierarchy.rs:197 |
| 17 | /// The value of this node's `type:` label (e.g. `"epic"`), or `None` when i | keep | contract | — |
| 18 | /// carries no type label. | keep | contract | — |
| 28 | /// The resolved hierarchy facts for one node. | keep | contract | — |
| 29 | /// | keep | contract | — |
| 30 | /// See the [module docs]\(self) for how each field is derived from the DAG. | keep | contract | — |
| 31 | /// | keep | contract | — |
| 32 | /// This type is the **single serialization path** for resolved hierarchy: every | keep | contract | — |
| 33 | /// surface that publishes a node's parent/children/cluster/rank flattens this | keep | contract | — |
| 34 | /// struct into its own node shape (`graph tree` and the server's `GET /graph`), | keep | contract | — |
| 35 | /// apart. [`Default`] is the resolution of a node absent from the input: a root | keep | contract | — |
| 36 | /// orphan sink. | keep | contract | — |
| 39 | /// The nearest dominating container's id, or `None` for a root node. | keep | excluded | — |
| 42 | /// Ids of nodes whose resolved `parent` is this node, sorted ascending. | keep | excluded | — |
| 45 | /// The strategic root container's id, or `None` for an orphan leaf. | keep | excluded | — |
| 48 | /// Longest dependency-path length from this node to an in-set sink. | keep | excluded | — |
| 63 | /// The resolved hierarchy for a whole set of nodes. | delete | Type name restated | restates |
| 64 | /// | delete | Separator for removed text | restates |
| 65 | /// Every input node has an entry (roots and orphans included). Look facts up by | delete | Coverage duplicated and lookup narrated | hierarchy.rs:209 |
| 66 | /// id through the accessors; the map is keyed by node id. | delete | Map and accessors restated | restates |
| 83 | /// The full [`NodeHierarchy`] for `id`, if the node was in the input. | keep | contract | — |
| 88 | /// The nearest dominating container's id for `id`, or `None` when the node | keep | contract | — |
| 89 | /// is a root (or absent). | keep | contract | — |
| 94 | /// The ids of `id`'s resolved children (empty when it has none, or is absen | keep | contract | — |
| 102 | /// The strategic root container's id for `id`, or `None` for an orphan leaf | keep | contract | — |
| 103 | /// (or absent node). | keep | contract | — |
| 108 | /// The longest-path rank for `id`, or `None` when the node is absent. | keep | contract | — |
| 125 | /// The DAG-authoritative containment membership of `root`: `root` itself | keep | contract | — |
| 126 | /// plus every node reachable by descending resolved [`children`](Self::chil | keep | contract | — |
| 127 | /// edges (its whole subtree, at any depth). | keep | contract | — |
| 128 | /// | keep | contract | — |
| 129 | /// This is containment membership, not the raw dependency closure: it | keep | contract | — |
| 130 | /// follows the resolved parent/child relation, so a dependency that points | keep | contract | — |
| 131 | /// into another container's subtree is *not* pulled in (that edge crosses | keep | contract | — |
| 132 | /// the membership boundary). An unknown `root` yields an empty vector. | keep | contract | — |
| 155 | /// Resolve the canonical hierarchy for `nodes` using the dependency DAG. | keep | contract | — |
| 156 | /// | keep | contract | — |
| 157 | /// The input edge set is transitively reduced first, so the result depends only | keep | contract | — |
| 158 | /// on the node ids, the *reachability relation* their edges induce, and their | keep | contract | — |
| 159 | /// configured type levels. Pure and deterministic; membership labels are not | keep | contract | — |
| 160 | /// consulted and the input is left untouched. | keep | contract | — |
| 161 | /// | keep | contract | — |
| 162 | /// # Errors | keep | contract | — |
| 163 | /// | keep | contract | — |
| 164 | /// [`GraphError::CycleDetected`] with the detector's cycle path when the | keep | contract | — |
| 165 | /// in-set edges are cyclic. | keep | contract | — |
| 166 | /// | keep | contract | — |
| 167 | /// # The DAG is authoritative; membership labels are advisory | keep | contract | — |
| 168 | /// | keep | contract | — |
| 169 | /// Containment in JIT can be read two ways, and they can disagree: | keep | contract | — |
| 170 | /// | keep | contract | — |
| 171 | /// 1. **The dependency DAG** — a container issue *depends on* the work it | keep | contract | — |
| 172 | ///    contains (an epic depends on its stories/tasks, a milestone on its epics) | keep | contract | — |
| 173 | ///    Following a container's outgoing dependency edges into more-tactical node | keep | contract | — |
| 174 | ///    yields its contents. | keep | contract | — |
| 175 | /// 2. **Membership labels** — an advisory grouping tag (`epic:auth`, | keep | contract | — |
| 176 | ///    `milestone:v1.0`) an issue carries to say "I belong to this group". | keep | contract | — |
| 177 | /// | keep | contract | — |
| 178 | /// This module resolves hierarchy **exclusively from the dependency DAG**. The | keep | contract | — |
| 179 | /// dependency graph is the single source of truth for parent, children, cluster | keep | contract | — |
| 180 | /// and rank; membership labels are never consulted here. Where a label claims a | keep | contract | — |
| 181 | /// membership the DAG does not back, that disagreement is *reported* (see | keep | contract | — |
| 182 | /// [`detect_membership_divergences`]) rather than silently reconciled — the lab | keep | contract | — |
| 183 | /// does not change the resolved hierarchy. | keep | contract | — |
| 184 | /// | keep | contract | — |
| 185 | /// The core library holds the one canonical resolver; the CLI, the web UI, and | keep | contract | — |
| 186 | /// exports all project its result. | keep | contract | — |
| 187 | /// | keep | contract | — |
| 188 | /// # Resolution is defined on the transitively-reduced graph | keep | contract | — |
| 189 | /// | keep | contract | — |
| 190 | /// [`resolve_hierarchy`] reduces the input edge set before resolving, so every | keep | contract | — |
| 191 | /// resolved fact is a function of the **reachability relation** alone. Two edge | keep | contract | — |
| 192 | /// sets with the same reachability, a graph and any transitively-redundant | keep | contract | — |
| 193 | /// superset of it, resolve identically. This decouples resolution from edge | keep | contract | — |
| 194 | /// hygiene: `jit dep add` removes the redundancy its edges cause and | keep | contract | — |
| 195 | /// `jit validate --fix` removes any other redundant edge in storage, and whethe | keep | contract | — |
| 196 | /// either has run yet cannot move a node's parent. | keep | contract | — |
| 197 | /// | keep | contract | — |
| 198 | /// The reduction is internal. A caller's stored `dependencies` are read, never | keep | contract | — |
| 199 | /// rewritten. | keep | contract | — |
| 200 | /// | keep | contract | — |
| 201 | /// # What "container" means | keep | contract | — |
| 202 | /// | keep | contract | — |
| 203 | /// Container-ness comes from the configured [type hierarchy | keep | contract | — |
| 204 | /// levels](crate::domain::type_taxonomy::HierarchyConfig), never from label nam | keep | contract | — |
| 205 | /// (@/inv/domain-agnostic). A type is a **container** iff its level is strictly | keep | contract | — |
| 206 | /// less than the deepest (leaf) configured level. Under a declared | keep | contract | — |
| 207 | /// `milestone=1, epic=2, story=3, task=4`, the leaf level is `4`, so | keep | contract | — |
| 208 | /// `milestone`, `epic`, and `story` are containers and `task` is a leaf. Nodes | keep | contract | — |
| 209 | /// whose type is unknown to the config (or that carry no `type:` label) have no | keep | contract | — |
| 210 | /// level and are treated as leaves, so a repository declaring no hierarchy | keep | contract | — |
| 211 | /// resolves every node as a leaf with no container. | keep | contract | — |
| 212 | /// | keep | contract | — |
| 213 | /// # Resolution rules | keep | contract | — |
| 214 | /// | keep | contract | — |
| 215 | /// For every node the resolver produces a [`NodeHierarchy`]: | keep | contract | — |
| 216 | /// | keep | contract | — |
| 217 | /// - **parent** — the *nearest dominating container*: among all containers whos | keep | contract | — |
| 218 | ///   dependency closure includes the node, the one that most directly contains | keep | contract | — |
| 219 | ///   it. Containment descends the type hierarchy — a container contains only | keep | contract | — |
| 220 | ///   nodes at a strictly deeper level (plus level-less leaves), so a dependency | keep | contract | — |
| 221 | ///   into a same- or higher-tier node (an epic that depends on a milestone to | keep | contract | — |
| 222 | ///   sequence its work after the release) is *not* containment: it bounds the | keep | contract | — |
| 223 | ///   closure, and the higher-tier node keeps its own parent rather than nesting | keep | contract | — |
| 224 | ///   under the depender. Directness is read off the reduced graph, where a | keep | contract | — |
| 225 | ///   **direct** edge is an | keep | contract | — |
| 226 | ///   irreducible one: the container reaches the node by no other route. Such an | keep | contract | — |
| 227 | ///   edge outranks a container that reaches the node through intermediate nodes | keep | contract | — |
| 228 | ///   so a task stays under the epic that solely owns it even when a deeper | keep | contract | — |
| 229 | ///   container elsewhere reaches it via a cross edge. A redundant direct edge i | keep | contract | — |
| 230 | ///   gone by then and confers no claim. Among equally-direct candidates the | keep | contract | — |
| 231 | ///   deepest level wins, then the fewest hops from container to node, then the | keep | contract | — |
| 232 | ///   lexicographically smallest container id. | keep | contract | — |
| 233 | /// - **children** — the inverse of `parent`: the nodes whose resolved parent is | keep | contract | — |
| 234 | ///   this node, sorted by id. A node that is a direct dependency of a container | keep | contract | — |
| 235 | ///   but resolves to a *nearer* container is that nearer container's child, so | keep | contract | — |
| 236 | ///   `parent`/`children` always form a consistent forest. | keep | contract | — |
| 237 | /// - **cluster** — the strategic root of the node's parent chain: follow `paren | keep | contract | — |
| 238 | ///   pointers upward to the topmost container. A leaf with no container ancesto | keep | contract | — |
| 239 | ///   has no cluster (`None`); a root container is its own cluster. | keep | contract | — |
| 240 | /// - **rank** — the longest dependency path length from the node to a sink (a | keep | contract | — |
| 241 | ///   node with no in-set dependencies), which the reduction leaves unchanged. | keep | contract | — |
| 242 | ///   Sinks have rank `0`. Used as a stable layout depth. | keep | contract | — |
| 243 | /// | keep | contract | — |
| 244 | /// ## Defined edge cases | keep | contract | — |
| 245 | /// | keep | contract | — |
| 246 | /// - **Root nodes** (no container ancestor): `parent = None`. A root *container | keep | contract | — |
| 247 | ///   is its own `cluster`; a root *leaf* has `cluster = None` (an orphan). | keep | contract | — |
| 248 | /// - **Multi-parent / diamond containment** (two containers both contain a node | keep | contract | — |
| 249 | ///   exactly one is chosen as the canonical `parent` by the deterministic tie | keep | contract | — |
| 250 | ///   break above (deepest level, then fewest hops, then smallest id); the node | keep | contract | — |
| 251 | ///   appears under only that one container's `children`. | keep | contract | — |
| 252 | /// - **Cyclic input** has no hierarchy: resolution fails with the cycle the | keep | contract | — |
| 253 | ///   detector reports. | keep | contract | — |
| 254 | /// - **Rejected / archived containers**: resolution is purely structural and | keep | contract | — |
| 255 | ///   does **not** consult issue state. A rejected or archived container still | keep | contract | — |
| 256 | ///   contains its DAG descendants; consumers that want to hide such subtrees | keep | contract | — |
| 257 | ///   filter by state themselves. | keep | contract | — |
| 258 | /// | keep | contract | — |
| 259 | /// ## Deliberate divergence from the web UI's clustering | keep | contract | — |
| 260 | /// | keep | contract | — |
| 261 | /// The web UI, for display, clusters on the declared strategic type with the | keep | contract | — |
| 262 | /// greatest level among the types present in the graph, so more strategic types | keep | contract | — |
| 263 | /// stay visible nodes rather than containers. The canonical core instead treats | keep | contract | — |
| 264 | /// **every** non-leaf level as a container, so a node clusters to the strategic | keep | contract | — |
| 265 | /// root of its parent chain. The DAG-authoritative rule wins; the UI's choice i | keep | contract | — |
| 266 | /// a presentation concern layered on top. | keep | contract | — |
| 267 | /// | keep | contract | — |
| 268 | /// # Examples | keep | doctest | — |
| 269 | /// | keep | doctest | — |
| 270 | /// \`\`\` | keep | doctest | — |
| 271 | /// use jit::domain::Issue; | keep | doctest | — |
| 272 | /// use jit::graph::hierarchy::resolve_hierarchy; | keep | doctest | — |
| 273 | /// use jit::test_utils::issue_id; | keep | doctest | — |
| 274 | /// use jit::domain::type_taxonomy::HierarchyConfig; | keep | doctest | — |
| 275 | /// | keep | doctest | — |
| 276 | /// // milestone → epic → task (each container depends on what it contains) | keep | doctest | — |
| 277 | /// let mut milestone = Issue::draft(issue_id(56), "Release".into(), String::new | keep | doctest | — |
| 278 | /// milestone.labels = vec!["type:milestone".into()]; | keep | doctest | — |
| 279 | /// let mut epic = Issue::draft(issue_id(57), "Auth".into(), String::new()); | keep | doctest | — |
| 280 | /// epic.labels = vec!["type:epic".into()]; | keep | doctest | — |
| 281 | /// let mut task = Issue::draft(issue_id(58), "Login".into(), String::new()); | keep | doctest | — |
| 282 | /// task.labels = vec!["type:task".into()]; | keep | doctest | — |
| 283 | /// | keep | doctest | — |
| 284 | /// milestone.dependencies = vec![epic.id.clone()]; | keep | doctest | — |
| 285 | /// epic.dependencies = vec![task.id.clone()]; | keep | doctest | — |
| 286 | /// | keep | doctest | — |
| 287 | /// // Whatever `[type_hierarchy]` declares; here three levels. | keep | doctest | — |
| 288 | /// let config = HierarchyConfig::new( | keep | doctest | — |
| 289 | ///     std::collections::HashMap::from([ | keep | doctest | — |
| 290 | ///         ("milestone".to_string(), 1), | keep | doctest | — |
| 291 | ///         ("epic".to_string(), 2), | keep | doctest | — |
| 292 | ///         ("task".to_string(), 3), | keep | doctest | — |
| 293 | ///     ]), | keep | doctest | — |
| 294 | ///     std::collections::HashMap::new(), | keep | doctest | — |
| 295 | /// ) | keep | doctest | — |
| 296 | /// .unwrap(); | keep | doctest | — |
| 297 | /// let nodes = [&milestone, &epic, &task]; | keep | doctest | — |
| 298 | /// let resolution = resolve_hierarchy(&nodes, &config).unwrap(); | keep | doctest | — |
| 299 | /// | keep | doctest | — |
| 300 | /// // The task's nearest container is the epic, not the milestone. | keep | doctest | — |
| 301 | /// assert_eq!(resolution.parent(&task.id), Some(&epic.id)); | keep | doctest | — |
| 302 | /// assert_eq!(resolution.parent(&epic.id), Some(&milestone.id)); | keep | doctest | — |
| 303 | /// assert_eq!(resolution.parent(&milestone.id), None); | keep | doctest | — |
| 304 | /// | keep | doctest | — |
| 305 | /// // The whole chain clusters to the strategic root (the milestone). | keep | doctest | — |
| 306 | /// assert_eq!(resolution.cluster(&task.id), Some(&milestone.id)); | keep | doctest | — |
| 307 | /// \`\`\` | keep | doctest | — |
| 324 | // The container level of `id`, i.e. `Some(level)` only when the node is a | delete | Container criterion duplicated | hierarchy.rs:199 |
| 325 | // container (its level is strictly above a leaf). Returning the level and t | delete | Container criterion duplicated, lookup narrated | hierarchy.rs:199 |
| 326 | // container-ness together lets the loop below extract the level with no | delete | Lookup narrated | restates |
| 327 | // fallible re-lookup — the "container has a level" fact is proven by the | delete | Pattern match restated | restates |
| 328 | // `Some` rather than asserted with a panic. | delete | Pattern match and hypothetical implementation | restates |
| 383 | break; // defensive: never loop on malformed data | keep | rationale | — |
| 410 | /// The transitive reduction of the in-set dependency edges, keyed by node id. | delete | Helper name and map construction restated | restates |
| 411 | /// | delete | Separator for removed text | restates |
| 412 | /// Computed once per resolution, so the parent search reads this map rather | delete | Single call and map use narrated | restates |
| 413 | /// than recomputing a reduction per node. Edges to ids absent from `nodes` are | delete | In-set edge rule duplicated | graph/mod.rs:635 |
| 414 | /// dropped: the reduction is taken over the subgraph the caller supplied. | delete | In-set edge rule duplicated | graph/mod.rs:635 |
| 433 | /// Whether parent candidate `a` beats `b`, both drawn from the reduced graph. | delete | Helper name restated, reduced graph documented | hierarchy.rs:218 |
| 434 | /// | delete | Separator for removed text | restates |
| 435 | /// A **direct** edge (distance 1) there is an irreducible containment claim: th | delete | Direct-edge rule duplicated | hierarchy.rs:218 |
| 436 | /// container reaches the node by no other route. It outranks a container that | delete | Direct-edge rule duplicated | hierarchy.rs:220 |
| 437 | /// reaches the node through intermediate nodes, whatever their levels. Among | delete | Direct-edge precedence duplicated | hierarchy.rs:221 |
| 438 | /// equally-direct candidates: deeper level, then fewer hops, then smaller id. | delete | Tie-break duplicated | hierarchy.rs:224 |
| 444 | /// A membership label whose claim the dependency DAG does not back. | delete | Divergence definition duplicated | hierarchy.rs:435 |
| 445 | /// | delete | Separator for removed text | restates |
| 446 | /// Produced by [`detect_membership_divergences`]. The issue carries a membershi | keep | contract | Deleted sentence at hierarchy.rs:433 |
| 447 | /// label `namespace:value`, and a container that owns that label exists, but th | delete | Anchor rule duplicated | hierarchy.rs:433 |
| 448 | /// issue is **not** in that container's dependency closure — so the label says | delete | Divergence condition duplicated | hierarchy.rs:435 |
| 449 | /// "member" while the authoritative DAG says "not a member". | delete | Divergence condition duplicated | hierarchy.rs:435 |
| 452 | /// The id of the issue carrying the unsupported membership label. | delete | Field restated | restates |
| 454 | /// The full `namespace:value` label (e.g. `"epic:auth"`). | delete | Label format and example duplicated | hierarchy.rs:433 |
| 456 | /// The label namespace (e.g. `"epic"`). | delete | Field restated | restates |
| 458 | /// The label value (e.g. `"auth"`). | delete | Field restated | restates |
| 462 | /// Report membership labels that disagree with DAG-resolved containment. | delete | Divergence condition duplicated | hierarchy.rs:435 |
| 463 | /// | delete | Separator for removed text | restates |
| 464 | /// For each configured membership namespace (from | keep | contract | — |
| 465 | /// [`label_associations`](crate::domain::type_taxonomy::HierarchyConfig::member | keep | contract | — |
| 466 | /// the *anchor* of a label `ns:val` is the container issue whose type maps to | keep | contract | — |
| 467 | /// `ns` and that carries `ns:val` (e.g. the `type:epic` issue labeled | keep | contract | — |
| 468 | /// `epic:auth`). An issue that carries `ns:val` but does not sit in any such | keep | contract | — |
| 469 | /// anchor's dependency closure is reported as a divergence. | keep | contract | — |
| 470 | /// | keep | contract | — |
| 471 | /// Only the label-claims-membership-but-DAG-disagrees direction is flagged. The | keep | contract | Deleted sentence at hierarchy.rs:435 |
| 472 | /// reverse (a DAG descendant that does not repeat its container's label) is | keep | contract | — |
| 473 | /// **not** a divergence: labels are advisory, and children normally rely on the | keep | contract | — |
| 474 | /// DAG rather than re-declaring the label. A label with no anchor at all is lef | keep | contract | — |
| 475 | /// to the membership-reference validation, not reported here. | keep | contract | — |
| 476 | /// | keep | contract | — |
| 477 | /// The result is sorted by `(issue_id, label)` for deterministic reporting. | keep | contract | — |
| 559 | /// A minimal [`HierarchyNode`] double so resolution can be tested without | delete | Test double restated | restates |
| 560 | /// building full issues. | delete | Test double restated | restates |
| 701 | // Two initiatives; the shared action resolves to exactly one container | delete | Fixture and assertions narrated | restates |
| 702 | // smaller id wins the tie), so it is a member of `e1` only. The other | delete | Tie-break repeated and assertion narrated | hierarchy.rs:224 |
| 703 | // initiative's closure must not reach across the boundary into it. | delete | Test name and assertion restated | restates |
| 750 | // The initiative reaches `t1` twice: directly, and through its delivera | delete | Fixture narrated | restates |
| 751 | // (fe → fs → t2 → t1). The direct edge is transitively redundant, so | delete | Fixture and redundancy rule repeated | hierarchy.rs:223 |
| 752 | // resolution ignores it and the deliverable keeps `t1`. | delete | Test name and assertion restated | restates |
| 838 | // Resolution operates on Issues, so build them here. | delete | Fixture creation narrated | restates |
| 934 | /// A minimal [`HierarchyNode`] for generated graphs. | delete | Test double restated | restates |
| 973 | /// Ids `start` transitively depends on (excluding `start`). | delete | Closure contract duplicated | graph/mod.rs:583 |
| 997 | /// Resolution never panics on arbitrary acyclic input, and each resolve | delete | Test setup and assertions narrated | restates |
| 998 | /// fact satisfies its definition: every parent is a container that | delete | Property assertions narrated | restates |
| 999 | /// transitively depends on the node; children invert parent; and rank | delete | Property assertions narrated | restates |
| 1000 | /// is the graph's dependency rank. | delete | Property assertion narrated | restates |
| 1051 | /// Resolution is invariant under transitively-redundant edges: adding a | delete | Reachability rule duplicated | hierarchy.rs:184 |
| 1052 | /// subset of the closure edges leaves the reachability relation untouch | delete | Reachability rule duplicated | hierarchy.rs:184 |
| 1053 | /// so every resolved fact is unchanged. This is the canonicalization | delete | Reachability rule duplicated | hierarchy.rs:184 |
| 1054 | /// property — resolution is defined on the transitive reduction. | delete | Reduced-graph rule duplicated | hierarchy.rs:182 |
| 1101 | /// Resolution is invariant under input reordering: the tie-break is by | delete | Property and tie-break repeated | hierarchy.rs:225 |
| 1102 | /// node id, not vector position, so a reversed input yields identical | delete | Tie-break and test setup repeated | hierarchy.rs:225 |
| 1103 | /// facts for every node. | delete | Assertion restated | restates |

## Part B

The `old line` column uses `c99fc88ee`. The homes use final line numbers. The two restored lines are recorded under Edits because they no longer appear as deletions in the diff.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 1 | //! Canonical hierarchy resolution over the dependency DAG. | home hierarchy.rs:1 |
| 2 | //! | home hierarchy.rs:160 |
| 3 | //! # The DAG is authoritative; membership labels are advisory | home hierarchy.rs:161 |
| 4 | //! | home hierarchy.rs:162 |
| 5 | //! Containment in JIT can be read two ways, and they can disagree: | home hierarchy.rs:163 |
| 6 | //! | home hierarchy.rs:164 |
| 7 | //! 1. **The dependency DAG** — a container issue *depends on* the work it | home hierarchy.rs:165 |
| 8 | //!    contains (an epic depends on its stories/tasks, a milestone on its epics) | home hierarchy.rs:166 |
| 9 | //!    Following a container's outgoing dependency edges into more-tactical node | home hierarchy.rs:167 |
| 10 | //!    yields its contents. | home hierarchy.rs:168 |
| 11 | //! 2. **Membership labels** — an advisory grouping tag (`epic:auth`, | home hierarchy.rs:169 |
| 12 | //!    `milestone:v1.0`) an issue carries to say "I belong to this group". | home hierarchy.rs:170 |
| 13 | //! | home hierarchy.rs:171 |
| 14 | //! This module resolves hierarchy **exclusively from the dependency DAG**. The | home hierarchy.rs:172 |
| 15 | //! dependency graph is the single source of truth for parent, children, cluster | home hierarchy.rs:173 |
| 16 | //! and rank; membership labels are never consulted here. Where a label claims a | home hierarchy.rs:174 |
| 17 | //! membership the DAG does not back, that disagreement is *reported* (see | home hierarchy.rs:175 |
| 18 | //! [`detect_membership_divergences`]) rather than silently reconciled — the lab | home hierarchy.rs:176 |
| 19 | //! does not change the resolved hierarchy. | home hierarchy.rs:177 |
| 20 | //! | home hierarchy.rs:178 |
| 21 | //! The core library holds the one canonical resolver; the CLI, the web UI, and | home hierarchy.rs:179 |
| 22 | //! exports all project its result. | home hierarchy.rs:180 |
| 23 | //! | home hierarchy.rs:181 |
| 24 | //! # Resolution is defined on the transitively-reduced graph | home hierarchy.rs:182 |
| 25 | //! | home hierarchy.rs:183 |
| 26 | //! [`resolve_hierarchy`] reduces the input edge set before resolving, so every | home hierarchy.rs:184 |
| 27 | //! resolved fact is a function of the **reachability relation** alone. Two edge | home hierarchy.rs:185 |
| 28 | //! sets with the same reachability, a graph and any transitively-redundant | home hierarchy.rs:186 |
| 29 | //! superset of it, resolve identically. This decouples resolution from edge | home hierarchy.rs:187 |
| 30 | //! hygiene: `jit dep add` removes the redundancy its edges cause and | home hierarchy.rs:188 |
| 31 | //! `jit validate --fix` removes any other redundant edge in storage, and whethe | home hierarchy.rs:189 |
| 32 | //! either has run yet cannot move a node's parent. | home hierarchy.rs:190 |
| 33 | //! | home hierarchy.rs:191 |
| 34 | //! The reduction is internal. A caller's stored `dependencies` are read, never | home hierarchy.rs:192 |
| 35 | //! rewritten. | home hierarchy.rs:193 |
| 36 | //! | home hierarchy.rs:194 |
| 37 | //! # What "container" means | home hierarchy.rs:195 |
| 38 | //! | home hierarchy.rs:196 |
| 39 | //! Container-ness comes from the configured [type hierarchy | home hierarchy.rs:197 |
| 40 | //! levels](crate::domain::type_taxonomy::HierarchyConfig), never from label nam | home hierarchy.rs:198 |
| 41 | //! (@/inv/domain-agnostic). A type is a **container** iff its level is strictly | home hierarchy.rs:199 |
| 42 | //! less than the deepest (leaf) configured level. Under a declared | home hierarchy.rs:200 |
| 43 | //! `milestone=1, epic=2, story=3, task=4`, the leaf level is `4`, so | home hierarchy.rs:201 |
| 44 | //! `milestone`, `epic`, and `story` are containers and `task` is a leaf. Nodes | home hierarchy.rs:202 |
| 45 | //! whose type is unknown to the config (or that carry no `type:` label) have no | home hierarchy.rs:203 |
| 46 | //! level and are treated as leaves, so a repository declaring no hierarchy | home hierarchy.rs:204 |
| 47 | //! resolves every node as a leaf with no container. | home hierarchy.rs:205 |
| 48 | //! | home hierarchy.rs:206 |
| 49 | //! # Resolution rules | home hierarchy.rs:207 |
| 50 | //! | home hierarchy.rs:208 |
| 51 | //! For every node the resolver produces a [`NodeHierarchy`]: | home hierarchy.rs:209 |
| 52 | //! | home hierarchy.rs:210 |
| 53 | //! - **parent** — the *nearest dominating container*: among all containers whos | home hierarchy.rs:211 |
| 54 | //!   dependency closure includes the node, the one that most directly contains | home hierarchy.rs:212 |
| 55 | //!   it. Containment descends the type hierarchy — a container contains only | home hierarchy.rs:213 |
| 56 | //!   nodes at a strictly deeper level (plus level-less leaves), so a dependency | home hierarchy.rs:214 |
| 57 | //!   into a same- or higher-tier node (an epic that depends on a milestone to | home hierarchy.rs:215 |
| 58 | //!   sequence its work after the release) is *not* containment: it bounds the | home hierarchy.rs:216 |
| 59 | //!   closure, and the higher-tier node keeps its own parent rather than nesting | home hierarchy.rs:217 |
| 60 | //!   under the depender. Directness is read off the reduced graph, where a | home hierarchy.rs:218 |
| 61 | //!   **direct** edge is an | home hierarchy.rs:219 |
| 62 | //!   irreducible one: the container reaches the node by no other route. Such an | home hierarchy.rs:220 |
| 63 | //!   edge outranks a container that reaches the node through intermediate nodes | home hierarchy.rs:221 |
| 64 | //!   so a task stays under the epic that solely owns it even when a deeper | home hierarchy.rs:222 |
| 65 | //!   container elsewhere reaches it via a cross edge. A redundant direct edge i | home hierarchy.rs:223 |
| 66 | //!   gone by then and confers no claim. Among equally-direct candidates the | home hierarchy.rs:224 |
| 67 | //!   deepest level wins, then the fewest hops from container to node, then the | home hierarchy.rs:225 |
| 68 | //!   lexicographically smallest container id. | home hierarchy.rs:226 |
| 69 | //! - **children** — the inverse of `parent`: the nodes whose resolved parent is | home hierarchy.rs:227 |
| 70 | //!   this node, sorted by id. A node that is a direct dependency of a container | home hierarchy.rs:228 |
| 71 | //!   but resolves to a *nearer* container is that nearer container's child, so | home hierarchy.rs:229 |
| 72 | //!   `parent`/`children` always form a consistent forest. | home hierarchy.rs:230 |
| 73 | //! - **cluster** — the strategic root of the node's parent chain: follow `paren | home hierarchy.rs:231 |
| 74 | //!   pointers upward to the topmost container. A leaf with no container ancesto | home hierarchy.rs:232 |
| 75 | //!   has no cluster (`None`); a root container is its own cluster. | home hierarchy.rs:233 |
| 76 | //! - **rank** — the longest dependency path length from the node to a sink (a | home hierarchy.rs:234 |
| 77 | //!   node with no in-set dependencies), which the reduction leaves unchanged. | home hierarchy.rs:235 |
| 78 | //!   Sinks have rank `0`. Used as a stable layout depth. | home hierarchy.rs:236 |
| 79 | //! | home hierarchy.rs:237 |
| 80 | //! ## Defined edge cases | home hierarchy.rs:238 |
| 81 | //! | home hierarchy.rs:239 |
| 82 | //! - **Root nodes** (no container ancestor): `parent = None`. A root *container | home hierarchy.rs:240 |
| 83 | //!   is its own `cluster`; a root *leaf* has `cluster = None` (an orphan). | home hierarchy.rs:241 |
| 84 | //! - **Multi-parent / diamond containment** (two containers both contain a node | home hierarchy.rs:242 |
| 85 | //!   exactly one is chosen as the canonical `parent` by the deterministic tie | home hierarchy.rs:243 |
| 86 | //!   break above (deepest level, then fewest hops, then smallest id); the node | home hierarchy.rs:244 |
| 87 | //!   appears under only that one container's `children`. | home hierarchy.rs:245 |
| 88 | //! - **Cyclic input** has no hierarchy: resolution fails with the cycle the | home hierarchy.rs:246 |
| 89 | //!   detector reports. | home hierarchy.rs:247 |
| 90 | //! - **Rejected / archived containers**: resolution is purely structural and | home hierarchy.rs:248 |
| 91 | //!   does **not** consult issue state. A rejected or archived container still | home hierarchy.rs:249 |
| 92 | //!   contains its DAG descendants; consumers that want to hide such subtrees | home hierarchy.rs:250 |
| 93 | //!   filter by state themselves. | home hierarchy.rs:251 |
| 94 | //! | home hierarchy.rs:252 |
| 95 | //! ## Deliberate divergence from the web UI's clustering | home hierarchy.rs:253 |
| 96 | //! | home hierarchy.rs:254 |
| 97 | //! The web UI, for display, clusters on the declared strategic type with the | home hierarchy.rs:255 |
| 98 | //! greatest level among the types present in the graph, so more strategic types | home hierarchy.rs:256 |
| 99 | //! stay visible nodes rather than containers. The canonical core instead treats | home hierarchy.rs:257 |
| 100 | //! **every** non-leaf level as a container, so a node clusters to the strategic | home hierarchy.rs:258 |
| 101 | //! root of its parent chain. The DAG-authoritative rule wins; the UI's choice i | home hierarchy.rs:259 |
| 102 | //! a presentation concern layered on top. | home hierarchy.rs:260 |
| 103 | //! | home hierarchy.rs:261 |
| 104 | //! # Examples | home hierarchy.rs:262 |
| 105 | //! | home hierarchy.rs:263 |
| 106 | //! \`\`\` | home hierarchy.rs:264 |
| 107 | //! use jit::domain::Issue; | home hierarchy.rs:265 |
| 108 | //! use jit::graph::hierarchy::resolve_hierarchy; | home hierarchy.rs:266 |
| 109 | //! use jit::test_utils::issue_id; | home hierarchy.rs:267 |
| 110 | //! use jit::domain::type_taxonomy::HierarchyConfig; | home hierarchy.rs:268 |
| 111 | //! | home hierarchy.rs:269 |
| 112 | //! // milestone → epic → task (each container depends on what it contains) | home hierarchy.rs:270 |
| 113 | //! let mut milestone = Issue::draft(issue_id(56), "Release".into(), String::new | home hierarchy.rs:271 |
| 114 | //! milestone.labels = vec!["type:milestone".into()]; | home hierarchy.rs:272 |
| 115 | //! let mut epic = Issue::draft(issue_id(57), "Auth".into(), String::new()); | home hierarchy.rs:273 |
| 116 | //! epic.labels = vec!["type:epic".into()]; | home hierarchy.rs:274 |
| 117 | //! let mut task = Issue::draft(issue_id(58), "Login".into(), String::new()); | home hierarchy.rs:275 |
| 118 | //! task.labels = vec!["type:task".into()]; | home hierarchy.rs:276 |
| 119 | //! | home hierarchy.rs:277 |
| 120 | //! milestone.dependencies = vec![epic.id.clone()]; | home hierarchy.rs:278 |
| 121 | //! epic.dependencies = vec![task.id.clone()]; | home hierarchy.rs:279 |
| 122 | //! | home hierarchy.rs:280 |
| 123 | //! // Whatever `[type_hierarchy]` declares; here three levels. | home hierarchy.rs:281 |
| 124 | //! let config = HierarchyConfig::new( | home hierarchy.rs:282 |
| 125 | //!     std::collections::HashMap::from([ | home hierarchy.rs:283 |
| 126 | //!         ("milestone".to_string(), 1), | home hierarchy.rs:284 |
| 127 | //!         ("epic".to_string(), 2), | home hierarchy.rs:285 |
| 128 | //!         ("task".to_string(), 3), | home hierarchy.rs:286 |
| 129 | //!     ]), | home hierarchy.rs:287 |
| 130 | //!     std::collections::HashMap::new(), | home hierarchy.rs:288 |
| 131 | //! ) | home hierarchy.rs:289 |
| 132 | //! .unwrap(); | home hierarchy.rs:290 |
| 133 | //! let nodes = [&milestone, &epic, &task]; | home hierarchy.rs:291 |
| 134 | //! let resolution = resolve_hierarchy(&nodes, &config).unwrap(); | home hierarchy.rs:292 |
| 135 | //! | home hierarchy.rs:293 |
| 136 | //! // The task's nearest container is the epic, not the milestone. | home hierarchy.rs:294 |
| 137 | //! assert_eq!(resolution.parent(&task.id), Some(&epic.id)); | home hierarchy.rs:295 |
| 138 | //! assert_eq!(resolution.parent(&epic.id), Some(&milestone.id)); | home hierarchy.rs:296 |
| 139 | //! assert_eq!(resolution.parent(&milestone.id), None); | home hierarchy.rs:297 |
| 140 | //! | home hierarchy.rs:298 |
| 141 | //! // The whole chain clusters to the strategic root (the milestone). | home hierarchy.rs:299 |
| 142 | //! assert_eq!(resolution.cluster(&task.id), Some(&milestone.id)); | home hierarchy.rs:300 |
| 143 | //! \`\`\` | home hierarchy.rs:301 |
| 153 | /// A [`GraphNode`] with a *type name*, the value of its `type:` label, which | home hierarchy.rs:15 |
| 154 | /// the [`HierarchyConfig`] maps to a level. | home hierarchy.rs:197 |
| 202 | /// The resolved hierarchy for a whole set of nodes. | restates |
| 203 | /// | restates |
| 204 | /// Every input node has an entry (roots and orphans included). Look facts up by | home hierarchy.rs:209 |
| 205 | /// id through the accessors; the map is keyed by node id. | restates |
| 252 | /// Iterate over every resolved node as `(id, facts)`. | restates |
| 257 | /// Number of resolved nodes. | restates |
| 262 | /// Whether the resolution is empty (no input nodes). | restates |
| 302 | /// consulted and the input is left untouched. See the [module docs]\(self) for t | home hierarchy.rs:154 |
| 303 | /// resolution rules and edge-case semantics. | home hierarchy.rs:207 |
| 316 | // Canonical edge set: the transitive reduction, computed once for the whole | home hierarchy.rs:184 |
| 317 | // input and read by every step below. Reducing here makes every fact a | home hierarchy.rs:184 |
| 318 | // function of the reachability relation alone. | home hierarchy.rs:185 |
| 328 | // The container level of `id`, i.e. `Some(level)` only when the node is a | home hierarchy.rs:199 |
| 329 | // container (its level is strictly above a leaf). Returning the level and t | home hierarchy.rs:199 |
| 330 | // container-ness together lets the loop below extract the level with no | restates |
| 331 | // fallible re-lookup — the "container has a level" fact is proven by the | restates |
| 332 | // `Some` rather than asserted with a panic. | restates |
| 341 | // Nearest containing container per node: id -> (container level, distance, | restates |
| 342 | // A higher level, then a shorter distance, then a smaller id wins. | home hierarchy.rs:225 |
| 350 | // Containment descends the type hierarchy: `container` can only | home hierarchy.rs:213 |
| 351 | // contain a node at a strictly deeper level, or a level-less leaf. A | home hierarchy.rs:214 |
| 352 | // dependency into a same- or higher-tier node — e.g. an epic that | home hierarchy.rs:215 |
| 353 | // depends on a milestone so the epic's work lands after the milestone | home hierarchy.rs:215 |
| 354 | // ships — is sequencing, not containment. Such an edge bounds the | home hierarchy.rs:216 |
| 355 | // closure: the higher-tier node is neither captured as a child nor | home hierarchy.rs:217 |
| 356 | // traversed through (it roots its own independent subtree), so a | home hierarchy.rs:216 |
| 357 | // milestone never nests under an epic that merely sequences after it. | home hierarchy.rs:217 |
| 358 | // Breadth-first distance is the hop count the tie-break reads. | home hierarchy.rs:225 |
| 381 | // Parent map and its inverse (children). | home hierarchy.rs:227 |
| 394 | // Cluster: climb the parent chain to the topmost container. | home hierarchy.rs:231 |
| 427 | /// The transitive reduction of the in-set dependency edges, keyed by node id. | restates |
| 428 | /// | restates |
| 429 | /// Computed once per resolution, so the parent search reads this map rather | restates |
| 430 | /// than recomputing a reduction per node. Edges to ids absent from `nodes` are | home graph/mod.rs:635 |
| 431 | /// dropped: the reduction is taken over the subgraph the caller supplied. | home graph/mod.rs:635 |
| 450 | /// Whether parent candidate `a` beats `b`, both drawn from the reduced graph. | home hierarchy.rs:218 |
| 451 | /// | restates |
| 452 | /// A **direct** edge (distance 1) there is an irreducible containment claim: th | home hierarchy.rs:218 |
| 453 | /// container reaches the node by no other route. It outranks a container that | home hierarchy.rs:220 |
| 454 | /// reaches the node through intermediate nodes, whatever their levels. Among | home hierarchy.rs:221 |
| 455 | /// equally-direct candidates: deeper level, then fewer hops, then smaller id. | home hierarchy.rs:224 |
| 458 | // Key order: direct edge (distance 1) first, then deeper level, then fewer | home hierarchy.rs:224 |
| 459 | // hops, then smaller id. | home hierarchy.rs:225 |
| 463 | /// A membership label whose claim the dependency DAG does not back. | home hierarchy.rs:435 |
| 464 | /// | restates |
| 465 | /// Produced by [`detect_membership_divergences`]. The issue carries a membershi | home hierarchy.rs:422 |
| 466 | /// label `namespace:value`, and a container that owns that label exists, but th | home hierarchy.rs:433 |
| 467 | /// issue is **not** in that container's dependency closure — so the label says | home hierarchy.rs:435 |
| 468 | /// "member" while the authoritative DAG says "not a member". | home hierarchy.rs:435 |
| 471 | /// The id of the issue carrying the unsupported membership label. | restates |
| 473 | /// The full `namespace:value` label (e.g. `"epic:auth"`). | home hierarchy.rs:433 |
| 475 | /// The label namespace (e.g. `"epic"`). | restates |
| 477 | /// The label value (e.g. `"auth"`). | restates |
| 481 | /// Report membership labels that disagree with DAG-resolved containment. | home hierarchy.rs:435 |
| 482 | /// | restates |
| 490 | /// Only the label-claims-membership-but-DAG-disagrees direction is flagged. The | home hierarchy.rs:435 |
| 505 | // Membership namespaces declared by the config (e.g. {"epic", "milestone"}) | home hierarchy.rs:431 |
| 511 | // Anchor containers per label: an issue whose type maps to namespace `ns` | home hierarchy.rs:433 |
| 512 | // and that carries label `ns:val` anchors that membership group. | home hierarchy.rs:434 |
| 529 | // Dependency closures for anchor containers, computed on demand and cached. | restates |
| 542 | continue; // no anchor container → not a divergence here | home hierarchy.rs:441 |
| 545 | continue; // the issue is itself the anchor | restates |
| 582 | /// A minimal [`HierarchyNode`] double so resolution can be tested without | restates |
| 583 | /// building full issues. | restates |
| 647 | // objective → initiative → deliverable → action | restates |
| 659 | // Every node in the chain clusters to the strategic root. | restates |
| 689 | // objective → initiative → deliverable → action | restates |
| 716 | // A leaf's closure is just itself. | restates |
| 728 | // Two initiatives; the shared action resolves to exactly one container | restates |
| 729 | // smaller id wins the tie), so it is a member of `e1` only. The other | home hierarchy.rs:224 |
| 730 | // initiative's closure must not reach across the boundary into it. | restates |
| 748 | // Both the initiative and the objective directly depend on the action; the | restates |
| 749 | // NEAREST (deepest level) container — the initiative — is the parent. | restates |
| 762 | // Initiative `ex` directly contains `tx` (ex→tx). A deeper deliverable | restates |
| 763 | // reaches `tx` transitively through a cross-cutting dependency | restates |
| 764 | // (sy→ty→tx). The direct container wins even though the deliverable is | restates |
| 782 | // The initiative reaches `t1` twice: directly, and through its delivera | restates |
| 783 | // (fe → fs → t2 → t1). The direct edge is transitively redundant, so | home hierarchy.rs:223 |
| 784 | // resolution ignores it and the deliverable keeps `t1`. | restates |
| 798 | // Reduction is internal to resolution; the caller's edge list survives. | home hierarchy.rs:192 |
| 813 | // Two initiatives at the same level, same hop distance → smallest id wi | home hierarchy.rs:224 |
| 826 | // A later initiative depends on an objective so its work sequences afte | home hierarchy.rs:215 |
| 827 | // release ships (m2 → e_late → m1). The dependency is sequencing, not | home hierarchy.rs:216 |
| 828 | // containment: the objective m1 must stay a root, keep its own child t, | restates |
| 829 | // and never nest under the initiative. The initiative itself stays unde | restates |
| 830 | // objective m2. | restates |
| 837 | // The objective is not captured by the initiative that sequences after | restates |
| 843 | // The objective keeps its own subtree, unreached by the initiative. | restates |
| 846 | // The initiative clusters under its own objective, not the one it depen | restates |
| 853 | // One initiative depending on another (sequencing between peers) does n | home hierarchy.rs:215 |
| 854 | // the depended-on initiative a child; both stay roots. | restates |
| 865 | // An action with no container ancestor has no parent and no cluster. | home hierarchy.rs:240 |
| 874 | // A node with no type label is treated as a leaf, never a container. | home hierarchy.rs:203 |
| 884 | // State is out of scope for resolution: a rejected initiative still con | home hierarchy.rs:248 |
| 885 | // its action. Resolution operates on Issues, so build them here. | home hierarchy.rs:249 |
| 923 | // An action reachable transitively (initiative → deliverable → action) | restates |
| 943 | // A label with no anchor container is left to membership-reference | home hierarchy.rs:441 |
| 944 | // validation, not reported as a divergence. | home hierarchy.rs:442 |
| 979 | //! Property-based coverage for hierarchy resolution over arbitrary DAGs, | restates |
| 980 | //! mirroring the graph proptest suite in [`crate::domain::type_taxonomy`]. | history |
| 986 | /// A minimal [`HierarchyNode`] for generated graphs. | restates |
| 1025 | /// Ids `start` transitively depends on (excluding `start`). | home graph/mod.rs:583 |
| 1049 | /// Resolution never panics on arbitrary acyclic input, and each resolve | restates |
| 1050 | /// fact satisfies its definition: every parent is a container that | restates |
| 1051 | /// transitively depends on the node; children invert parent; and rank | restates |
| 1052 | /// is the graph's dependency rank. | restates |
| 1060 | // Every input node is resolved. | restates |
| 1077 | // A resolved parent is a container whose closure includes the n | restates |
| 1090 | // Children invert parent, and are sorted. | restates |
| 1099 | // Every parented node appears under its parent's children. | restates |
| 1107 | /// Resolution is invariant under transitively-redundant edges: adding a | home hierarchy.rs:184 |
| 1108 | /// subset of the closure edges leaves the reachability relation untouch | home hierarchy.rs:184 |
| 1109 | /// so every resolved fact is unchanged. This is the canonicalization | home hierarchy.rs:185 |
| 1110 | /// property — resolution is defined on the transitive reduction. | home hierarchy.rs:182 |
| 1159 | /// Resolution is invariant under input reordering: the tie-break is by | home hierarchy.rs:225 |
| 1160 | /// node id, not vector position, so a reversed input yields identical | home hierarchy.rs:226 |
| 1161 | /// facts for every node. | restates |

## Edits

Deletion numbers refer to the dispatch file. Restoration numbers refer to the edited file. `git diff --check` passed. A byte comparison verified the code, and the lead has the build and test checks. The file is unstaged and uncommitted.

```text
deleted L14
deleted L15
deleted L63
deleted L64
deleted L65
deleted L66
deleted L324
deleted L325
deleted L326
deleted L327
deleted L328
deleted L410
deleted L411
deleted L412
deleted L413
deleted L414
deleted L433
deleted L434
deleted L435
deleted L436
deleted L437
deleted L438
deleted L444
deleted L445
deleted L446 (second sentence, continued through L449)
deleted L447
deleted L448
deleted L449
deleted L452
deleted L454
deleted L456
deleted L458
deleted L462
deleted L463
deleted L471 (first sentence)
deleted L559
deleted L560
deleted L701
deleted L702
deleted L703
deleted L750
deleted L751
deleted L752
deleted L838
deleted L934
deleted L973
deleted L997
deleted L998
deleted L999
deleted L1000
deleted L1051
deleted L1052
deleted L1053
deleted L1054
restored // Every closure edge that is not already declared is transitively at L1010
restored // redundant: adding it preserves both acyclicity and reachability. at L1011
deleted L1101
deleted L1102
deleted L1103
```

The kept count includes the two lines with sentence deletions. The edited file has 205 comment lines.

kept: 203, deleted: 55, restored: 2

## Contract-loss screen (adversarial check e, read-only)

LOST: 0

## Lead adjudication

- Steward ruling 7: lines 1–5 are the ruled overview, including the accepted "(a root container is its own)" correction; the seven original sections stand verbatim on `resolve_hierarchy`; `NodeHierarchy` rustdoc byte-identical to c99fc88ee.
