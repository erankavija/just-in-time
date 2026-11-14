# Handoff: Share one tracker store kept in its own Git repository across checkouts (e6a31644), session 1

**Date:** 2026-11-15
**Prior handoffs:** none

## Current state

Wave 1 of 5 (`progress.json` holds the wave plan).

- Done: planning 94bef7ec, breakdown 0c340ab4, charter task 80cfe056 (D-28, landed `c5db373bf`).
- 851e3d88 (store repository resolves as a relocated store): in progress, not landed. Branch `worktree-agent-851e3d88` holds `0928a94d9` (feat) and `2d5ecbb4e` (docs); docs-mechanical and cargo-ci passed on them. code-review failed on F1 (REQ-08: an invocation inside the store directory with no overrides selects a nested `.jit` instead of failing with `StoreRepositoryWithoutCodeCheckoutError`). Gate records are committed on the branch in `82f823526`. `edfad8d38` is a `wip` commit holding a partial, unreviewed and untested F1 fix (`storage/discovery.rs`, `commands/bootstrap.rs`, `external_data_root_tests.rs`, +172/-49). Rework attempt count: 0 of 2 used, since the owner cancelled the first attempt before it finished.
- Ready, not dispatched: b10b7db1 (`jit worktree info` reports both roots without Git). It waits on 851e3d88 landing because both touch `CHANGELOG.md`.
- Backlog: the six remaining terminals and the three stories.
- Claims: e6a31644 (agent:planning-lead) and 851e3d88 (agent:execution-lead).
- Open escalations: none.
- Owner rule for session 1: no reworks; the cancelled F1 attempt is recorded above.

## What happened

- Filed the epic from gf2-96's report. Owner decisions: support the separate-store layout fully; store history is one commit per landing, made by `land.sh` (no per-mutation engine commit, no hook); a new charter decision instead of amending D-1; document links in the shared-store layout warn rather than fail (DEC-08); no event-log rotation; holding dependents is a documented landing-gate pattern.
- The investigation (`investigation.md`) found the primary checkout fails without `[worktree].root`, linked worktrees find no store, and every checkout shares one worktree id. It also corrected two of gf2's claims: gate runs are tracked, not ignored, and `.agents/skills/` paths do resolve for a profile install.
- The plan took three review rounds: round 1 found that recording the code checkout while the store stays a Git checkout makes every mutation refuse, among six findings; round 2 found five smaller ones. The plan-review gate passed first try; coverage passed; breakdown-review passed on its third run (see Traps).
- Rejected ba7aa27a as a duplicate; its criteria live in 851e3d88, 45f460f5 and 26da6a1a (plan DEC-05).
- Added `per:@/charter/D-28` across the epic after D-28 landed (DEC-12, `19024bffb`).
- 851e3d88: docs-mechanical and cargo-ci passed; code-review failed on F1. A rework was dispatched, then cancelled by the owner; its partial edits are committed as `wip` on the branch.
- The host cargo pool deadlocked at 01:04 (gf2's gate timeouts killed token holders); unblocked at 01:10 by stopping every waiter. gf2 issue 18276ff1 owns the fix.

## Next

1. Rework 851e3d88 on its existing worktree (`.agents/worktrees/agent-851e3d88`): decide whether to keep or drop `edfad8d38`, fix F1 (read it with `jit gate status 851e3d88 code-review --all --status failed --json` from that worktree), then rerun all three gates there with a short TMPDIR, commit the gate records on the branch, and land it with `land.sh`.
2. Reclaim the 851e3d88 worktree after it lands (`reclaim-worker-worktree.sh 851e3d88`); 80cfe056's is already reclaimed.
3. Claim and dispatch b10b7db1 in its own worktree.
4. Wave 2 after b10b7db1 lands: 45f460f5 (linked-worktree discovery), 1f33e2fd (document links), 7c78bf8b (landing store commit). 7c78bf8b needs b10b7db1's `code_root` field.
5. Then waves 3-5 per `progress.json`, and the container completion steps.

## Traps

- **Long TMPDIR breaks one test.** `dispatch-worker-worktree.sh` sets `TMPDIR=/tmp/lead-worker-tmp/<repo-path>/agent-<id>`. Under it, `profile::package::tests::test_read_regular_entry_refuses_a_name_replaced_by_a_socket_after_it_was_listed` panics "path must be shorter than SUN_LEN", so `cargo-ci` fails for reasons unrelated to the change. Evaluate `cargo-ci` with a short `TMPDIR` such as `/tmp/w<id>`, and tell workers to do the same. The lead session's own scratchpad TMPDIR is also too long.
- **`jit issue reject --reason` takes a label value**, not prose (`resolution:<reason>`). A prose reason fails, and a `jq` pipe that reads `.state` prints `null` instead of the error; check the state after rejecting.
- **Stuck host cargo pool** shows as many `cargo-pool-run` waiters with idle CPU and a silent `/tmp/cargo-pool-1000/log`. The daemon refills only when no client holds the lease, so stop every waiter, jit's included, and it refills within about 10 s. Do not write tokens into the FIFO by hand. gf2 runs at most two `cargo-ci` at once until 18276ff1 lands; jit runs at most one.
- **Gate records land on the worker branch.** Gates evaluated in a worktree write `.jit/` there; commit them on the branch before `land.sh`.
- **Worker briefs:** the dispatch header forbids absolute paths, but Read/Edit/Write need them; the briefs allow the worktree's absolute path.

## Open questions for the invoker

None.

## References

- Container e6a31644; plan [plan.md](plan.md), manifest [breakdown.json](breakdown.json), investigation [investigation.md](investigation.md), [progress.json](progress.json).
- Charter `@/charter/D-28` (`dev/vision/9db27a3a-charter.md`).
