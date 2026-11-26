# The Plan-Before-Fan-Out Bracket

> **Diátaxis Type:** Explanation
> **Audience:** Users and ruleset authors who want to understand why planning is a gated node in the DAG, sequenced before work fans out

JIT can make planning a **first-class, reviewable, gated node** in the dependency
graph, sequenced *before* the implementation fan-out. This document explains the
shape of that structure — the **bracket** — the three gates it carries, and the
coverage split that lets the same rule kind check the decomposition twice: once
at plan time, once at closure.

The preferred way to install JIT's portable bracket workflow is to apply the
`jit-dogfood` package; see
[Repository Profiles](../reference/profiles.md). The configuration and examples
below explain the mechanism and remain the advanced path for repositories that
want a different taxonomy, container type, rule names, or review integration.

The bracket is **opt-in configuration**, not engine behaviour. The engine stays
domain-agnostic; an adopting ruleset declares the vocabulary and wires the gates.
Two worked rulesets ship it: [`docs/examples/sdd/`](../examples/sdd/config.toml)
(software, `epic` breakable) and [`docs/examples/research/`](../examples/research/config.toml)
(research, `goal` breakable, no `epic` anywhere). To adopt it in your own project,
see [How-To: Adopt the Planning Bracket](../how-to/adopt-planning-bracket.md).

**The bracket is optional configuration.** A project with no `planning`/`breakdown`
types and no `plan` template has no template for `jit apply plan` to apply, and its
issues carry no bracket. Adopting it is opt-in: declare the `planning` and `breakdown`
types in the type hierarchy and add a `plan` template to `.jit/templates.toml`
(plus the two coverage rules), then `jit apply plan <C>` on a container scaffolds
the bracket. Issues stay untouched until you bracket them. A template names its
gates; see [Graph Template Registry](../reference/storage-format.md#graph-template-registry).
The [how-to guide](../how-to/adopt-planning-bracket.md) walks through every block.

## The problem it solves

A container — an epic, a research goal, whatever a ruleset's top type is — usually
conflates three roles:

1. the **planning artifact** (a design doc, produced out of band);
2. the **fan-out trigger** (the breakdown into children, run speculatively); and
3. the **fan-in acceptance node** (coverage checked when the container closes).

Without a bracket, breakdown happens before anyone reviews whether the
decomposition is right, and plan review lives entirely outside the graph. There
is no checkpoint where a plan is reviewed and approved before work fans out, and
no place coverage can be checked at *plan* time rather than only at the very end.

[Methodology-agnostic validation](validation-engine.md) already enforces the
*back end* of planning rigor: coverage rules are lifecycle-scoped and bite at the
container's `→ done` transition. The bracket is the **front-end counterpart** —
it pulls plan review and a coverage check forward, in front of the fan-out.

## The bracket

A **breakable container** `C` — a type a ruleset *declares* as requiring planning
— is bracketed by two **function-typed children**:

- **`P` — the planning node** (`type:planning`). It owns a concise Markdown design
  and an authoritative JSON breakdown manifest, and carries `plan-review`. The
  Markdown task table and Mermaid DAG are generated from the manifest.
- **`B` — the breakdown node** (`type:breakdown`). It is created **at scaffold
  time** by `jit apply plan`, carries **two gates** — a **deterministic
  coverage-preview gate** (`coverage-preview`) and the `breakdown-review` review
  checkpoint, also a warning-only placeholder by default — and wears a
  `brackets:<C-short-id>` label naming
  the container it brackets. The breakdown step **consumes** this pre-created `B`;
  it does not create one.

"Function-typed" means the role lives in the **type axis**, not a separate `role:`
namespace: `planning` and `breakdown` are real types an adopting ruleset adds to
its hierarchy as valid children of breakable containers. (JIT types already mix
altitude and function — `bug`, `chore`, `spike` — so this fits the grain.)

### The spine

`jit apply plan <C>` scaffolds **both** `P` and `B` in one step, wiring
`B → P` (the breakdown waits on the plan) and the anchor edge `C → B` (the
container waits on the breakdown). At scaffold time the spine is therefore:

```mermaid
graph LR
  C["C — container"]
  B["B — type:breakdown<br/>brackets:&lt;C-short-id&gt;, coverage-preview gate"]
  P["P — type:planning<br/>plan-review gate"]
  C -->|depends on| B
  B -->|depends on| P
```

After plan review, breakdown feeds `breakdown.json` from the directory `C` owns
directly to one native batch-create call, then uses its key→id map only for
external wiring. Entry impl
issues depend on `B`, impl sinks become what `C` depends on, and the
`jit dep add` that adds `C → sinks` removes the `C → B` anchor those edges
make redundant, yielding `C → impl → B → P`:

```mermaid
graph LR
  C["C — container"]
  impl["{impl subgraph}"]
  B["B — type:breakdown<br/>brackets:&lt;C-short-id&gt;, coverage-preview gate"]
  P["P — type:planning<br/>plan-review gate"]
  C -->|depends on| impl
  impl -->|depends on| B
  B -->|depends on| P
```

Each arrow is a **dependency edge** (`A --> B` reads "A depends on B"). Read the
spine as precedence `P > B > impl > C`:

1. **plan first** (`P`, held at the plan-review checkpoint),
2. **then breakdown** (`B`, checked by the coverage-preview gate),
3. **then the work** (the impl subgraph),
4. **then the container closes** (`C`, checked by the closure coverage rule at
   `→ done`).

Because the implementation subgraph transitively depends on `B`, and `B` depends
on `P`, **no implementation issue becomes ready until the plan-review checkpoint
and the breakdown gates pass**. The gates are sequenced by the graph itself — no
ordering rule kind is needed, only dependency edges. With the built-in
warning-only review placeholders, those passes reserve sequencing checkpoints;
they become approval evidence only after the repository installs real reviewers.

### Edge geometry

Dependency addition repairs only the redundancy its requested edges cause;
redundancy it did not cause stays until `jit validate` reports it and
`jit validate --fix` repairs it (see
[the transitive-reduction guarantee](guarantees.md#dag-property)). The bracket's
edges are added through that rule, by template application and by breakdown's
`jit dep add`. On a repository that `jit validate` passes, the spine edges
therefore stay reduced:

- **`C` → impl: sinks only.** Only the impl issues immediately before container
  completion carry an edge to `C`. A requested `C → (non-sink)` edge is implied
  by a sink edge, so it is skipped and reported with that path.
- **impl → `B`: sources only.** Only entry impl issues (those with no
  intra-subgraph predecessor) depend on `B`; internal chains carry the rest. This
  transitively gates *all* impl work behind the breakdown checkpoints.
- **The `C → B` anchor edge disappears after breakdown.** `jit apply plan` wires
  a direct `C → B` edge at scaffold time. Once breakdown splices the impl subgraph
  in (`C → impl → B`), the `jit dep add <C> <sinks...>` that adds the
  sink edges removes that direct edge, which those edges make redundant, leaving the
  spine `C → impl → B → P`. There is never a direct
  `C → P` edge.
- **`B → P`.** The breakdown depends on the plan (breakdown after the
  plan-review checkpoint passes); `jit apply plan` wires this internal edge at
  scaffold time.
- **Retrofit moves upstream deps onto `P`.** When you bracket a container
  (`jit apply plan <C>`), `C`'s pre-existing upstream dependencies **move onto
  `P`** — planning waits on that upstream work, and `C` becomes the pure closure
  node at the back of its own bracket. The move cannot tell children from
  prerequisites, so on a populated container `jit apply` reports each moved
  edge; re-home the children that do not gate planning.

## The three gates

The bracket carries three gates. One sits on `P`; the other two share `B` in a
deliberate **quality-vs-coverage split** — the same axis runs across the whole
bracket:

| Gate | Node | Mode | Checks |
|------|------|------|--------|
| `plan-review` | `P` | review placeholder | Reserves the plan-quality checkpoint. Replace the checker with a real reviewer before relying on it. |
| `coverage-preview` | `B` | deterministic, in-process | Does the *decomposition* cover every `[hard]` criterion? Applies the configured preview rule with `B` as its sole firing issue. |
| `breakdown-review` | `B` | review placeholder | Reserves the decomposition-quality checkpoint. Replace the checker with a real reviewer before relying on it. |

**`plan-review`** is declared with the in-process `review_placeholder` checker. It
passes with the structured warning `WARNING: EXTERNAL REVIEW PLACEHOLDER`, so the
bracket can be installed without a shell, source checkout, or selected agent. It
does not judge plan quality. Replace it with a repository-owned reviewer before
treating a pass as approval.

**`coverage-preview`** is deterministic. Its native `rule_validation` checker
names the configured preview rule and applies it with the gated breakdown `B` as
the sole firing issue. The rule's own `container-from-label` setting resolves
the criteria-bearing container `C` from `B`'s declared label; the rest of the
repository is graph and identifier-resolution context only. A missing, disabled,
or non-matching configured rule is an error, never a vacuous pass. The selected
rule exits 4 — failing the gate — when drafted children leave a `[hard]`
criterion uncovered. No human judgment, no agent: pure structural coverage over
the drafted decomposition.

**`breakdown-review`** is declared with the same warning-only placeholder on `B`.
Its intended role is the *quality* half of `B`'s split: a repository-supplied
reviewer can audit child content, dependency-DAG coherence, decomposition depth,
and blank-workspace reachability without duplicating `coverage-preview`. The
placeholder checker performs none of those judgments.

The three checkpoints are designed to answer different questions once real
review integrations replace the placeholders. `plan-review` asks *"is this plan
any good?"*; `coverage-preview` asks *"does this breakdown actually cover what the
container promised?"*; `breakdown-review` asks *"is the decomposition itself sound
— right pieces, right wiring?"* Only `coverage-preview` answers its question with
a placeholder checker in place.

## Coverage at both ends: preview vs closure

The bracket's defining trick is that **coverage is checked twice by one rule
kind** (`label-coverage`), differing only in *when* it fires and *what "covered"
means*.

```mermaid
graph LR
  subgraph plan_time["Plan time — the breakdown gate"]
    Bnode["B (type:breakdown)"]
    preview["PREVIEW rule<br/>child-state OMITTED<br/>= mapping EXISTS"]
    Bnode --- preview
  end
  subgraph close_time["Closure — the container's → done transition"]
    Cnode["C (container)"]
    closure["CLOSURE rule<br/>child-state = done<br/>= mapping DONE"]
    Cnode --- closure
  end
```

Both are `label-coverage` instances. They share every criteria knob —
`criteria-section`, `marker = "[hard]"`, `id-pattern`, the satisfies namespace,
`child-link = "dependencies"`, and `child-type-exclude`. They differ in exactly
two knobs:

- **The closure rule** sets `child-state = "done"` and fires on the container at
  `when = { type = "<container>", state = "done" }`. It asks *mapping DONE*: every
  `[hard]` criterion is satisfied by a child that carries
  `satisfies:<C-short-id>/<id>` **and is itself done**. This is the back-end enforcement that bites at the `→ done`
  transition, blocking completion (exit 4) if anything is uncovered.

- **The preview rule** **omits `child-state` entirely** and fires on the transient
  breakdown node at `when = { type = "<breakdown>" }`. An **absent `child-state`
  means "any state"** in the evaluator. At breakdown time the drafted children sit
  in Backlog, so the check is *mapping EXISTS*: every `[hard]` criterion has *some*
  child carrying the satisfies label, in **any** state. The literal `"any"` is
  **not** a valid token — "any state" is expressed by leaving the key out.

State-projection cannot bridge this gap, because the `child-state` *filter itself*
differs between the two checks. So the preview rule is **derived** from the closure
rule by dropping `child-state` and adding the breakdown indirection — the only
authored difference.

### Container indirection and bounded traversal

Two mechanics make the preview rule fire on `B` yet evaluate `C`'s criteria:

- **`container-from-label = "brackets"`.** The preview rule is *keyed* on
  `type:breakdown`, so it fires only while `B` exists — never on an in-progress
  container. Coverage counts the container's criteria, not any criteria `B`
  carries itself; this knob redirects the criteria source from `B` to its
  container `C`, recovered from the
  `brackets:<C-short-id>` label. The value must equal the container's
  8-character short id and identify exactly one issue; a shared short id is
  ambiguous. So a rule keyed on the breakdown node evaluates `C`'s coverage.

- **`child-type-exclude = ["planning", "breakdown"]`.** Coverage traversal is
  **transitive by default** — it walks `C`'s dependency closure, so a criterion
  satisfied by a *non-sink* impl issue deep in the subgraph is still credited.
  This exclusion drops the bracket nodes `P`/`B` from coverage *candidates* **and
  halts the walk at `B`**, so coverage tallies exactly the impl interior between
  `C` and `B`. A satisfies label on `P` (beyond the boundary) does not count.

One subtlety worth naming: `B` is simultaneously **in scope** for `jit validate
--scope <C>` (so its preview rule's findings are reported) *and* an **excluded
coverage candidate** (so it never counts as a coverer). Scope membership (whose
findings are reported; rules evaluate over the whole repository) and
coverage-candidate exclusion (what the coverage walk tallies) are two distinct
traversals; the bracket relies on both.

## Why this shape

- **Plan-review checkpoint *before* fan-out.** The `plan-review` gate sits on `P`
  at the front of the spine. Once its placeholder is replaced with a real
  reviewer, a weak plan is caught before any implementation issue becomes ready
  — not after the work is half-built.
- **Coverage checked *before* fan-out.** The preview gate catches an uncovered
  `[hard]` criterion at the moment the decomposition is drafted, when fixing it is
  cheap (add a child, redraft), rather than only at the `→ done` transition when
  the work is supposedly finished.
- **One engine, no baked-in vocabulary.** Nothing about `epic`, `planning`, or
  `breakdown` lives in the engine. The container type, the two node types, the
  gate names, and the coverage knobs are all read from a ruleset. Swap the names
  and the same machinery drives a research program instead of software — which is
  exactly what the SDD and research examples demonstrate.
- **The same rule kind at both ends.** Because preview and closure are two
  instances of `label-coverage`, there is no new "preview coverage" subsystem to
  maintain — only a second rule that drops one knob.

## See Also

- [Repository Profiles](../reference/profiles.md) — install the portable recommended workflow
- [How-To: Adopt the Planning Bracket](../how-to/adopt-planning-bracket.md) — declare the vocabulary, wire the gates, scaffold a container
- [Methodology-Agnostic Validation](validation-engine.md) — why coverage is configuration, and the `→ done` closure enforcement the bracket front-ends
- [How-To: Author Validation Rules](../how-to/validation-rules.md) — the `label-coverage` rule kind and its knobs
- [How-To: Custom Gates](../how-to/custom-gates.md) — replace the review placeholders with repository-owned integrations
- [`docs/examples/sdd/`](../examples/sdd/config.toml) — the bracket on a software `epic`
- [`docs/examples/research/`](../examples/research/config.toml) — the bracket on a research `goal`, with no software vocabulary
