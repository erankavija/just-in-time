# Migration Analyst Prompt

Fill the bracketed fields and dispatch a write-capable agent.

---

Read these planning documents in full and write a migration manifest to
`[MANIFEST_PATH]`:

[FILE_LIST]

The manifest is a bare JSON array in the format `jit issue batch-create --help`
describes. Use only these configured types, broadest first:

[TYPE_HIERARCHY]

Rules:

1. One entry per distinct work item, with the narrowest type that fits its
   scope.
2. Each description stands alone, with the context a reader needs and a
   `## Success Criteria` section per `.jit/reference/content-standards.md`.
3. A parent depends on its children; a child never depends on its parent.
4. An entry depends on a peer when it cannot start before the peer is done.
   Add an edge only for a real constraint.
5. An entry may depend on a container in another branch when that whole body
   of work is a prerequisite.
6. Include vague items at the broadest type and say what is unclear.
7. Keys are short, semantic, and unique; the graph has no cycle.

Qualified addresses (`@/…`) in the documents resolve with `jit item show`.

[RETURN CONTRACT — paste `.agents/skills/jit-manage/references/return-contract.md` verbatim]

Outcome deliverables: the manifest path, issue and edge counts, and each
ambiguity or assumption under Needs decision.
