# Scope and Domain Coverage

> **Diátaxis Type:** Explanation

JIT is a domain-agnostic issue tracker. While examples often use software development terminology, JIT works equally well for research, knowledge work, operations, and creative projects.

## Domain Coverage

### Software Development

| JIT Concept | Maps To |
|-------------|---------|
| Issue | Feature, bug, technical debt |
| Gate | Tests, linting, code review |
| Dependency | Build order, feature prerequisites |
| Priority | Severity, business impact |

**Typical workflow:** Plan → Implement → Test → Review → Deploy

**Example setup:**

```toml
# .jit/gates.toml
# Define quality gates

[[gates]]
key = "tests"
title = "Unit Tests"
description = "Unit Tests"
stage = "postcheck"
mode = "auto"
checker = { type = "exec", command = "cargo test", timeout_seconds = 300 }

[[gates]]
key = "clippy"
title = "Lint Check"
description = "Lint Check"
stage = "postcheck"
mode = "auto"
checker = { type = "exec", command = "cargo clippy -- -D warnings", timeout_seconds = 300 }

[[gates]]
key = "code-review"
title = "Code Review"
description = "Code Review"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

# Create feature with dependencies
jit issue create --slug add-user-authentication --title "Add user authentication" \
  --label type:epic --label component:auth

jit issue create --title "Add password hashing" \
  --label type:task --label component:auth

jit dep add <auth-issue> <hashing-issue>  # Auth depends on hashing
jit gate add <auth-issue> tests clippy code-review
```

### Research Projects

| JIT Concept | Maps To |
|-------------|---------|
| Issue | Experiment, analysis, paper section |
| Gate | Peer review, data validation, IRB approval |
| Dependency | Prior studies, sequential experiments |
| Priority | Publication deadline, grant timeline |

**Typical workflow:** Hypothesis → Literature → Data → Analysis → Publication

**Example setup:**

```toml
# .jit/gates.toml
# Research-specific gates

[[gates]]
key = "lit-review"
title = "Literature Review"
description = "Verify relevant prior work is cited"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "data-validation"
title = "Data Validation"
description = "Confirm data quality and methodology"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "peer-review"
title = "Peer Review"
description = "Internal review before submission"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

# Create experiment pipeline
jit issue create --title "Literature review: ML in genomics" \
  --label type:task --label phase:research

jit issue create --title "Experiment: Model comparison" \
  --label type:task --label phase:experiment

jit issue create --title "Analysis: Statistical validation" \
  --label type:task --label phase:analysis

# Chain dependencies
jit dep add <experiment> <lit-review>
jit dep add <analysis> <experiment>
```

### Knowledge Work

| JIT Concept | Maps To |
|-------------|---------|
| Issue | Document, report, presentation |
| Gate | Fact-checking, editing, stakeholder approval |
| Dependency | Chapter order, prerequisite research |
| Priority | Deadline, audience importance |

**Typical workflow:** Outline → Draft → Review → Revise → Publish

**Example setup:**

```toml
# .jit/gates.toml
# Knowledge work gates

[[gates]]
key = "fact-check"
title = "Fact Check"
description = "Verify all claims and citations"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "editing"
title = "Editorial Review"
description = "Grammar, style, and clarity review"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "stakeholder"
title = "Stakeholder Approval"
description = "Sign-off from relevant stakeholders"
stage = "postcheck"
mode = "manual"
```

```bash
jit validate

# Create document structure
jit issue create --title "Chapter 1: Introduction" \
  --label type:task --label doc:annual-report

jit issue create --title "Chapter 2: Financial Summary" \
  --label type:task --label doc:annual-report

jit issue create --title "Chapter 3: Future Outlook" \
  --label type:task --label doc:annual-report

# Chapters depend on previous chapters
jit dep add <chapter-2> <chapter-1>
jit dep add <chapter-3> <chapter-2>
```

### Operations / DevOps

| JIT Concept | Maps To |
|-------------|---------|
| Issue | Runbook, migration, incident response |
| Gate | Change approval, rollback plan, testing |
| Dependency | Infrastructure prerequisites |
| Priority | Urgency, blast radius |

**Typical workflow:** Plan → Approve → Execute → Verify → Document

**Example setup:**

```toml
# .jit/gates.toml
# Operations gates

[[gates]]
key = "change-approval"
title = "Change Approval"
description = "CAB approval for production changes"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "rollback-plan"
title = "Rollback Plan"
description = "Documented rollback procedure"
stage = "postcheck"
mode = "manual"

[[gates]]
key = "staging-test"
title = "Staging Test"
description = "Staging Test"
stage = "postcheck"
mode = "auto"
checker = { type = "exec", command = "./scripts/test-staging.sh", timeout_seconds = 300 }
```

```bash
jit validate

# Create migration with prerequisites
jit issue create --title "Backup production database" \
  --label type:task --label change:db-migration --priority high

jit issue create --title "Run migration scripts" \
  --label type:task --label change:db-migration --priority high

jit issue create --title "Verify data integrity" \
  --label type:task --label change:db-migration --priority high

# Strict ordering for operations
jit dep add <run-migration> <backup-db>
jit dep add <verify-data> <run-migration>
jit gate add <run-migration> change-approval rollback-plan
```

## Domain Comparison

| JIT Concept | Software | Research | Knowledge Work | Operations |
|-------------|----------|----------|----------------|------------|
| Issue | Feature/Bug | Experiment | Document | Runbook |
| Gate | CI Check | Peer Review | Approval | Change Control |
| Dependency | Prerequisite | Prior Study | Chapter Order | Infra Prereq |
| Priority | Severity | Impact | Deadline | Urgency |
| Assignee | Developer | Researcher | Writer | Engineer |
| Epic | Feature Set | Paper | Report | Migration |
| Milestone | Release | Submission | Publication | Quarter |

## What JIT Is

**Dependency-driven coordination:**
- Express "B needs A done first" with automatic blocking
- Visualize work order with `jit graph deps --depth 0`
- Query what's ready with `jit query available`

**Quality gating:**
- Enforce process checkpoints (tests, reviews, approvals)
- Automated gates run scripts; manual gates require sign-off
- Block completion until gates pass

**Multi-agent orchestration:**
- Exclusive lease acquisition (`jit claim acquire`) serializes conflicting claims; ordinary `jit issue claim`/`claim-next` assign work but do not lock
- Lease-based coordination with TTL
- Event log for observability

**Local-first, git-friendly:**
- Repository data in `.jit/` (JSON issues and events, TOML config and registries), version-controlled
- Machine-local runtime state also under `.jit/`, gitignored; lease coordination under `.git/jit/`, or `.jit/control/` for a store kept in its own Git repository ([control plane](../reference/storage-format.md#the-gitjit-control-plane))
- Version, diff, merge with git
- No external database or cloud service

## What JIT Is Not

**Not a project management tool:**
- No Gantt charts or timeline views
- No resource allocation or budgeting
- No time estimates (use labels if needed)

**Not a communication platform:**
- No built-in comments or chat
- No notifications (integrate via scripts)
- No @mentions

**Not a CI/CD system:**
- Automated gates run either native in-process checks or configured local `exec`
  checker commands (for example, build or test tools), but JIT is not a CI
  scheduler or worker system
- No artifact storage or deployment
- Integrates with CI/CD, doesn't replace it

**Not a knowledge base:**
- Tracks work items, not documentation content
- Can link to docs, but not a wiki
- No full-text document search

**Not a distributed system:**
- Repository-local coordination only
- No multi-repository dependencies
- File-based, not client-server

## When to Use JIT

**Good fit:**
- Work has clear dependencies between tasks
- Quality gates are important to your process
- AI agents or automation involved
- You prefer CLI/JSON over web UI
- Local-first tracking without cloud dependencies

**Consider alternatives when:**
- Non-technical users need rich web UI
- You need cloud-hosted collaboration
- Project management features required (Gantt, budgets)
- Built-in communication essential

## Integration Points

JIT focuses on coordination. Integrate with:

| Need | Integration |
|------|-------------|
| Communication | Slack, email, chat tools |
| Time tracking | External tools + labels |
| Document authoring | Editors, IDEs |
| Build/deployment | CI/CD systems (GitHub Actions, etc.) |
| Visualization | Web UI (`jit-server`) |

## See Also

- [Core Model](core-model.md) - Issues, dependencies, gates, states
- [Design Philosophy](design-philosophy.md) - Why JIT works this way
- [How-To: Software Development](../how-to/software-development.md)
- [How-To: Research Projects](../how-to/research-projects.md)
- [How-To: Knowledge Work](../how-to/knowledge-work.md)
