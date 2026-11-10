# Investigator Prompt

Fill the bracketed fields and dispatch a write-capable agent.

---

Establish what is true about the current system, so the plan rests on fact.
Read code, configuration, and documents; write no plan, edit no code, and
change no tracker state.

**Container:** [C_SHORT_ID] — [C_TITLE]
**Intent and criteria:** [CONFIRMED_INTENT_AND_HARD_CRITERIA]
**Claims to verify:** [LIST_OF_CLAIMS]
**Decisions so far:** [DECISION_LOG_SO_FAR]

Qualified addresses (`@/…`) resolve with `jit item show`.

Write `investigation.md` to the path the dispatch names, with:

1. **Claim classification.** Each claim is `already-done`, `valid-and-open`,
   or `invalid-as-stated`, with the reason and a `file:line` cite.
2. **Prior art.** Study, decision, and session documents that already record
   facts about this area.
3. **Consumers.** For anything removed, renamed, migrated, or changed in
   contract: every consumer in the whole tree, including examples, fixtures,
   tests, and documents, with paths. The plan cites this list.
4. **Primitives.** For each property the plan will assert (atomic,
   idempotent, validated first, reuses X): whether the cited operation
   delivers it, with `file:line`.
5. **Architecture fit.** The primitives to reuse and the layer boundaries to
   respect.
6. **Invariants.** For each change to a protected layer: whether the design
   preserves the project's stated invariants, with source and `file:line`.

Cite `file:line` for every finding and name each construct for what it is.
State plainly when a claim cannot be verified from the code.

[RETURN CONTRACT — paste `.agents/skills/jit-execution-lead/references/return-contract.md` verbatim]

Outcome deliverables: the report path and the claim count per class. List each
invalid or unverifiable claim under Needs decision.
