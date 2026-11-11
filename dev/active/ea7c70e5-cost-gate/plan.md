# Plan: Enforce history-independent command cost with one slope gate (ea7c70e5)

> Planning node: 5bf8117c. Authoritative graph:
> [breakdown.json](breakdown.json).

## Outcome and criterion approach

One harness, `scripts/benchmark-cost-slope.sh`, measures each fixed scenario at $N$ and $10N$ and gates on deterministic counters, so the verdict does not sit inside timing noise. One committed baseline names the enforced set; the graph scenarios that are superlinear at main are reported until epic 16c53cc2 flips them to enforced. A `cost-slope` gate replaces the four one-off harnesses and their selftest gate.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | `/proc/self/io` and `os.wait4` wrapper around each reaped child, against a release binary the harness builds or is given (DEC-01, DEC-07). | Investigation §4a, §5b |
| REQ-02 | Three history axes grown alone under eight fixed-key commands; ten graph scenarios G1–G9 over batch-created DAGs (DEC-03, DEC-04). | Investigation §4b, §4c |
| REQ-03 | Starting thresholds 1.1 on `rchar` and 10 on a deterministic compute counter; timing advisory; README records each reason (DEC-01, DEC-02). | Investigation §4b, §4d; final values open until measured |
| REQ-04 | `cost-slope` exec gate over `cost-slope-verdict` (DEC-08, DEC-09). | Investigation §5c |
| REQ-05 | Registry edit plus `jit project render` (DEC-09). | `.jit/invariants.toml:133-136` |
| REQ-06 | `cost-slope-baseline` is the one enforced-set source (DEC-05). | — |
| REQ-07 | Delete without shims, sweep live consumers, pin f1dc843a's reference (DEC-10). | Investigation §3 |
| REQ-08 | Warm-target scenario runtime measured after the build; estimate 45 s (DEC-07). | Investigation §4d |

## Shared architectural contracts

### `cost-slope-verdict` [plan-fixed] — Verdict and exit status

A metric's ratio is $r = \frac{c(10N)}{c(N)}$ over medians. A scenario passes when every gated metric's ratio is at or below its threshold; a breached time cap counts as over threshold. The harness exits 0 when every enforced scenario passes, 1 when an enforced scenario fails or a fixture fails `jit validate`, and 75 for any environment-sensitive failure (no usable `/proc/self/io`, missing Python or counter tool, an environment-caused build failure), per the cargo-ci convention (`.jit/gates.toml:52`). A non-enforced scenario is printed with its ratio and never changes the exit status. Every invocation first runs the verdict logic over a fixed synthetic table (DEC-11).

### `cost-slope-baseline` [implementation-produced] — Baseline and enforced set

`dev/benchmarks/cost-slope/baseline.json` names the main commit the measured binary was built from and, per stable scenario id, its axis, sizes, ratios per metric, thresholds, gated metrics, and `enforced`. A scenario is enforced exactly when it passes at that commit. The harness reads the enforced set only from this file; tightening flips a scenario's `enforced` after a passing run. `dev/benchmarks/cost-slope/README.md` records the reasons. The directory is a `permanent_paths` entry. Producer: `cost-slope-harness`.

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| cost-slope-harness | Cost-slope harness with fixtures, scenario set and baseline | task | One harness measures every scenario's cost ratio at N and 10N and writes the committed baseline with its enforced set. | cost-slope-verdict | REQ-01, REQ-02, REQ-03, REQ-06, DEC-01, DEC-02, DEC-03, DEC-04, DEC-05, DEC-06, DEC-07, DEC-08, DEC-11, DEC-12, DEC-13 | creates 4, touches 1 | — | — |
| cost-slope-gate-cutover | Cost-slope gate replaces the superseded cost harnesses | task | The cost-slope gate enforces the invariant and the superseded harnesses, selftest and gate are gone. | cost-slope-verdict, cost-slope-baseline | REQ-04, REQ-05, REQ-07, REQ-08, DEC-07, DEC-09, DEC-10, DEC-11, DEC-13 | touches 14 | — | cost-slope-harness |

```mermaid
flowchart LR
    N0["cost-slope-harness: Cost-slope harness with fixtures, scenario set and baseline"]
    N1["cost-slope-gate-cutover: Cost-slope gate replaces the superseded cost harnesses"]
    N0 --> N1
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| DEC-01 Cost metric | Chosen: the enforced verdict uses only deterministic counters: `rchar` ≤ about 1.1 for history scenarios, and a deterministic compute counter ≤ about 10 for graph scenarios, unprivileged where one shows the same slope, otherwise `instructions:u` via `perf`; an unavailable counter exits 75. Wall and CPU are reported and advisory by default. Rejected: wall-clock 1.1, inside the ±10 % noise below 15 ms (§4b); gating CPU where a spread allows, which a busy host can still move (owner decision, DEC-13). Steward amendment. |
| DEC-02 Sizes and repeats | Chosen starting points: history $N$ = 20 000 events and claims, 2 000 gate runs, over a 1 000-issue layered base; graph 300 → 3 000 issues; gate runs 7 history / 5 graph repeats, one warm-up, median; Confirmed by measurement. Rejected: 10 000-issue graph, whose batch-create alone takes 20 s (§4c). |
| DEC-03 Fixtures | Chosen: `jit issue batch-create` from a generated layered manifest (width 50, out-degree 2, no isolated issue, no redundant edge); history axes by fresh-id replay (§4b). Every fixture passes `jit validate`. Prototypes in [prototype/](prototype/) may be lifted. Rejected: the session-cost 665 edgeless leaves, which fail validation (§4c); direct issue-file writes, which must match the serializer byte for byte (§5a). |
| DEC-04 Scenario set | Chosen: history = `issue show`, `issue update --priority`, `gate status <id> <gate>`, `gate evaluate`, `claim acquire`, `claim release`, `claim status`, `issue search`, each under events, gate-runs and claims; graph = G1, G1b, G2–G9 as agreed with the graph lead (session just-in-time-28). G6's path explosion is bounded by a time cap reported as over threshold. Rejected: `gate status --all`, per-key history that grows by design; deep chains and the transitive depends-on rule, which 16c53cc2 owns as graph-layer tests. |
| DEC-05 Enforced set | Chosen: every scenario within threshold at the baseline commit; `validate`, `validate <id>` and `dep add` are recorded failures (`enforced = false`). Rejected: per-scenario allow-lists in the gate command, a second source. |
| DEC-06 Placement | Chosen: `scripts/benchmark-cost-slope.sh` with a Python helper beside it; baseline and README under `dev/benchmarks/cost-slope/`, a `permanent_paths` entry. Rejected: a Rust bench target, which counts against `@/inv/bounded-rust-build-footprint`; the unregistered precedent `dev/benchmarks/rust-build-budgets/` (§5b). |
| DEC-07 Binary and budget | Chosen: build `cargo build --release --locked -p jit` when no binary path is given, with no host build lock; timing starts after the build and a cold target never fails the gate; REQ-08's 180 s measures the scenarios, about 45 s, and the build time is recorded beside it. Rejected: the host lock of `benchmark-session-cost.sh:196-220`, which `scripts/cargo-ci.sh` dropped (fba8d478) (`@/charter/D-18`). Steward amendment. |
| DEC-08 Exit codes | Chosen: 0 / 1 / 75 per `cost-slope-verdict`. 75 records an `error` run that is never reused (`gate_execution.rs:143-152`). |
| DEC-09 Gate and invariant | Chosen: gate `cost-slope` with inputs `crates/jit/src`, `crates/jit/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, the harness and baseline; `history-independent-cost` becomes `kind = "enforced"`, `enforced-by = "@/gate/cost-slope"`; `jit project render` refreshes projections. Default assignment follows DEC-13. |
| DEC-10 Deletion and sweep | Chosen: delete the four harnesses, `scripts/benchmark-session-cost-selftest.sh` and its gate; drop `benchmark-session-cost.sh` from the `cargo-ci-selftest` inputs, its lock case and the host-lock assertion, which still cover `benchmark-rust-build.sh` (and `profile-test-suite.sh` in the lock case) and so stay; the new harness joins neither; re-point or unlink `dev/TESTING.md:480-481`; pin f1dc843a's reference so `repo-validate` passes. Records stay: tracker data under `.jit/`, issue work products under the configured `managed_paths` (including this epic's and 16c53cc2's `dev/active/` artifacts), and `dev/archive/`; every other file is a living document. Rejected: re-pointing the lock checks at the new harness (steward amendment). |
| DEC-11 Self-test | Chosen: one owning check, the verdict function over a fixed synthetic table, run by every invocation; the main-branch run exercises the over-threshold path through the recorded failures. Rejected: a separate selftest gate (`@/inv/orthogonal-tests`). |
| DEC-12 Scope | `crates/jit/src/graph/`, `crates/jit/src/validation/graph.rs`, `crates/jit/src/commands/dependency.rs` stay with 16c53cc2. |
| DEC-13 Default gate | Owner decision: `cost-slope` becomes a default wherever `cargo-ci` is required, on the condition that a concurrent `cargo-ci` run leaves every enforced verdict unchanged (evidence in the README). No preset or template assigns `cargo-ci`, so the cutover adds `cost-slope` to every open issue that requires `cargo-ci`. If the condition fails, the cutover reports it and assigns nothing. Rejected: load detection or retries. |
| Risk: diamond-dense fixture cost | Full layer-to-layer wiring at width 50 is 2 500 edges per layer and batch-create is superlinear (§4c). The implementer sizes G6's width to fit the budget and records it. |

## Investigation sources

- [Investigation](investigation.md) — history readers (§1a), superlinear graph paths (§1b), consumer sweep (§3) and measurements (§4) remain there.
