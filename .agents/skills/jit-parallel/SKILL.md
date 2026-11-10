---
name: jit-parallel
description: >
  Implement several independent jit issues concurrently with sub-agents:
  pre-flight conflict analysis, dispatch, result verification, commit.
  jit-execution-lead wraps this for whole-container delivery.
compatibility: Designed for AI coding agents with the JIT CLI available
---

# Parallel Issue Work

Run several ready issues at once, one agent per issue.

## Select

Take issues that are ready and independent. Run a pair in sequence when one
consumes the other's output, or when both will change the same existing file,
shared type, exhaustive match, module index, dependency manifest, or generated
document. Check where the named symbols live before deciding.

## Dispatch

1. Claim every issue.
2. Dispatch all agents in one message, each with a brief from
   [agent-prompt-template.md](references/agent-prompt-template.md). Use an
   agent type that can write files.
3. Give each agent its own worktree when the batch is large or overlap is
   unavoidable, per
   `.agents/skills/jit-execution-lead/references/worktree-dispatch-protocol.md`.

## Integrate

1. Read every diff, including edits outside the issue's scope.
2. Run the project's checks on the combined tree.
3. Complete each issue through its gates, and commit.
