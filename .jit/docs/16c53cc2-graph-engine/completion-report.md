## Epic Complete: Run graph queries on one traversal, one cycle detector and one reverse index (16c53cc2)

Dependency-graph queries now run on one breadth-first walk, one iterative cycle detector and one reverse-dependency index, and the cycle error names the issues on the cycle. Ten of the eleven graph cost scenarios pass at N and 10N; the one that fails, G8, fails on a storage check outside this epic.

### Success Criteria

- [x] REQ-01: one traversal primitive, `breadth_first_walk` (`crates/jit/src/graph/mod.rs`); reachability, both closures, shortest path, hierarchy closure, bracket scope and the profile package walks derive from it. Delivered by 93aef84a, 93c58b0d, 466b103b. Evidence: `traversal_tests::test_walk_matches_reference_distances_in_both_directions`.
- [x] REQ-02: `is_transitive` and `has_path_excluding_direct` removed; `HierarchyNode` is `GraphNode` plus `type_name`; `EdgeView` removed. Delivered by 93aef84a, 93c58b0d.
- [x] REQ-03: one iterative detector, `graph::cycle::topological_order`, behind DAG validation, dependency addition, batch create, template expansion and profile resolution; `has_cycle_dfs` and `batch_create::detect_cycle` removed. Delivered by 4827ea01, 466b103b.
- [x] REQ-04: `GraphError::CycleDetected { path }` displays "Dependency cycle: a → b → a"; `jit validate` and `jit dep add` name the cycle. Delivered by 4827ea01. Evidence: `test_validation_detects_cycle`, `test_cycle_detected_error_json`.
- [x] REQ-05: seven 100,000-issue tests pass on a 256 KiB stack (durations in `dev/benchmarks/graph-engine-39831798/deep-chains.nextest.txt`), covering the detector, DAG validation, ranks, the expansion fold and the whole `graph deps --depth 0` command. Delivered by 4827ea01, 8fe33d1d. Evidence: `dev/benchmarks/graph-engine-39831798/README.md`, "100,000-issue chains".
- [x] REQ-06: reverse index built once per graph; delivered before planning by e7635f2f, linked under story 64424371.
- [x] REQ-07: rule evaluation and scoped brackets by 6a19e93f (before planning); issue deletion through the reverse index and a keyed, layered `IssueIndex` by 3788798d. Evidence: `test_delete_issue_publishes_no_update_for_issues_that_do_not_depend_on_it`, `test_delete_issue_index_lookups_grow_linearly_with_the_dependents_records`; graph, index and readiness code is 0.1 % of `issue delete`'s instructions at 3,000 dependents.
- [x] REQ-08: one closure per source in the transitive depends-on rule (held at planning); `find_shortest_path` builds its path once from the predecessor map. Delivered by 93aef84a.
- [x] REQ-09: `redundant_dependencies`, one rank-bounded walk per node with ranks computed once per graph; per-node reduction, whole-graph redundancy, integrity validation, `validate --fix` and hierarchy reduction derive from it; the guarantees page states the bound. Delivered by bf55e731. Evidence: G3 71.09 → 9.24, G5 91.01 → 8.26, G10 787.83 → 6.63.
- [x] REQ-10: `dependency_add_effects`, one graph per operation, no copy of the issue set; `jit dep add` and template apply share it. Delivered by 7a794c55. Evidence: G1 119.65 → 9.13, G1b 98.43 → 9.16.
- [x] REQ-11: each property has one graph-layer owner: the walk (93aef84a), `prop_topological_order_orders_or_reports_a_real_cycle` (4827ea01), `reduction_tests::test_transitive_reduction_preserves_reachability_and_matches_the_minimal_pairwise_reduction` (bf55e731), `dependency_add_tests::test_dependency_add_matches_whole_graph_redundancy_and_exact_shadow_attribution` (7a794c55), and the reverse-index test delivered by e7635f2f.
- [x] REQ-12: consumers keep wiring tests only; matrix tests outside the graph module removed. Delivered by 466b103b, bf55e731, 93c58b0d. The epic's commits remove 63 tests.

Cost evidence, instruction-count ratio at N and 10N against a threshold of 10, run at `26db8218b`: G1 9.13, G1b 9.16, G2 7.82, G3 9.24, G4 8.93, G5 8.26, G6 8.58, G7 8.69, G9 8.64, G10 6.63 pass; G8 11.97 fails. 34 of 35 harness scenarios are enforced in `dev/benchmarks/cost-slope/baseline.json`. The epic's own commits add 22 production lines net and remove 26 production items. Raw outputs and reproduction commands for every figure are in `dev/benchmarks/graph-engine-39831798/`.

### Key Decisions

- Wave 1's three tasks ran in parallel although two share `graph/mod.rs`; the plan's disjoint regions held and the second lander rebased.
- Codex workers stop at any file outside an issue's listed footprint. For bf55e731 and 7a794c55 the lead authorized the smallest correct edit to existing callers and to `domain/queries.rs`, listed in each report; the code review accepted both footprints.
- The explicit counterexample test the steward required for 7a794c55 became a fixed input of the owning property test, after the review found a separate test duplicated its ownership.
- Each merge was preceded by a full check run in the task's worktree and followed by gate evaluation on main.
- Model tiers: Codex gpt-6.2-astra for bf55e731 and 7a794c55; Opus for 4827ea01, 3788798d, 93c58b0d, 5d151a98 and the evidence task; Codex gpt-6.1-sol for 93aef84a and 8fe33d1d; Sonnet for 466b103b, 25b58c05 and one test rework.

### Escalations

- 93c58b0d REQ-05 and the epic Background named `graph export` and the artifact inventory, both removed from main. Steward approved naming every caller of `resolve_hierarchy`.
- 7a794c55 REQ-01's walk budget was one walk short: rule (a) needs the source's descendants. Steward approved k+2 walks after checking the worker's counterexample.
- 39831798 REQ-02 and REQ-05 conflicted on G10. Steward ruled that G10 is enforced when it passes, since the enforced set has one mechanism. REQ-07 amended to expect no validation finding about e7635f2f and 6a19e93f.
- G8 stays over threshold. Cause: `RedoRecord::ensure_disjoint_paths` compares every pair of written paths, quadratic in the dependent count. Steward ruled it outside this epic and filed 6575afb3.
- Host faults reported to the steward and cleared by them: an exhausted cargo job pool, and a main-tree lock pinned by a compiler-cache daemon that inherited it. Both protocols changed as a result.
- 25b58c05 and 5d151a98 of epic ea7c70e5 were assigned to this lead by the steward. 25b58c05 is done. 5d151a98 is merged and held in progress: its REQ-08 fails as written because fixture regeneration, not load, moves two ratios by up to 1 %; the owner has not ruled, and REQ-09 waits with it.

### Issues Discovered During Execution

- 6575afb3 — Redo-record path disjointness check is subquadratic (wave 5, found by the evidence task's G8 breakdown; filed by the steward under v1.0). It also explains `batch-create`'s superlinear slope.
- `gate_execution::tests::test_execute_command_timeout_holds_an_exited_leader_unreaped_until_its_member_is_killed` failed once under host load and passed on every later run; not filed.
- fe660f27 — Graph-engine evidence keeps its raw outputs and two pages match the delivered behaviour (wave 6, remediation for the first holistic review: raw measurement outputs and reproduction commands saved beside the evidence, the guarantees page and the root README corrected to what `jit dep add` does since 7a794c55, the testing guide's property table and seed locations corrected). Done.
- ec393a25 — No page claims the dependency graph is always transitively reduced (wave 7, remediation for the second holistic review: 58 matches examined across living documents, 9 corrected, recorded in `.jit/docs/ec393a25/completion.md`). Done.
- Not filed, for the steward: `crates/jit/tests/proptest-regressions/template_apply_tests.txt` and `readiness_coherence_tests.txt` sit where proptest never reads them, so their seeds are not replayed; `crates/jit/tests/fast_issue/short_hash_tests.proptest-regressions` has no property test left to replay it.

### Holistic Quality Notes

- The first holistic review accepted the implementation and failed on two points the task reviews had missed: the evidence README reported measurements whose raw outputs were not saved, and `docs/concepts/guarantees.md` still described the old `--reduce` behaviour. fe660f27 closed both. The second review found the same stale guarantee in `docs/concepts/planning-bracket.md`; ec393a25 closed it with a recorded sweep, and the third review passed.
- The code review rejected the same two patterns across tasks: hidden superlinear work (a per-call sort, `Vec::contains` in per-record loops, linear-scan overlays) and tests that re-prove a property another test owns. Later briefs named both, and bf55e731, 8fe33d1d and 466b103b then passed their first review.
- Plan DEC-16 (add the `cost-slope` gate to graph tasks) was not applied: it depends on 5d151a98's REQ-09, which the owner has not released.
- The 100,000-issue command test is the slowest of the deep-chain tests (`dev/benchmarks/graph-engine-39831798/deep-chains.nextest.txt`); its margin against the 6 s integration period is the one to watch under the test-timing gate.
- `HierarchyResolution::membership_closure` keeps its own queue; the plan classifies it as a walk over resolved containment, not over dependency edges.
