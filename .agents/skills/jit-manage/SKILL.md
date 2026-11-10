---
name: jit-manage
description: >
  Work jit issues through their lifecycle: survey available work, claim and
  plan, create with DAG wiring, check status, complete through gates. The
  default for any single-issue jit operation; container delivery belongs to
  jit-execution-lead.
compatibility: Requires JIT CLI on PATH. Works in any repository with a .jit/ directory.
---

# JIT Issue Work

`jit <command> --help` documents the commands. This skill states how to work.

## Rules

1. Read `.jit/config.toml` and `.jit/reference/content-standards.md` first.
   Types, label namespaces, and gates come from configuration.
2. Every issue has verifiable success criteria and a place in the dependency
   graph: a parent depends on its children, and an issue depends on what must
   land before it. Where several issues need the same group of prerequisites,
   they depend on the group's parent.
3. Claim an issue before working on it, and close it before starting the next.
4. Work only what the criteria state. When the scope must change, get the
   owner's approval and update the criteria first.
5. Complete an issue when each criterion has evidence and every gate has
   passed. On a gate failure, read the whole report and resolve every finding
   before evaluating again.
6. Commit tracker state (`.jit/`) apart from code, one commit per step, naming
   the issue's short id.
7. Save each durable artifact (design, findings, report, data) in the
   directory `jit doc dir` resolves, and link it to its issue.

## Choosing the path

- **No `.jit/`:** suggest `jit init`, a profile, or `jit-migrate` when planning
  documents exist.
- **A non-trivial issue without a design:** write one, link it, and show it to
  the owner before implementing.
- **Several issues from one document:** `jit-breakdown`.
- **Several independent ready issues:** `jit-parallel`.
- **A whole container:** `jit-planning-lead`, then `jit-execution-lead`.

## Survey

Asked what to work on, report counts by state, the progress of each strategic
issue, available work by priority with its gates, and blocked issues with their
blockers.
