# Plan: Run graph queries on one traversal, one cycle detector and one reverse index (16c53cc2)

> Planning node: 3ad87352. Authoritative graph:
> [breakdown.json](breakdown.json).

## Outcome and criterion approach

Every walk over dependency edges derives from one breadth-first walk (`breadth-first-walk`). Every acyclicity check derives from one iterative detector that yields a topological order or the cycle (`cycle-detector`, `cycle-error`), and every walk a command reaches survives a 100,000-issue chain. Reduction is one per-node function (`per-node-reduction`), and dependency addition checks only the edges it affects (`dependency-add-affected-edges`). Each replaces several mechanisms (`@/charter/D-18`, `@/charter/D-20`, `@/inv/one-computation`), and the mutation paths stop scaling with graph size beyond $O(V+E)$ per requested edge (`@/inv/history-independent-cost`). Graph properties have one owning test at the graph layer, and consumers test their wiring (`@/inv/orthogonal-tests`). Cost evidence comes from epic ea7c70e5's slope harness (DEC-09). Line citations in issue bodies refer to `f172988ca`.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | `traversal-primitive` adds the walk and moves the graph-module, `reach` and bracket-scope walks onto it. `hierarchy-graph-nodes` moves the hierarchy walks. `cycle-detector-consumers` moves the four profile package walks, the two loaders through a fallible neighbour function (DEC-03). | Investigation C1, walk table |
| REQ-02 | Test-only walks are deleted in `traversal-primitive`. `HierarchyNode` becomes a `GraphNode` subtrait and `EdgeView` goes, in `hierarchy-graph-nodes`. | C2, C3 |
| REQ-03 | `one-cycle-detector` replaces `has_cycle_dfs`, the reachability edge check and the keyed searches. `cycle-detector-consumers` moves batch create, template expansion, the registry and profile resolution, and deletes the wrapper. | C5a–C5d |
| REQ-04 | The path travels in `GraphError` and is rendered by the existing classifier for validate, dep add and the server (`cycle-error`). | C9 |
| REQ-05 (amended) | The iterative detector and rank in `one-cycle-detector` each have a 100k-chain graph-layer test on a 256 KiB thread. `iterative-dependency-tree` makes `graph deps` a flat occurrence list, built, rendered and serialized without recursion, and proves the whole command, JSON and human, on a 100k chain at the harness layer. `longest_path` is replaced by `dependency-rank` (DEC-08, DEC-12). | C10 |
| REQ-06 | Met by done task e7635f2f; no new work (DEC-01). | C6 |
| REQ-07 | Rule evaluation and scoped brackets were met by done task 6a19e93f (DEC-01). Deletion is done in `indexed-issue-deletion`. Evidence: G8. | C4, C7 |
| REQ-08 | The first sentence already holds (C8g). Shortest path is rebuilt from predecessors in `traversal-primitive`. | C8f, C8g |
| REQ-09 (amended) | `linear-transitive-reduction` with exact rank pruning (`per-node-reduction`, DEC-06). Duplicate loops are removed (DEC-11), and the guarantees page states the cost bound. Evidence: G3, G5. | C8a, C8b; "Measured cost baseline" |
| REQ-10 | `incremental-dependency-add` with the multi-target affected-edge rule and the change-based readiness helper (`change-readiness`). It drops dep add's whole-graph reduction, the per-edge `find_redundant_edges` and the linear `captured_issue` find. Template apply converges on it (DEC-07, DEC-11). Evidence: G1, G1b. | C8c, C8d |
| REQ-11 (amended) | Each property has one graph-layer owner: traversal in `traversal-primitive`; detector in `one-cycle-detector`; reduction, including rank-bounded equal to unbounded on long-range graphs, in `linear-transitive-reduction`. The reverse index is owned by `test_dependents_index_queries_equal_their_definitions_over_arbitrary_dags` (done). | Test inventory, "Missing for REQ-11" |
| REQ-12 | Consumer matrix tests are removed in `cycle-detector-consumers` and `traversal-primitive`. | "Outside graph/ repeating the cycle matrix" |

## Shared architectural contracts

### `breadth-first-walk` [plan-fixed] — One breadth-first walk

One walk in `graph/`, generic over a neighbour function, so that issue graphs in both directions, keyed adjacencies and package graphs share it. It takes a seed set (multi-source), a distance bound (0 = unlimited) and an admit/stop predicate. It yields each reached node once with its breadth-first distance, plus a predecessor map. The neighbour function may be fallible; the walk then stops at the first error and returns it, which lets I/O-backed loaders walk package edges. Depth means breadth-first distance in every consumer, `graph rdeps --depth N` included (DEC-02). `find_shortest_path` seeds it with the source's other dependencies and rebuilds its path once, which replaces `has_path_excluding_direct`. Identifiers are the implementer's choice (DEC-04).

### `cycle-detector` [plan-fixed] — One iterative cycle detector

One iterative three-colour depth-first search in `graph/`, generic over a neighbour function with a seed set. It returns either a topological (post)order or the cycle as an ordered id path whose consecutive ids are edges and whose first and last ids are equal. The edge check for $u \to v$ seeds it from $v$ over the graph plus the new edge, so its cost is bounded by the subgraph reachable from $v$ (DEC-05).

### `cycle-error` [plan-fixed] — Cycle error carries its path

`GraphError::CycleDetected` carries the path and displays "Dependency cycle: a → b → a", which is correct for both validate and dep add. `ErrorCode::CycleDetected` (`CYCLE_DETECTED`), exit code 4 and the server's 409 are unchanged. JSON error details add the cycle ids in order, beside dep add's existing `from` and `to` (DEC-05; investigation C9).

### `dependency-rank` [implementation-produced] — Longest-path rank

One graph-module function computes each node's rank, the length of its longest path to a sink (0 without dependencies, otherwise 1 + the highest dependency rank), from the detector's topological order, without recursion. It runs once per graph: the result is cached on `DependencyGraph` or passed explicitly, so a whole-graph loop costs one rank pass. On cyclic input it returns the detector's `CycleDetected { path }`. Consumers on a cycle: `resolve_hierarchy` returns the error, graph export, tree and the artifact inventory propagate it, and server `GET /graph` (`routes.rs:412`) reports it as 409; the reduction returns it, and `jit validate --fix` (`commands/validate.rs:189-193,217`) reports the cycle and skips reduction fixes. This replaces the defensive guard at `hierarchy.rs:517`. Producer: `one-cycle-detector`.

### `per-node-reduction` [plan-fixed] — One per-node reduction

For node $x$ with direct dependencies $D$, run `breadth-first-walk` once from $\bigcup_{w \in D} \text{deps}(w)$ with one shared visited set. The walk records every $w \in D$ it reaches as redundant. With $m = \min_{w \in D} \text{rank}(w)$, the walk stops at a node whose rank is below $m$, or equal to $m$ without being in $D$. The check stays exact because $a$ can reach $b$ only if $\text{rank}(a) > \text{rank}(b)$. The check is exact, and its total work is linear in the graph on layered or rank-local graphs of bounded degree, plus a seeding term $O(\sum_w \deg^-(w)\deg^+(w))$, and superlinear in the worst case on graphs with long-range edges; `docs/concepts/guarantees.md` states the same bound. Whole-graph redundancy, integrity validation, `derive_reduced_graph_intents` and `transitively_reduced_edges` derive from it, and `find_shortest_path` only explains a violation (DEC-06).

### `dependency-add-affected-edges` [plan-fixed] — Edges a dependency add affects

A call validates every requested edge against the would-be-final graph, every edge applied at once (contract: header of `tests/fast_issue/dep_add_atomic_tests.rs`, `tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:90-93`). Let $G$ be acyclic, $u \to v_1, \dots, u \to v_k$ the requested edges that close no cycle, and $C_j = \{v_j\} \cup \text{desc}_G(v_j)$. (a) A requested $u \to v_i$ is redundant iff $v_i \in \text{desc}_G(u) \cup \bigcup_{j \ne i} C_j$. (b) An existing $x \to y$ becomes redundant iff $x \in \{u\} \cup \text{anc}_G(u)$ and $y \in \bigcup_j C_j$: a path that newly bypasses $x \to y$ must use some $u \to v_j$, and $x \leadsto u \to v_j \leadsto y$ has length at least 2. A shadowed $x \to y$ is attributed to each $v_j$ with $y \in C_j$, which keeps the per-edge attribution `dep_add_atomic_tests.rs:147` checks. A cycle-failing edge is named by the detector and does not suppress its siblings' redundancy check. One reverse walk from $u$ and one forward walk per $v_j$ cost $O(k(V+E))$. A graph-layer property test proves the rule, for one and several targets, equal to the whole-graph redundancy of $G$ plus every requested edge. Reject and `--reduce` behave as today. Template apply uses the same derivation (DEC-07).

### `change-readiness` [implementation-produced] — Readiness from explicit changes

One command-layer helper takes several explicit changes of a captured index, removals included, and returns their readiness intents through `derive_changed_readiness_corrections`. It generalises `derive_dependent_readiness` (`commands/mod.rs:1717-1735`), which handles one replaced record, and leaves no single-change variant. Deletion and dependency add derive readiness through it. Producer: `indexed-issue-deletion`.

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| traversal-primitive | One breadth-first traversal primitive for dependency walks | task | Graph-module walks, issue-view reach and bracket scope derive from one breadth-first walk whose depth is distance. | breadth-first-walk | REQ-01, REQ-02, REQ-06, REQ-08, REQ-11, REQ-12, DEC-02, DEC-03, DEC-04, DEC-10 | touches 7 | — | — |
| hierarchy-graph-nodes | Hierarchy resolution over graph nodes and the shared traversal | task | Hierarchy nodes are graph nodes plus a type name, and hierarchy walks and ranks run on the shared walk and order. | breadth-first-walk, dependency-rank | REQ-01, REQ-02, DEC-03, DEC-04, DEC-05, DEC-08, DEC-12 | touches 8 | — | traversal-primitive, one-cycle-detector |
| iterative-dependency-tree | Dependency tree as a flat occurrence list built without recursion | task | The dependency tree is a flat occurrence list that graph deps builds, prints and serializes without recursion at linear cost. | breadth-first-walk | REQ-05, DEC-08 | touches 12 | — | traversal-primitive, one-cycle-detector |
| traversal | Graph queries derive from one breadth-first traversal | story | Every dependency-edge walk in the crate derives from one breadth-first primitive over graph nodes. | — | REQ-01, REQ-02, REQ-05, REQ-08, REQ-11, REQ-12 | — | — | hierarchy-graph-nodes, iterative-dependency-tree |
| one-cycle-detector | One iterative cycle detector that reports the cycle | task | One iterative three-colour detector backs DAG validation and edge checks and its error names the cycle's issues. | cycle-detector, cycle-error | REQ-03, REQ-04, REQ-05, REQ-09, REQ-11, DEC-05, DEC-06, DEC-12 | touches 16 | — | — |
| cycle-detector-consumers | Batch create, template and profile graphs on the one cycle detector | task | Batch create, template expansion, the template registry and profile graphs call the one detector and walk, with wiring tests only. | cycle-detector, cycle-error, breadth-first-walk | REQ-01, REQ-03, REQ-04, REQ-12, DEC-03, DEC-05 | touches 9 | — | one-cycle-detector, traversal-primitive |
| cycle-detection | One iterative cycle detector reports the cycle it finds | story | One iterative detector serves every acyclicity check and names the cycle's issues. | — | REQ-03, REQ-04, REQ-05, REQ-11, REQ-12 | — | — | cycle-detector-consumers |
| linear-transitive-reduction | Transitive reduction from one per-node walk with a shared visited set | task | One rank-pruned per-node reduction with a shared visited set backs integrity checks, hierarchy reduction and validate --fix. | per-node-reduction, dependency-rank, breadth-first-walk | REQ-09, REQ-11, DEC-06, DEC-11, DEC-12 | touches 7 | — | hierarchy-graph-nodes |
| incremental-dependency-add | Dependency addition checks only the edges the new edge affects | task | Dep add, its multi-target path and template apply check one ancestor walk and one descendant walk per target over one graph. | dependency-add-affected-edges, breadth-first-walk, cycle-detector, change-readiness | REQ-03, REQ-10, DEC-07, DEC-11 | touches 5 | — | linear-transitive-reduction, indexed-issue-deletion |
| indexed-issue-deletion | Issue deletion finds dependents through the reverse index | task | Issue deletion rewrites only the deleted issue's dependents, found through the reverse index, with no copy of the issue set. | change-readiness | REQ-07, DEC-01 | touches 3 | — | — |
| reduction-and-mutation-cost | Transitive reduction and graph mutations stay linear in graph size | story | Reduction is linear per node and dependency add and issue deletion touch only the affected edges and dependents. | — | REQ-07, REQ-09, REQ-10, REQ-11 | — | — | incremental-dependency-add |
| cost-and-simplicity-evidence | Cost and simplicity evidence for the graph engine | task | Slope-harness runs at N and 10N mark passing graph scenarios enforced, with the deep-chain result and line delta recorded. | — | REQ-05, REQ-07, REQ-09, REQ-10, DEC-01, DEC-08, DEC-09 | creates 1, touches 1 | — | traversal, cycle-detection, reduction-and-mutation-cost |

```mermaid
flowchart LR
    N0["traversal-primitive: One breadth-first traversal primitive for dependency walks"]
    N1["hierarchy-graph-nodes: Hierarchy resolution over graph nodes and the shared traversal"]
    N2["iterative-dependency-tree: Dependency tree as a flat occurrence list built without recursion"]
    N3["traversal: Graph queries derive from one breadth-first traversal"]
    N4["one-cycle-detector: One iterative cycle detector that reports the cycle"]
    N5["cycle-detector-consumers: Batch create, template and profile graphs on the one cycle detector"]
    N6["cycle-detection: One iterative cycle detector reports the cycle it finds"]
    N7["linear-transitive-reduction: Transitive reduction from one per-node walk with a shared visited set"]
    N8["incremental-dependency-add: Dependency addition checks only the edges the new edge affects"]
    N9["indexed-issue-deletion: Issue deletion finds dependents through the reverse index"]
    N10["reduction-and-mutation-cost: Transitive reduction and graph mutations stay linear in graph size"]
    N11["cost-and-simplicity-evidence: Cost and simplicity evidence for the graph engine"]
    N0 --> N1
    N4 --> N1
    N0 --> N2
    N4 --> N2
    N1 --> N3
    N2 --> N3
    N4 --> N5
    N0 --> N5
    N5 --> N6
    N1 --> N7
    N7 --> N8
    N9 --> N8
    N8 --> N10
    N3 --> N11
    N6 --> N11
    N10 --> N11
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| DEC-01 Consumed work | Chosen: no work for REQ-06 (e7635f2f) or for REQ-07's rule-evaluation and scoped-bracket clauses (6a19e93f). At breakdown, re-home them onto manifest keys: `traversal` depends on e7635f2f and `reduction-and-mutation-cost` on 6a19e93f, with no direct 16c53cc2 → task edge. The coverage rule credits their `satisfies:16c53cc2/REQ-06`/`REQ-07` labels through the epic's dependency closure. Their `epic:one-mutation-path` labels cause a containment-divergence advisory, which the evidence task names as the only finding about them. Rejected: rebuilding the index; relabelling new tasks for REQ-06. |
| DEC-02 Depth semantics | Chosen: breadth-first distance everywhere. `test_traverse_dependencies_respects_depth_bound` is rewritten, and `traversal-primitive` adds a CHANGELOG entry for the `graph rdeps --depth` change. Rejected: keeping a preorder DFS primitive, which leaves two depth meanings (`expand` already uses distance). |
| DEC-03 REQ-01 scope | Chosen: every walk in the investigation's walk table, including the `resolve_hierarchy` container walk, `dependency_closure`, `ResolvedProfileGraph::transitive_dependencies` and `selected_packages`, plus the package loaders `load_package_dependencies` (`commands/profile.rs:929-958`) and `capture_profile_package_closure` (`test_utils.rs:424-445`), which walk package edges through fallible I/O. The remaining non-walks in the investigation stay. Rejected: graph/mod.rs only, which fails REQ-01's "no other walk". |
| DEC-04 Primitive shape | `breadth-first-walk`. Rejected: a depth-first primitive with an edge-exclusion flag, which cannot give distances or predecessors. |
| DEC-05 Detector shape | `cycle-detector`, `cycle-error`. Rejected: keeping `find_keyed_cycle` beside a new issue-graph detector, which leaves two detectors. |
| DEC-06 Reduction (steward-approved criterion amendment to REQ-09 and REQ-11, a031b528b) | Chosen: `per-node-reduction` with exact rank pruning. The walk records each direct dependency it reaches and stops at nodes ranked below the lowest direct-dependency rank, or at that rank without being a direct dependency. The rank comes from `one-cycle-detector`. A property test shows the rank-bounded result equals the unbounded reference, including on graphs with long-range edges. The guarantees page states the bound. Rejected: (a) memoised descendant sets, which cost $O(V^2)$ memory; (b) accepting $r \approx 100$, which leaves the two most-used graph commands unenforced; (c) not re-verifying reduction in validate, because a merge or a hand edit can break reduction without passing through a mutation. |
| DEC-07 Dep add | `dependency-add-affected-edges`, over all requested edges at once. Rejected: keeping the whole-graph check with a faster reduction, which still costs $O(V(V+E))$ per add; checking edges in order against the graph plus earlier edges, which misses a shadow that a later sibling creates and breaks the would-be-final-graph contract. |
| DEC-08 Recursion and tree output (steward-approved amendment to REQ-05, e68e78b8b; tree-output ruling option (a)) | Chosen: `expand_from`, `Expansion::fold`, the expansion's drop, the dependency summary (`commands/graph.rs:906-930`) and the human renderer become iterative; `Expansion::occurrences` already is. `graph deps` JSON becomes a flat occurrence list, each entry carrying its level, reference flag and parent index, and the nested `DependencyTreeNode` shape is removed (`@/inv/canonical-cutover`). Human output uses one rule at every depth, a capped indent plus the level number, so its cost is linear in output size. The schema, CLI reference, guide and CHANGELOG are updated. REQ-05 evidence is the whole command path through dispatch on a 100k chain at the harness layer. `longest_path` is replaced by `dependency-rank`. The work sits in its own terminal, `iterative-dependency-tree`, because the output cutover spans the graph, command, output, schema and docs layers, which does not fit in `traversal-primitive`'s cycle. Rejected: leaving the tree recursive, which saves about half a terminal but keeps a second walk with a different failure mode (`@/inv/one-computation`); (b) keeping nested JSON and testing only the graph layer, which meets the letter while the command still overflows; a second human format that switches on at a depth threshold. |
| DEC-09 Evidence | Chosen: ea7c70e5's slope harness (`dev/active/ea7c70e5-cost-gate/investigation.md` §1b, §4c). Its graph scenarios gate on a deterministic instruction count (`perf` `instructions:u`), with CPU time reported. `cost-and-simplicity-evidence` runs G1–G9 and marks the scenarios whose instruction-count ratio passes as enforced in `dev/benchmarks/cost-slope/baseline.json`. Mapping: REQ-09 → G3, G5; REQ-10 → G1, G1b; REQ-07 → G8. A dense layered case (complete bipartite layers, width growing with $N$) measures the reduction's seeding term and is reported only, never enforced; it is the harness's scenario G10, accepted into ea7c70e5's harness (25b58c05), because a second fixture generator would fork the one harness (@/inv/convention-convergence). It records the 100k-chain results and the line delta against the `f172988ca` baseline, and edits neither `scripts/benchmark-*` nor `.jit/gates.toml`. External edge, wired at breakdown: the evidence task depends on 25b58c05 (`cost-slope-harness`), which delivers the harness and the `dev/benchmarks/cost-slope/` format; 5d151a98 is ea7c70e5's gate cutover. Rejected: a new harness. |
| DEC-10 Bug 06177584 | At breakdown, re-home done bug 06177584 from 16c53cc2 onto `traversal-primitive`, which absorbs its `breadth_first_parents`. |
| DEC-11 Duplicate loops | Chosen: `validate_integrity`'s reduction loop (REQ-09) and template apply's per-edge rebuild (REQ-10) are in scope (C8b, C8d). |
| DEC-12 Rank producer | Chosen: `one-cycle-detector` produces `dependency-rank` from its topological order. `hierarchy-graph-nodes` replaces the recursive `longest_path` with it, because hierarchy levels are that module's only rank consumer and it already rewrites the module. `linear-transitive-reduction` reaches the detector through the hierarchy task. Rejected: computing the rank inside the hierarchy task, which would hide the reduction's dependency on the detector. |
| DEC-13 Single-issue validation scope | Out of scope by steward ruling: scoping `jit validate <id>` to its own computation, instead of selecting from the whole report, is filed as task 53d20954 under v1.0. |
| DEC-14 REQ-04 placement | Chosen: all of REQ-04, including `jit dep add`'s cycle output, sits in `one-cycle-detector`. Once `GraphError::CycleDetected` carries a path, every constructor in `graph/mod.rs` must supply one, and the shared output classifier renders both commands, so this is one change. Its minimal compile fix outside those layers is `template_expand.rs:426`, which propagates the error, and `template_apply_tests.rs:1406`, which matches `CycleDetected { .. }`; moving template expansion onto the detector stays in `cycle-detector-consumers`. Rejected: splitting the dep-add rendering into `incremental-dependency-add`, which would leave a pathless variant as a bridge. |
| DEC-15 G5 scenario | Chosen: G5 is `jit validate <id>`, as ea7c70e5's manifest defines it (`cost-slope-harness` REQ-05). No scenario runs `validate --scope`. Rejected: treating G5 as scoped validation, which ea7c70e5 does not measure. |
| DEC-16 `cost-slope` gate (steward ruling) | Chosen: every graph task requires the `cost-slope` gate once it exists. Breakdown adds `cost-slope` to every task's gates once 5d151a98 registers it. The manifest leaves it out until then, because an unregistered gate fails batch creation. |
| Parallel edits | Pairs that stay parallel after the dependency edges, with the regions each edits; every task places its new graph tests in its own `#[cfg(test)]` submodule, so test modules do not collide, and the task that lands second rebases. `graph/mod.rs`: `traversal-primitive` ∥ `one-cycle-detector` (walks and closures vs `validate_dag`, `would_create_cycle`, `GraphError`; the detector drops the `is_reachable` call the walk task rewrites); `hierarchy-graph-nodes` ∥ `iterative-dependency-tree` (`GraphNode` trait vs `expand`/`Expansion`); `hierarchy-graph-nodes` ∥ `cycle-detector-consumers` (`GraphNode` trait vs the keyed re-export, `mod.rs:16`); `iterative-dependency-tree` ∥ `cycle-detector-consumers` (`Expansion` vs the re-export); `iterative-dependency-tree` ∥ `linear-transitive-reduction` (`Expansion` vs `compute_transitive_reduction`/`find_redundant_edges`); `iterative-dependency-tree` ∥ `incremental-dependency-add` (`Expansion` vs the new affected-edge function); `cycle-detector-consumers` ∥ `linear-transitive-reduction` and ∥ `incremental-dependency-add` (re-export vs reduction or affected-edge function). `domain/queries.rs`: `traversal-primitive` ∥ `indexed-issue-deletion` (`reach`, `bracket_scope_ids` vs `IssueIndex` removal support). `commands/mod.rs`: `iterative-dependency-tree` ∥ `indexed-issue-deletion` and ∥ `incremental-dependency-add` (`DependencyTreeNode` re-export, `:99`, vs the readiness helper, `:1717-1735`). `commands/graph.rs`: `hierarchy-graph-nodes` ∥ `iterative-dependency-tree` (`resolve_hierarchy` call sites `:519,615,759` vs `build_dependency_tree` and the summary). Every other shared file is ordered by a dependency edge. |
| `batch-create` slope | Its cause is unidentified and outside graph code by reading. The evidence task profiles it and escalates if the cause lies outside `graph/`; fixing it is no criterion here. |

## Investigation sources

- [Investigation](investigation.md): walk table, consumer sweep, test inventory, line baseline and measured cost baseline.
- [ea7c70e5 investigation](../ea7c70e5-cost-gate/investigation.md) §1b, §4c: slope measurements; [ea7c70e5 manifest](../ea7c70e5-cost-gate/breakdown.json): scenario ids and baseline format.
