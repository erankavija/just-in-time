# Graph-engine cost and simplicity evidence (jit:39831798)

Evidence for epic 16c53cc2 at its finished tip: the cost-slope run over the graph scenarios, the
100,000-issue chain results, a `batch-create` profile, and the line delta against `f172988ca`.
[After the sorted disjointness check](#after-the-sorted-disjointness-check-jit6575afb3) re-measures
G8 and `batch-create` at `474f3dbdb`.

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
- **Enforced-set check:** `scripts/benchmark-cost-slope.sh --out dev/benchmarks/graph-engine-39831798/cost-slope-rerun.json 2>dev/benchmarks/graph-engine-39831798/cost-slope-rerun.stderr.txt`,
  a plain check run against the regenerated baseline at `53091ddbf` (tracker commits only since
  `26db8218b`; same binary sha256), load 0.88 at start. Its verdict document
  [`cost-slope-rerun.json`](cost-slope-rerun.json) and summary lines
  [`cost-slope-rerun.stderr.txt`](cost-slope-rerun.stderr.txt) record exit 0 with
  `35 scenarios, 34 enforced, 1 over threshold`. Every gated graph ratio stays within 0.85 % of the
  recorded run (G2, −0.85 %; [`summary.txt`](summary.txt), "rerun").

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
| G10 | `validate`, dense layered (REQ-05) | 768.80 / 128.96 | 787.83 / 147.02 | 6.63 / 2.62 | pass | yes |

Source: `scenarios[].metrics.instructions.ratio` and `scenarios[].metrics.cpu_ms.ratio` in each
document. Every history scenario passes as before (`rchar` 1.0000–1.0001).

### Still over threshold: G8

G8 (`issue delete {hub}`, the hub having round(0.1 N) dependents: 30 at N = 300, 300 at 10N) is
11.97 against 10, unchanged from before (11.96): 46.4 M → 555.0 M instructions (G8 in
[`cost-slope-run.json`](cost-slope-run.json)).

**Verdict:** the excess lies in work that grows with the dependent count by the scenario's design,
in storage publication, and not in what issue deletion's criteria cover. Finding dependents
through the reverse index, readiness derivation and the per-dependent lookups are 0.1 % of the
instructions even at 3,000 dependents ([`g8-profile.groups.txt`](g8-profile.groups.txt)). The superlinear term is `RedoRecord::ensure_disjoint_paths`
(`crates/jit/src/storage/redo_record.rs`), which checks every pair of the record's paths with
`overlap`. The deletion rewrites one record per dependent, so that check is quadratic in the
dependent count.

**Instruction grid.** `perf stat -e instructions:u` of `jit issue delete <target>`, two runs per
cell, on harness-shaped layered fixtures with the hub's dependent count K set independently of N
(`tools/measure.sh`, "Reproducing"). K = 0 drops the hub and deletes the layer-0 issue `k0`, which
has 2 dependents. Raw counts: `g8-grid/<N>-<K>.r<run>.perf-stat.txt`; targets and dependent
counts: [`g8-grid/cells.tsv`](g8-grid/cells.tsv); medians and derived columns:
[`summary.txt`](summary.txt), "issue delete grid" (run-to-run spread ≤ 0.021 %).

| Layered issues N | Dependents | Instructions | Above `k0` at the same N | Per dependent | Instructions at `474f3dbdb` |
|---|---|---|---|---|---|
| 300 | 2 (`k0`) | 35.6 M | | | 35.6 M |
| 300 | 30 | 44.6 M | 8.9 M | 0.30 M | 43.2 M |
| 300 | 300 | 253.8 M | 218.2 M | 0.73 M | 116.5 M |
| 3,000 | 2 (`k0`) | 314.2 M | | | 314.2 M |
| 3,000 | 30 | 322.7 M | 8.5 M | 0.28 M | 321.3 M |
| 3,000 | 300 | 533.2 M | 219.0 M | 0.73 M | 396.0 M |
| 3,000 | 1,000 | 2,144.6 M | 1,830.4 M | 1.83 M | 609.0 M |
| 3,000 | 3,000 | 15,236.2 M | 14,921.9 M | 4.97 M | 1,377.9 M |

The last column is the sorted check's re-measurement; its derived figures are in
["After the sorted disjointness check"](#after-the-sorted-disjointness-check-jit6575afb3).

- The repository-size term at few dependents is linear: 35.6 M → 314.2 M, r = 8.82.
- The dependent term does not depend on N (8.9 M and 8.5 M at 30 dependents; 218.2 M and 219.0 M at
  300) and is quadratic in the dependent count: from 1,000 to 3,000 dependents the term grows ×8.15
  and the per-dependent cost ×2.72 (a quadratic term gives ×9 and ×3).
- G8 is the (300, 30) and (3,000, 300) cells: 44.6 M → 533.2 M, r = 11.96 (the harness's 11.97).
  With the dependent term linear at its (300, 30) cost, 10N would cost 403.5 M, r = 9.05.

**Profile.** `perf record -e instructions:u -c 1000000` of the (3,000, 3,000) cell, where the
dependent term is 98 % of the count; call graphs are refused on this host at
`perf_event_paranoid` 2. Report: [`g8-profile.perf-report.txt`](g8-profile.perf-report.txt)
(15,230 samples); groups: [`g8-profile.groups.txt`](g8-profile.groups.txt), by `tools/group.py`,
whose rules define each group.

| Function group | Share |
|---|---|
| Pairwise path comparison: `Path::_starts_with`, `Components::parse_next_component_back`, `Components::next_back`, `Component::eq`, `Rev<Components>::eq_by`, `redo_record::overlap` | 52.1 % |
| Other `std::path` (`Components::next`, `Path::components`, …) | 26.8 % |
| Unresolved internal `libc.so.6` symbols | 14.5 % |
| Repository image, listing, storage (`jit::repository_state`, `jit::storage`, directory reads) | 2.3 % |
| Deserialization and serialization (`serde`, `chrono`, `uuid`) | 1.6 % |
| Unattributed (`[unknown]`) | 1.2 % |
| Allocation, B-tree, hashing | 0.8 % |
| Other | 0.6 % |
| Graph, index, readiness (`jit::graph`, `jit::domain::queries`, `IssueIndex`, maps keyed by `IssueId`) | 0.1 % |
| Regex | 0.0 % |

`redo_record::overlap` is the only `jit` function among the report's top ten symbols, and the path
symbols around it are the component iteration that `Path::starts_with` and `Path` equality
perform. The cause lies in storage, outside the graph module; see "Escalation".

### G10: dense layered case (REQ-05)

G10 is the harness's dense-layered `jit validate` scenario: complete bipartite layers of width
round(√N), measured at N and 10N in the same run.

| Issues | Width | Edges | Instructions |
|---|---|---|---|
| 20 | 4 | 64 | 18.3 M |
| 200 | 14 | 2,604 | 121.5 M |

Edges are (N − w) · w (every issue above layer 0 depends on the whole layer below), counted from the
harness's `manifest()` by `tools/fixture.py edges bipartite-sqrt <N>`:
[`g10-edges.txt`](g10-edges.txt). Instructions, ratio 6.63 and CPU ratio 2.62: G10 in
[`cost-slope-run.json`](cost-slope-run.json). Before: 787.83 (19.6 M → 15.41 G), G10 in
`git show 26db8218b:dev/benchmarks/cost-slope/baseline.json`.

What the pass shows: at 20 → 200 issues `validate` on wide layers no longer runs away, and the
harness now guards that size. What it does not show: on complete-bipartite layers the edge count
grows as about N√N (×40.7 here for ×10 issues), and the reduction's seeding term
$\sum_w \deg^-(w)\deg^+(w)$, about $N \cdot w^2 = N^2$ on these layers, is superlinear; at these
sizes fixed per-command cost is a large share of the count (18.3 M at 20 issues, against 11.8 M for
G2's `query available` at 300; both in `cost-slope-run.json`). The ratio is a guard at that size, not a claim of linear cost on
wide layers. The regenerated baseline enforces G10 like every other passing scenario (steward
ruling on REQ-05).

## After the sorted disjointness check (jit:6575afb3)

`RedoRecord::ensure_disjoint_paths` now sorts the record's paths by root class and component
order and compares sort neighbours, O(P log P). Every figure below comes from
[`redo-disjointness-6575afb3/`](redo-disjointness-6575afb3/), measured at `474f3dbdb` (binary sha256 `046f434448b0a3d0e6b690d3a713f5ac462a488cb608b02a0a55bf0813f555fe`).
The earlier sections keep their figures for `26db8218b`.

**Harness.** `scripts/benchmark-cost-slope.sh --write-baseline --out <scratch>/cost-slope-run.json 2><scratch>/cost-slope-run.stderr.txt`
on the clean tree at `474f3dbdb` (load 1.90 → 1.78), copied to
[`redo-disjointness-6575afb3/cost-slope-run.json`](redo-disjointness-6575afb3/cost-slope-run.json) and
[`redo-disjointness-6575afb3/cost-slope-run.stderr.txt`](redo-disjointness-6575afb3/cost-slope-run.stderr.txt). Exit 0;
`35 scenarios, 35 enforced, 0 over threshold`. G8 is 9.19 against 10 (43.3 M → 397.8 M
instructions; 11.97 before) and the regenerated [`../cost-slope/baseline.json`](../cost-slope/baseline.json)
enforces it.

**Instruction grid.** `tools/measure.sh target/release/jit redo-disjointness-6575afb3` at the same cells; medians and
derived figures: [`redo-disjointness-6575afb3/summary.txt`](redo-disjointness-6575afb3/summary.txt), "issue delete grid" (run-to-run spread
≤ 0.019 %); raw counts: `redo-disjointness-6575afb3/g8-grid/<N>-<K>.r<run>.perf-stat.txt`.

| Figure | Before (`26db8218b`) | After (`474f3dbdb`) |
|---|---|---|
| Dependent term at N = 300, 300 dependents | 218.2 M | 80.8 M |
| Dependent term at N = 3,000, 3,000 dependents | 14,921.9 M | 1,063.7 M |
| Dependent-term growth, 1,000 → 3,000 dependents | ×8.15 | ×3.61 |
| Per-dependent growth, 1,000 → 3,000 dependents | ×2.72 | ×1.20 |
| G8 cells (300, 30) → (3,000, 300) | 11.96 | 9.16 |

The dependent term no longer grows quadratically: the per-dependent cost rises ×1.20 for ×3
dependents, against ×3 for a quadratic term. In the (3,000, 3,000) profile path comparison is
0.4 % of the samples, against 52.1 % before ([`redo-disjointness-6575afb3/g8-profile.groups.txt`](redo-disjointness-6575afb3/g8-profile.groups.txt);
the group rules are unchanged).

**`batch-create`.** Same manifests and method as "`batch-create` profile";
[`redo-disjointness-6575afb3/batch-create/<N>.perf-stat.txt`](redo-disjointness-6575afb3/batch-create/) and
[`redo-disjointness-6575afb3/summary.txt`](redo-disjointness-6575afb3/summary.txt), "batch-create".

| Figure | Before (`26db8218b`) | After (`474f3dbdb`) |
|---|---|---|
| Instructions ratio 300 → 3,000 | ×27.4 | ×9.8 |
| CPU ratio 300 → 3,000 | ×18.7 | ×8.7 |
| Path-comparison share at 300 / 3,000 / 10,000 | 7.3 / 32.6 / 46.3 % | 0.1 / 0.1 / 0.1 % |
| Regex share at 300 / 3,000 / 10,000 | 43.8 / 20.5 / 8.4 % | 52.4 / 51.4 / 51.5 % |

Shares: [`redo-disjointness-6575afb3/batch-create/<N>.groups.txt`](redo-disjointness-6575afb3/batch-create/). Regex compilation and matching
now holds a constant share at every size, so batch creation scales linearly with its issue count.

## 100,000-issue chains (REQ-04)

Each test runs its check on a thread with a 256 KiB stack (`std::thread::Builder::stack_size(256 * 1024)`),
which a per-node recursion over 100,000 nodes would overflow. Command:
`cargo nextest run -p jit --no-fail-fast -E 'test(/on_a_small_stack$/)' >dev/benchmarks/graph-engine-39831798/deep-chains.nextest.txt 2>&1`
(test profile, unoptimized plus debuginfo) at `53091ddbf`; 7 passed. Durations are nextest's, from
[`deep-chains.nextest.txt`](deep-chains.nextest.txt).

| Property | Test | Stack | Duration |
|---|---|---|---|
| Cycle detection orders a chain | `graph::cycle::tests::test_topological_order_orders_a_100k_chain_on_a_small_stack` | 256 KiB | 0.098 s |
| Cycle detection reports a 100k cycle | `graph::cycle::tests::test_topological_order_reports_a_100k_cycle_on_a_small_stack` | 256 KiB | 0.083 s |
| DAG validation accepts a chain | `graph::cycle::tests::test_validate_dag_accepts_a_100k_chain_on_a_small_stack` | 256 KiB | 0.271 s |
| DAG validation names a 100k cycle | `graph::cycle::tests::test_validate_dag_names_a_100k_cycle_on_a_small_stack` | 256 KiB | 0.245 s |
| Dependency ranks over a chain | `graph::cycle::tests::test_dependency_ranks_ranks_a_100k_chain_on_a_small_stack` | 256 KiB | 0.361 s |
| Tree folding | `graph::expansion_tests::test_expansion_fold_counts_a_deep_chain_on_a_small_stack` | 256 KiB | 0.313 s |
| Tree unfolding and rendering (`graph deps --depth 0`) | `fast_issue::dependency_tree_tests::test_graph_deps_unlimited_renders_a_hundred_thousand_issue_chain_on_a_small_stack` | 256 KiB | 2.945 s |

## `batch-create` profile (REQ-06)

Fixtures: the harness's `layered` shape (width 50, out-degree 2, `spokes` 0.1, `base`, `apex`),
manifests from the harness's own `manifest()` (`tools/fixture.py manifest layered <N>`); 300,
3,000 and 10,000 layered issues are 333, 3,303 and 11,003 records. Each run is
`jit issue batch-create --from-json <manifest> --json` into a fresh `git init` plus `jit init`
repository, with the binary above (`tools/measure.sh`).

| Layered issues | `instructions:u` | CPU (`task-clock`) | `instructions:u` at `474f3dbdb` | CPU at `474f3dbdb` |
|---|---|---|---|---|
| 300 | 0.862 G | 0.085 s | 0.693 G | 0.079 s |
| 3,000 | 23.594 G | 1.590 s | 6.818 G | 0.691 s |
| 10,000 | 209.301 G | 12.147 s | 22.767 G | 2.273 s |

The `474f3dbdb` columns are the sorted check's re-measurement
(["After the sorted disjointness check"](#after-the-sorted-disjointness-check-jit6575afb3)).

Source: `perf stat -e instructions:u,task-clock`, [`batch-create/300.perf-stat.txt`](batch-create/300.perf-stat.txt),
[`batch-create/3000.perf-stat.txt`](batch-create/3000.perf-stat.txt) and
[`batch-create/10000.perf-stat.txt`](batch-create/10000.perf-stat.txt). From 300 to 3,000 issues
the instruction count grows ×27.4 and CPU ×18.7 ([`summary.txt`](summary.txt), "batch-create").

Profile: `perf record -e cycles:u -F 9999` on a second fresh repository per size (flat; call graphs
are refused at `perf_event_paranoid` 2), reported by
`perf report --no-children --sort dso,symbol -n --stdio` into `batch-create/<N>.perf-report.txt`
and grouped by `tools/group.py` into `batch-create/<N>.groups.txt` (shares of event weight):

| Function group | 300 | 3,000 | 10,000 |
|---|---|---|---|
| Pairwise path comparison (as in the G8 table) | 7.3 % | 32.6 % | 46.3 % |
| Other `std::path` | 3.8 % | 18.5 % | 27.2 % |
| Unresolved internal `libc.so.6` symbols | 15.3 % | 14.7 % | 12.9 % |
| Regex compilation and matching (`regex_automata`, `fancy_regex`) | 43.8 % | 20.5 % | 8.4 % |
| Allocation, B-tree, hashing | 13.3 % | 6.6 % | 2.7 % |
| Graph, index, readiness | 0.1 % | 0.1 % | 0.1 % |
| Deserialization and serialization | 2.9 % | 0.9 % | 0.3 % |
| Repository image, listing, storage | 1.0 % | 0.7 % | 0.3 % |
| Unattributed (`[unknown]`) | 2.1 % | 0.9 % | 0.4 % |
| Other | 10.2 % | 4.5 % | 1.5 % |
| Samples | 866 | 16,043 | 127,210 |

The pairwise comparison's share rises with the issue count while regex
compilation's falls, so the superlinear time goes to `RedoRecord::ensure_disjoint_paths` in
`crates/jit/src/storage/redo_record.rs`: it checks every pair of the record's paths with
`overlap`, which compares path components (`Path::starts_with` and `Path` equality). A batch
publishes one record putting one file per issue, so P paths cost P(P−1)/2 comparisons. The cause
lies outside `crates/jit/src/graph/`; it is not fixed here.

### Escalation

`RedoRecord::ensure_disjoint_paths` (storage) is quadratic in the number of paths one publication
writes. It makes `batch-create` superlinear (above) and is G8's remaining excess: `issue delete` with K
dependents spends a term quadratic in K there ("Still over threshold: G8").
Sorting the paths by components puts an ancestor immediately before its descendants, so comparing
each path with its successor would decide disjointness in O(P log P). Owner: the storage publication path
(`@/charter/D-17`, `@/inv/history-independent-cost`), outside epic 16c53cc2.
Resolved by jit:6575afb3; see ["After the sorted disjointness check"](#after-the-sorted-disjointness-check-jit6575afb3).

## Reproducing

Every command runs from the repository root with the release binary of `26db8218b`
(`cargo build --release --locked -p jit`; sha256 above). The fixture and grouping scripts sit in
[`tools/`](tools/): `fixture.py` builds manifests with the harness's own `manifest()`,
`group.py` assigns each symbol of a saved report to the first group whose rule matches it,
`summarize.py` derives the computed figures, and `lines.py` counts production lines.

| File | Produced by |
|---|---|
| `host.txt`, `g10-edges.txt`, `batch-create/<N>.perf-stat.txt`, `batch-create/<N>.perf-report.txt`, `batch-create/<N>.groups.txt`, `g8-grid/cells.tsv`, `g8-grid/<N>-<K>.r<run>.perf-stat.txt`, `g8-profile.perf-report.txt`, `g8-profile.groups.txt` | `dev/benchmarks/graph-engine-39831798/tools/measure.sh target/release/jit` (fixtures: fresh `git init` plus `jit init` repositories filled by `jit issue batch-create` from `fixture.py` manifests; every `issue delete` run starts from a copy of the pristine fixture) |
| `deep-chains.nextest.txt` | `cargo nextest run -p jit --no-fail-fast -E 'test(/on_a_small_stack$/)' >dev/benchmarks/graph-engine-39831798/deep-chains.nextest.txt 2>&1` |
| `cost-slope-run.json` | `scripts/benchmark-cost-slope.sh --write-baseline --out dev/benchmarks/graph-engine-39831798/cost-slope-run.json` |
| `cost-slope-rerun.json`, `cost-slope-rerun.stderr.txt` | `scripts/benchmark-cost-slope.sh --out dev/benchmarks/graph-engine-39831798/cost-slope-rerun.json 2>dev/benchmarks/graph-engine-39831798/cost-slope-rerun.stderr.txt` |
| `summary.txt` | `python3 -B -I dev/benchmarks/graph-engine-39831798/tools/summarize.py >dev/benchmarks/graph-engine-39831798/summary.txt` (after the files above) |
| `lines.txt` | `python3 -B -I dev/benchmarks/graph-engine-39831798/tools/lines.py >dev/benchmarks/graph-engine-39831798/lines.txt` |
| `redo-disjointness-6575afb3/` (except the harness files) | `dev/benchmarks/graph-engine-39831798/tools/measure.sh target/release/jit dev/benchmarks/graph-engine-39831798/redo-disjointness-6575afb3` with the release binary of `474f3dbdb` |
| `redo-disjointness-6575afb3/cost-slope-run.json`, `redo-disjointness-6575afb3/cost-slope-run.stderr.txt` | the harness command in "After the sorted disjointness check" |
| `redo-disjointness-6575afb3/summary.txt` | `python3 -B -I dev/benchmarks/graph-engine-39831798/tools/summarize.py dev/benchmarks/graph-engine-39831798/redo-disjointness-6575afb3 >dev/benchmarks/graph-engine-39831798/redo-disjointness-6575afb3/summary.txt` |

`host.txt` records the binary's sha256 and the load at the start and end of `measure.sh`
(0.37 → 0.95). The `perf.data` files stay out of the record; the text reports are kept with
trailing padding stripped.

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

`python3 scripts/production-lines.py f172988ca` against `python3 scripts/production-lines.py 5f47489b6`
(the measured head); for a single file, `--file` over `git show <rev>:<path>`. `tools/lines.py`
runs these counts and writes [`lines.txt`](lines.txt), the source of every figure below. "Net" is HEAD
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
