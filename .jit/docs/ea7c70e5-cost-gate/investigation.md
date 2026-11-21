# Investigation: one slope gate for history-independent command cost (ea7c70e5)

Verified facts about the current system that the plan for epic ea7c70e5 builds on. Tree:
main at `02ccca457`. Measurements used `target/release/jit` (built 2026-11-09, sha256 prefix
`c35a80d968921ef6`, the tip binary recorded in `dev/benchmarks/cost-evidence-45d0a971/`),
fixtures on tmpfs under the session scratchpad, host AMD Ryzen 9 5900X, 24 logical CPUs,
1-minute load 2–4 during the runs.

## 1. Claim classification

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | Four harnesses measure cost; none gates a change; `session-cost-benchmark-selftest` is the only cost gate and runs against a fake `jit` | **valid-and-open** | No gate in `.jit/gates.toml` runs any of the four (`grep '^key = '` lists 27 gates). The selftest gate is at `.jit/gates.toml:546-570`, command `./scripts/benchmark-session-cost-selftest.sh`; the script drives the harness with a fake binary (`scripts/benchmark-session-cost-selftest.sh:16`) and reads the archived template `.jit/docs/1cc809de-repository-state-quality/studies/perf/session-cost-27ffbd2d.json` (`:92`, also a gate input at `.jit/gates.toml:564`). |
| 2 | `benchmark-read-concurrency.sh` measures concurrency (D-22), not a slope; deleting it loses nothing gated | **valid-and-open** | Header `scripts/benchmark-read-concurrency.sh:4-24`: reader/writer throughput beside a continuous writer. Its only outputs and consumers are its dated record `dev/benchmarks/read-concurrency-bb596228/` (README `:11-12`, `raw/host.json:36`) and archived plans. No gate, test or script runs it or its `validate.py`/`validate_selftest.py`. Lost on deletion: the ability to re-run the D-22/D-25 throughput comparison; the committed evidence stays valid because `validate.py` rederives `summary.json` from `raw/` without the harness. |
| 3 | Fixtures at $N$ and $10N$ can be generated cheaply per axis | **valid-and-open** | Verified in §4: `jit issue batch-create` for the graph and the issue base, replayed records for the three history axes; every fixture passes `jit validate`. |
| 4 | Fixed-key commands may read whole history | **already-done** (for the commands named) | Code: only named history readers read history (§1a). Measurement: every fixed-key command is flat under each axis grown $20\,000 \to 200\,000$ (§4b). |
| 5 | Graph commands may be superlinear | **valid-and-open** | `jit validate`, `jit validate <id>`, `jit dep add` and `jit issue batch-create` are superlinear in code and by measurement; `jit query available`, `jit graph deps --depth 2` and `jit dep rm` are linear (§1b, §4c). |
| 6 | Wall-clock, CPU, `rchar` or syscalls as the metric | **valid-and-open** | `/usr/bin/time` is absent on this host. A Python `os.wait4` wrapper with `/proc/self/io` deltas gives per-child CPU and `rchar` (§4a). Recommendation in §4d. |
| 7 | Gate and `enforced-by` mechanics | **valid-and-open** | §5c. |

Count: valid-and-open 6, already-done 1, invalid-as-stated 0.

### 1a. History readers in code

| Reader | Reads | Location |
|---|---|---|
| `jit events query` / `tail` | whole event log | `crates/jit/src/commands/events.rs:15` → `storage/json.rs:1205-1214` |
| whole-repository `jit validate`, `repository_validation` checker | whole log, every gate-run, verdict and archive-evidence record | `commands/validate.rs:1438-1448` (`capture_record_fidelity_validation`), `:1397-1406`, `commands/mod.rs:2612-2660`; triggered by gates at `commands/gate_check.rs:550-555`, `:1266-1270`, `commands/mod.rs:3231-3233` |
| `jit gate status <id> --all` | that issue's run directory and records | `commands/gate.rs:1421` → `storage/gate_run_reader.rs:36-50` |
| claim operations | append only; `claims.seq` read; no history read | `storage/claim_coordinator.rs:806-819`, `:848-850` |
| issue mutations | event-log length and tail only | `storage/repository_state_store.rs:1961-1971` (`ReadMode::Tail`) |
| latest-run views | the named record, after listing that issue's run directory | `storage/gate_run_reader.rs:58-68` (`list_issue_directory`, $O(\text{runs of that issue})$ names) |

This matches the History Files table at `docs/reference/storage-format.md:407-424`.

Fixed-key cost that grows with the **issue count** (outside the REQ-02 axes):
`resolve_issue_id` lists every issue file even for a full UUID
(`storage/json.rs:1150-1151` → `:805-812` → `:293-298`). `jit issue show <id>` rose from 5.87 to
9.41 ms (ratio 1.60) from 1 000 to 10 000 issues with constant `rchar` (97.7 KB), so the cost is
directory listing, which `rchar` does not count.

### 1b. Superlinear graph paths (owned by epic 16c53cc2; report only)

The 16c53cc2 description cites pre-rework line numbers. The reverse index (its REQ-06) has landed
(`graph/mod.rs:137-158`, `get_isolated_nodes` $O(V+E)$ at `:363-372`). What remains:

| Path | Cost | Command |
|---|---|---|
| `compute_transitive_reduction` (`graph/mod.rs:457-479`) runs `is_reachable` (`:270`) once per pair of a node's dependencies | $O(d^2 (V+E))$ per node | all below |
| `find_redundant_edges` (`graph/mod.rs:536-558`) calls it for every node | $O(V d^2 (V+E))$ | `jit dep add` (`commands/dependency.rs:525-527`, `:566`), on a clone of every issue (`:658-674`) |
| `validate_integrity` calls `compute_transitive_reduction` for every issue (`validation/repository.rs:618-620`); `find_shortest_path` clones the path per edge (`graph/mod.rs:487-525`) | same | `jit validate`, and `jit validate <id>`, which computes the whole report and selects from it |
| `validate_dag` recursion `has_cycle_dfs` (`graph/mod.rs:375-410`) | linear time, recursion depth = chain length | fixture shape must avoid long chains |
| `Expansion` trees repeat shared subtrees (in-progress issue 06177584) | exponential on diamond DAGs | `jit graph deps --depth 0` and `graph dependents --depth 0` on a layered fixture; excluded from measurement |

`validation/repository.rs` sits outside the 16c53cc2 exclusion list, but the superlinear functions
it calls are in `graph/mod.rs`, which 16c53cc2 owns (its REQ-09).

## 2. Prior-art sweep

| Record | Cost fact to reuse |
|---|---|
| `dev/benchmarks/publication-cost-722878d4/README.md:40-60` | Label update on this repository at 1x and 10x event-log bytes: 49 vs 50 ms (ratio 1.02) after the redo record; 3.61 before. First evidence that mutations are history-independent. |
| `dev/benchmarks/cost-evidence-45d0a971/README.md:56-75` | Bulk update per-match slope $s(2000)/s(500) = 0.99$ (tip); archive candidates per-candidate cost and `config.toml` opens flat in candidate count; `dep add` declaration-size overhead. Uses ratio thresholds computed inside one run, the same shape as this epic. Event log replayed with fresh ids (`scripts/benchmark-cost-evidence.sh:214-225`). |
| `.jit/docs/f8a6b298-history-independent-reads/active/f8a6b298-history-independent-reads/completion-report.md:31-45` | REQ-01–REQ-14: per-key gate-run, verdict, lease and archive-evidence records; claims use only the end-of-log probe; default search reads no history; only named readers read history. Code-level basis of §1a. |
| `dev/benchmarks/read-concurrency-bb596228/README.md` | Concurrency evidence (D-22, D-25), not a cost slope. |
| `dev/unowned/studies/perf/session-cost-27ffbd2d.md:28-32` and `.jit/docs/1cc809de-repository-state-quality/studies/perf/` | 665-issue absolute timings (`--version` 3.0 ms, `issue show` 50.6 ms, `issue update` 3 720 ms at the time); dated, superseded by the redo-record work. |
| `scripts/benchmark-mutation-cost.sh:33-37`, `:102-140` | Inflated-log fixture by replaying lines under fresh ids, with a parse and unique-id verification. |

No prior record measures gate-run or claims-log growth, or any graph-size slope.

## 3. Consumer sweep

Search: `grep -rnI -E "benchmark-(session-cost|mutation-cost|cost-evidence|read-concurrency)|session-cost-benchmark-selftest"`
over the tree, excluding `target/`, `node_modules/`, `.git/`.

### Live consumers (must change for REQ-07)

| Path:line | Consumer |
|---|---|
| `.jit/gates.toml:546-570` | the `session-cost-benchmark-selftest` gate (command `:555`, inputs `:562-566`) |
| `.jit/gates.toml:138` | `cargo-ci-selftest` gate input `scripts/benchmark-session-cost.sh` |
| `scripts/cargo-ci-selftest.sh:431` | build-lock case loops over `benchmark-session-cost.sh` |
| `crates/jit/tests/scratch_build/build_profile_policy_tests.rs:219-230` | `test_cargo_ci_enables_available_sccache_and_benchmark_scripts_share_the_host_lock` (`:192`) asserts `scripts/benchmark-session-cost.sh` holds the host build lock |
| `scripts/benchmark-read-concurrency.sh:12`, `:108`, `:234` | calls `benchmark-session-cost.sh` fixture mode (deleted together) |
| `scripts/benchmark-session-cost-selftest.sh:16` | drives the harness (deleted together) |
| `dev/TESTING.md:480-481` | permanent doc cites `scripts/benchmark-mutation-cost.sh` and its run |
| `docs/reference/rules-and-gates.md:59` | generated projection of the gate; `jit project render` removes it |
| `.jit/issues/f1dc843a-06ef-42a1-9e8e-4e38e60168ef.json:68` | **unpinned document reference** to `scripts/benchmark-mutation-cost.sh` on an archived issue. `resolve_document_reference` (`crates/jit/src/document/reference.rs:223-246`) reports a reference absent from both working tree and HEAD as unresolved, and whole-repository validation fails on it (`commands/validate.rs:1341-1355`). Deleting the script breaks `repo-validate` unless the reference is pinned (`jit doc add f1dc843a scripts/benchmark-mutation-cost.sh --commit <sha>`) or removed. |

Removing the gate key is safe for the issues that require it: fa9bf296 and d6635a93 are done and
c780514e archived, and `validation/repository.rs:582-593` checks required gates only on open issues.

### Dated evidence records (stay)

- `dev/benchmarks/publication-cost-722878d4/README.md:10,13`; `cost-evidence-45d0a971/{README.md:11,101,103, validate.py:8, raw/**}`; `read-concurrency-bb596228/{README.md:11-22, raw/host.json:36}`. Their harness links go dead after deletion; no gate checks links under `dev/benchmarks/`.
- `dev/archive/**`: 1cc809de, 8e071e18, 9876a23a, b697a3f7, c780514e, e204e63d, f1dc843a, f3f7de97, f8a6b298, 842b0ac6 plans, breakdowns, investigations and reports.
- `dev/unowned/studies/perf/session-cost-27ffbd2d.md` names the archived JSON, not a harness.
- Tracker data: `.jit/gate-runs/**` (runs of fa9bf296, d6635a93, c780514e, 73981310 and others), `.jit/events.jsonl` (gate events, e.g. lines 19083, 19809, 21818), descriptions in `.jit/issues/` (45d0a971, fa9bf296, c7e3ac1b, d9e70703, 73981310, a4b0fadf, d752293b, bb596228, 5d774061, 4b66bc6b, 86d76e01, e7635f2f, ee809651 asset metadata), `.jit/archive-evidence/container/1cc809de-…json:418-460`.

## 4. Primitive verification

### 4a. Measurement method

A wrapper reads `/proc/self/io`, spawns the command, reaps it with `os.wait4`, and reads
`/proc/self/io` again. Linux adds a reaped child's I/O counters to its parent, so the
`rchar` delta is the child's bytes read; `ru_utime + ru_stime` is its CPU. One warm-up run, then
$R$ measured runs.

Start-up floor and a fixed-key read on this repository (1 964 issues, 26 263 event lines,
8 850 gate runs, 4 116 claim lines), $R = 10$, two series each:

| Command | Wall median (min–max), ms | CPU median, ms | `rchar` |
|---|---|---|---|
| `jit --version` | 1.66 (1.45–1.86); 1.90 (1.70–1.99) | 1.59; 1.83 | 7 936 ± 1 |
| `jit issue show ea7c70e5 --json` | 7.30 (6.83–8.20); 7.55 (7.02–8.19) | 7.21; 7.49 | 333 260 ± 3 |

Wall and CPU agree within 2 % for single-threaded commands; repeat-to-repeat spread is about
±10 % on commands under 10 ms. `rchar` is deterministic to a few bytes.

### 4b. History axes

Base: the 1 000-issue graph fixture of §4c, `git init` plus one empty commit, one exec gate
`bench` (checker `true`) evaluated once on the target issue, three claim acquire/release
cycles. Each axis is grown alone, by `grow.py` (scratchpad `tools/grow.py`):

- **events**: replay `.jit/events.jsonl` lines under fresh `id`s (the method of `benchmark-mutation-cost.sh:102-140`).
- **gate-runs**: copy the seed run record with a fresh `run_id` and a rotating `issue_id`, keeping its canonical bytes, into `.jit/gate-runs/<issue>/<run>.json`. Only the target issue's gate state names a run; the rest are history.
- **claims**: replay `.git/jit/claims.jsonl` lines with increasing `seq`, then write the last `seq` to `claims.seq`.

All six fixtures ($20\,000$ and $200\,000$ records per axis) pass whole-repository `jit validate`
(exit 0), including record fidelity and the duplicate-event-id check. Generation at $200\,000$:
events 1.2 s, claims 1.2 s, gate runs 5.5 s and 782 MB on tmpfs (4 KB per record), so
$2\,000 / 20\,000$ is the practical gate-run size.

Ratios $r = \frac{c(10N)}{c(N)}$ on wall median, $R = 7$, $N = 20\,000$ ($200\,000$ for $10N$):

| Command | events | gate-runs | claims | `rchar` at $N$ |
|---|---|---|---|---|
| `issue show <id> --json` | 1.05 | 1.01 | 1.01 | 99 316 |
| `gate status <id> bench --json` | 1.02 | 0.95 | 1.01 | 34 109 |
| `claim status --json` | 0.98 | 1.00 | 0.94 | 52 554 |
| `issue search <text> --json` | 0.95 | 1.02 | 1.10 | 554 485 |
| `issue update <id> --priority`, alternating values | 1.02 | 1.02 | 1.04 | 604 900 |
| `claim acquire <id>` / `claim release <id>`, alternating | 1.02 / 0.96 | 1.00 / 0.94 | 0.99 / 0.96 | 134 725 |
| `gate evaluate <id> bench` | 1.00 | 0.99 | 1.01 | 898 135 |
| `gate status <id> --all --json` (that issue's own history) | 1.08 | 2.47 | 0.92 | 38 134 |

Every `rchar` ratio for the fixed-key rows is 1.0000 (delta ≤ 4 bytes). `gate status --all` is
per-key history and grows by design: in the gate-runs fixture the target issue's own runs grow
from 20 to 200. The wall ratios range from 0.92 to 1.10, so a 1.1 threshold on wall or CPU sits
inside the noise on commands under 15 ms.

### 4c. Graph axis

`jit issue batch-create` over a layered DAG (width 50; every issue past layer 0 depends on two
issues of the previous layer): no isolated issue, no redundant edge, no cycle. All fixtures pass
`jit validate`. A fixture without edges fails `jit validate` with "isolated issue(s)"
(`validation/repository.rs:602-616`), so the session-cost corpus of 665 edgeless leaves
(`scripts/benchmark-session-cost.sh:259-279`) is no valid base.

Generation cost is itself superlinear: batch-create took 0.09 s at 300 issues, 1.52 s at 3 000 and
20.3 s at 10 000.

| Command | $c(300)$ ms | $c(3000)$ ms | $r$ | $c(1000)$ ms | $c(10\,000)$ ms | $r$ |
|---|---|---|---|---|---|---|
| `validate` | 17.1 | 663 | **39** | 60.8 | 17 435 | **287** |
| `validate <leaf>` | | | | 49.8 | 16 060 | **323** |
| `dep add <a> <b>` | 14.5 | 1 696 | **117** | 81.1 | 37 998 | **469** |
| `dep rm <a> <b>` | 13.2 | 74.4 | 5.6 | 29.2 | 212 | 7.3 |
| `query available --json` | 6.65 | 31.5 | 4.7 | 13.2 | 82.8 | 6.3 |
| `graph deps <leaf> --depth 2 --json` | 6.66 | 32.8 | 4.9 | 14.3 | 91.3 | 6.4 |
| `issue show <leaf> --json` | | | | 5.87 | 9.41 | 1.6 |

$R = 5$ except $10N$ `dep add`/`dep rm` at 10 000 ($R = 1$) and at 3 000 ($R = 3$). `rchar` grows
linearly for every row (validate 0.99 MB to 9.43 MB): the superlinear cost is CPU, which
`rchar` cannot see.

### 4d. Recommendation

- **Metric:** gate history scenarios on the `rchar` ratio (deterministic; a whole-history read shows up as $r \approx 10$) and gate graph scenarios on the user+sys CPU ratio (the superlinear paths are compute-bound and invisible to `rchar`). Report wall and CPU for every scenario. `rchar` misses directory listing (`getdents`) and `mmap`, so a CPU ratio with a loose bound (for example 1.5) beside the `rchar` threshold catches a listing regression without flaking.
- **Sizes:** history $N = 20\,000$ records for events and claims (near this repository's 26 263 and 4 116) and $N = 2\,000$ for gate runs (each record is a file); $10N$ for each. Base of 1 000 issues. Graph $N = 300$, $10N = 3\,000$: $c(N)$ is 4–9 times the 1.7 ms start-up floor, linear commands give $r \le 6.3$, and the superlinear ones finish in under 2 s each at $10N$.
- **Repeats:** 7 for history, 5 for graph, one warm-up each, median.
- **Runtime estimate:** graph fixtures about 1.7 s, graph scenarios about 20 s at $R = 5$; history fixtures about 4 s, history scenarios about 15 s. Total about 45 s, excluding the release build. A cold `cargo build --release` does not fit 180 s; the gate needs a warm target directory or a prebuilt binary (§5b).

## 5. Architecture fit

### 5a. Reusable pieces

- The 665-edgeless-issue generator of `benchmark-session-cost.sh` produces repositories that fail `jit validate`; it is not reusable as the base.
- `batch-create` from a generated JSON manifest is the cheapest valid issue and edge generator up to a few thousand issues. Direct issue-file writes would have to match `serialize_issue` byte for byte (record fidelity, `validation/record_fidelity.rs:26-60`); batch-create avoids that.
- The fresh-id replay of `benchmark-mutation-cost.sh:102-140` and `benchmark-cost-evidence.sh:214-225` is the event-axis generator. The gate-run and claims replays of §4b are new and pass validation.
- Load gating (1-minute load below 2.0) exists in both prior harnesses; it is less necessary with `rchar` and CPU, which load hardly moves.
- The host build lock `${XDG_RUNTIME_DIR:-/tmp}/cargo-ci.lock` (`benchmark-session-cost.sh:81`) is a policy asserted by `build_profile_policy_tests.rs:219-230` and `cargo-ci-selftest.sh:431`. A new harness that builds the release binary joins both.

### 5b. Placement

- **Harness:** `scripts/`, beside `benchmark-rust-build.sh` and `rust-build-budget.sh`.
- **Baseline:** `dev/benchmarks/` is a managed path (`.jit/config.toml:16-25`). A live baseline that the gate or its README keeps current needs a `permanent_paths` entry (`.jit/config.toml:32-40`), as `dev/benchmarks/suite-profile.json` has. `dev/benchmarks/rust-build-budgets/README.md`, which `scripts/rust-build-budget.sh:38` cites as live, has no such entry; it is the precedent to avoid.
- **Gate inputs:** the gate is a verdict over code, so its inputs must cover `crates/` (at least `crates/jit/src`, `crates/jit/Cargo.toml`), `Cargo.lock`, the harness and the baseline. Digest reuse then skips re-measurement for unchanged code.
- **Binary:** REQ-01 names the release binary. Options: build with `cargo build --release --locked -p jit` into a dedicated target under the host lock (warm-only fits 180 s), or take a binary path argument. `benchmark-session-cost.sh:196-220` already builds under the lock, with a bounded wait.

### 5c. Gate and invariant mechanics

- An exec gate declares `[gates.checker] type = "exec"`, `command`, `timeout_seconds`, `pass_context`, `[gates.checker.env]` and `[gates.inputs] roots`/`exclude` (`.jit/gates.toml:120-147`, `:546-570`).
- Exit 0 passes; 75 (`CHECKER_TEMPFAIL_EXIT`, `crates/jit/src/gate_execution.rs:181-183`) and 126/127, a signal or a timeout record an `error` run, never reused; any other code fails (`gate_execution.rs:143-152`). `cargo-ci` documents the convention for environment-sensitive outcomes (`.jit/gates.toml:52`, header of `scripts/cargo-ci.sh`). A cost harness can exit 75 when it cannot measure (missing tool, unusable `/proc/self/io`).
- `history-independent-cost` is a repository-own entry below the packaged region (`.jit/invariants.toml:107` end marker; entry `:133-136`, `kind = "advisory"`). It becomes `kind = "enforced"` plus `enforced-by = "@/gate/<key>"`, as `:33-34` does for `@/gate/repo-validate`. Drift (a binding naming a missing gate) is reported by `jit invariant check` and by whole-repository validation (`validation/repository.rs:455`, `validation/drift.rs:102-136`), so `repo-validate` enforces the binding. `jit project render` refreshes the projections (`docs/reference/rules-and-gates.md:23-65`; the invariants list in `CLAUDE.md`/`AGENTS.md:155`).

## 6. Invariant check

| Invariant | Bearing |
|---|---|
| history-independent-cost | The gate's subject. §4b shows fixed-key commands already hold it on the three history axes; §1a shows the issue-count dependence of id resolution, which REQ-02 does not cover. |
| one-computation | One harness replaces four plus a selftest. The harness must name what it could not unify: it reuses the replay generator rather than adding a parallel one. Per-issue validation computing the whole report is one-computation by design and inherits the whole report's superlinear cost (§1b). |
| canonical-cutover | Deleting the superseded harnesses without shims fits. The archived issue f1dc843a's unpinned reference to a deleted script is the one cutover hazard (§3). |
| orthogonal-tests | The harness's own correctness (ratio arithmetic, threshold verdict, exit codes) needs one owning self-test, or the gate's run on main is its test; the deleted selftest's contract test is not carried over unchanged. |
| domain-agnostic | Repository-local tooling under `scripts/` and `.jit/gates.toml`; the fixtures run `jit init` defaults. No engine change. |
| bounded-rust-build-footprint | A shell or Python harness adds no Cargo target. A Rust bench or integration target would count against the integration-target and executable budgets in `scripts/rust-build-budget.sh`. |
| no-ignored-tests | Applies only if a Rust target is proposed. |
