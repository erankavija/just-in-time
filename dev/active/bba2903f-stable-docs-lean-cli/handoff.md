# Handoff: Keep issue documents at stable paths and give each CLI capability one command (bba2903f), session 1

**Date:** 2026-11-19
**Prior handoffs:** none

## Current state

Wave 1 of 6 complete. Waves run serially, one task each, in the order recorded in `progress.json`.

| Task | State |
|---|---|
| ed7f6f5f stable document directories | done, landed at ff2a4580f |
| 0efc3ea2 remove archival | ready next (its only dependency is done) |
| f8077672 remove shell wrappers | ready, wave 3 |
| 5e925051 one spelling per capability | ready, wave 4 |
| a69e3988 registries and checkers | ready, wave 5 |
| 47f1f24a migrate this repository's docs | backlog, wave 6 |

- The epic is assigned to `agent:lead-bba2903f`. `issue claim` refuses it until its dependencies are done.
- Production lines in `crates/jit/src`: 78983 at 7728baa91 (baseline), 78360 at ff2a4580f.
- Open escalations: none.
- 88ab2dd2 (nextest pin, done) is now a dependency of the epic so `jit validate` sees a connected graph.

## What happened

- The user approved gate additions: `docs-mechanical` on all five code tasks and `npm-ci` on 0efc3ea2 (791073ce0).
- The host's cargo-nextest is 0.9.152, and the repository pinned 0.9.133. With the user's choice, the pin moved to 0.9.152 in task 88ab2dd2, outside the epic (448d2b0f7). That task is done.
- The user decided that `doc dir` human output is the absolute path. JSON carries `directory` (repository-relative) and `path` (absolute).
- The user's test policy, binding on every brief: delete tests of removed behaviour instead of patching them, and write a small new set for the new contract.
- ed7f6f5f took three code-review rounds: 6 findings in round 1, then 2, then a pass. Every document path now maps to disk and to its git checkout through `crates/jit/src/storage/document_location.rs` `locate_document`. Temp cleanup skips `.jit/docs`. `[documentation] root` rejects absolute paths, escaping paths and a leading `.jit`. 67 tests were deleted and about 36 added.
- ed7f6f5f also removed `doc conformance`, which 0efc3ea2 owned, because its only input was the deleted `issue_scoped_areas`. It cut archive owner-stripping and archiving of owned documents by location, leaving archival code that never runs. 0efc3ea2 deletes the rest.

## Next

1. `jit recover`. Read `progress.json` and this handoff.
2. The ed7f6f5f worktree is reclaimed; its branch `worktree-agent-ed7f6f5f` is kept and fully merged.
3. Claim 0efc3ea2 and dispatch it in a worktree on a strong model (a large deletion across code, the storage format, the web UI and docs). Its brief notes that `doc conformance` is already gone and that archive owner-stripping was removed in ed7f6f5f.
4. Continue serially: f8077672, 5e925051, a69e3988, then 47f1f24a.
5. Lead decision for a69e3988: link checking folds into `validate` and must go through `locate_document`.

## Traps

- **Gate runs recorded in a worker worktree do not land.** `land.sh` run from main syncs main's store, not the worktree's `.jit`. Gates evaluated in the worktree were lost and had to be re-run on main after landing. Instead: evaluate gates in the worktree to drive rework, then land and evaluate them once on main before closing the issue. Or evaluate on main from the start, after landing.
- **Generators refuse the symlinked worktree path.** `.agents/worktrees` links to `/mnt/nvme/jit/agents/worktrees`. `scripts/generate-template-region.sh` fails there with "contains a symlinked component". Run generators from the real `/mnt/nvme/...` path. Tell workers this in the brief.
- **Background workers report before reading queued messages.** A worker's idle report can predate a message sent to it. Check the branch HEAD before acting on a report.
- **Hand-written wait loops.** A hook blocks `pgrep -f` wait loops. Run each gate as its own background command.

## Open questions for the invoker

None.

## References

- Plan: `dev/active/bba2903f-stable-docs-lean-cli/plan.md`
- Progress: `dev/active/bba2903f-stable-docs-lean-cli/progress.json`
- Code-review verdicts for ed7f6f5f: `jit gate status ed7f6f5f code-review --all --json`
