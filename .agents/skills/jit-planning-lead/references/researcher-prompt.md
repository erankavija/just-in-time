# Researcher Prompt

Dispatch for a new external dependency, a choice among real alternatives, or
unfamiliar architecture. Fill the bracketed fields.

---

Resolve the open questions this plan depends on. Write no plan and create no
issues.

**Container:** [C_SHORT_ID] — [C_TITLE]
**Open questions:** [OPEN_QUESTIONS]
**Constraints:** [CONSTRAINTS]

Qualified addresses (`@/…`) resolve with `jit item show`.

Write `research.md` in the container's artifact directory and link it to the
planning node. For each question give:

- the question and the decision it blocks;
- the options, each with evidence;
- a recommendation, its reasons, and what the rejected options cost;
- a tag on every claim: `VERIFIED` (checked against code, documents, or a
  run), `CITED` (with the source), or `ASSUMED` (with the risk if wrong).

For a question you cannot resolve, state the safest default and the remaining
risk.

[RETURN CONTRACT — paste `.agents/skills/jit-execution-lead/references/return-contract.md` verbatim]

Outcome deliverables: the document path and one line per question with its
recommendation and tag.
