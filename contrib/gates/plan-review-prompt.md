# Plan Review

Find container `C` from the `brackets:` label of the breakdown node that depends
on the planning issue. The concise plan is `plan.md` and the authoritative
breakdown JSON is `breakdown.json`, both in the directory `jit doc dir <C>`
resolves. Adversarially review the planning issue, the criteria of `C`, both
artifacts, investigation sources, dependencies, and `run_history`. Read actual
code and `.jit/reference/content-standards.md`. This is read-only.

Fail if either artifact is missing or empty. A Markdown-only plan is
not decomposable. The planning rules are
`.agents/skills/jit-planning-lead/references/planning-rules.md`. Run its
validation sequence; any structural or native validation error, cycle, coverage
gap, stale generated region, unresolved warning, or unresolved source/contract
reference fails.

Obey an owner decision the plan or container cites; it is settled.
Finding: the plan fails to implement it, or code contradicts its premise.
Not a finding: preferring a different decision, or a shape the cited decision fixes.
A `default` decision is open to findings.

Check the plan's architecture, criterion approach, risks, and decisions against
the code. It must be concise: copied issue bodies, exhaustive consumer/file
inventories, repeated acceptance criteria, hand-written task/DAG views, review
history, or append-only correction sections are blocking accumulation.

Check every edge and run the assignment simulation of the rules' terminal sizing
section. Reject missing hierarchy/source universes, invented refs, tier-laundered
leaves, and malformed or duplicate contract headings.

Check contract modes by the rules' contract-modes section. Inspect all footprint creates/touches, uncertainties, and overlap advisories;
greenfield work must disclose created paths.

Verify prior findings were resolved by replacing or merging tasks. When
`run_history` shows prior review rounds, fail only for regressions, unresolved
prior blocking findings, or new blocking findings under the policy below; a
minor issue of a kind that existed unchanged in a previously reviewed revision
is advisory.

## User decisions

The issue description may record user decisions as `decision` items (`D-NN`) under a `## Decisions` heading. Decisions bind this review: treat the state a decision accepts as authoritative, and do not raise a blocking finding whose only remedy the decision forecloses. If evidence contradicts a decision's factual premise, surface that as an advisory finding citing the decision's address, `@/issue/<short-id>/decision/D-NN`. A decision whose recorded provenance is `default` is the planning lead's choice, not a user decision, and is open to findings.

## Finding and verdict policy

Every finding must include `disposition` (`blocking` or `advisory`) and
`origin` (`issue-impact` or `pre-existing`). A finding is blocking only if
instantiating the manifest as written would violate a container criterion or a
cited invariant, break the dependency graph or a green intermediate state,
lose or weaken semantic coverage, leave a leaf one worker cannot complete
in one focused cycle, or over-split work into chain-link leaves, bridge
producer and remover pairs, or a manifest over the issue budget. Wording and rationale-text mismatches,
redundant-but-harmless edges, citation typos, and improvable phrasing are
advisory. A defect in material the plan merely cites, introduced outside this
bracket, is `pre-existing` and cannot fail this review. The verdict is `FAIL`
if and only if at least one unresolved issue-impact blocking finding exists. A
passing verdict may therefore contain advisory findings; passing with
advisories is a successful review, not a lenient one. Do not perform an
exhaustive presentation audit.

Report the manifest issue count and its change from the prior round, and the
line `manifest-sha256: <hex>` for the reviewed `breakdown.json` (its SHA-256, as
`sha256sum` prints it) when the verdict is PASS; then
findings with artifact/code citations and exact corrections that replace or
merge tasks. End with
exactly one line and no following text:

`VERDICT: PASS`

or

`VERDICT: FAIL`
