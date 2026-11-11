# Handoff: Run graph queries on one traversal, one cycle detector and one reverse index (16c53cc2), session 1

**Date:** 2026-11-11
**Prior handoffs:** none

## Current state

- Planning is complete and execution has not started. Wave 0 of 5 is done.
- Execution waves are in `progress.json`. Wave 1 is ready: 93aef84a traversal-primitive, 4827ea01 one-cycle-detector and 3788798d indexed-issue-deletion.
- Children by state:
  - 9 tasks and 3 stories are in backlog or ready, and none are in progress.
  - The planning node 3ad87352 and the breakdown node 1cf50ac5 are done.
  - Bug 06177584 is done and lives under 93aef84a.
- Claims: the epic is assigned to `agent:graph-lead` with assign-only. There are no leases and no worktrees for this epic.
- Open escalations: none. Every ruling the steward made is recorded in the epic's Notes and in the plan's decisions (DEC-01 to DEC-17).

## What happened

- Bug 06177584 was redone from current main, because the stale branch was 1,389 commits behind.
  - The dependency tree unfolds each issue once; all other occurrences are references.
  - JSON for df129d9e went from 750 MB in 2.6 s to 425 KB in 0.08 s.
  - Landed in f172988ca, with gates cargo-ci, docs-mechanical and code-review all passing.
- The plan bracket was applied, and the investigation is in `investigation.md`.
- The epic criteria were amended under steward rulings:
  - REQ-05 now covers the tree walks and flat output.
  - REQ-09 is rank-bounded with a true cost bound.
  - REQ-11 adds the exactness property.
  - The Background was corrected.
- Single-issue validation scoping was split out as 53d20954 under v1.0.
- Independent plan review took three rounds: 10, then 4, then 0 findings.
- plan-review: gate run 1 failed because REQ-06 had no coverage credit; run 2 passed.
- Breakdown: 12 issues were created with an exact fidelity match.
  - coverage-preview and breakdown-review both passed on the first run.
  - The external edges were re-homed as the plan decisions specify.
- Scenario G10 was added to the cost-slope harness issue 25b58c05 (e30081ead).

## Next

1. Re-read `.agents/skills/jit-execution-lead/SKILL.md`; it was rewritten this session. Then run it on 16c53cc2.
2. Dispatch wave 1 (93aef84a, 4827ea01, 3788798d), each in its own worktree. Their footprints overlap only in the regions the plan's parallel-edits risk row names.
3. When 5d151a98 (cost-slope gate cutover) is done, add the `cost-slope` gate to every graph task not yet done (DEC-16). Session just-in-time-9f announces it.
4. Report to the steward (just-in-time-e1) at each story checkpoint, with the evidence the steward accepts:
   - cost ratios at N and 10N;
   - the 100,000-issue chain result;
   - the production-line delta from `scripts/production-lines.py` against the baseline in `investigation.md`;
   - the list of removed functions and tests.
5. The evidence task 39831798 needs 25b58c05 landed.
   - Scenario data lives in `dev/benchmarks/cost-slope/baseline.json`, with top-level keys `shapes`, `scenarios` and `measured`.
   - A scenario has `id`, `shape`, `command` (argv with role placeholders) and `enforced`.
   - G10 uses shape `bipartite-sqrt` at 20→200 issues.
   - Recorded failures at main: G1, G1b, G3, G4, G5, G6, G8, G10. G4 and G6 (`graph deps --depth 0`) are evidence for 8fe33d1d iterative-dependency-tree as well as for traversal.
   - Tighten by running `scripts/benchmark-cost-slope.sh --write-baseline` on the commit that fixes a path. It only adds to the enforced set; do not hand-edit `baseline.json`'s enforced flags.
   - Per session just-in-time-9f at its pause, these names are likely stable through its rework.

## Traps

- **Stale worktree branch.** `git reset --hard` of the old 06177584 worktree was blocked as destructive. Redo stale work on a fresh branch instead. The old worktree `/mnt/nvme/jit/agents/worktrees/agent-06177584` (branch `worktree-agent-06177584`, three superseded commits) still exists, and the owner has not decided whether to delete it.
- **Dropping an upstream edge from a planning node.** It left 06177584 isolated, and `jit validate` failed on main. Re-wire the issue elsewhere in the same step.
- **Staging all of `.jit`.** Several sessions write to the main checkout, and `git add .jit` swept in another session's issue edits (1448be0c2). Stage only your own issue files and their gate-run directories.
- **Strict manifest validation.** The plan-review gate runs it with every criterion required. A criterion credited by a done task outside the manifest still needs a `satisfies:` label on a manifest entry that depends on that task. Here, `traversal` carries REQ-06.
- **Sub-agent message order.** Rework messages to a running synthesizer arrived after it had already reported, so its reports described older rounds. Check the artifact itself (grep or validator) before trusting a report.
- **Depth semantics change.** `graph rdeps --depth N` moves to breadth-first distance (DEC-02). `test_traverse_dependencies_respects_depth_bound` encodes the old miss and must be rewritten, not kept green.
- **100,000-chain tests.** Build the chain directly in in-memory storage and run it on a small thread stack (256 KiB). A CLI-built chain exceeds the 6 s integration-test limit.

## Open questions for the invoker

- **Stale branch.** Should the superseded 06177584 worktree and branch be deleted?
  - Context: its three commits are fully replaced by f172988ca.
  - Options: delete both, or keep them as a record.
  - Recommendation: delete; the work is landed and the commits hold nothing extra.

## References

- Container: 16c53cc2. Planning node 3ad87352. Breakdown node 1cf50ac5.
- Plan: `dev/active/16c53cc2-graph-engine/plan.md`
- Manifest: `dev/active/16c53cc2-graph-engine/breakdown.json`
- Investigation: `dev/active/16c53cc2-graph-engine/investigation.md`
- Wave plan: `dev/active/16c53cc2-graph-engine/progress.json`
- Cost baseline: `dev/active/ea7c70e5-cost-gate/investigation.md` §1b, §4c
- Harness issue 25b58c05, gate cutover issue 5d151a98, split-out task 53d20954
- Bug evidence: `dev/active/06177584/completion.md`
