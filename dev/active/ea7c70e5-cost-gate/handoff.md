# Handoff: Enforce history-independent command cost with one slope gate (ea7c70e5), session 1

**Date:** 2026-11-11
**Prior handoffs:** none

## Current state

Wave 1 of 2.

- Done: planning 5bf8117c, breakdown a58224a2.
- In progress: harness 25b58c05. Its first implementation is on main (merge faf980947). Rework attempt 1 of 3 is complete but not landed: branch `worktree-agent-25b58c05` (worktree `.agents/worktrees/agent-25b58c05`, clean) holds dde75cd24 (F1–F3 code fixes) and 9dd836ed9 (baseline rewritten at dde75cd24, README with the five-regeneration spread and runtime). Neither gate has run on it; it stays off main until both pass.
- Ready but blocked by steward ruling: cutover 5d151a98. Do not start it until every gate on 25b58c05 passes.
- Claims: `agent:cost-gate-lead` holds indefinite leases on ea7c70e5 and 25b58c05. Release or renew them under `JIT_AGENT_ID=agent:cost-gate-lead`.
- Escalations: none open. All steward rulings are recorded in the issues and `progress.json`.

## What happened

- Created epic ea7c70e5 with 8 hard criteria. Applied the plan bracket. The investigation found that fixed-key commands are flat on all three history axes, and that `validate` and `dep add` are superlinear in graph size.
- Plan review passed in round 2. The owner amendment (a deterministic-only verdict, the gate as a default wherever `cargo-ci` is required) was applied, and plan review reran and passed. Breakdown gates passed. The breakdown has 2 tasks and 1 edge.
- G10 and the declarative scenario set were added to 25b58c05 REQ-05 (steward-approved). REQ-05 was then reworded to "stable scenario ids" (steward-approved, with a regeneration-spread condition).
- The harness landed with 35 scenarios: 27 enforced, 8 recorded failures (G1, G1b, G3, G4, G5, G6, G8, G10). The graph counter is `instructions:u` via `perf_event_open`. The post-build runtime was 83–102 s at load 11–18.
- `code-review` on 25b58c05 failed with F1–F4. `cargo-ci` exited 75: two tests timed out at load 21.
- Milestone 9db27a3a now depends on ea7c70e5 (steward instruction).

## Next

1. Run `jit recover`, then read `jit gate status 25b58c05 code-review --all --status failed --json`.
2. Review branch `worktree-agent-25b58c05` against the open findings below (lead review protocol, round 2), then evaluate `code-review` and `cargo-ci` on that code before landing, on a quiet host (1-minute load below 0.17 × CPUs). Land with `land.sh worktree-agent-25b58c05` only after both pass; on failure, rework from that branch (attempt 2 of 3).
3. Reclaim the worktree after landing, and delete the merged branch.
4. Runtime: the rework measured 63.4 s post-build at load 7.9→5.0 (62–124 s over five runs), above the owner's ~45 s. About 35 s is reported-only superlinear scenarios (G1, G1b, G3, G5, G10). Settle the open question below with the steward before the cutover makes the gate a default, and state the figure in the cutover task.
5. Only then claim and dispatch 5d151a98. When it lands, tell just-in-time-28, whose 16c53cc2 tasks then add the `cost-slope` gate.
6. Send just-in-time-28 the settled scenario data names: `dev/benchmarks/cost-slope/baseline.json`, keys `shapes` and `scenarios`, scenario fields `shape`/`command`/`enforced`.

## Open findings on 25b58c05 (code-review round 1; worker reports all fixed on the unlanded branch, unverified)

- F1 (high): fixture validation runs with no timeout (`scripts/benchmark-cost-slope.py:335`). A runaway validate blocks the capped measurement (REQ-06).
- F2: capped samples are mixed into the median (`:377`). Values 100, 100, 10000 report ratio 1.0. Make the ratio cap-bound and covered by the self-check table (REQ-06).
- F3: `tool()` maps every nonzero subprocess exit to exit 1 (`:248`). Environment failures (ENOSPC, missing tool, OSError in workspace setup) must exit 75 (REQ-10).
- F4: resolved by the REQ-05 rewording. The README must still show each enforced ratio's spread across at least five fixture regenerations, with every threshold outside it. If a spread reaches its threshold, report it to the steward; do not widen the threshold.

## Traps

- The harness's first version landed before `code-review` passed. Evaluate every gate before `land.sh`, so no unreviewed code reaches main.
- `reclaim-worker-worktree.sh` keeps the branch. `dispatch-worker-worktree.sh` for the same short id then fails without a clear error at worktree creation. Delete the merged branch (`git branch -d worktree-agent-<id>`) before redispatching.
- `coverage-preview` on a breakdown node in `ready` errors with "configured rule does not match selected issue": the rule fires only in in_progress, gated or done. Move the breakdown node to in_progress first.
- Under a lease, `jit issue update` refuses to write without `JIT_AGENT_ID` set to the holder. The `--json` output then has no `state`, so a `jq .state` pipe prints null instead of failing.
- Other sessions share this checkout. Stage only this epic's files, never `.jit` wholesale; `land.sh` commits every pending tracker change.
- `cargo-ci` exits 75 above load 0.17 × CPUs. With other sessions building, the host is rarely quiet; check `uptime` first.

## Open questions for the invoker

- Runtime vs default gate: 63 s on a near-quiet host against the owner's ~45 s; reported-only superlinear scenarios take ~35 s. Options: (a) run non-enforced scenarios with one repeat, (b) accept ~63 s until 16c53cc2 makes those paths linear, (c) keep the gate non-default. Recommendation: (a), which keeps every scenario reported and costs no enforced coverage.

## References

- Container ea7c70e5; plan [plan.md](plan.md), manifest [breakdown.json](breakdown.json), [investigation.md](investigation.md), [progress.json](progress.json).
- Harness `scripts/benchmark-cost-slope.sh`/`.py`; baseline and README under `dev/benchmarks/cost-slope/`.
