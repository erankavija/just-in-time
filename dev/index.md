# JIT Development Documentation

Development documentation for Just-In-Time (JIT), written for contributors working on JIT itself.

## Documentation Domains

**Product documentation** — [docs/index.md](../docs/index.md). What JIT is and how to use it, for adopters.

**Development documentation** — this directory (`dev/`). How JIT is built: architecture, evaluation, vision, testing, authoring conventions, and benchmarks. [unowned/](unowned/) keeps the studies, sessions, and records that no issue owns. [tasks/](tasks/) keeps drafts of work that has no issue yet.

**Issue documents** — each issue's plans, investigations, handoffs, and reports live in the directory it owns under `.jit/docs/`, whatever its state.

---

## Adding a Document

1. Save an issue's document in the directory it owns, which the tool names
   ([`jit doc dir`](../docs/reference/cli-commands.md#jit-doc-dir)):

   ```bash
   mkdir -p "$(jit doc dir <issue-id>)"
   ```

   `jit doc list <issue-id>` reports the files there without a reference.

2. Reference a document outside that directory from its issue:

   ```bash
   jit doc add <issue-id> <path>
   ```

3. Keep assets and links portable — [authoring-conventions.md](authoring-conventions.md)
   gives the patterns, and `jit validate` checks them.

## Regenerating a Generated Artifact

Some files in this checkout are generated and committed: reference pages
projected from engine declarations, and marked regions rendered from a packaged
authority. Each one is guarded by an assertion that fails when the committed
bytes differ from what its source renders, and the failure names the command
that repairs it.

Every such command is one script under `scripts/`, named `generate-` and the
artifact, taking no arguments:

```bash
./scripts/generate-events-reference.sh
```

A run prints one `updated: <path>` line per file it rewrote and then one `OK: …`
summary, so an unchanged artifact is distinguishable from a repaired one. It
exits 0 when the artifact holds its rendered values, 1 when the render or the
publication failed, and 2 when the run was refused or the environment could not
support it. Nothing here runs during `cargo test`: the assertions read, and only
these entry points write.

The set of artifacts, each one's target and entry point, and where each render
lives are declared in
[crates/jit/src/generated_artifacts.rs](../crates/jit/src/generated_artifacts.rs);
a test there holds every declared entry point against the checkout. A generator
whose values come from library code renders through the `regenerate` example,
which that declaration names. Each script’s header identifies its source.

Regions declared as `[projection.*]` in this repository's `.jit/` configuration
reach their targets through `jit project render`, the product command an adopter
runs the same way; [../AGENTS.md](../AGENTS.md) states the rule for editing
them.

---

## Packing the Workflow Package

This repository's workflow package is a directory: a manifest, the assets it
declares, and a managed-region source. Most of those assets name a repository
file as their target and carry that file's bytes, so the repository file is the
authority and the archive is produced from it:

```bash
jit profile pack --source profiles/jit-dogfood --output target/package/jit-dogfood.jitprof
```

Pack is the product command an adopter runs the same way, documented in
[the CLI reference](../docs/reference/cli-commands.md#jit-profile-pack); this
repository has no entry point of its own over it. It draws each declared source
from the side that owns it — a live asset from the repository file its
declaration targets, everything else from the checked-in sources under
[profiles/jit-dogfood](../profiles/jit-dogfood) — so a source the manifest stops
declaring is absent from the next run.

The archive is not one of the artifacts above: it is not committed, so it
carries no drift assertion. The output is whichever path the caller names — the
example above names one under `target/`, which this repository ignores. No build
consumes what a run produces, so packing during a build would make every build
do work no build consumes. The release workflow packs the package with the
binary it ships, so the packaged tree is the one the released commit declares.

---

## Key Documents

### Architecture
- [core-system-design.md](architecture/core-system-design.md) — start here for the system overview
- [domain-agnostic-engine.md](architecture/domain-agnostic-engine.md) — classifying engine code as mechanism or instance
- [web-ui-architecture.md](architecture/web-ui-architecture.md) — web UI design
- [graph-filtering-architecture.md](architecture/graph-filtering-architecture.md) — graph query design
- [cli-and-mcp-strategy.md](architecture/cli-and-mcp-strategy.md) — historical CLI and MCP integration strategy, superseded by @/charter/D-23

### Vision
- [9db27a3a-charter.md](vision/9db27a3a-charter.md) — the v1.0 charter and its decision log
- [knowledge-management-vision.md](vision/knowledge-management-vision.md) — knowledge management direction

### Reference
- [TESTING.md](TESTING.md) — testing strategy and focused test commands
- [authoring-conventions.md](authoring-conventions.md) — asset and link conventions
- [workflow-contract.md](workflow-contract.md) — how the committed GitHub workflows are verified and how their action pins are updated
- [architecture-pitfalls.md](unowned/studies/architecture-pitfalls.md) — common pitfalls
- [clippy-suppressions.md](unowned/studies/clippy-suppressions.md) — documented suppressions

---

## For Contributors

**Getting started:**
1. Read [../AGENTS.md](../AGENTS.md).
2. Review [architecture/core-system-design.md](architecture/core-system-design.md).
3. Use `jit query available` to find work.

**Agent surfaces:** [docs/tutorials/quickstart.md](../docs/tutorials/quickstart.md)
is the ten-minute introduction;
[docs/reference/cli-commands.md](../docs/reference/cli-commands.md)
describes CLI commands; `--json` and `--schema` support agents.

**Review policy ownership:** Treat applicable `AGENTS.md` files as canonical
engineering prose and configured addressable-item sources as canonical for
registry or issue policy. Repository-specific review prompts describe how to
discover and judge that policy; they do not duplicate it. The reviewer emits
human-readable findings, a structured findings block, and a terminal verdict.
The shared AI-review wrapper stays tool-agnostic: it transports the prompt and
context and determines its checker exit code from the terminal verdict. jit
parses and persists the structured findings block. When a qualified item
governs a finding, record its resolved ID in the finding's optional
`references` array so the review remains traceable. See [Custom Gates](../docs/how-to/custom-gates.md#ground-a-repository-review-in-canonical-policy)
for the integration pattern.
