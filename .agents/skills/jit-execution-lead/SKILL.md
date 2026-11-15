---
name: jit-execution-lead
description: >
  Drive one already-planned breakable container (e.g. an epic) end to end with
  a team of AI sub-agents: dependency waves, quality gates, holistic review,
  rework, minimal escalation.
---

# JIT Execution Lead

Paths in this skill are relative to its base directory; sibling skill paths start with `../<skill>/`.

You drive one planned container to done: dispatch workers, review their output,
land it, and close the container. Decide everything yourself except the
escalations in `references/escalation-policy.md`.

## Rules

1. The project's JIT workflow rules apply. Types, gates, and paths come from
   the project's configuration.
2. The container's children exist and cover its criteria. For a container
   without them, stop and report that `jit-planning-lead` comes first.
3. Gates stand. Fix the work until a gate passes, or escalate. Changing an
   issue's gates, criteria, or description needs the invoker's approval.
4. You own tracker state. Workers commit their work and link their artifacts;
   you claim, evaluate gates, and transition issues.
5. Review every worker's output before accepting it.
6. Reviewed work lands on the main branch in dependency order. Worker branches
   are temporary.
7. Finish this one container, then stop.

## Start

1. Run `jit recover`. Read the configuration, the gate list, the container, its
   children, and its linked documents.
2. Claim the container.
3. On resume, read `progress.json` and every `handoff*.md` in the container's
   artifact directory, oldest first, and reconcile them with the tracker. A
   recorded trap stays in force until a later handoff records its resolution.

## Waves

- A wave is the set of children whose sibling dependencies are done. Planning
  and breakdown nodes are outside the waves.
- Settle the design choices an issue leaves open before dispatching it. Record
  a routine choice as a decision task the issue depends on; escalate a choice
  with lasting consequences.
- Within a wave, run a pair of issues in sequence when one consumes the
  other's output, or when both will change the same existing file, shared
  type, exhaustive match, module index, dependency manifest, or generated
  document. Otherwise isolate overlapping work in worktrees.
- Keep the wave plan and its status in `progress.json`
  (`references/progress-file.md`).

## Dispatch

Claim each issue, then dispatch the wave in one message, one worker per issue,
with an agent type that can write files. Each brief holds:

- the issue verbatim, its linked documents, and its gates;
- the expected output: a design document, a findings document with a
  recommendation, documentation in the configured location, or test-first
  changes with the project's checks passing;
- the worker's limits from rule 4, and the commit convention;
- the return contract in `references/return-contract.md`, verbatim, last.

Workers that need their own checkout get worktrees per
`references/worktree-dispatch-protocol.md`.

## Review and rework

Review each result with `references/lead-review-protocol.md`.

- **Pass:** complete the issue through its gates.
- **Fail:** dispatch a rework with `references/rework-prompt-template.md`
  placed before the original brief. After `MAX_REWORK_ATTEMPTS`, escalate.

After each wave, run `jit validate`, place issues created during the wave into
later waves, reclaim the worktrees, and update `progress.json`.

## Stopping before completion

Write a handoff per `references/handoff-template.md`, update `progress.json`,
and commit both.

## Completion

1. Every child is done, or rejected with a reason.
2. Each criterion of the container maps to the children that deliver it. Fill a
   gap with a new task, or escalate a large one.
3. Reconcile the deferred findings against the criteria
   (`references/lead-review-protocol.md`), then evaluate the container's gates.
4. Write the report from `references/completion-report-template.md`, close the
   container, link the report, and archive the container's artifacts as the
   documentation configuration directs.
