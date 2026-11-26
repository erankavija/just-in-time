# Manifest-first Synthesizer Prompt

Write `[MANIFEST_PATH]` first, then `[PLAN_PATH]`; create no issues.

Inputs: container `[C_ID]` / planning node `[P_ID]`, confirmed criteria
`[CRITERIA]`, decisions `[DECISIONS]`, investigation `[INVESTIGATION_PATH]`,
research `[RESEARCH_PATHS]`, type hierarchy `[TYPES]`, gate tiers `[GATES]`, and
content standards `[CONTENT_STANDARDS]`.

## Manifest

Follow the canonical JSON schema and helper in this skill. Produce a bare array
accepted directly by `jit issue batch-create`. Each entry contains every native
field plus `planning`; its `description` is the complete final issue body. Use
semantic keys, concrete membership/coverage labels and gates, and real dependency
edges. Give an entry a `slug`, the lowercase-kebab name of its document
directory, when its type takes a template or the repository asks for one. A
coverage label names the container it credits:
`satisfies:<C-short-id>/<id>` for `C`, `satisfies:{<key>.short_id}/<id>` for a
container this manifest creates. `planning.source_refs` provides total criterion/design/finding coverage;
`contract_refs` names contracts defined once in the plan.

Read [planning-rules.md](planning-rules.md) and apply its terminal sizing,
contract modes, and decision provenance. Group a multi-area container's entries
under the configured intermediate tier. When the criteria cannot fit the issue
budget, list criteria to defer under Needs decision. Every terminal declares a
`footprint`; new files belong in `creates`.

## Plan

Use [plan-doc-template.md](plan-doc-template.md). Keep it concise: outcome and
criterion approach; named contracts; generated overview; material risks and owner
decisions with provenance; investigation sources, each id in backticks. Cite
exhaustive inventories instead of copying them. Do not copy issue bodies, task
criteria, DAG prose, or review history.

Run the validation sequence in [planning-rules.md](planning-rules.md) and fix
every failure before returning.

[RETURN CONTRACT — paste `../jit-execution-lead/references/return-contract.md` verbatim]

Outcome deliverables: both paths and issue/edge counts. Unresolved owner decisions go
under Needs decision.
