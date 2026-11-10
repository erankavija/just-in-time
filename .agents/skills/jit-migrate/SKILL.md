---
name: jit-migrate
description: >
  Adopt jit in an existing project: scan planning artifacts (ROADMAP, TODO,
  issue lists), extract work items, infer the dependency DAG, populate .jit/.
compatibility: Requires JIT CLI on PATH.
---

# JIT Migration

Turn a project's planning documents into issues and dependency edges.

1. **Prepare.** The repository has a `.jit/` (initialize one otherwise) and
   `jit validate` passes. When issues already exist, tell the user that
   migration adds to them.
2. **Find the sources.** Collect roadmaps, TODO and backlog files, plans, and
   planning notes. Leave out generated files, vendored code, and API reference.
   Confirm the list with the user.
3. **Analyse.** Dispatch an agent with
   [analysis-prompt.md](references/analysis-prompt.md). It writes one manifest
   file in the format `jit issue batch-create` reads.
4. **Review.** Validate the manifest with a batch-create dry run. Show the user
   the issues as a tree with the edge count and the analyst's notes, and apply
   their corrections to the manifest.
5. **Create.** On approval, create the batch, run `jit validate`, and report
   the issue and edge counts.
