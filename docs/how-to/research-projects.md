# How-To: Research Projects

> **Diátaxis Type:** How-To Guide

Practical recipes for academic research, experiments, and literature management.

## Track Research Questions

### Recipe: Research Question Hierarchy

```bash
# Main research question as epic
jit issue create --slug rq-does-x-improve-y --title "RQ: Does X improve Y?" \
  --label "type:epic" --label "research:main-study"

# Sub-questions as stories
jit issue create --slug rq1-baseline-measurement --title "RQ1: Baseline measurement" \
  --label "type:story" --label "research:main-study"

jit issue create --slug rq2-intervention-effect --title "RQ2: Intervention effect" \
  --label "type:story" --label "research:main-study"

# RQ2 depends on RQ1 baseline
jit dep add <rq2-id> <rq1-id>

# Tasks under each sub-question
jit issue create --title "Design baseline survey" \
  --label "type:task" --label "research:main-study"
```

## Manage Literature Review

### Recipe: Paper Reading Queue

```bash
# Literature review epic
jit issue create --slug literature-review-topic-x --title "Literature Review: Topic X" \
  --label "type:epic" --label "lit-review:topic-x"

# Papers as tasks
jit issue create --title "Read: Smith 2024 - Key Paper" \
  --label "type:task" --label "lit-review:topic-x" \
  --priority critical

jit issue create --title "Read: Jones 2023 - Background" \
  --label "type:task" --label "lit-review:topic-x"

# Reading order (Jones before Smith)
jit dep add <smith-id> <jones-id>

# Link PDFs and notes
jit doc add <smith-id> papers/smith-2024.pdf
jit doc add <smith-id> notes/smith-2024-notes.md
```

### Literature Status

```bash
# What's left to read?
jit query available --label "lit-review:*"

# What's been reviewed?
jit issue list --closed --label "lit-review:topic-x"
```

## Coordinate Experiments

### Recipe: Experiment Validation

```toml
# .jit/gates.toml
# Experiment with quality gates

[[gates]]
key = "irb-approved"
title = "IRB Approval"
description = "IRB approval granted"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "data-collected"
title = "Data Collection Complete"
description = "Data collection finished"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "analysis-done"
title = "Statistical Analysis Done"
description = "Statistical analysis complete"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

jit issue create --title "Experiment 1: User Study" \
  --label "type:task" --label "research:main-study" \
  --gate irb-approved --gate data-collected --gate analysis-done

# Must have IRB before data collection
jit issue create --title "Submit IRB application" \
  --label "type:task" --label "research:main-study"

jit dep add <experiment-id> <irb-id>
```

### Recipe: Reproducibility Checklist

```toml
# .jit/gates.toml
# Gates for reproducible research

[[gates]]
key = "code-documented"
title = "Code Documented"
description = "Analysis code documented"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "data-archived"
title = "Data Archived"
description = "Data deposited in an archive"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "methods-described"
title = "Methods Section Complete"
description = "Methods section written"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

jit issue create --title "Prepare replication package" \
  --label "type:task" --label "research:main-study" \
  --gate code-documented --gate data-archived --gate methods-described
```

## Document Findings

### Recipe: Paper Writing Workflow

```bash
# Paper sections as dependent tasks
jit issue create --title "Write: Introduction" \
  --label "type:task" --label "paper:main-paper"

jit issue create --title "Write: Methods" \
  --label "type:task" --label "paper:main-paper"

jit issue create --title "Write: Results" \
  --label "type:task" --label "paper:main-paper"

# Results depends on experiments reaching an effective terminal state (done, rejected, or archived from one)
jit dep add <results-id> <experiment-id>
```

```toml
# .jit/gates.toml
# Co-author review gates

[[gates]]
key = "coauthor-reviewed"
title = "Co-author Approval"
description = "All co-authors approved"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

jit issue create --title "Final paper draft" \
  --label "type:task" --label "paper:main-paper" \
  --gate coauthor-reviewed

# Link manuscript
jit doc add <paper-id> manuscript/main-paper.tex
```

### Track Revisions

```bash
# Reviewer feedback as tasks
jit issue create --title "Address Reviewer 1 comments" \
  --label "type:task" --label "paper:main-paper" \
  --label "revision:r1"

jit issue create --title "Address Reviewer 2 comments" \
  --label "type:task" --label "paper:main-paper" \
  --label "revision:r1"

# Track by revision round
jit issue list --label "revision:r1"
```

## See Also

- [Knowledge Work](knowledge-work.md) - Personal productivity patterns
- [Dependency Management](dependency-management.md) - Complex dependency graphs
- [CLI Reference](../reference/cli-commands.md) - Full command documentation
