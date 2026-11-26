# Breakdown Review

Adversarially compare the created breakdown with the authoritative JSON manifest.
Find container `C` from the gated breakdown node's `brackets:` label; the plan is
`plan.md` and the manifest `breakdown.json`, both in the directory
`jit doc dir <C>` resolves. Traverse the full implementation graph and read
content standards. This is read-only.

Fail a missing manifest; never reconstruct authority from Markdown. The planning
rules are `.agents/skills/jit-planning-lead/references/planning-rules.md`. Run
`jit validate` and, from the container's directory record `key-map.json`:

```bash
.agents/skills/jit-planning-lead/scripts/breakdown_manifest.py verify <dir>/breakdown.json --map <dir>/key-map.json
```

Any reported mismatch fails; it owns field, edge, spine, and re-home fidelity, so
do not recompare them by hand. A missing `key-map.json` fails. Check that every
issue meets content standards and every root can start on a blank workspace.

Repeat the assignment simulation of the rules' terminal sizing section. A shared
`landing_group` or single final landing never excuses oversized implementation
work. Do not recount criterion labels; the separate coverage gate owns
deterministic coverage.

Obey an owner decision the plan or container cites; it is settled. A `default`
decision is open to findings.
Finding: the graph fails to implement it, or code contradicts its premise.
Not a finding: preferring a different decision, or a shape the cited decision fixes.

Recheck contract modes by the rules' contract-modes section, and all footprint
creates/touches, uncertainties, and overlap advisories against the created graph.

Check `run_history` cumulatively. Superseded prose/issues must be replaced or
merged, not accumulated. A minor issue of a kind that existed unchanged in a previously
reviewed revision is advisory.

## User decisions

The issue description may record user decisions as `decision` items (`D-NN`) under a `## Decisions` heading. Decisions bind this review: treat the state a decision accepts as authoritative, and do not raise a blocking finding whose only remedy the decision forecloses. If evidence contradicts a decision's factual premise, surface that as an advisory finding citing the decision's address, `@/issue/<short-id>/decision/D-NN`. A decision whose recorded provenance is `default` is the planning lead's choice, not a user decision, and is open to findings.

## Finding and verdict policy

Every finding must include `disposition` (`blocking` or `advisory`) and
`origin` (`issue-impact` or `pre-existing`). A finding is blocking only if the
created graph as it stands would diverge from the authoritative manifest,
violate a container criterion or a cited invariant, break the dependency graph
or a green intermediate state, lose or weaken semantic coverage, leave an
issue one worker cannot complete in one focused cycle, or over-split work into
chain-link issues, bridge producer and remover pairs, or a graph over the issue
budget. Wording and
rationale-text mismatches, redundant-but-harmless edges, citation typos, and
improvable phrasing are advisory. A defect introduced outside this bracket is
`pre-existing` and cannot fail this review. The verdict is `FAIL` if and only
if at least one unresolved issue-impact blocking finding exists. A passing
verdict may therefore contain advisory findings; passing with advisories is a
successful review, not a lenient one. Do not perform an exhaustive
presentation audit.

Report the created issue count and its change from the prior round. For each
blocking finding give the exact manifest correction, replacing or merging
issues, and any graph reconciliation; shared-contract changes must return to plan-review. End
with exactly one line and no following text:

`VERDICT: PASS`

or

`VERDICT: FAIL`
