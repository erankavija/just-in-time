# How-To: Manually Adopt the Planning Bracket

> **Diátaxis Type:** How-To Guide
> **Audience:** Ruleset authors who want plan review and a coverage check sequenced *before* work fans out

This guide walks you through adopting the **plan-before-fan-out bracket** in your
own project: declaring the breakable container and bracket node types, wiring the
three gates, adding the preview and closure coverage rules, then scaffolding a
container and breaking it down. For the *why* — the spine, the three gates, and the
preview-vs-closure split — read
[The Plan-Before-Fan-Out Bracket](../concepts/planning-bracket.md) first.

For JIT's portable recommended workflow, apply the `jit-dogfood` package
instead. The [Repository Profiles reference](../reference/profiles.md) owns how
that package is obtained and applied, its inventory, and its guarantees.
Continue with this guide when you need an alternative container type, taxonomy,
coverage convention, template, or gate integration.

The bracket is **configuration**, not engine behaviour. Two copy-ready rulesets
carry its taxonomy, template, and coverage rules; this guide points you at the
exact blocks to lift:

- [`docs/examples/sdd/`](../examples/sdd/config.toml) — software, `epic` breakable.
- [`docs/examples/research/`](../examples/research/config.toml) — research, `goal`
  breakable, with **no** software vocabulary anywhere (proof the bracket carries
  no baked-in altitude).

> The files under `docs/examples/` are EXAMPLES, not active on this repository.
> Copy an example as a set
> ([why](../reference/storage-format.md#graph-template-registry)): its `config.toml` to
> `.jit/config.toml`, its `rules.toml` to `.jit/rules.toml`, its
> `templates.toml` to `.jit/templates.toml`, and its `schemas/` directory to
> `.jit/schemas/`. Neither example carries a `gates.toml`; the three gate
> definitions the template names come from
> [Step 4](#step-4--declare-the-three-gates-then-replace-the-review-placeholders).

**Bracket configuration is optional and affects issues only when applied.** A
project with no `planning`/`breakdown` types and no `plan` template needs nothing
in this guide. The opt-in path is the four additions below: declare the `planning` and
`breakdown` types ([Step 1](#step-1--declare-the-breakable-container-and-the-two-bracket-types)),
add a `plan` template ([Step 1](#step-1--declare-the-breakable-container-and-the-two-bracket-types)),
add the preview + closure coverage rules ([Steps 2–3](#step-2--add-the-closure-coverage-rule)),
and supply the three gate definitions
([Step 4](#step-4--declare-the-three-gates-then-replace-the-review-placeholders)).
Existing issues are untouched until you bracket one with `jit apply plan <C>`.

## Prerequisites

- A JIT repository (`jit init`).
- A methodology already expressed (or about to be) as a ruleset — the bracket
  *adds to* a coverage ruleset; it does not replace one. If you are starting from
  scratch, copy `docs/examples/sdd/` or `docs/examples/research/` wholesale, then
  take [Step 4](#step-4--declare-the-three-gates-then-replace-the-review-placeholders)
  and skip to [Step 5](#step-5--scaffold-a-container).
- A repository-owned review integration if `plan-review` and
  `breakdown-review` must provide real approval rather than warning-only
  placeholders (see
  [Step 4](#step-4--declare-the-three-gates-then-replace-the-review-placeholders)).

## Step 1 — Declare the breakable container and the two bracket types

First add `planning` and `breakdown` to your type hierarchy in `.jit/config.toml`,
as valid children of the breakable container. From
[`docs/examples/sdd/config.toml`](../examples/sdd/config.toml):

```toml
[type_hierarchy]
# `planning` and `breakdown` are the two bracket node types — function-typed
# children of the breakable `epic`.
types = { epic = 2, story = 3, planning = 3, breakdown = 3, task = 4, bug = 4 }
```

Then declare the bracket itself as a `plan` `[[template]]` in
`.jit/templates.toml`. `jit apply plan <C>` instantiates this subgraph onto a
container. From [`docs/examples/sdd/templates.toml`](../examples/sdd/templates.toml):

```toml
[[template]]
name        = "plan"
applies_to  = ["epic"]           # container types that require a bracket

  [[template.anchors]]
  name = "container"             # bound at apply time to the target container

  [[template.nodes]]
  role        = "planning"       # node P
  type        = "planning"       # P's issue type (must exist in [type_hierarchy])
  gates       = ["plan-review"]  # review checkpoint applied to P
  doc_area    = "dev/active"     # issue-scoped area {container.dir} resolves in
  doc         = "{container.dir}/plan.md"

  [[template.nodes]]
  role        = "breakdown"      # node B
  type        = "breakdown"      # B's issue type
  gates       = ["coverage-preview", "breakdown-review"]  # the TWO gates on B
  labels      = ["brackets:{container.short_id}"]         # B's container pointer
  depends_on  = ["planning"]     # internal edge B → P

  [[template.anchor_edges]]
  from = "container"             # container depends on the breakdown node (C → B)
  to   = "breakdown"

  [[template.transforms]]
  kind = "move-upstream-to-role"
  role = "planning"             # move C's pre-existing upstream deps onto P
```

The research example is identical in shape, with `goal` substituted for `epic`
(`applies_to = ["goal"]`) — see
[`docs/examples/research/templates.toml`](../examples/research/templates.toml).

The engine hardcodes **none** of these names — `epic`/`goal`, `planning`,
`breakdown`, and the gate names are all read from the template.

`doc_area` and `doc` place `P`'s plan in the canonical artifact directory `C` owns
in `dev/active` — the directory `jit doc dir <C> dev/active` prints — so the
filename beside it is the artifact's own name, `plan.md`. Both fields are
specified under
[Node document fields](../reference/configuration.md#node-document-fields).
To make `P`'s plan an inline body rather than an external file, omit the `doc`
field.

The `planning` / `breakdown` node `role`s and the `container` anchor `name` above
are the defaults the bracket tooling assumes. To use your own vocabulary, name
them in `.jit/templates.toml`'s top-level `[roles]` and `[anchors]` tables — see
[Template bindings](../reference/configuration.md#template-bindings-jittemplatestoml).

> **New types take effect immediately.** The `type-hierarchy-known` rule (a
> built-in default) derives its allowed-type enum from `[type_hierarchy]` in
> memory at load, so adding `planning` / `breakdown` to config recognizes them on
> the next command with no regeneration step. The `schemas/default-*.json` files
> The schemas are regenerated projections for external consumers, not the
> validation authority. Their contents follow the registries declared by the
> repository or supplied by the profile package it applies.

Declare the `brackets:` namespace so `B`'s container pointer validates cleanly:

```toml
[namespaces.brackets]
description = "On a breakdown node B: names the container C used by the preview rule's container-from-label setting."
unique = true
examples = ["brackets:2fbd2a82"]
```

## Step 2 — Add the closure coverage rule

The bracket front-ends an existing `→ done` coverage check, so you need a
**closure** `label-coverage` rule keyed on the container at `state = "done"`. This
is the same rule you would write for done-transition coverage without a bracket.
From [`docs/examples/sdd/rules.toml`](../examples/sdd/rules.toml):

```toml
[[rules]]
name = "sdd-hard-criteria-covered"
when = { type = "epic", state = "done" }
severity = "error"
enforce = true
assert = { label-coverage = { criteria-section = "success_criteria", marker = "[hard]", id-pattern = "REQ-[0-9]+", satisfies-namespace = "satisfies", child-state = "done", child-link = "dependencies", child-type-exclude = ["planning", "breakdown"] } }
```

Two knobs make this bracket-aware:

- **`child-state = "done"`** — closure asks *mapping DONE*: a covering child must
  itself be done.
- **`child-type-exclude = ["planning", "breakdown"]`** — drops the bracket nodes
  `P`/`B` from coverage candidates and halts the transitive walk at `B`, so
  coverage tallies exactly the impl interior between `C` and `B`. In a plain
  (unbracketed) container this exclusion is simply a no-op.

`child-link = "dependencies"` makes the walk transitive, so a criterion satisfied
by a non-sink impl issue deep in the subgraph is still credited. A child credits
`C`'s criterion `REQ-01` with `satisfies:<C-short-id>/REQ-01`; the label names
`C`, so a nested container's own `REQ-01` is never credited by it. A manifest
that also creates a story credits the story through its manifest key
([key references](../reference/cli-commands.md#batch-create-with-dependency-wiring-jit-issue-batch-create)).

## Step 3 — Add the preview coverage rule

The **preview** rule is the same `label-coverage` kind, keyed on the **breakdown
node** and checking *mapping EXISTS* instead of *mapping DONE*. From
[`docs/examples/sdd/rules.toml`](../examples/sdd/rules.toml):

```toml
[[rules]]
name = "sdd-coverage-preview"
when = { type = "breakdown" }
severity = "error"
enforce = true
assert = { label-coverage = { criteria-section = "success_criteria", marker = "[hard]", id-pattern = "REQ-[0-9]+", satisfies-namespace = "satisfies", child-link = "dependencies", child-type-exclude = ["planning", "breakdown"], container-from-label = "brackets" } }
```

It differs from the closure rule in exactly the two ways the
[concept page](../concepts/planning-bracket.md#coverage-at-both-ends-preview-vs-closure)
describes:

1. **`child-state` is OMITTED.** An absent `child-state` means "any state", so a
   drafted child in Backlog counts. (Do **not** write `child-state = "any"` — that
   is not a valid token; the *absence* of the key is how "any state" is expressed.)
2. **`container-from-label = "brackets"`** redirects the criteria source from `B`
   (which has no criteria of its own) to its container `C`, recovered from the
   `brackets:<C-short-id>` label. The rule is keyed on `type:breakdown`, so it fires only
   while `B` exists — never on an in-progress container.

Keep every other knob identical to the closure rule (`criteria-section`, `marker`,
`id-pattern`, the satisfies namespace, `child-link`, `child-type-exclude`). The
research example mirrors this exactly with its `hypotheses` section and `tests`
namespace (`research-hypotheses-covered-preview`).

Verify the ruleset loads:

```bash
jit validate --explain
```

## Step 4 — Declare the three gates, then replace the review placeholders

The bracket needs three gate definitions — `plan-review`, `coverage-preview`,
and `breakdown-review` — under the keys the template's `gates` fields name.
There are two routes to them.

**Route one: apply the `jit-dogfood` workflow package.** It contributes all
three definitions to your gate registry when it is applied. [Repository
Profiles](../reference/profiles.md) covers obtaining that package and applying
it, and is the whole recommended workflow rather than the gates alone.

**Route two: declare them in your own gate registry.** These are the three
definitions the package would contribute, in `.jit/gates.toml`. Every checker
here runs in process, so this route needs no checker script and no JIT source
checkout:

```toml
[[gates]]
version = 1
key = "plan-review"
title = "Plan Review"
description = "External-review placeholder for the linked plan before implementation work fans out."
stage = "postcheck"
mode = "auto"
priority = 100

[gates.checker]
type = "review_placeholder"

[[gates]]
version = 1
key = "breakdown-review"
title = "Breakdown Review"
description = "External-review placeholder for decomposition quality, issue content, and dependency ordering before implementation."
stage = "postcheck"
mode = "auto"
priority = 100

[gates.checker]
type = "review_placeholder"

[[gates]]
version = 1
key = "coverage-preview"
title = "Coverage Preview"
description = "Evaluate the configured coverage-preview rule with the gated breakdown as its sole firing issue."
stage = "postcheck"
mode = "auto"
priority = 100

[gates.checker]
type = "rule_validation"
rule = "sdd-coverage-preview"
```

The titles and descriptions are yours to reword; the keys, checker types, and
the configured rule name are what this example depends on. This checker names
the `sdd-coverage-preview` rule declared in Step 3. If you adapt the research
example instead, set it to `research-hypotheses-covered-preview`; the gate key
can remain `coverage-preview`. The `brackets` namespace is not a checker
hardcode: the preview rule's own
`container-from-label = "brackets"` assertion setting declares how its selected
breakdown resolves the criteria-bearing container.
[Gate Presets](../reference/gate-presets.md#portable-checker-types) specifies
each checker type and the registry syntax above.

What each gate does:

- **`coverage-preview`** uses the in-process `rule_validation` checker. It names
  the configured preview rule and evaluates it with `B` as the sole firing issue.
  The rule's `container-from-label` setting reads `B`'s `brackets:<C-short-id>`
  label and checks `C`'s criteria. Unrelated graph issues, historical brackets,
  and rejected targets remain context and cannot become additional subjects.
- **`plan-review`** and **`breakdown-review`** use the in-process
  `review_placeholder` checker. Each passes with an advisory structured finding
  and prints `WARNING: EXTERNAL REVIEW PLACEHOLDER`. This is an unmistakable
  installation placeholder, not review evidence.

Before relying on either review gate, replace its checker with your own external
integration. For example:

```bash
jit gate update plan-review \
  --checker-command './scripts/review-plan.sh'
jit gate update breakdown-review \
  --checker-command './scripts/review-breakdown.sh'
```

The commands and scripts are repository policy; JIT does not require a particular
agent, JSON processor, or source checkout. See
[Custom Gates](custom-gates.md#context-aware-gates) for passing gate context to an
external reviewer.

Whichever route supplied them, the three definitions are then in your gate
registry and inspectable there:

```bash
jit gate list
jit gate show plan-review
```

## Step 5 — Scaffold a container

Bracket an existing container `C` by applying the `plan` template (its `type:`
label must be one of the template's `applies_to` types):

```bash
jit apply plan epic-123
```

This reads the `plan` template (the node types, gate names, doc location, and
the `brackets:` label all come from `.jit/templates.toml`) and in one step:

- creates the planning node `P` (`type:planning`), requires the `plan-review`
  gate on it, and sets `P`'s plan-doc location from the template's `doc`;
- creates the breakdown node `B` (`type:breakdown`, labelled `brackets:<C-short-id>`),
  requiring the `coverage-preview` and `breakdown-review` gates, depending on `P`;
- wires the anchor edge `C → B` and **moves `C`'s pre-existing upstream
  dependencies onto `P`** (so planning waits on that upstream work and `C` becomes
  the pure closure node).

If the repository lacks any declaration the template names (a node type, a
label namespace, a gate, or the `doc_area`), apply creates nothing and one
failure lists every unmet requirement by kind; see
[`jit apply`](../reference/cli-commands.md#jit-apply).

Add `--json` for a machine-readable result; re-applying requires `--force`, which
refreshes the existing nodes' prose in place. After scaffolding the bracket is
`C → B → P`:

```bash
jit graph deps epic-123
```

## Step 6 — Write and review the plan

Author and link two artifacts to `P`, both inside the directory
`jit doc dir <C> dev/active` resolves:

- `plan.md`: concise shared architecture, decisions, risks, sources, and a
  generated overview;
- `breakdown.json`: the authoritative bare batch-create array, including
  complete issue bodies, edges, and planning metadata.

Validate the manifest, check the generated region, and run native validation
without allocating ids or writing issues/events:

```bash
DIR="$(jit doc dir <C> dev/active)"
.agents/skills/jit-planning-lead/scripts/breakdown_manifest.py validate \
  "$DIR/breakdown.json" --config .jit/config.toml \
  --plan "$DIR/plan.md" \
  --known-source <every-valid-source-id> ... \
  --required-source <mandatory-source-id> ... --deny-warnings
jit issue batch-create --from-json "$DIR/breakdown.json" --dry-run --json
```

Then drive `P` through `plan-review`. Review fails missing/invalid manifests,
stale generated output, duplicated task prose, terminal tasks one worker cannot
deliver in one focused cycle, over-split chain links, and a manifest over the
validator's issue budget (`--max-issues`, default 50). Missing hierarchy/source universes, invented references, tier-laundered
leaves, and malformed/duplicate contract headings also fail. Per-code sizing
overrides remain visible for reviewer judgment. Shared contracts are marked
`plan-fixed` or `implementation-produced`; produced contracts require one
dependency-reachable producer. Each terminal discloses created/touched paths or
footprint uncertainty, including greenfield files. The placeholder checker is
not approval; replace it as described in Step 4. Correct the manifest first,
regenerate the plan, and rerun validation.

## Step 7 — Break down after the plan checkpoint

Once a real `plan-review` passes, the breakdown consumes both the pre-created `B`
and the linked manifest. Markdown-only plans are rejected; there is no legacy
reinterpretation path. It then:

1. creates every implementation issue and intra-manifest edge in one
   `jit issue batch-create` call, using its returned semantic key→id map;
2. wires the **spine** — entry impl issues depend on `B` (sources), and the impl
   sinks are what `C` depends on; transitive reduction drops the now-redundant
   `C → B` anchor edge (`jit dep add --reduce <C> <sinks...>` when wiring by
   hand) — yielding `C → impl → B → P`;
3. re-homes recorded external dependencies through the key→id map, verifies
   issues and edges against the manifest, then runs `B`'s gates.

`coverage-preview` applies your preview rule with `B` as its sole firing issue.
For the SDD rule declared in Step 3, reproduce the exact application directly
with `jit validate <B> --rule sdd-coverage-preview`. If the drafted children
leave a `[hard]` criterion with no satisfying child (in any state), the gate
**blocks** (exit 4) and names the uncovered criteria. The
`breakdown-review` placeholder separately reserves the decomposition-quality
checkpoint but performs no judgment until you replace its checker. Because the
impl subgraph transitively depends on `B`, all configured gates must pass before
any implementation issue becomes ready. Replace the placeholder before relying
on that sequencing as review approval.

You can run the scoped check directly at any time:

```bash
jit validate --scope epic-123
```

`--scope` remains the broad explicit-subtree validation surface. Use it when you
intentionally want the findings of every rule applicable in that bracket
subtree, evaluated over the whole repository; the gate's `rule_validation`
checker is narrower by design.

The `jit-planning-lead` skill's breakdown procedure performs the batch and external wiring. Planning
metadata is accepted for authoring but is neither persisted nor exported.

## Step 8 — Implement, then close

With the breakdown gates passed, the impl children become ready in dependency
order and the work proceeds normally. The warning-only `breakdown-review`
placeholder is not approval evidence until replaced with a real reviewer. When
the container finally transitions to `done`, your **closure** rule from Step 2
fires: every `[hard]` criterion must now be satisfied by a **done** child. An
uncovered criterion blocks the `→ done` transition (exit 4); `--force` bypasses
it and records a bypass event in the audit log.

So coverage is checked at **both ends** of the bracket — *mapping exists* at the
breakdown gate (plan time), *mapping done* at the container's done transition
(closure) — by one rule kind instanced twice.

## See Also

- [Repository Profiles](../reference/profiles.md) — preferred workflow setup: obtaining and applying the package
- [The Plan-Before-Fan-Out Bracket](../concepts/planning-bracket.md) — the spine, the three gates, and the preview-vs-closure split
- [How-To: Author Validation Rules](validation-rules.md) — the `label-coverage` rule kind and selectors
- [How-To: Custom Gates](custom-gates.md) — the agent-gate mechanism and gate presets
- [Methodology-Agnostic Validation](../concepts/validation-engine.md) — why coverage is configuration
- [`docs/examples/sdd/`](../examples/sdd/config.toml) — the complete software ruleset
- [`docs/examples/research/`](../examples/research/config.toml) — the complete research ruleset (no software vocabulary)
