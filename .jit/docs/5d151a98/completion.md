# 5d151a98 completion notes

Change: commit `6abb57562` (`feat(jit:5d151a98)`).

## Deleted scripts

| Script | Lines |
|---|---:|
| `scripts/benchmark-session-cost.sh` | 605 |
| `scripts/benchmark-mutation-cost.sh` | 311 |
| `scripts/benchmark-cost-evidence.sh` | 478 |
| `scripts/benchmark-read-concurrency.sh` | 256 |
| `scripts/benchmark-session-cost-selftest.sh` | 211 |
| **Total** | **1 861** |

## Lines removed from other files

| File | Removed | Added | What |
|---|---:|---:|---|
| `.jit/gates.toml` | 29 | 32 | removed the `session-cost-benchmark-selftest` gate (28 lines) and the `scripts/benchmark-session-cost.sh` input of `cargo-ci-selftest` (1); added the `cost-slope` gate |
| `.jit/invariants.toml` | 1 | 2 | `history-independent-cost`: `kind = "advisory"` → `kind = "enforced"`, `enforced-by = "@/gate/cost-slope"` |
| `scripts/cargo-ci-selftest.sh` | 4 | 2 | the lock case no longer runs `benchmark-session-cost.sh` or sets its `SESSION_BENCH_*` variables |
| `crates/jit/tests/scratch_build/build_profile_policy_tests.rs` | 2 | 2 | the host-lock assertion covers `benchmark-rust-build.sh` and `profile-test-suite.sh`, the scripts that still hold the lock; test renamed `test_cargo_ci_enables_available_sccache_and_build_profiling_scripts_share_the_host_lock` |
| `dev/TESTING.md` | 3 | 4 | the publication-cost sentence cites `scripts/benchmark-cost-slope.sh` and `dev/benchmarks/cost-slope/` |
| `docs/reference/rules-and-gates.md` (generated) | 1 | 1 | `jit project render`: the selftest gate's line out, the `cost-slope` line in |
| `dev/benchmarks/cost-slope/README.md` | 0 | 54 | the gate, its warm and cold runtime (REQ-06), and the quiet and loaded runs (REQ-08) |

## Measurements

Recorded in `dev/benchmarks/cost-slope/README.md` ("Gate runtime", "Load independence"). Warm gate:
116.9 s. Cold target: 41.8 s build, 144.0 s total. Beside a concurrent `cargo-ci`, every enforced
scenario keeps its verdict and every history ratio is identical. The G2 and G7 instruction ratios
move 0.28–0.29 %, which is outside the quiet run's own repeat spread (0.10–0.13 %) and inside the
spread from one run to the next over regenerated fixtures at constant load (0.50–1.07 %).

## Validation

Whole-repository `jit validate` passes after the deletions with 74 warnings, as many as main has.
The `benchmark-mutation-cost.sh` link warnings, in four archived f1dc843a documents, are on main
too, where their relative links already resolve wrongly (to `dev/scripts/`).
