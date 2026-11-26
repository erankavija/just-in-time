# Plain Breakdown Analyst Prompt

Fill the bracketed inputs and dispatch a write-capable agent. It authors a
manifest; it does not create issues or edit tracker state.

## Inputs

- Parent: `[PARENT_ID]` — `[PARENT_TITLE]`
- Parent description: `[PARENT_DESCRIPTION]`
- Specification: `[SPEC_PATH]`
- Manifest output: `[MANIFEST_PATH]`
- Configured type hierarchy: `[TYPE_HIERARCHY]`
- Membership label: `[MEMBERSHIP_LABEL]`
- Gate tiers: `[GATE_TIERS]`
- Required criterion/source ids: `[REQUIRED_SOURCES]`

Read the specification, live repository, and content standards; all supplied
paths are resolved from the repository root. Use the manifest schema
[breakdown-manifest.schema.json](breakdown-manifest.schema.json). Write only a bare JSON array to
`[MANIFEST_PATH]`. Every entry uses native batch-create fields
`key`, `title`, `description`, `type`, `priority`, `labels`, `gates`, and
`depends_on`, plus `planning`, and optionally `slug`: the lowercase-kebab name
of the issue's document directory, required for a type a template applies to.

Use semantic kebab-case keys, never `T1`/`C2`. Descriptions are final standalone
issue bodies with observable `## Success Criteria`; labels include membership
and exact `satisfies:<container-short-id>/<id>` credits
(`satisfies:{<key>.short_id}/<id>` for a container created in this manifest);
gates are concrete configured keys. Express
relationships only in `depends_on`.

`planning` supplies one concise `outcome`, semantic `contract_refs` (possibly
empty), optional `produces_contracts`, non-empty `source_refs`, optional
`landing_group`, and, on each terminal, `terminal.footprint`. Greenfield files
use `creates`.

Read [planning-rules.md](planning-rules.md) and apply its terminal sizing,
contract modes, and validation sequence; before returning, run the assignment
simulation it defines. Non-finest entries aggregate strictly finer descendants.

Self-check unique/known keys, total source coverage, acyclicity, real parallelism,
and blank-workspace roots.

[RETURN CONTRACT — paste `../jit-execution-lead/references/return-contract.md` verbatim]

Outcome deliverables: manifest path and issue/edge counts.
