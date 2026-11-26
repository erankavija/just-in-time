# Planning Rules

The single statement of the rules the planning skill, its prompts, and the
plan-review and breakdown-review gates apply. Cite a section here instead of
restating it.

## Terminal sizing

A terminal is the largest coherent change one agent can implement and review in
one focused cycle. Adding a form, moving its callers, and deleting the old form
within one module is one terminal, together with its tests and docs. Merge
terminals that exist only as links in such a chain, including bridge producer and
remover pairs. Split a terminal only when one agent cannot deliver it in one
cycle, or when it combines implementation with release. Each terminal discloses a
non-empty footprint `creates`/`touches`, or a concrete uncertainty. A shared
`landing_group` is integration metadata only and never excuses oversized work.
Every non-finest entry depends transitively on a strictly finer entry. The
manifest stays within the validator's issue budget (`--max-issues`, default 50);
when the criteria cannot fit, propose criteria to defer instead of exceeding it.

Judge sizing by simulating the assignment of every finest-tier entry to one
worker:

| Key | Coherent change | Observable test boundary | Footprint credible | One focused implementation/review cycle | Not a chain link | Result |
|---|---|---|---|---|---|---|

A row fails only when the mis-sizing is material; a borderline row is advisory.

## Contract modes

Every plan contract under `## Shared architectural contracts` is `plan-fixed` or
`implementation-produced`. A plan-fixed contract has no producer. An
implementation-produced contract has exactly one `produces_contracts` owner, and
every entry naming it in `contract_refs` depends transitively on that owner.

## Decisions

Every decision a plan or container records states its provenance: `owner` when
the owner confirmed it, `default` when the lead chose it. In an interactive
session a decision becomes `owner` only through the interview. Reviewers treat
owner decisions as settled and may raise findings against defaults.

## Validation sequence

```bash
DIR="$(jit doc dir <C>)"
scripts/breakdown_manifest.py validate "$DIR/breakdown.json" \
  --container <C> --plan "$DIR/plan.md" --deny-warnings
scripts/breakdown_manifest.py render "$DIR/breakdown.json" "$DIR/plan.md" --write
scripts/breakdown_manifest.py render "$DIR/breakdown.json" "$DIR/plan.md" --check
jit issue batch-create --from-json "$DIR/breakdown.json" --dry-run --json
scripts/breakdown_manifest.py digest "$DIR/breakdown.json"
```

`--container` supplies the container's hard criteria and decisions as required
sources; the plan's `## Investigation sources` section declares every other
source id in backticks, one per id. `--known-source`, `--required-source`, and
`--required-criterion` add sources outside both. Validation also bounds the
plan's prose outside the generated overview (`--max-plan-chars`).

## Approval and escalation

A passing plan review reports `manifest-sha256: <hex>` for the manifest it
approved; instantiation refuses any other manifest. Escalate to the owner when a
blocking finding recurs unresolved in a second consecutive review round of the
same gate; a round whose blocking findings are all new does not count.
