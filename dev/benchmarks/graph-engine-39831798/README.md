# Graph-engine cost and simplicity evidence (jit:39831798)

Evidence for epic 16c53cc2 at its finished tip: the cost-slope run over the graph scenarios, the
100,000-issue chain results, a `batch-create` profile, and the line delta against `f172988ca`.

## Harness run

- **Command:** `scripts/benchmark-cost-slope.sh --write-baseline --out dev/benchmarks/graph-engine-39831798/cost-slope-run.json`.
  [`cost-slope-run.json`](cost-slope-run.json) is that run's verdict document; the same run wrote
  [`../cost-slope/baseline.json`](../cost-slope/baseline.json) through the harness's tightening
  procedure.
- **Commit:** `26db8218b40e7692893b5ebcc704e597148aa446` (main, contains 7a794c55), `source_dirty`
  false. The harness built it with `cargo build --release --locked -p jit` (29.2 s).
- **Binary sha256:** `a22809ffda9c40c7a0e690b3e834e98f65c52cc50e5d06c6ceea4263405f567a`.
- **Host:** AMD Ryzen 9 5900X, 24 logical CPUs; 1-minute load 4.87 before, 3.37 after
  (`host` in the run document). Post-build runtime 28.5 s, fixtures 5.4 s.
- **Exit:** 0; 35 scenarios, 34 enforced, 1 over threshold (G8).
- **Enforced-set check:** `scripts/benchmark-cost-slope.sh` against the regenerated baseline, at
  `5f47489b6` (a test-comment change only; same binary sha256), load 0.19 at start, exited 0 with
  the summary `35 scenarios, 34 enforced, 1 over threshold; exit 0`; every gated graph ratio stayed
  within 0.95 % of the recorded run.

## Graph scenarios before and after

Gated metric `instructions:u`, threshold 10; CPU-time ratio beside it (advisory). "Before" is the
baseline 25b58c05 recorded: its first record (`git show 83d0188f7:dev/benchmarks/cost-slope/baseline.json`,
measured at `dde75cd24`) and its current record (`git show 26db8218b:dev/benchmarks/cost-slope/baseline.json`,
measured at `83d0188f7`). G9 measured `graph export` in the first record and `graph tree --json` in
the second, so only the second is comparable for G9.

| Scenario | Command | Before, first (instr / CPU) | Before, current (instr / CPU) | After (instr / CPU) | Verdict after | Enforced after |
|---|---|---|---|---|---|---|
| G1 | `dep add` | 119.00 / 102.11 | 119.65 / 102.78 | 9.13 / 5.79 | pass | yes |
| G1b | `dep add` of an implied edge | 96.99 / 60.39 | 98.43 / 63.67 | 9.16 / 5.81 | pass | yes |
| G2 | `query available` | 7.45 / 4.20 | 7.70 / 4.76 | 7.82 / 4.16 | pass | yes (before: yes) |
| G3 | `validate` | 70.23 / 58.81 | 71.09 / 56.09 | 9.24 / 7.14 | pass | yes |
| G4 | `graph deps --depth 0`, layered | 13.31 / 7.48 | 13.53 / 6.82 | 8.93 / 5.17 | pass | yes |
| G5 | `validate <id>` | 90.11 / 68.53 | 91.01 / 70.13 | 8.26 / 5.89 | pass | yes |
| G6 | `graph deps --depth 0`, diamond | 27.79 / 8.63 | 28.42 / 9.17 | 8.58 / 3.64 | pass | yes |
| G7 | `graph rdeps --depth 0` | 8.40 / 4.82 | 8.56 / 5.40 | 8.69 / 4.81 | pass | yes (before: yes) |
| G8 | `issue delete`, growing dependents | 11.69 / 6.11 | 11.96 / 6.88 | 11.97 / 6.60 | **fail** | no |
| G9 | `graph tree --json` | (`graph export`) 8.00 / 4.74 | 115.41 / 82.39 | 8.64 / 4.57 | pass | yes |
| G10 | `validate`, dense layered (reported, REQ-05) | 768.80 / 128.96 | 787.83 / 147.02 | 6.63 / 2.62 | pass | yes |

Source: `scenarios[].metrics.instructions.ratio` and `scenarios[].metrics.cpu_ms.ratio` in each
document. Every history scenario passes as before (`rchar` 1.0000–1.0001).

### Still over threshold: G8

G8 (`issue delete {hub}`, the hub having round(0.1 N) dependents: 30 at N = 300, 300 at 10N) is
11.97 against 10, unchanged from before (11.96): 46.4 M → 555.0 M instructions.

**Verdict:** the excess lies in work that grows with the dependent count by the scenario's design,
in storage publication, and not in what issue deletion's criteria cover. Finding dependents
through the reverse index, readiness derivation and the per-dependent lookups are 0.1 % of the
instructions even at 3,000 dependents. The superlinear term is `RedoRecord::ensure_disjoint_paths`
(`crates/jit/src/storage/redo_record.rs`), which checks every pair of the record's paths with
`overlap`. The deletion rewrites one record per dependent, so that check is quadratic in the
dependent count.

**Instruction grid.** `perf stat -e instructions:u` of `jit issue delete <target>` (binary above,
two runs each, spread ≤ 0.04 %) on harness-shaped layered fixtures (`manifest()` with `spokes` set
to K / N), each restored from a pristine copy before every run. K is the target's dependent count:
the hub's spokes, or, for K ≈ 2, the layer-0 issue `k0` with no hub.

| Layered issues N | Dependents K | Instructions | Above K ≈ 2 at the same N | Per dependent |
|---|---|---|---|---|
| 300 | ≈ 2 | 37.3 M | | |
| 300 | 30 | 46.2 M | 9.0 M | 0.30 M |
| 300 | 300 | 256.2 M | 218.9 M | 0.73 M |
| 3,000 | ≈ 2 | 326.7 M | | |
| 3,000 | 30 | 334.4 M | 7.8 M | 0.26 M |
| 3,000 | 300 | 547.6 M | 220.9 M | 0.74 M |
| 3,000 | 1,000 | 2,162.3 M | 1,835.6 M | 1.84 M |
| 3,000 | 3,000 | 15,258.0 M | 14,931.3 M | 4.98 M |

- The repository-size term at few dependents is linear: 37.3 M → 326.7 M, r = 8.77.
- The dependent term does not depend on N (9.0 M and 7.8 M at K = 30; 218.9 M and 220.9 M at
  K = 300) and is quadratic in K: the per-dependent cost grows with K, and 1,000 → 3,000
  dependents multiplies it by 8.1.
- G8 is the (300, 30) and (3,000, 300) cells: 46.2 M → 547.6 M. With the dependent term at its
  K = 30 per-dependent cost (0.30 M × 300 = 90 M), 10N would cost about 417 M, r ≈ 9.0.

**Profile.** `perf record -e instructions:u -c 1000000` of the (3,000, 3,000) cell, where the
dependent term is 98 % of the count (15,256 samples, symbols grouped by name; call graphs are
refused on this host at `perf_event_paranoid` 2):

| Function group | Share |
|---|---|
| Pairwise path comparison: `Path::_starts_with`, `Components::parse_next_component_back`, `Components::next_back`, `Component::eq`, `Rev<Components>::eq_by`, `redo_record::overlap` | 51.7 % |
| Other `std::path` (`Components::next`, `Path::components`, …) | 29.0 % |
| Unresolved internal `libc.so.6` symbols | 13.1 % |
| Repository image, listing, storage (`jit::repository_state`, `jit::storage`, directory reads) | 2.1 % |
| Deserialization and serialization (`serde`, `chrono`, `uuid`) | 1.5 % |
| Allocation, B-tree, hashing | 0.9 % |
| Graph, index, readiness (`jit::graph`, `jit::domain::queries`, `IssueIndex`, maps keyed by `IssueId`) | 0.1 % |
| Other and unattributed | 1.7 % |

`redo_record::overlap` is the only `jit` function among the top samples, and the path symbols
around it are the component iteration `Path::starts_with` and `Path` equality perform. Sampling
profiles of the G8 cells themselves lose samples to throttling (1,854 samples where the period
predicts 23,000), so the grid above, not their shares, carries the G8 attribution. The cause lies in
storage, outside the graph module; see "Escalation".

### G10: dense layered case (REQ-05)

G10 is the harness's dense-layered `jit validate` scenario: complete bipartite layers of width
round(√N), measured at N and 10N in the same run.

| Issues | Width | Edges | Instructions |
|---|---|---|---|
| 20 | 4 | 64 | 18.3 M |
| 200 | 14 | 2,604 | 121.5 M |

Edges are (N − w) · w (every issue above layer 0 depends on the whole layer below), counted from the
harness's `manifest()`. Ratio 6.63 on instructions, CPU 2.62. Before: 787.83 (19.6 M → 15.41 G).

What the pass shows: at 20 → 200 issues `validate` on wide layers no longer runs away, and the
harness now guards that size. What it does not show: on complete-bipartite layers the edge count
grows as about N√N (×40.7 here for ×10 issues), and the reduction's seeding term
$\sum_w \deg^-(w)\deg^+(w)$, about $N \cdot w^2 = N^2$ on these layers, is superlinear; at these
sizes fixed per-command cost is a large share of the count (18.3 M at 20 issues, against 11.8 M for
G2's `query available` at 300). The ratio is a guard at that size, not a claim of linear cost on
wide layers. The regenerated baseline enforces G10 like every other passing scenario (steward
ruling on REQ-05).

## 100,000-issue chains (REQ-04)

Each test runs its check on a thread with a 256 KiB stack (`std::thread::Builder::stack_size(256 * 1024)`),
which a per-node recursion over 100,000 nodes would overflow. Command:
`cargo nextest run -p jit --no-fail-fast -E 'test(/on_a_small_stack$/)'` (test profile, unoptimized
plus debuginfo), at `5f47489b6`; 7 passed. Durations are nextest's.

| Property | Test | Stack | Duration |
|---|---|---|---|
| Cycle detection orders a chain | `graph::cycle::tests::test_topological_order_orders_a_100k_chain_on_a_small_stack` | 256 KiB | 0.101 s |
| Cycle detection reports a 100k cycle | `graph::cycle::tests::test_topological_order_reports_a_100k_cycle_on_a_small_stack` | 256 KiB | 0.089 s |
| DAG validation accepts a chain | `graph::cycle::tests::test_validate_dag_accepts_a_100k_chain_on_a_small_stack` | 256 KiB | 0.276 s |
| DAG validation names a 100k cycle | `graph::cycle::tests::test_validate_dag_names_a_100k_cycle_on_a_small_stack` | 256 KiB | 0.245 s |
| Dependency ranks over a chain | `graph::cycle::tests::test_dependency_ranks_ranks_a_100k_chain_on_a_small_stack` | 256 KiB | 0.365 s |
| Tree folding | `graph::expansion_tests::test_expansion_fold_counts_a_deep_chain_on_a_small_stack` | 256 KiB | 0.301 s |
| Tree unfolding and rendering (`graph deps --depth 0`) | `fast_issue::dependency_tree_tests::test_graph_deps_unlimited_renders_a_hundred_thousand_issue_chain_on_a_small_stack` | 256 KiB | 2.983 s |

## `batch-create` profile (REQ-06)

Fixtures: the harness's `layered` shape (width 50, out-degree 2, `spokes` 0.1, `base`, `apex`),
manifests generated by the harness's own `manifest()`; 300 and 3,000 layered issues are 333 and
3,303 records, 10,000 are 11,003. Each run is
`jit issue batch-create --from-json <manifest> --json` into a fresh `git init` plus `jit init`
repository, with the binary above.

| Layered issues | `instructions:u` | CPU (`task-clock`) |
|---|---|---|
| 300 | 0.861 G | 0.091 s |
| 3,000 | 23.59 G | 1.597 s |
| 10,000 | 209.3 G | 12.20 s |

Source: `perf stat -e instructions:u,task-clock`. The 300 → 3,000 instruction ratio is 27.4.
`perf record -e cycles:u` (flat; call graphs are refused at `perf_event_paranoid` 2), grouped by
symbol, `perf report --no-children --sort symbol`:

| Layered issues | `std::path` and `redo_record::overlap` | pairwise-compare subset | regex compilation | other |
|---|---|---|---|---|
| 300 | 10.3 % | 6.8 % | 40.5 % | 49.2 % |
| 3,000 | 48.6 % | 32.9 % | 20.8 % | 30.6 % |
| 10,000 | 70.8 % | 44.8 % | 8.4 % | 20.8 % |

The pairwise-compare subset is `Path::_starts_with`, `Components::parse_next_component_back`,
`Components::next_back`, `Component::eq`, `Rev<Components>::eq_by` and `redo_record::overlap`. As
time, the `std::path` group takes about 9 ms, 0.78 s and 8.6 s at the three sizes (×84 for 10× the
issues), while regex compilation (`regex_automata` determinization, `fancy_regex`) takes about
37 ms, 0.33 s and 1.0 s, linear in the issue count. Unresolved internal `libc.so.6` symbols are
14.8 % of samples at 10,000 issues and are counted under "other".

The superlinear time goes to `RedoRecord::ensure_disjoint_paths` in
`crates/jit/src/storage/redo_record.rs`: it checks every pair of the record's paths with
`overlap`, which compares path components (`Path::starts_with` and `Path` equality). A batch
publishes one record putting one file per issue, so P ≈ N paths cost P(P−1)/2 comparisons: 55 k
pairs at 333 records, 5.5 M at 3,303. The cause lies outside `crates/jit/src/graph/`; it is not
fixed here.

### Escalation

`RedoRecord::ensure_disjoint_paths` (storage) is quadratic in the number of paths one publication
writes. It makes `batch-create` superlinear (above) and is G8's remaining excess: `issue delete` with K
dependents spends a term quadratic in K there ("Still over threshold: G8").
Sorting the paths by components puts an ancestor immediately before its descendants, so comparing
each path with its successor would decide disjointness in O(P log P). Owner: the storage publication path
(`@/charter/D-17`, `@/inv/history-independent-cost`), outside epic 16c53cc2.

## Validation of the pre-planned tasks (REQ-07)

e7635f2f is linked under the traversal story 64424371 and 6a19e93f under the reduction story
664ef127 (`jit graph rdeps <id> --json`). `jit validate` prints `Repository validation passed`;
`jit validate --json` reports `error_count` 0, `warning_count` 0, `divergence_count` 0 and an empty
`membership_divergences`, so it reports nothing about either issue. `jit query divergence --json`
reports `count` 0. No containment-divergence advisory appears: both issues sit in the dependency
closure of the `epic:one-mutation-path` anchor b697a3f7 (through 45d0a971), and divergence is
reported only for a membership label whose anchor's closure does not contain the issue
(`detect_membership_divergences`, `crates/jit/src/graph/hierarchy.rs`).

## Production lines (REQ-08)

`python3 scripts/production-lines.py f172988ca` against `python3 scripts/production-lines.py HEAD`
(`HEAD` = `5f47489b6`); for a single file, `--file` over `git show <rev>:<path>`. "Net" is HEAD
minus baseline and includes every commit since `f172988ca`, other epics' among them. "Epic" sums
the same counts over the epic's 14 non-merge code commits (each against its first parent:
`d684b816b`, `518ab8bb7`, `93b58d170`, `96d3f7dc4`, `8e1ddee01`, `d940a9754`, `532d2da14`,
`5b838b71e`, `6978c2d61`, `e190176ed`, `eafd157db`, `7376e1e33`, `b0b07c5b7`, `9575f1831`).

| Module | Baseline | HEAD | Net | Epic |
|---|---|---|---|---|
| `graph/` | 887 | 897 | +10 | +15 |
| `validation/graph.rs` | 840 | 840 | 0 | 0 |
| `validation/repository.rs` | 792 | 961 | +169 | −9 |
| `commands/dependency.rs` | 674 | 645 | −29 | −29 |
| `commands/issue.rs` | 792 | 693 | −99 | +8 |
| `domain/queries.rs` | 640 | 700 | +60 | +52 |
| `commands/batch_create.rs` | 450 | 454 | +4 | +1 |
| `commands/template_expand.rs` | 291 | 264 | −27 | −12 |
| `commands/template.rs` | 1169 | 1088 | −81 | −27 |
| crate total | 77875 | 66141 | −11734 | +22 |

`#[test]` attributes under `crates/` (`git grep -c`) fell by 25 over the epic's commits.

### Removed by the epic

Production items present at `f172988ca` and absent at HEAD, each removed by an epic commit
(`git show <commit>` and `git grep -w` at both revisions):

- `graph/mod.rs`: `DependencyGraph::has_cycle_dfs`, `would_create_cycle`, `is_reachable`,
  `is_transitive`, `has_path_excluding_direct`, `traverse_with`.
- `graph/keyed.rs`: `find_keyed_cycle`.
- `graph/hierarchy.rs`: `longest_path`, `dependency_closure`, `EdgeView`.
- `commands/batch_create.rs`: `detect_cycle`.
- `commands/template_expand.rs`: `ProspectiveNode`.
- `commands/graph.rs`: `DependencyTreeNode`, `show_dependencies_with_depth`, `collect_stats`.
- `commands/dependency.rs`: `candidate_issues`, `dependency_graph`, `dependency_set`.
- `domain/queries.rs`: `candidate_dependents`, `captured_record`, `index`, `replaced`.
- `output.rs`: `JsonError::cycle_detected`.
- `output/graph.rs`: `push_dependency_tree`.

Test helpers removed: `adjacency_from_masks`, `assert_targets_precede_sources` (`graph/keyed.rs`),
`bracket_spine`, `reference_closure` (`domain/queries.rs`), the test-module `longest_path`
(`graph/hierarchy.rs`).

Tests removed (63, present at `f172988ca`, absent at HEAD):

- `crates/jit/src/graph/mod.rs` (22): `prop_find_keyed_cycle_reports_none_for_dags`, `prop_traverse_unlimited_matches_transitive_dependencies`, `test_compute_transitive_reduction_complex`, `test_compute_transitive_reduction_no_redundancy`, `test_compute_transitive_reduction_simple`, `test_generic_graph_cycle_detection`, `test_generic_graph_with_test_nodes`, `test_is_transitive_complex_graph`, `test_is_transitive_diamond`, `test_is_transitive_long_chain`, `test_is_transitive_no_path`, `test_is_transitive_simple_chain`, `test_traverse_dependencies_depth_one_returns_immediate_neighbors`, `test_traverse_dependencies_visits_each_node_once`, `test_traverse_dependents_walks_incoming_edges`, `test_traverse_excludes_start_node`, `test_traverse_unlimited_matches_transitive_dependencies`, `test_validate_add_dependency_detects_direct_cycle`, `test_validate_add_dependency_detects_indirect_cycle`, `test_validate_add_dependency_success`, `test_validate_dag_detects_cycle`, `test_validate_dag_success_for_valid_graph`
- `crates/jit/src/graph/keyed.rs` (19): `prop_keyed_topological_order_is_deterministic`, `prop_keyed_topological_order_places_every_target_before_its_source`, `prop_keyed_topological_order_refuses_exactly_the_cyclic_graphs`, `test_find_keyed_cycle_acyclic_returns_none`, `test_find_keyed_cycle_empty_graph_returns_none`, `test_find_keyed_cycle_excludes_acyclic_prefix_from_path`, `test_find_keyed_cycle_finds_cycle_in_later_component`, `test_find_keyed_cycle_ignores_edges_to_unknown_keys`, `test_find_keyed_cycle_reports_closed_path`, `test_find_keyed_cycle_reports_self_loop`, `test_find_keyed_cycle_revisits_shared_node_once`, `test_find_keyed_cycle_works_over_index_keys`, `test_keyed_topological_order_carries_every_component`, `test_keyed_topological_order_orders_a_diamond_with_the_shared_key_once`, `test_keyed_topological_order_orders_an_empty_graph`, `test_keyed_topological_order_places_a_chain_deepest_first`, `test_keyed_topological_order_reports_a_cycle_no_key_of_it_roots`, `test_keyed_topological_order_reports_the_cycle_it_cannot_order`, `test_keyed_topological_order_works_over_index_keys`
- `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs` (9): `test_complex_chain_reduction`, `test_detect_transitive_redundancy`, `test_dry_run_does_not_modify`, `test_fix_transitive_reduction_logs_event`, `test_fix_transitive_redundancy`, `test_multiple_issues_with_redundancies`, `test_no_false_positives_diamond_pattern`, `test_no_false_positives_independent_deps`, `test_validate_reports_all_redundancies`
- `crates/jit/src/domain/queries.rs` (5): `test_bracket_scope_boundary_type_is_caller_supplied`, `test_bracket_scope_includes_container_impl_and_breakdown`, `test_bracket_scope_lone_container_is_just_itself`, `test_bracket_scope_no_boundary_walks_full_closure`, `test_bracket_scope_stops_at_breakdown_excludes_plan_and_upstream`
- `crates/jit/src/templates.rs` (2): `test_acyclic_chain_accepted`, `test_self_dependency_is_cycle`
- `crates/jit/src/graph/hierarchy.rs` (1): `test_rank_longest_path`
- `crates/jit/src/commands/template_expand.rs` (1): `test_validate_delta_acyclic_accepts_the_plan_spine`
- `crates/jit/src/schema.rs` (1): `test_graph_deps_schema_matches_tree_response`
- `crates/jit/tests/cli_query_graph/graph_depth_tests.rs` (1): `test_graph_deps_tree_structure`
- `crates/jit/tests/fast_docs_templates/template_apply_tests.rs` (1): `prop_apply_always_yields_acyclic_dag`
- `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs` (1): `test_combination_redundancy_neither_edge_alone_would_trigger`
