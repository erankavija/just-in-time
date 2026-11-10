# Investigation: one traversal, one cycle detector, one reverse index (16c53cc2)

Verified against `main` at `f172988ca`. That commit already contains bug 06177584 (`2dbfa068c`, fast-forwarded after the dispatch). `DependencyGraph::expand` with `breadth_first_parents` is therefore current code and no longer pending. Every `file:line` below refers to `f172988ca`.

## Claim classification

Tally: **15 valid-and-open**, **9 already-done**, **3 invalid-as-stated** (27 atomic claims).

### C1 Traversals

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 1a | Six walks in `graph/mod.rs` | valid-and-open, corrected | `traverse` (`mod.rs:192`) is itself a thin wrapper over the free function `traverse_with` (`mod.rs:78`). The separate walks are `is_reachable` (`:311`), `get_transitive_dependents` (`:357`), `get_transitive_dependencies` (`:380`), `has_path_excluding_direct` (`:465`) and `find_shortest_path` (`:528`). On top of these come `breadth_first_parents` (`:222`), the recursive `expand_from` (`:252`) and the recursive `has_cycle_dfs` (`:430`). |
| 1b | `hierarchy.rs` `dependency_closure` is a separate walk | valid-and-open | `hierarchy.rs:644-662`, a private stack DFS over `Issue::dependencies`. Its one caller is `detect_membership_divergences` (`hierarchy.rs:566`, call at `:625`). |
| 1c | `bracket_scope_ids` is a separate walk | **invalid-as-stated** | It already runs on `traverse_with` (`domain/queries.rs:943-956`), with a neighbour closure that returns nothing past a boundary node. |

Complete list of walks over dependency edges in `crates/jit/src` (production code only):

| Walk | Location | Order | Callers |
| --- | --- | --- | --- |
| `traverse_with` (free fn) | `graph/mod.rs:78` | DFS preorder, visited-on-pop, depth counted along the DFS path | `DependencyGraph::traverse` (`mod.rs:193`), `IssueView::reach` (`domain/queries.rs:453`), `bracket_scope_ids` (`queries.rs:943`) |
| `DependencyGraph::traverse` | `mod.rs:192` | wraps `traverse_with` | `commands/graph.rs:468` (`traverse_dependency_edges` ← `show_rdeps_with_depth`, `dispatch/graph.rs:53`; `show_dependencies_with_depth`, `commands/graph.rs:435`, has no caller) |
| `IssueView::reach` | `queries.rs:444` | wraps `traverse_with` | `validation/graph.rs:816-817` (`children_of`), `:979` (`depends_on_target`), `commands/mod.rs:1515-1516` (transition graph-rule slice), test `queries.rs:2165` |
| `breadth_first_parents` | `mod.rs:222` | BFS, parent map | `expand` (`mod.rs:210`) |
| `expand_from` | `mod.rs:252` | recursive unfold along the parent map | `expand` ← `commands/graph.rs:410` (`graph deps`) |
| `is_reachable` | `mod.rs:311` | DFS, early stop | `would_create_cycle` (`:305`) ← `validate_add_dependency` (`:282`); `compute_transitive_reduction` (`:513`) |
| `get_transitive_dependents` | `mod.rs:357` | DFS over reverse index | no production caller; tests `mod.rs:1305` |
| `get_transitive_dependencies` | `mod.rs:380` | DFS | `commands/graph.rs:768` (`graph tree <root>`) |
| `has_cycle_dfs` | `mod.rs:430` | recursive DFS | `validate_dag` (`:416`) |
| `has_path_excluding_direct` | `mod.rs:465` | DFS, edge excluded | `is_transitive` (`:459`), tests only |
| `find_shortest_path` | `mod.rs:528` | BFS, path cloned per enqueue | `validation/repository.rs:624` |
| `find_keyed_cycle` | `graph/keyed.rs:33` | iterative three-colour DFS | `keyed_topological_order` (`keyed.rs:102`), `batch_create.rs:660`, `templates.rs:706` |
| `keyed_topological_order` (second DFS) | `keyed.rs:99-129` | iterative postorder DFS, after a full `find_keyed_cycle` pass | `profile/graph.rs:124` |
| `resolve_hierarchy` container BFS | `graph/hierarchy.rs:359-397` | BFS per container over the reduced edges, level-bounded | `resolve_hierarchy` consumers (section 3) |
| `longest_path` | `hierarchy.rs:508` | recursive, memoised | `resolve_hierarchy` (`:433`) |
| `dependency_closure` | `hierarchy.rs:644` | DFS | `detect_membership_divergences` |
| `ResolvedProfileGraph::transitive_dependencies` | `profile/graph.rs:139` | fold over topological order (package edges) | `profile/graph.rs:321`, `commands/profile.rs:767` |
| `ResolvedProfileGraph::selected_packages` | `profile/graph.rs:160` | BFS (package edges) | `profile/graph.rs:285,391`, `commands/profile.rs:733` |

The following are not walks over the dependency relation:

- `HierarchyResolution::membership_closure` (`hierarchy.rs:297`) walks resolved `children`.
- `cluster_of` (`hierarchy.rs:417`) climbs the parent chain.
- `Expansion::occurrences` / `fold` (`mod.rs:604`, `:619`) walk the expansion tree.
- `expand_artifact_closure` (`domain/artifact_discovery.rs:251`) follows document references.
- `commands/profile.rs:929` `load_package_dependencies` performs I/O loading.
- `validation/graph.rs` has no walk of its own; it goes through `IssueView::reach`.
- No walk exists in `crates/server`, in `commands/*` outside `profile.rs:929`, or in `web/`.

### C2 Test-only API

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 2 | `is_transitive` and `has_path_excluding_direct` have only test callers | valid-and-open | Callers are only `mod.rs:836-921` (five `test_is_transitive_*` tests). `rules.rs:788` `DependencyShapeConfig::is_transitive` is an unrelated method of the same name. |

### C3 HierarchyNode

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 3 | `HierarchyNode` re-declares `id`/`dependencies` and forces `EdgeView` | valid-and-open | The trait at `hierarchy.rs:157-170` (`type Id`, `id`, `dependencies`, `type_name`) re-declares `GraphNode` (`mod.rs:49-58`). `EdgeView` is at `hierarchy.rs:465-476` inside `transitively_reduced_edges` (`:461-490`). Implementations: `Issue` (`hierarchy.rs:172`), `TestNode` (`:695`), `PropNode` (`:1068`), and `FixtureNode` (`crates/jit/tests/fast_issue/hierarchy_vectors_test.rs:33`). `Issue` also implements `GraphNode` at `domain/types.rs:771`. |

### C4 Bracket scope cost

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 4 | `bracket_scope_ids` is $O(V^2 d)$ | **already-done** (6a19e93f, `be754ee04`) | Resolution goes through `IndexedIssues::get`, an id index (`validation/report.rs:340-344`, `Selectable.records: IndexedIssues` at `:249`), over `traverse_with`, which makes it $O(V+E)$. It runs on `jit validate --scope` (`dispatch/validate.rs:76`) and on gate scope selection (`commands/gate_check.rs:1501`, `:4020`), both via `Selectable::scope_membership` (`report.rs:335`). One residue remains: `Selectable::applicable` (`report.rs:318-326`) is $O(R \cdot S)$ in rules × scope members, which is a scan of rules rather than of issues. |

### C5 Cycle detection

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 5a | `validate_dag` recurses through `has_cycle_dfs` with two `HashSet`s and returns bare `CycleDetected` | valid-and-open | `mod.rs:416-456`. The sets are `HashSet<T::Id>` (typed `IssueId`, not `String`, since `e34855dd2`), and an `Id` is cloned into both sets per node. |
| 5b | `find_keyed_cycle` is iterative and returns the cycle path | valid-and-open (as one of several detectors) | `keyed.rs:33-79`. See section 4. |
| 5c | "Two detectors"; batch create, breakdown, template expansion and profile graph use `find_keyed_cycle` | **invalid-as-stated** | There are three mechanisms: (1) `has_cycle_dfs`; (2) `find_keyed_cycle`; (3) `would_create_cycle` → `is_reachable` (`mod.rs:305-334`), which dep add (`dependency.rs:505`) and template apply (`commands/template.rs:1200`, per edge) use. Template **expansion** calls `validate_dag` (`commands/template_expand.rs:423-426`) and drops the result with `.map_err(\|_\| CycleDetected)`. Only template **registry loading** uses `find_keyed_cycle` (`templates.rs:694-717`). The profile graph uses `keyed_topological_order` (`profile/graph.rs:124`). Breakdown has no Rust call site; it reaches batch create (`batch_create.rs:407`). `jit validate` uses `validate_dag` (`validation/repository.rs:601`). |
| 5d | `batch_create::detect_cycle` is a thin wrapper | valid-and-open | `batch_create.rs:651-662`, one caller at `:407`. |
| 5e | …whose four unit tests repeat the `keyed.rs` matrix | **already-done** | Removed in `c25d5733f` (jit:2cbe3ed8). No `test_detect_cycle*` remains. The surviving `test_batch_create_cycle_creates_nothing` (`batch_create.rs:1139`) is a wiring test. |

### C6 Reverse dependencies (REQ-06)

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 6a | `get_dependents` scans every node | **already-done** (e7635f2f, `d3b03a461`) | `mod.rs:352-354` reads the `dependents` index (`mod.rs:119-125`) built in `new` (`:141-163`). |
| 6b | `get_transitive_dependents` is $O(V(V+E))$ | **already-done** | `mod.rs:357-372` reads the index and is $O(V+E)$. It is still a separate walk (REQ-01). |
| 6c | `get_isolated_nodes` calls `get_dependents` per node | **already-done** | `mod.rs:405-413` checks `dependents.contains_key` and is $O(V+E)$. Caller: `validation/repository.rs:603`. |
| 6d | `neighbors(Dependents)` builds the index per call | **already-done** | `mod.rs:167-176` reads `dependents_of` (`:179`). |

REQ-06 is fully met at the graph layer. The index costs $O(V + E \log E)$ (sort + dedup per list, `mod.rs:150-155`). `IssueIndex` (`domain/queries.rs:206-221`) holds a `DependencyGraph<Issue>` and takes candidate dependents from it (`:304-310`), plus `relinked` for replaced records. Proptest owner: `test_dependents_index_queries_equal_their_definitions_over_arbitrary_dags` (`mod.rs:1305`).

### C7 Rule evaluation, scope, deletion (REQ-07)

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 7a | `children_of` scans all issues per visited node | **already-done** (6a19e93f) | `validation/graph.rs:802-819` uses `IssueView::reach` / `IssueView::labelled`. |
| 7b | `linked_issues` scans per firing issue | **already-done** | `validation/graph.rs:912-922` uses `IssueView::dependents` (reverse index). |
| 7c | Issue deletion is $O(D \cdot N)$ | **invalid-as-stated** | `derive_issue_deletion` (`commands/issue.rs:456-513`) clones every issue except the target, then makes one `iter_mut` pass with a `contains` per issue (`:465-478`). That is $O(N \cdot d)$ once, not per dependent. REQ-07's deletion clause is still **open**, because dependents are found by a full scan instead of the reverse index, and every record is cloned. `derive_readiness_intents` (`commands/mod.rs:1633`) then builds an `IssueIndex` over `projected`. |

REQ-07 status: graph rule evaluation and scoped-bracket resolution are done. Only deletion remains.

### C8 Transitive reduction and paths

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 8a | `compute_transitive_reduction` runs $O(d^2)$ traversals per node | valid-and-open | `mod.rs:498-518`: `is_reachable(other, dep)` for every ordered pair. |
| 8b | `find_redundant_edges` repeats it for every node | valid-and-open | `mod.rs:577-598`. Further whole-graph per-node reduction loops repeat the same computation: `validate_integrity` (`validation/repository.rs:619-641`), `derive_reduced_graph_intents` (`commands/dependency.rs:684-700`, also used by `validate --fix` at `commands/validate.rs:327`), `transitively_reduced_edges` (`hierarchy.rs:481-489`), and `add_captured_template_edge` (`commands/template.rs:1216-1229`). |
| 8c | `jit dep add` clones every issue and runs a whole-graph check | valid-and-open, worse than stated | `derive_batch_dependency_add` (`dependency.rs:472`) clones into `candidate` (`:497`, via `candidate_issues` `:658-674`), clones again (`:517`), and clones once more for `acyclic_candidate` (`:520`). It runs `find_redundant_edges` over the whole graph (`:525-531`). `derive_reduced_graph_intents` (`:623`) then builds a fourth graph, reduces every node, and does a linear `captured_issue` find per node (`:694`, `:377-382`), which is $O(V^2)$. `projected` (`:627-639`) is $O(V \cdot \lvert intents \rvert)$, and `derive_readiness_intents` (`:640`) builds another graph. Under the default policy `Reject` (`commands/mod.rs:2468-2471`) the graph count is at least 4, plus one per valid edge. |
| 8d | The batch reject path rebuilds per edge on a fresh clone | valid-and-open | `dependency.rs:560-579`: per valid edge, `candidate_issues` (full clone), then `dependency_graph`, then `find_redundant_edges`. Template apply does the same per edge (`template.rs:1191-1229`: new graph + `validate_add_dependency`, then a new graph + whole-graph reduction). |
| 8e | `resolve_hierarchy` reduces on `GET /graph`, tree, export and artifact inventory | valid-and-open | Call sites: `crates/server/src/routes.rs:412`; `commands/graph.rs:519` (export), `:615` (batch export), `:759` (tree); `commands/archive.rs:52-53` → `HierarchyResolution` passed to `domain/artifact_inventory.rs:377`; `test_taxonomy.rs:73`. |
| 8f | `find_shortest_path` clones the path per enqueued edge | valid-and-open | `mod.rs:551-559`, with visited-on-pop, so a node can be enqueued several times. The single caller (`validation/repository.rs:624`) runs only on the first violation, because it returns `Err`. |
| 8g | The transitive depends-on rule runs one BFS per (source, target) pair | **already-done** | `depends_on_target` (`validation/graph.rs:966-982`) makes one `reach` per source and tests each reached issue with `target.matches`. REQ-08's first sentence holds. Its second sentence (shortest path from a predecessor map) is open. |

### C9 Cycle error surfacing

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 9 | Cycle errors carry no path | valid-and-open | `GraphError` (`mod.rs:62-69`) has `CycleDetected` (unit) and `NodeNotFound { id }`. Its message, "Cycle detected: adding dependency would create a cycle" (`mod.rs:64`), is the text `jit validate` shows when `validate_dag` fails (`repository.rs:601`, `?` into `anyhow`), and the wording is wrong for validate. Classification downcasts in `output/failure.rs:513-519` to `ErrorCode::CycleDetected` (`CYCLE_DETECTED`, exit 4; `output.rs:964`, `:1077`, `:3024`). `jit dep add` names only the requested edge endpoints: `JsonError::cycle_detected(from, requested)` (`output.rs:1208-1219`, `details: {from, to}`) and the batch `rejected[].message` (`failure.rs:734-736`). Human output reads "- <to>: Cycle detected: adding dependency would create a cycle" (`docs/how-to/dependency-management.md:176`). Other cycle errors: `BatchValidationProblem::Cycle { keys }` (`batch_create.rs:117`, carries the path), `TemplateConfigError::CyclicDependsOn { template, role }` (`templates.rs:84`, first role only), `ProfileGraphError::DependencyCycle { cycle }` (`profile/graph.rs:221`, full path). The server maps `CycleDetected` to 409 (`crates/server/src/routes.rs:45`). `docs/reference/error-codes.md:15` and `docs/reference/exit-codes.md:15,37` document the code. |

### C10 Stack depth

| # | Claim | Class | Evidence |
| --- | --- | --- | --- |
| 10 | A 100,000-node chain overflows `validate_dag` | valid-and-open (reasoned, not executed) | `has_cycle_dfs` (`mod.rs:430-456`) recurses once per chain node. Each frame holds `&self`, the node, two `&mut HashSet`, and a live `dependencies()` iterator, and the recursion clones an `IssueId(String)` (`domain/identity.rs:32`) into two sets. At roughly 100–200 B per frame in release, $10^5$ frames need 10–20 MB, which exceeds the 8 MiB main-thread default. No `stack_size` or `RUST_MIN_STACK` is configured in `crates/`. The server runs validation on tokio blocking threads (2 MiB default). The same depth hazard exists in `expand_from` (`mod.rs:252`, for `graph deps --depth 0`), `Expansion::fold` (`:619`) and `hierarchy::longest_path` (`hierarchy.rs:508`, which runs on every `resolve_hierarchy`). REQ-05 names only cycle detection and DAG validation. This was not verified by running code, as the brief required. |

## Prior-art sweep

- **e7635f2f** (done) built the reverse index in `DependencyGraph::new` at commit `d3b03a461`. An invoker ruling names it the canonical primitive for 16c53cc2 REQ-06. Scope excluded traversal unification and the cycle detector.
- **6a19e93f** (done) did the following:
  - Rulings in its description: graph rule neighbour resolution goes through the reverse index; id/prefix resolution has one indexed form on `IssueIndex`; `require_issue_in_capture` goes through `IdIndex`.
  - Commits: `fb38ed248` ("one traversal": `IssueView::reach` over `traverse_with`) and `be754ee04` (`bracket_scope_ids` and selection through one index).
  - Evidence: `dev/benchmarks/cost-evidence-45d0a971/README.md:91` (graph-rule smoke).
- **b697a3f7** completion report: `dev/archive/b697a3f7-one-mutation-path/active/b697a3f7-one-mutation-path/completion-report.md:30` lists e7635f2f and 6a19e93f under REQ-22.
- **45d0a971** harness: `scripts/benchmark-cost-evidence.sh`. Its `dep` scenario times `jit dep add` against declaration size, not graph size.
- **ea7c70e5** (backlog; planning node 5bf8117c `ready`; breakdown a58224a2) is the cost-slope harness, one gate measuring $c(10N)/c(N)$. The harness is not yet on main (no `scripts/benchmark-slope*`). Manifest key `cost-slope-harness` in ea7c70e5's draft breakdown delivers it, together with the `dev/benchmarks/cost-slope/` scenario format. Its investigation, `dev/active/ea7c70e5-cost-gate/investigation.md` (§1b, §4c), records the measured main-branch slopes. Its Notes declare `graph/`, `validation/graph.rs` and `commands/dependency.rs` out of scope and say the gate enforces only the scenarios that pass at main, with 16c53cc2 tightening the rest.
- `dev/archive/9876a23a-one-validation-report/active/investigation.md:300,475` defers graph queries to 16c53cc2.
- `dev/archive/2195c98f-semantic-types/active/plan.md:417` (DEC-05) leaves evaluation algorithms to 16c53cc2.
- No study or decision document on traversal unification exists under `dev/studies` or `dev/architecture`.

## Consumer sweep

Paths are on `f172988ca`. `dev/benchmarks/**` raw logs and `dev/archive/**` are dated evidence and are excluded.

| Symbol | Production consumers | Test consumers | Docs / dev |
| --- | --- | --- | --- |
| `is_transitive` | none | `graph/mod.rs:836-921` | none |
| `has_path_excluding_direct` | `is_transitive` (`mod.rs:461`) | via above | none |
| `has_cycle_dfs` | `validate_dag` (`mod.rs:416`) | via `validate_dag` | `dev/vision/document-graph-implementation-plan.md:277-311` (a different `dfs_detect_cycle` in a vision sketch) |
| `validate_dag` | `validation/repository.rs:601`, `commands/template_expand.rs:423-426` | `graph/mod.rs:698,801,818`; `tests/fast_docs_templates/template_apply_tests.rs:1870` (`store_is_acyclic`) | rustdoc link `template_expand.rs:375` |
| `validate_add_dependency` / `would_create_cycle` / `is_reachable` | `commands/dependency.rs:505`, `commands/template.rs:1200` | `graph/mod.rs:712-780` | `docs/concepts/guarantees.md:23-31`, `docs/concepts/design-philosophy.md:207-225` (stale `is_reachable` sample) |
| `batch_create::detect_cycle` | `batch_create.rs:407` | `batch_create.rs:1139` (wiring) | rustdoc `batch_create.rs:647` |
| `GraphError::CycleDetected` | `mod.rs:299,423`; `template_expand.rs:426`; `output/failure.rs:517` | `output/failure.rs:900,1637,1703`; `tests/fast_docs_templates/template_apply_tests.rs:1400-1408` | — |
| `ErrorCode::CycleDetected` | `output.rs:964,1040,1077,1210`; `output/failure.rs:734,754`; `dispatch/dep.rs:75`; `dispatch/apply.rs:52`; `crates/server/src/routes.rs:45` | `output.rs:3024`; `schema.rs:1368-1375`; `output/failure.rs:1649`; `routes.rs:1232`; `tests/cli_issue/error_json_tests.rs:28`; `tests/cli_issue/command_exit_code_projection_tests.rs:71,588,802,809` | `docs/reference/error-codes.md:15`, `docs/reference/exit-codes.md:15,37`, `docs/how-to/dependency-management.md:176`, `docs/how-to/custom-gates.md:1105-1108` |
| `HierarchyNode` | `hierarchy.rs:157,172`; generic bound of `resolve_hierarchy`, `HierarchyResolution`, `transitively_reduced_edges` | `hierarchy.rs:695,1068`; `tests/fast_issue/hierarchy_vectors_test.rs:15,33` | `docs/concepts/hierarchy-resolution.md:11` (module path only) |
| `EdgeView` | `hierarchy.rs:465-489` | — | — |
| `compute_transitive_reduction` | `validation/repository.rs:620`; `commands/dependency.rs:584,701`; `commands/template.rs:1224`; `hierarchy.rs:485` | `graph/mod.rs:968-1009,1351` | — |
| `find_redundant_edges` | `commands/dependency.rs:527,566` | `graph/mod.rs:1351` | — |
| `find_shortest_path` | `validation/repository.rs:624` | `graph/mod.rs:925,942,1351` | — |
| `get_dependents` | `domain/queries.rs:306` | `graph/mod.rs:1305` | — |
| `get_transitive_dependents` | none | `graph/mod.rs:1305` | — |
| `get_transitive_dependencies` | `commands/graph.rs:768` | `graph/mod.rs:1152,1378` | — |
| `traverse` | `commands/graph.rs:468` | `graph/mod.rs:1055-1152,1305,1378`; CLI `tests/cli_query_graph/graph_depth_tests.rs:180-260` (rdeps) | `dev/TESTING.md:69` |
| `traverse_with` | `mod.rs:193`; `domain/queries.rs:453,943` | indirect | — |
| `expand` / `Expansion` / `fold` / `occurrences` | `commands/graph.rs:410-426`; `output/graph.rs:78` (`reference`) | `graph/mod.rs:1170-1252`; `tests/cli_query_graph/graph_depth_tests.rs:87-154` | `docs/reference/cli-commands.md` (graph deps) |
| `dependency_closure` | `hierarchy.rs:625` | (test-local twin `hierarchy.rs:1119`) | — |
| `bracket_scope_ids` | `validation/report.rs:340` | `domain/queries.rs:974` (`scope_of`), `:1382-1457,1588`; doctest `:890-918`; `validation/selection_proptests.rs:283` | archive plans only |
| `find_keyed_cycle` | `keyed.rs:102`; `batch_create.rs:660`; `templates.rs:706`; re-export `mod.rs:16` | `keyed.rs:145-195,348,355`; `graph/mod.rs:1399` | `dev/TESTING.md:69` |
| `keyed_topological_order` | `profile/graph.rs:124` | `keyed.rs:232-322,348-398` | — |
| `resolve_hierarchy` (transitive reduction consumer) | `crates/server/src/routes.rs:412`; `commands/graph.rs:519,615,759`; `commands/archive.rs:53`; `test_taxonomy.rs:73` | `visualization.rs:488-610` (tests); `tests/fast_docs_templates/artifact_inventory_tests.rs`, `artifact_discovery_tests.rs`; `tests/fast_issue/hierarchy_vectors_test.rs:60` | `docs/concepts/hierarchy-resolution.md`, `docs/concepts/containment-and-completion.md:56` |

`web/` references none of these, and `CYCLE_DETECTED` does not occur in `web/src`. Docs that describe the algorithm and will go stale: `docs/concepts/guarantees.md:23-31,695`, `docs/how-to/dependency-management.md:176-210`, `docs/concepts/design-philosophy.md:207-225`, `dev/TESTING.md:69-70`.

## Primitive verification

- **`find_keyed_cycle` path.** On a back edge to a `Visiting` key, it returns `path[entry..] ++ [target]` (`keyed.rs:60-68`). `path` mirrors the active DFS frames, so consecutive keys are edges and the result is a closed cycle. It is iterative, using an explicit `(key, next-edge)` stack (`:43-75`). Edges to keys absent from the adjacency are skipped (`:56-58`). A repeated key takes the edges of its last entry (`:34`), but every entry is still tried as a root (`:37`). Cost is $O(V+E)$ plus one $O(\lvert path \rvert)$ `position` on return. Gap: no proptest proves "reports a cycle exactly when one exists" or "the path is a cycle". `prop_find_keyed_cycle_reports_none_for_dags` (`mod.rs:1399`) covers only DAGs. `prop_keyed_topological_order_refuses_exactly_the_cyclic_graphs` (`keyed.rs:348`) checks agreement with `find_keyed_cycle`, not cycle validity.
- **`keyed_topological_order`** runs `find_keyed_cycle` and then a second full DFS (`keyed.rs:102-129`). One iterative three-colour DFS can produce both the postorder and the cycle.
- **`traverse_with` order.** Preorder DFS, with visited marked on pop and the depth bound counted along the DFS discovery path (`mod.rs:96-108`). With a bound, the result depends on neighbour order and is not distance-based. On `A→B→C→D` plus `A→C` with depth 2, DFS reaches `C` through `B` at depth 2, never expands it, and then skips `A→C`. `D` (distance 2 via `A→C→D`) is therefore missed. `test_traverse_dependencies_respects_depth_bound` (`mod.rs:1066-1079`) **codifies this**: it expects `{B, C}` at depth 2. `expand` now uses breadth-first distance (`breadth_first_parents`), so `graph deps --depth 2` and `graph rdeps --depth 2` already disagree on the depth meaning.
- No caller depends on DFS preorder sequence. Order-sensitive assertions (`ids(...)` at `mod.rs:1058,1113,1121,1131`) are depth-1 or single-element. `reach` results are consumed as sets or `any` (`validation/graph.rs:816,979`; `queries.rs:956` collects into a `HashSet`). The transition slice order (`commands/mod.rs:1514-1518`) feeds rule evaluation. Rdeps CLI tests assert membership or single elements only (`graph_depth_tests.rs:193-255`). `rdeps` JSON order is user-visible but undocumented as ordered.
- **Reverse index dedupe.** Yes: `sort_unstable_by(id)` + `dedup_by(id)` per list (`mod.rs:150-155`).
- **Dep add candidate check.** It is whole-graph. The cycle test itself is one `is_reachable(to, from)` per new edge on a full graph (`dependency.rs:502-509`). Redundancy is `find_redundant_edges` over the whole candidate graph (`:525`), filtered afterwards to edges out of the source (`:532-538`).
- **D3: one BFS-with-predecessor primitive.**
  - Every reachability-family walk can derive from it: `is_reachable` (stop predicate), the transitive closures, `dependency_closure`, `bracket_scope_ids` (neighbour fn that halts at the boundary), `reach` (admit predicate), the `resolve_hierarchy` container BFS (admit = level check, distance needed), `breadth_first_parents` (it *is* that BFS), and `find_shortest_path` (multi-source BFS seeded with `from`'s other dependencies, path rebuilt from predecessors).
  - Per-node reduction with a shared visited set also needs **multi-source** start: seed with the dependencies of each dependency, and mark any direct dependency that gets reached as redundant.
  - `has_path_excluding_direct` needs an edge-level exclusion, or the same multi-source seeding.
  - Cycle detection with a path, and topological order (`keyed_topological_order`; `longest_path` needs one too), need DFS colouring or Kahn peeling. These are the separate "one cycle detector", not the traversal.
  - Expansion tree unfolding (`expand_from`) and `fold` are recursions over the BFS parent tree. They can be made iterative but are not graph walks.
- **Cycle check cost for REQ-03 / REQ-10.** Running the single detector over the whole graph on every dep add costs $O(V+E)$. A detector that accepts a root set and is seeded with `to` over the graph plus the new edge keeps dep add proportional to the subgraph reachable from `to`, and yields the path.

## Architecture fit

- **Pure layers.** `graph/` and `domain/` are I/O-free. Module coupling is mutual: `graph/hierarchy.rs:143-145,172,566` uses `domain::Issue`, `IssueId`, `HierarchyConfig` and `labels`, and `domain/types.rs:771` and `domain/queries.rs:13` use `graph`. `detect_membership_divergences` and `dependency_closure` are `Issue`-specific code inside `graph/`.
- **Reusable holders.**
  - `IssueIndex` (`domain/queries.rs:206`) already owns a `DependencyGraph<'a, Issue>` (`:209`), and `IssueView::reach` (`:444`) is the domain-side adapter over `traverse_with`.
  - `validation/graph.rs` evaluators take `IssueView` (e.g. `:802`, `:912`, `:966`), so they already sit on the graph index.
  - `validation/repository.rs:599-600` builds its own `DependencyGraph` for integrity.
  - `validation/report.rs` resolves through `IndexedIssues`, an id index without a graph.
- **Commands orchestrate.** `commands/dependency.rs` builds graphs from cloned slices (`:676`). `commands/validate.rs:327` reuses `dependency::derive_reduced_graph_intents` (a commands-to-commands call). `commands/template.rs:1191` repeats the dep-add derivation inline for template edges, a parallel variant of the same capability (`@/inv/convention-convergence`).
- **Template expansion** keeps a private `ProspectiveNode: GraphNode` (`template_expand.rs:439`) to call `validate_dag`. A keyed detector over the delta adjacency would remove it.
- **Generic node shape.** `HierarchyNode` can become `GraphNode` plus `fn type_name`, either as a supertrait or as `trait HierarchyNode: GraphNode`. This removes `EdgeView` and lets `resolve_hierarchy` build `DependencyGraph::new(nodes)` directly.

## Architectural-invariant check

| Layer | Touched by | Invariant | State |
| --- | --- | --- | --- |
| `graph/` | REQ-01–06, 09, 11 | architecture-dependency-direction | Pure; no I/O. Imports from `domain` (`hierarchy.rs:143-145`) already exist. `#[cfg(test)]` construction counter at `mod.rs:127-135`. |
| `graph/` | REQ-03 | dag-acyclic | Three detection mechanisms (C5c) currently enforce it. |
| `domain/queries.rs` | REQ-01, 07 | one-computation | `bracket_scope_ids` and `reach` already derive from `traverse_with` (`:453`, `:943`). |
| `validation/graph.rs` | REQ-07, 08 | history-independent-cost | Neighbour resolution is indexed (`:816-817`, `:912-922`, `:979`). |
| `validation/repository.rs` | REQ-04, 05, 09 | one-computation | Duplicates whole-graph reduction (`:619-641`) instead of calling `find_redundant_edges`. |
| `commands/dependency.rs` | REQ-10 | history-independent-cost, derived-state-coherence | Full clones and several graph builds per add (C8c/d). The single read of the capture (`publish_captured_dependency_mutation`, `:205-268`) is respected. |
| `commands/issue.rs` | REQ-07 | history-independent-cost | $O(N)$ scan + clone (`:465-478`). |
| `commands/template.rs`, `template_expand.rs` | REQ-03, 10 | convention-convergence | Inline per-edge reduction (`template.rs:1191-1229`); private `ProspectiveNode` (`template_expand.rs:439`). |
| `output/`, `crates/server` | REQ-04 | architecture-dependency-direction | The cycle path must arrive typed through `GraphError` and be rendered in `output/failure.rs`, `output.rs:1208`, and `routes.rs:45` (409). |

## Test inventory

**Graph layer (`graph/mod.rs`).**

- Unit tests:
  - Construction and cycles: `test_generic_graph_with_test_nodes` `:663`, `test_generic_graph_roots` `:683`, `test_generic_graph_cycle_detection` `:698` (duplicates `test_validate_dag_detects_cycle` `:818`).
  - Add-dependency checks: `test_validate_add_dependency_*` `:712,725,746,763`, `test_get_roots_returns_issues_with_no_dependencies` `:783`, `test_validate_dag_success_for_valid_graph` `:801`.
  - `test_is_transitive_*` ×5 `:836-905`.
  - Paths and reduction: `test_find_shortest_path_returns_alternative_nodes_in_order` `:925`, `test_graph_queries_skip_absent_nodes` `:942`, `test_compute_transitive_reduction_*` ×3 `:968,989,1009`.
  - `test_traverse_*` ×8 `:1055-1152`. `:1152` duplicates the proptest at `:1378`.
  - `test_expand_*` ×3 `:1170,1192,1209`.
- Proptests:
  - `test_expand_unfolds_each_node_once_at_its_distance_over_arbitrary_dags` `:1252`
  - `test_dependents_index_queries_equal_their_definitions_over_arbitrary_dags` `:1305` (REQ-06 owner)
  - `test_graph_queries_borrow_nodes_from_the_input_set` `:1351`
  - `prop_traverse_unlimited_matches_transitive_dependencies` `:1378` (one direction only)
  - `prop_find_keyed_cycle_reports_none_for_dags` `:1399` (DAGs only)
- Generators: `dag_from_masks` (`mod.rs:1229`), `adjacency_from_masks` (`keyed.rs:331`), `test_harness::arbitrary_dag` (`test_harness.rs:21`). These are three DAG generators, and none produces cyclic graphs except `adjacency_from_masks` filtered at `keyed.rs:367`.

**Missing for REQ-11:**

- A reference-closure match for traversal in the Dependents direction is covered only via `:1305`.
- Detector completeness on cyclic graphs, and validity of the reported path.
- Reduction preserving reachability and leaving no redundant edge (`hierarchy.rs:1216` covers resolution invariance only).

**`keyed.rs`:** unit tests `:145-195` (9 `find_keyed_cycle`) and `:232-322` (9 `keyed_topological_order`); proptests `:348,362,393`.

**`hierarchy.rs`:** unit tests `:730-1041`; proptests `:1140,1158,1216,1267`; test-local reference `dependency_closure` `:1119` and `longest_path` `:1098`.

**`domain/queries.rs` bracket scope:** `:1382,1395,1410,1440,1457,1588`, doctest `:890-918`.

**Outside graph/ repeating the cycle matrix (REQ-12 candidates):**

- `templates.rs:1478` `test_cyclic_depends_on_rejected`, `:1497` `test_self_dependency_is_cycle` (repeats the keyed self-loop case), `:1680` `test_acyclic_chain_accepted`.
- `commands/template_expand.rs:966` `test_validate_delta_acyclic_accepts_the_plan_spine`, `:997` `test_validate_delta_acyclic_rejects_a_prospective_cycle`. `:1064` `…_models_transform_removals` tests its own removal modelling and stays.
- `tests/fast_rules/validation_tests.rs:69` `test_validation_detects_cycle` (wiring).
- `tests/fast_docs_templates/template_apply_tests.rs:1337` `test_apply_rejects_prospective_cycle_and_creates_nothing`, `:1945` `prop_apply_always_yields_acyclic_dag`.
- `profile/graph.rs:334` `test_resolved_profile_graph_reports_a_cycle_with_all_package_ids`; `commands/profile.rs:3578` `test_apply_profiles_rejects_a_dependency_cycle_before_applying_anything`.
- `batch_create.rs:1139` (wiring, keep one).
- CLI: `tests/cli_issue/error_json_tests.rs:28`, `tests/cli_issue/command_exit_code_projection_tests.rs:71,588,802,809`, `tests/fast_issue/dep_add_atomic_tests.rs:189,235`, `tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:208`.

**Outside graph/ repeating the reduction matrix:**

- `tests/fast_issue/transitive_reduction_validation_tests.rs`: `:60,88,121,157,178,225,255`; the dep-add cases `:312-465` are wiring.
- `tests/fast_issue/dep_add_atomic_tests.rs:147,286`.

## Measured cost baseline (ea7c70e5)

Source: `dev/active/ea7c70e5-cost-gate/investigation.md` §1b (cause table) and §4c (graph axis). Method: CPU and wall medians from a `/proc/self/io` + `wait4` wrapper (§4a). Fixture: layered DAG, width 50, every issue past layer 0 depending on two issues of the previous layer, no redundant edge. Binary: the 2026-11-09 tip build (§ header). The graph code it measured has the same reduction, validation and dep-add code as `f172988ca`; 06177584 touched only `expand`. `crates/` is unchanged from `f172988ca` to the current main `9c2209929`.

| Scenario (ea7c70e5 REQ-05 id) | $r$ 300→3 000 | $r$ 1 000→10 000 |
| --- | --- | --- |
| G3 `validate` | 39 | 287 |
| G5 `validate <id>` | — | 323 |
| G1 `dep add <a> <b>` | 117 | 469 |
| `batch-create` (fixture generator, no scenario id) | 0.09 s → 1.52 s ($r \approx 17$) | 20.3 s at 10 000 |

The scenario ids come from `dev/active/ea7c70e5-cost-gate/breakdown.json`, `cost-slope-harness` REQ-05. **G5 is `validate <id>`, not scoped validation.** No scenario runs `validate --scope <C>`. G1b (`dep add` of an already-implied edge) is the redundancy-rejection path. G2/G4/G6–G9 are `query available`, `graph deps --depth 0` (layered and diamond-dense), `graph rdeps --depth 0`, `issue delete`, and `graph export`.

### Cause analysis verified

The ea7c70e5 line numbers refer to `02ccca457`, before 06177584. Current lines:

- **Confirmed: `compute_transitive_reduction` runs `is_reachable` per ordered dependency pair.** See `graph/mod.rs:498-518`, with `is_reachable` at `:311`. On this fixture $d = 2$, so the $d^2$ factor is constant. The quadratic comes from each `is_reachable(other, dep)` exploring the other dependency's whole descendant set: every issue reaches all lower layers, about $V/2$ nodes on average. Whole-graph cost is $\Theta(V \cdot (V+E))$, so $r \approx 100$ is expected for $10\times$. The measured 287 adds hashing and cache effects on top.
- **Confirmed: `find_redundant_edges` calls it per node** (`mod.rs:577-598`). Dep add calls it at `commands/dependency.rs:525-527` and, under the default `Reject` policy, again per valid edge at `:564-567`. The clone of every issue is `candidate_issues` (`:658-674`), called at `:497`, `:520` and `:564`, plus the bare `issues.to_vec()` at `:517`.
- **Confirmed: `validate_integrity` calls it per issue** (`validation/repository.rs:619-621`). G5 inherits it because `jit validate <id>` and `--scope` build the whole `ValidationReport` (`validation/repository.rs:329`) and then select from it (`validation/report.rs:595-597`, `dispatch/validate.rs:76`).
- **Incomplete for G1.** Dep add also runs `derive_reduced_graph_intents` (`dependency.rs:623`, body `:684-700`) whenever an edge is added. It does a second whole-graph per-node reduction plus a linear `captured_issue` find per issue (`:694`, `:377-382`), which is $O(V^2)$ by itself. That explains why G1's ratio exceeds G3's.

### What stays superlinear once reduction is $O(V+E)$ per node

REQ-09 as worded bounds the work **per node**. A whole-graph pass over $V$ nodes is then still $O(V \cdot (V+E))$, and on this fixture each node's descendant set is $\Theta(V)$. So G3 and G5 stay at about $r \approx 100$ under REQ-09 alone. An exact whole-graph redundancy check is as hard as transitive closure in the worst case, so no $O(V+E)$ algorithm exists for arbitrary DAGs.

A pruning that does fit this fixture:

- Give each node a longest-path rank in one $O(V+E)$ topological pass. `hierarchy::longest_path` (`hierarchy.rs:508`) already computes this rank, recursively.
- Bound each per-node walk at rank $\le \min$ rank of the node's direct dependencies.
- This is sound because $x$ reaching $w$ implies $\text{rank}(x) > \text{rank}(w)$.
- On the layered fixture, every other dependency sits in the same layer as the target, so each walk stops immediately and G3 becomes linear.
- The worst case is unchanged.

| Path | Remaining superlinear work after per-node $O(V+E)$ reduction | Needs |
| --- | --- | --- |
| G3 `validate` | whole-graph reduction loop `repository.rs:619-641`, $V$ walks of $\Theta(V)$ each | rank pruning or a REQ-09 decision |
| G5 `validate <id>` | same; computes the whole report | as G3; ea7c70e5 records "per-issue validation computing the whole report is one-computation by design" (§6) |
| G1 `dep add` | `find_redundant_edges` on the whole candidate graph (`dependency.rs:525`); per-edge singleton rebuild (`:560-579`); `derive_reduced_graph_intents` whole-graph reduction and $O(V^2)$ `captured_issue` scans (`:684-700`); `projected` is $O(V \cdot \lvert\text{intents}\rvert)$ (`:627-639`) | REQ-10, plus replacing `derive_reduced_graph_intents` and the `captured_issue` scans with an id index. An edge $u \to w$ can make $x \to y$ redundant only for $x \in \text{anc}(u) \cup \{u\}$ and $y \in \text{desc}(w) \cup \{w\}$, so one ancestor walk and one descendant walk bound the check. |
| G1b | the same up to the rejection (`:540-579`); `derive_reduced_graph_intents` does not run | REQ-10 |
| `batch-create` | **no graph rebuild per issue or per edge.** The graph work is one `find_keyed_cycle` ($O(V+E)$, `batch_create.rs:407`) and one `IssueIndex` in `derive_draft_promotions` (`commands/mod.rs:1747-1762` → `domain/queries.rs:587`). Per-entry work in `collect_batch_problems_from_declarations` (`batch_create.rs:349-470`: local rules via `derive_write_validation`, `commands/mod.rs:1394-1418`), `batch_drafts` (`:474-521`) and `finalize` (`repository_state/mutation.rs:854-880`, `image.entry` is a `BTreeSet`/map lookup, `image.rs:1059-1068`) is constant or logarithmic per entry by reading. The superlinear cause is **unverified** and not in graph code as far as reading shows. `jit issue batch-create` validates twice (`batch_create.rs:287` and `:310`), a constant factor. | profiling (out of 16c53cc2's graph scope unless it lands in `graph/`) |

The rest of the validate path is linear by reading: `validate_dag`, `get_isolated_nodes`, the readiness-coherence pass (`repository.rs:647-670`, one `build_issue_map`), and graph rules. A fresh `jit init` declares only the local `label-format` rule (`.jit/rules.toml`), so no graph-rule evaluator runs on these fixtures. The `find_shortest_path` path clone (`mod.rs:551-559`) runs only on a violation, and these fixtures have none.

### Scenario files and enforced marking

`dev/benchmarks/cost-slope/` **does not exist** on main `9c2209929`. The ea7c70e5 manifest (`breakdown.json`, `cost-slope-harness` REQ-08–REQ-10) specifies the following:

- `dev/benchmarks/cost-slope/baseline.json` records, per scenario, ratios, thresholds, gated metrics, the 20-run spread and **enforced status** at a named main commit.
- A scenario is enforced exactly when every gated metric is within threshold at that commit, and each scenario over threshold is marked.
- `validate`, `validate <id>` and `dep add` are named among the recorded failures.
- The harness reads the enforced set from that file and nowhere else.
- A non-enforced scenario is printed and never changes the exit status (exit 0 pass, 1 enforced breach, 75 environment).
- `dev/benchmarks/cost-slope` is listed under `permanent_paths`.

16c53cc2 therefore flips G1, G1b, G3 and G5 to enforced by editing `baseline.json`. That file belongs to ea7c70e5's deliverable, and its existence on main is a precondition.

## Line baseline

Command: `python3 scripts/production-lines.py f172988ca` (module totals) and `python3 scripts/production-lines.py --file <path>` (working tree = `f172988ca`, clean). The second figure adds `--strip-line-comments`.

| Path | Production lines | Without `//` lines |
| --- | --- | --- |
| `crates/jit/src/graph/` (module total) | 887 | — |
| `crates/jit/src/graph/mod.rs` | 426 | 413 |
| `crates/jit/src/graph/hierarchy.rs` | 378 | 348 |
| `crates/jit/src/graph/keyed.rs` | 83 | 78 |
| `crates/jit/src/validation/graph.rs` | 840 | 783 |
| `crates/jit/src/validation/repository.rs` | 792 | 785 |
| `crates/jit/src/commands/dependency.rs` | 674 | 673 |
| `crates/jit/src/commands/issue.rs` | 792 | 768 |
| `crates/jit/src/domain/queries.rs` | 640 | 630 |
| `crates/jit/src/commands/batch_create.rs` | 450 | 423 |
| `crates/jit/src/commands/template_expand.rs` | 291 | 279 |
| `crates/jit/src/commands/template.rs` | 1169 | 1153 |
| crate total (`TOTAL production`) | 77875 | — |

At the pre-06177584 commit `5cd82722c` the `graph` module was 850 and the total 77834. 06177584 added 37 graph lines.
