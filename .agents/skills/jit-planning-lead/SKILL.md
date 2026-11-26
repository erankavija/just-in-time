---
name: jit-planning-lead
description: >
  Turn a vague idea, imported document, or existing container into a reviewed
  concise design plus an authoritative, worker-sized JIT issue manifest. Planning
  and breakdown only; jit-execution-lead executes the resulting graph.
---

# JIT Planning Lead

Paths in this skill are relative to its base directory; sibling skill paths start with `../<skill>/`.

Deliver two artifacts for each breakable container `C`, inside the
directory `jit doc dir <C>` resolves:

- `plan.md`: shared design, decisions, risks, and a generated overview.
- `breakdown.json`: the complete authoritative issue graph, directly consumable by `jit issue batch-create`.

Planning is complete only when `P` and `B` are done, both artifacts exist,
every manifest issue/edge was created exactly, and every finest-tier issue is
worker-sized. Never implement the planned work.

## 1. Pre-flight and intake

1. Run `jit recover` and `jit validate`; get the store with
   `STORE="$(jit worktree info --field data_root)"`, then read
   `$STORE/config.toml`, `$STORE/templates.toml`, `$STORE/rules.toml`, gate
   presets, and `$STORE/reference/content-standards.md`. Derive all types, labels, criterion
   syntax, gates, and paths from live configuration.
2. Select `research-and-plan`, `plan-from-existing`, or `plan-from-import`.
   Read inputs before interviewing. In an interactive session, interview the
   owner and resolve decisions one at a time; record chosen and rejected options
   and each decision's provenance
   ([planning-rules.md](references/planning-rules.md#decisions)). Autonomous
   callers record conservative defaults as `default`.
3. Create or reconcile `C`. Its description must have atomic, observable marked
   criteria such as `[hard] REQ-NN`. Verify input claims against the live system.
   Scope `C` before authoring the manifest. When `C` has many criteria or spans
   several unrelated areas, split it: give each area an entry of the configured
   intermediate tier under `C` with its terminals beneath it, or move unrelated
   areas to separate containers. Drop criteria that neither change observable
   behaviour nor remove a real duplicate.
4. Run `jit apply plan <C>` once. Record planning node `P`, breakdown node `B`,
   their configured gates, P's plan path, and any `upstream_move` report (the
   edges moved from `C` onto `P`). A template names its gates; see
   [Graph Template Registry](https://github.com/erankavija/just-in-time/blob/main/docs/reference/storage-format.md#graph-template-registry).
   Commit JIT state.

Read [interview-protocol.md](references/interview-protocol.md) when eliciting intent.

## 2. Investigate

End every dispatch prompt, including rework and ad-hoc prompts, with the return contract in `../jit-execution-lead/references/return-contract.md`.

Dispatch the investigator with
[investigator-prompt.md](references/investigator-prompt.md). It writes
`investigation.md` inside the directory `jit doc dir <C>` resolves. Consumer
and file inventories live there; the plan only cites them. Dispatch
[researcher-prompt.md](references/researcher-prompt.md) only for external
dependencies, real option selection, or unfamiliar architectural work.

## 3. Author manifest first

Dispatch the synthesizer with
[synthesizer-prompt.md](references/synthesizer-prompt.md) and
[plan-doc-template.md](references/plan-doc-template.md). It writes the manifest
first, then the concise plan. The manifest contract is
[breakdown-manifest.schema.json](references/breakdown-manifest.schema.json).
Run the [validation sequence](references/planning-rules.md#validation-sequence)
with the deterministic helper rather than retyping its rules; give an entry a
`slug` when its type takes a template or the repository asks for one.

The plan contains only outcome/criterion approach, named shared contracts, the
generated overview, material risks, decisions, and investigation sources. Never
copy issue bodies, exhaustive inventories, acceptance criteria, DAG prose, or
review history into it. Size terminals and declare contracts by
[planning-rules.md](references/planning-rules.md).

## 4. Review and approve P

Audit the upstream dependencies the recorded `upstream_move` report lists as
moved from `C` to `P`. Keep planning-required edges. For implementation-consumed
edges, remove them from `P` and record the external dependency plus its target
manifest key in Decisions for breakdown to re-home.

Run the configured plan-review gate on `P`; it is the one adversarial review of
the plan. Fix every finding by replacing or merging the defective contract or
entry, removing superseded prose, and rerunning the validation sequence.
Append-only correction sections fail. Report each round's issue count and its
change. Escalate by [planning-rules.md](references/planning-rules.md#approval-and-escalation).
On pass, change nothing in `breakdown.json`, mark `P` done, and commit.

## 5. Instantiate and approve B

Follow [breakdown.md](references/breakdown.md) for `C`. Bracketed work consumes
the approved `breakdown.json` directly; a Markdown-only plan is an actionable hard
failure with no fallback or backfill. Plain breakdown analysis produces the same
manifest before creation.

Instantiation creates the graph, wires the bracket spine, re-homes recorded
dependencies, and verifies fidelity in one command; it refuses a manifest the plan
review did not approve. Then run the coverage and breakdown-review gates on `B`.
A change to the manifest after approval returns to section 4.

## 6. Report

Report `C`, criterion count, both artifact paths, manifest issue/edge/terminal
counts, P/B gate rounds, re-homed dependencies, and any escalations. State that
the container is ready for `jit-execution-lead`.
