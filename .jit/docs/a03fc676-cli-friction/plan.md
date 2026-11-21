# Plan: Remove the highest-frequency CLI friction measured in agent sessions (a03fc676)

> **Diátaxis Type:** Reference

> Planning node: f57396c9. Authoritative graph:
> [breakdown.json](breakdown.json). Facts verified at `e2310c14c`.

## Outcome and criterion approach

The four causes above the [investigation](investigation.md)'s frequency floor
are each removed by unifying a surface with its sibling or by deleting a mode.
Item-address errors are the exception: their fix changes only message text. No
command, flag, or alias is added (`@/charter/D-18`). The graph is a flat task
list under the epic. Batch creation is the only edge: it adopts the rule that the
dependency-add terminal produces.

Source ids: `F-A`…`F-D` are tally rows in investigation §1, `INV-C1`…`INV-C4`
are claims in investigation §2, and `DEC-n` are the decisions below.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | `item-address-suggestions` | F-A; INV-C1 |
| REQ-02 | `gate-latest-envelope`, keyless selection | F-B; INV-C2 |
| REQ-03 | `gate-latest-envelope`, one response type | F-C2; INV-C2 |
| REQ-04 | `issue-json-cardinality` | F-C1; INV-C3 |
| REQ-05 | `dep-add-reduction-report` and `edge-write-rule` | F-D; INV-C4 |
| REQ-06 | Each terminal sweeps the prose, help and tests of its own surface; `jit --schema` derives from the changed types. | Investigation §4 |
| REQ-07 | One test per observed form, in the item terminal. | F-A |

## Shared architectural contracts

### `item-address-suggestions` [plan-fixed] — Repair suggestions from indexed items

When resolution fails, `ItemOps` (`crates/jit/src/commands/item.rs`) builds its
suggestions from items it has already indexed. A suggestion is an indexed item's
`qualified_id`, never a rewritten input string, so every suggestion resolves. An
issue reference alone also suggests `jit issue show <id>`. A self-id that several
kinds share yields one suggestion per kind. When nothing indexed matches, the
message states that no matching item exists. The message text carries the
suggestions, and the error kind and exit code are unchanged (investigation §5).

### `gate-latest-envelope` [plan-fixed] — One envelope for latest and history

The latest-run and history views of `jit gate status` serialize through
`GateRunHistoryResponse` (`{"count", "message", "results"}`,
`crates/jit/src/output.rs`). Latest selection keeps the published-run semantics:
for each selected gate, the run its gate state names, loaded through the bulk
projected-run lookup in `crates/jit/src/commands/gate_check.rs` and never read
from chronological history (DEC-1). With no key, the selection is the issue's
`gates_required` in stored order, and no required gates yields `count: 0`. The bulk
lookup (`get_last_gate_runs_for_issue`) iterates registered gates plus state keys
(investigation §5), so the terminal filters and orders its result by
`gates_required`; a required gate the registry lacks and that has no state is an
entry with status `pending`. An absent-record entry takes its `status` from the
gate state. A gate
without a recorded run becomes an entry holding `key` and `status` and no
run-record fields; it adds `run_id` when its state names a run whose record is
absent.

### `issue-json-cardinality` [plan-fixed] — Shape independent of id count

`jit issue show` takes exactly one id and emits one issue object.
`jit issue status --json` always emits `{"count", "issues"}` in argument order.
Text output is unchanged. Single-id `--field` and `--fields` projection becomes
structural, so its multi-id error path is deleted.

### `dep-add-reduction-report` [plan-fixed] — Reduction report

`DependencyAddResponse` (`crates/jit/src/output/dep.rs`) gains `reduced`, a list
of `{from, to}` pairs for the existing edges that the publication removed.
Implied requested edges stay in `skipped`, and their reason names the dependency
path that implies them. The human renderer prints both sections.
`TemplateApplyResponse` (`crates/jit/src/output/apply.rs`) carries the same
`reduced` and implied report for the edges that template application writes. Callers must
read these pairs from the one derivation (`derive_dependency_edits`); a scan of
the event log is ruled out (investigation §7).

### `edge-write-rule` [implementation-produced] — One dependency-add derivation

Produced by `dep-add-always-reduces`. `RedundancyPolicy` and its rejecting branch
are deleted, which leaves one derivation over `dependency_add_effects`. That
derivation returns the edges to add, the shadowed edges to remove, and the
implied edges with their paths. `jit dep add`, template application and batch
creation write edges only through it. Redundancy the request did not cause stays
in place, and `jit validate --fix` still repairs it.

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| item-address-repair-hints | Item-address errors name the addresses that resolve | task | Item-address failures print the resolvable form of what was typed | item-address-suggestions | REQ-01, REQ-06, F-A, INV-C1, REQ-07, DEC-4 | touches 5 | — | — |
| gate-status-latest-envelope | Gate status reports each required gate's latest run in the history envelope | task | gate status needs no key and its latest and history views share one envelope | gate-latest-envelope | REQ-02, REQ-03, REQ-06, F-B, F-C2, INV-C2, DEC-1 | touches 17 | — | — |
| issue-json-one-shape | Issue show and issue status keep one JSON shape for any id count | task | issue show takes one id and issue status always emits the list envelope | issue-json-cardinality | REQ-04, REQ-06, F-C1, INV-C3, DEC-2 | touches 14 | — | — |
| dep-add-always-reduces | Dependency add keeps the graph reduced and reports the edges it removes | task | dep add always keeps the graph reduced, reports removed edges, and loses --reduce | dep-add-reduction-report, edge-write-rule | REQ-05, REQ-06, F-D, INV-C4, DEC-3 | touches 28, uncertain | — | — |
| batch-create-reduced-edges | Batch creation writes its edges under the dependency-add rule | task | batch-create stores its edges reduced under the dep-add rule and reports what it dropped | edge-write-rule | REQ-05, DEC-3, DEC-5 | touches 5 | — | dep-add-always-reduces |

```mermaid
flowchart LR
    N0["item-address-repair-hints: Item-address errors name the addresses that resolve"]
    N1["gate-status-latest-envelope: Gate status reports each required gate's latest run in the history envelope"]
    N2["issue-json-one-shape: Issue show and issue status keep one JSON shape for any id count"]
    N3["dep-add-always-reduces: Dependency add keeps the graph reduced and reports the edges it removes"]
    N4["batch-create-reduced-edges: Batch creation writes its edges under the dependency-add rule"]
    N3 --> N4
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| DEC-1: meaning of "latest" | Chosen: the run the gate state names (published-run semantics). Rejected: the newest history record, because publication order can differ from start order and that read scales with history (investigation §2 claim 2, `@/inv/history-independent-cost`). |
| DEC-2: one shape for issue reads | Chosen: `issue show` takes one id, and `issue status` always emits the envelope (steward-approved 2026-11-22). Rejected: an envelope for every `issue show`, which breaks more than 2,000 single-id calls per month to save 9 multi-id calls. Rejected: removing `issue status`, which 537 sessions used in November. |
| DEC-3: redundant edges | Chosen: always reduce, report every removed edge, report an implied edge with its path, and delete `--reduce` (steward-approved 2026-11-22). The report exists because a removal changes what the graph states. Rejected: keeping the refusal with a better message, which still costs a second call each time. |
| DEC-4: item-address fix scope | Chosen: messages only (steward-approved). Rejected: accepting `@/issue/<id>` or kind-less issue addresses as new forms, which would add address grammar. |
| DEC-5: one edge rule everywhere | Chosen: batch creation adopts `edge-write-rule` (steward, `@/charter/D-20`). Template application already shares the derivation. |
| Code-review gate bootstrap | `contrib/gates/ai-review-ancestry.py` parses latest-view JSON, and the code-review gate runs it with the installed binary. The gate-status terminal is gated with its newly built binary on `PATH`. |
| JSON contract break | REQ-04 and REQ-05 change JSON shapes and delete a flag. Before v1.0 no released format constrains them (`@/inv/canonical-cutover`). The milestone placement is the owner's decision, and the steward has asked for it. The plan holds under either milestone. |
| Deferred minor findings | The `issue release` → `delete` clap tip and the capture-depth `Debug` path each have one or two sessions. Folding them into the item terminal would add independent clauses, so they stay out of scope. |

### Consumers swept per terminal

Investigation §4 is the exhaustive inventory. Its findings for the changed
shapes:

- Gate status latest JSON: `contrib/gates/ai-review-ancestry.py` and
  `contrib/gates/test-ai-review.py` are the only executable parsers outside the
  tests.
- Issue status single-id JSON: `docs/how-to/software-development.md` reads
  `.gates[]` from the root. The `.agents/skills/jit-project-lead/scripts`
  callers and the scripts under `scripts/` make single-id `issue show` calls,
  which are retained.
- `--reduce`: `.agents/skills/jit-planning-lead/references/bracket-spine.md` and
  `breakdown.md`, `.jit/reference/content-standards.md`, `README.md`, and the
  docs listed there.
- The HTTP server and web UI build these responses from library calls and read
  none of the changed CLI shapes (investigation §2 claim 5).

## Investigation sources

- [Investigation](investigation.md): tally, replay, claims, consumers,
  primitives and invariants.
- [Replay output](evidence/replay.out) from the installed binary.
