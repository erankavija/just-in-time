# Cost slope: baseline, scenario set and the reasons behind them (jit:25b58c05)

`scripts/benchmark-cost-slope.sh` measures how each command's cost grows when one axis of a
repository grows tenfold, and fails a change whose cost scales with project history or
superlinearly with the graph (`@/inv/history-independent-cost`, `@/charter/D-19`). The harness
reads [baseline.json](baseline.json) live: its `shapes` and `scenarios` are the scenario set, each
scenario's `enforced` flag is the enforced set, and `measured` is the run that set those flags. The
sizes, repeat counts, thresholds and gated metrics are constants in
`scripts/benchmark-cost-slope.py` (`SIZES`, `CLASSES`); this file records why each has its value.

## Running it

```sh
scripts/benchmark-cost-slope.sh                      # build the release binary, measure, judge
scripts/benchmark-cost-slope.sh --binary PATH        # measure a prebuilt binary
scripts/benchmark-cost-slope.sh --write-baseline     # tighten the enforced set at this commit
```

The `cost-slope` gate (`@/gate/cost-slope`) runs the first form and passes exactly when it exits 0.

The verdict document goes to stdout (or `--out FILE`); one line per scenario and the build time and
post-build runtime go to stderr. Without `--binary` the harness runs
`cargo build --release --locked -p jit` under no host lock, and its runtime is measured from the end
of that build, so a cold target only lengthens the build. Exit 0 when every enforced scenario is
within threshold; 1 when one is not, or when jit itself rejects a fixture (`jit validate` or another
jit setup step exits nonzero without reporting a full disk), or when the verdict self-check fails;
75 when the environment is at fault: no `python3`, `/proc/self/io`, `perf_event_open`, `git` or
`rsync`; a failing `git`, `rsync` or `mktemp`; any `OSError` while building the work directory or
running a command; a step or command reporting `ENOSPC` (`No space left on device`, `os error 28`);
a toolchain that cannot build and link a one-line release binary crate, which the harness tries before building `jit` (its time counts as build time); once that probe passes, a failing `jit` build exits 1. A reported scenario is printed with its ratio and
never changes the exit status.

Every invocation first runs the verdict logic (ratio, threshold comparison, enforced/reported split,
exit status) over a fixed synthetic table, `SELF_CHECK_ROWS` and `SELF_CHECK_EXITS`, and exits 1
when it disagrees. That table is the verdict logic's one owning check.

## Method

Each measured run is one child reaped with `os.wait4`. Linux adds a reaped child's I/O counters to
its parent, so the `/proc/self/io` deltas around the child are its bytes read (`rchar`) and read
syscalls (`syscr`); `ru_utime + ru_stime` is its CPU. A `perf_event_open` counter opened disabled
with `inherit` and `enable_on_exec` counts the child's retired user instructions
(`instructions:u`) and nothing of the harness. Each size's value is the median of the class's repeat
count after one warm-up. A run over its time cap is killed and the size stops there: its values are
the capped run's, lower bounds that no median hides. A capped size marks every metric `cap_bound`
and over threshold, so the scenario fails whatever its ratio; the ratio is a lower bound when only
10N capped and absent when N capped, which skips 10N. Every fixture-build step (`git`, `jit init`,
`batch-create`, the gate and claim setup, `jit validate`, the snapshot) and every `prep` command has
its own cap, `STEP_CAP_SECONDS`; a fixture whose step outruns it is not measured, and every scenario
on it is capped at that size with the step named in `cap_reason`.

Every fixture is a fresh `git init` plus `jit init` repository whose issues and edges come from
`jit issue batch-create`, so issue files match the serializer; each passes whole-repository
`jit validate` before it is measured. A scenario declared `mutates` (or with a `prep` step) has its
fixture restored with `rsync` from the pristine copy taken after validation before each run, so
every run starts from the same state. History axes grow by replaying the fixture's own records under
fresh ids: event lines with a fresh `id`, claim lines with increasing `seq` (and `claims.seq`), gate
runs copied from the seed run under a fresh `run_id` onto every issue except the target, whose own
run history stays fixed. All runs share a clean environment (`HOME`, `TMPDIR` and git identity
inside the work directory, `JIT_AGENT_ID=agent:cost-slope`).

## Scenario data

A scenario names a `shape`, a `command` and `enforced`; optional keys are `expect_exit` (G1b's
rejection exits 4 as its normal result), `mutates`, `prep` (unmeasured commands before each run),
`alternate` (values of `{alt}`, cycled per run) and `env`. Command words take role placeholders:
`{top}` (last layered issue), `{top_ancestor}` (the layer-0 issue under it, reached in two or more
hops), `{target}` and `{target_title}` (the middle issue), and, where the shape adds them, `{apex}`,
`{base}` and `{hub}`.

A shape names a `generator` and its parameters. `layered` takes `width` and `out_degree`: issue
`(layer, pos)` depends on `(layer - 1, pos + j mod width)` for `j < out_degree`.
`complete-bipartite` takes `width`: every issue depends on the whole layer below. `width` is a
number or `"sqrt"` (round √N). Every edge joins adjacent layers, so no edge is redundant and no
issue is isolated. `base` adds one root that layer 0 depends on and `apex` one issue that depends
on every sink, so a traversal from either visits the whole layered graph and its visited size grows
exactly with N; `spokes` adds a hub root with `round(N × spokes)` dependents. `grow` names the
history axis grown to N (`issues`, the default, sets the issue count instead), `issues` the base's
issue count, `n` overrides the axis's default N, `gate` defines one exec gate (checker `true`)
evaluated once on the target, and `claim_cycles` runs acquire/release cycles on it. Adding a scenario
over an existing shape is an edit of `baseline.json` alone.

## Why each value

Figures cite the `measured` run of the baseline recorded at `83d0188f7`
(`git show 26db8218b:dev/benchmarks/cost-slope/baseline.json`) unless they name the investigation
([.jit/docs/ea7c70e5-cost-gate/investigation.md](../../../.jit/docs/ea7c70e5-cost-gate/investigation.md))
or the probes of 2026-11-11 on this host (AMD Ryzen 9 5900X, 24 CPUs, 1-minute load 10–25 from other
work during every measurement).

| Choice | Value | Reason |
|---|---|---|
| History gated metric | `rchar` | Deterministic (spread 0 across repeats) and it sees a whole-history read as r ≈ 10; every fixed-key history scenario has r ≤ 1.0001. It misses directory listing and `mmap` (investigation §4b, §1a). |
| History threshold | 1.1 | Fixed-key reads are flat to four decimals, so 1.1 is far from the measurement and far below the r ≈ 10 of a history read. |
| Graph gated metric | `instructions:u` | The superlinear graph paths are compute: on G3 `validate` CPU r = 56.1, instructions r = 71.1, while `rchar` r = 8.4 and `syscr` r = 8.2; on G10 CPU r = 147, instructions r = 788, `rchar` 4.1, `syscr` 2.8; on G1 `dep add` CPU 103, instructions 120, `syscr` 7.4. A probe on the same layered fixture without `base`/`apex` also gave minor faults r = 4.6 for `validate`. No unprivileged counter shows the CPU slope, so retired user instructions are used; `perf_event_paranoid` ≤ 2 allows them unprivileged, and any refusal or missing PMU exits 75. |
| Counter source | `perf_event_open` | The same event as `perf stat -e instructions:u` (probe: 99.39 M against 99.31–99.41 M on `validate` at 300 issues), but `perf stat` adds 21 ms per run (1.96 → 22.8 ms around `true`), more than c(N) of most graph scenarios. |
| Graph threshold | 10 | Linear work with a fixed start-up stays below 10: G2 7.7, G7 8.6. Superlinear paths land far above (G1 120, G3 71, G5 91, G9 115). The nearest failure is G8 at 12.0. |
| Advisory metrics | wall, CPU, `rchar`/`syscr` (graph), instructions/`syscr` (history) | Reported for every scenario and never gating by default; `--gate-time` gates wall and CPU too, at 1.5 (history) and 10 (graph). Wall spread across repeats reached 24 % in the baseline run and 115 % in an earlier run at load 25, so a time verdict would follow host load. |
| History sizes | events and claims 20 000 → 200 000; gate runs 2 000 → 20 000; 1 000-issue base | Events and claims near this repository's 26 263 and 4 116 lines; a gate run is a 4 KB file, and 200 000 took 5.5 s and 782 MB (investigation §4b). |
| Graph size | 300 → 3 000 issues, width 50, out-degree 2, `spokes` 0.1 | c(N) is several times the start-up floor and the superlinear scenarios still finish at 10N (largest, G1 `dep add`, 3.5 s); 10 000 issues takes 20 s to batch-create (investigation §4c). |
| G6 shape | complete-bipartite, width 4, 100 → 1 000 issues | Every fixture must pass whole-repository `validate`, which is superlinear in edges: probe, width 10 at 3 000 issues took 254 s; at 300 issues 1.75 s. Width 4 at 1 000 issues validates in seconds. |
| G10 shape | complete-bipartite, width √N, 20 → 200 issues (widths 4 and 14) | The same validation cost bounds it: width 17 → 55 at 300 → 3 000 issues would hold 165 000 edges. At 200 issues the 10N run took 1.0 s before epic 16c53cc2. It quantifies the transitive-reduction seeding term; a pass at these sizes is a guard, not a claim of linear cost on wide layers. |
| Repeats | history 5, graph 3, one warm-up, median | The gated counters are deterministic: `rchar` spread 0, instructions spread ≤ 0.35 % across every scenario's repeats, so more repeats move no verdict; they only steady the advisory timings. |
| Time cap | 10 s per run | About three times the slowest run (G1 at 10N, 3.5 s), so it binds only on a runaway path such as an exploding tree expansion; a size stops at its first capped run, and a capped N skips 10N. |
| Step cap | 30 s per fixture-build step or `prep` command | Ten times the slowest step measured, `batch-create` of 3 000 issues (2.8 s under load 12) and whole-repository `validate` of the 10N graph fixtures (≤ 3.3 s in every earlier run recorded here), so only a runaway step reaches it. |

## Stable scenario ids over regenerated fixtures

Scenario ids are stable; fixture issue ids are fresh UUIDs on every run, because `batch-create`
allocates them, and commands reach their issues through roles. Five full runs at `83d0188f7`,
each regenerating every fixture, bound how much that moves an enforced ratio (the first run
wrote the baseline; 1-minute load 2.9–4.4 across the five):

| Enforced scenarios | Gated metric | Ratio range over 5 runs | Threshold |
|---|---|---|---|
| all 24 history scenarios | `rchar` | 1.0000–1.0001, identical in every run | 1.1 |
| G2 `query available` | instructions | 7.6689–7.7049 | 10 |
| G7 `graph rdeps` | instructions | 8.5629–8.5872 | 10 |

The widest enforced range is 0.47 % of its ratio (G2); every enforced ratio sits at least 14 % below
its threshold (history 1.0001 against 1.1, graph 8.59 against 10). Every recorded failure kept its
verdict in all five runs (G8, the nearest, 11.94–11.97).

## Runtime

Post-build runtime over the five runs was 67.5–70.1 s at 1-minute load 2.9–4.4; fixtures took
5.6 s of it (built in parallel). The graph scenarios dominate: G1 `dep add` alone reaches 3.5 s at
10N and G1b, G3, G5, G9 and G10 about 1–1.5 s each, per run, over the repeats and warm-up. The cost
of the paths epic 16c53cc2 owns kept the run above 45 s; after that epic, at `26db8218b`, the post-build
runtime is 28.5 s ([graph-engine evidence](../graph-engine-39831798/README.md)).

### Gate runtime (jit:5d151a98)

Measured 2026-11-21 on this host at commit `22616b0bb` with this change's working tree (binary sha256
prefix `42ce41e6dcdb76bb`), by timing `./scripts/benchmark-cost-slope.sh`, the gate's command, from
start to exit. Other agents' builds and two `cargo-ci` runs in other worktrees held the 1-minute
load at 13–28 throughout.

| Target | Build (probe + `jit` release build) | Post-build runtime | Wall clock | Load before → after |
|---|---|---|---|---|
| warm (`target/`, release binary current) | 0.5 s | 116.3 s | 116.9 s | 15.9 → 24.1 |
| cold (empty `CARGO_TARGET_DIR`) | 41.8 s | 102.1 s | 144.0 s | 12.9 → 16.8 |

The warm gate takes 117 s, within the 180 s budget. The gate's 900 s timeout admits the cold
run about six times over.

## Load independence (jit:5d151a98)

Two full runs of the gate's command on the warm target and the same binary, same day:

- **Quiet:** the warm run above; no run of this worktree's own was active, other agents' builds
  were (load 15.9 → 24.1).
- **Loaded:** started 45 s after `./scripts/cargo-ci.sh` in this worktree, which ran clippy and the
  workspace suite for the whole harness run and passed (load 22.9 → 27.8; runtime 133.6 s).

| Enforced scenarios | Gated metric | Quiet ratio (repeat spread at N + 10N) | Loaded ratio | Verdict quiet / loaded |
|---|---|---|---|---|
| all 24 history scenarios | `rchar` | 1.0000–1.0001 (0, one scenario 0.0014) | identical to quiet in every scenario | pass / pass |
| G2 `query available` | instructions | 7.7818 (0.0013) | 7.8042 (+0.29 %) | pass / pass |
| G7 `graph rdeps` | instructions | 8.6928 (0.0010) | 8.6687 (−0.28 %) | pass / pass |

Every enforced scenario keeps its verdict and every reported one stays failing (G1, G1b, G3–G6,
G8–G10). The history ratios are identical. G2 and G7 move by 0.28–0.29 %, two to three times the
quiet run's own repeat spread, so they are not within it.

That gap comes from regenerating the fixture, not from load. Each run builds new fixtures with fresh
issue ids, and the instruction count at N differs between fixtures by up to 1 % while repeats on one
fixture differ by at most 0.13 %. Eight more runs of G2 and G7 alone (the helper with a two-scenario
`--baseline`) show this, four at the background load and four beside 24 busy loops at normal
priority:

| Condition (1-minute load) | G2 ratios | G7 ratios | Repeat spread per run |
|---|---|---|---|
| background (31–39) | 7.7689, 7.7935, 7.8059, 7.8098 | 8.6528, 8.6804, 8.6886, 8.6961 | ≤ 0.0013 per size |
| 24 busy loops (32–35) | 7.7459, 7.7775, 7.8207, 7.8284 | 8.6455, 8.6502, 8.6738, 8.7039 | ≤ 0.0013 per size |

Under either condition, the spread from one run to the next (G2 0.53 % and 1.07 %, G7 0.50 % and
0.67 %) exceeds a single run's repeat spread. Fixture regeneration on its own therefore produces
the range G2 7.7459–7.8284 and G7 8.6455–8.7039 over these eight runs. The loaded full run's gated
ratios, G2 7.8042 and G7 8.6687, lie inside it, as do the quiet run's. Five baseline runs at load 3–4 show the same range (G2 7.6689–7.7049, see "Stable
scenario ids over regenerated fixtures"). The verdict is load-independent: the nearest enforced
ratio, 7.83, is 22 % below its threshold. A gated ratio matches the quiet run's repeat spread only
on the quiet run's own fixture.

## Recorded failures and tightening

At the baseline commit every history and graph scenario passes and is enforced. G8 (`issue delete`
with growing dependents) joined the enforced set at 9.19 once the redo record's path-disjointness
check became O(P log P) ([graph-engine evidence](../graph-engine-39831798/README.md), "After the
sorted disjointness check"). G9 measures `graph tree --json` over
the whole repository, the remaining whole-graph read. G10 passes at 20 → 200 issues, a guard at that
size rather than a claim of linear cost on wide layers.

To tighten after a change makes a reported scenario pass, run
`scripts/benchmark-cost-slope.sh --write-baseline` on that commit and commit `baseline.json`. The
run enforces exactly the scenarios within threshold and records the commit it built; it writes
nothing and exits 1 when a scenario enforced before now fails, so the enforced set only grows. To
add a scenario, append its declaration with `"enforced": false` and run the same command.
