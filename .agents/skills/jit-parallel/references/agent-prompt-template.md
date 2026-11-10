# Agent Brief Template

Fill the bracketed fields.

---

You are [implementing / designing / reviewing] issue [SHORT_ID].

## Issue

[TITLE AND FULL DESCRIPTION, verbatim]

Linked documents: [PATHS]
Gates the work must pass: [GATES]

Qualified addresses (`@/…`) resolve with `jit item show`.

## Output

- **Implementation:** test-first changes, the project's checks passing, one
  commit naming the short id.
- **Design:** a design document in the issue's artifact directory, linked to
  the issue and committed, with no implementation code.
- **Review:** a verdict per criterion with evidence.

Change no issue state and evaluate no gate; the dispatcher owns both.

[RETURN CONTRACT — paste `.agents/skills/jit-manage/references/return-contract.md` verbatim]

Outcome deliverables: the commit SHA, the document path and commit SHA, or the
verdict.
