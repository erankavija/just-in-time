# Plan: Superseded representations and the tests that pin them are removed (ae92b6fe)

> **Diátaxis Type:** Reference

> Planning node: 4a44ae4b. Authoritative graph:
> [breakdown.json](breakdown.json). Facts verified at `484198567`.

## Outcome and criterion approach

The [investigation](investigation.md) is the exhaustive site inventory. Each
site is deleted, required, or reworded by the terminal that owns its module or
document, and a closing audit terminal re-checks the merged tree. No migration
command, compatibility flag, or migration boundary is added. Stored records in a
superseded shape are rewritten in the terminal that removes their tolerance. The
graph is a flat task list under the epic. One edge orders two terminals that edit
the same struct, and the audit depends on every other terminal.

Source ids: `REQ-NN` are the epic's criteria. `OD-1`…`OD-4` are the four
individually decided cases in the epic's Background, in order: plain-text gate
runs, dangling dependencies, rule prose, and the criteria heading. `INV-1` is
investigation §1, `INV-2.1`…`INV-2.11` are the §2 tables, and `INV-4`…`INV-7`
are §4 to §7. `DEC-n` are the decisions below.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | The audit terminal writes `audit.md` from the investigation inventory and the merged tree. | INV Methods, INV-2 |
| REQ-02 | `superseded-test-deletion`, applied by each terminal to the tests of its own module, including removal of the module declaration of a deleted test file. | INV-2.1 to INV-2.6, INV-2.9 |
| REQ-03 | `current-absence-docs`. `origin` and `evaluation_stability` become required (DEC-2). Lifecycle timestamps, `content_format`, and `format` stay optional (DEC-4). | INV-2.1 to INV-2.3, INV-5 |
| REQ-04 | `short-id-container-match` | INV-1 claim 4, DEC-1 |
| REQ-05 | The P-only branch is deleted with no replacement check (DEC-7). | INV-2.5 |
| REQ-06 | Both timestamp scripts are deleted. Store rewrites use tooling kept outside the repository (`store-canonical-rewrite`). | INV-2.8, DEC-10 |
| REQ-07 | The `setup()` doc states its enforcement mode, and fixture names drop superseded references. | INV-2.7 |
| REQ-08 | Wording only, under `current-prose`; compaction behaviour is unchanged. | INV-1 claim 7, OD-1 |
| REQ-09 | Prose cites external edits or merge damage, and tests build the dangling state by external edit. | INV-1 claim 8, OD-2 |
| REQ-10 | Prose only, proven by an unchanged `jit validate` output. | INV-1 claim 9, OD-3 |
| REQ-11 | One heading in the standards, both standards scripts, the concept page, and the 54 stored issues. | INV-1 claim 10, OD-4 |
| REQ-12 | `store-canonical-rewrite` in the three terminals that change stored shapes, re-checked by the audit. | INV-7 |
| REQ-13 | `current-prose` in each terminal. The audit re-runs the word sweep under DEC-11's exclusions. | INV-2.11 |

## Shared architectural contracts

### `superseded-test-deletion` [plan-fixed] — Removed forms lose their tests

A test is deleted when it asserts that a superseded representation loads,
resolves, or round-trips, or that a removed form (command, route, flag, binding
form, address form, response key) fails or is absent. This holds whether the form
fails through a dedicated branch or a generic path (owner ruling, DEC-5). When
such a test is the sole owner of a current property, that property survives in a
test named for, and asserting, the current property (`@/inv/orthogonal-tests`).
Renaming a test without changing what it asserts is enough only when the
assertion already concerns the current property.

### `current-absence-docs` [plan-fixed] — Optional fields state current absence

Each persisted field that remains optional has rustdoc stating what its absence
means under current writers, with no mention of earlier records, field history, or
migration. A field whose absence no current writer produces is either made
required (with its records rewritten) or has its stored records rewritten so that
the remaining absences are the ones current writers produce (DEC-2, DEC-4). The
investigation's serde trap applies: removing `#[serde(default)]` from an `Option`
field does not make it required (INV-5).

### `store-canonical-rewrite` [plan-fixed] — One-off store rewrites

A stored record in a superseded shape is rewritten in the terminal that removes
its tolerance. The tooling is one-off and kept outside the repository, so no
committed script converts stored data (REQ-06). It reproduces the writer's
serialization byte for byte, so record fidelity in `jit validate` passes on every
rewritten file. Rewritten values are the ones the old decode assigned, or the ones
the event log or format detection yields. A value no source yields is a blocking
finding and is never invented. The tooling runs against the terminal's own
worktree data root while no jit process writes to it. It re-checks each file's
bytes before replacing it, writes each file atomically (temporary file, then
rename), and ends with whole-repository `jit validate`. Rewritten tracker files
land in a tracker-only commit apart from code, and that commit lands only after a
rebase onto current main, with the tooling re-run for any record added since
(DEC-12).

### `current-prose` [plan-fixed] — Prose describes current behaviour

Comments, rustdoc, test names, assertion messages, and documentation describe
current behaviour only, in the shortest form that conveys it
(`@/inv/essential-code-prose`). They cite no removed mechanism, earlier wording,
or issue history. "Legacy", "backward compatibility", and "compatibility fallback"
remain only where they name a current, documented concept, such as the project's
no-backward-compatibility policy or a third-party package name.

### `short-id-container-match` [plan-fixed] — Exact short-id container labels

A `container-from-label` value resolves only when it equals the
`SHORT_ID_LENGTH`-character short id of exactly one issue. One named predicate
beside `IssueIdPrefix` (`crates/jit/src/domain/identity.rs`) decides the match,
and the pure graph evaluator calls it (`@/inv/convention-convergence`). A full id,
or a prefix of any other length, yields the same unresolvable-label finding as a
value matching nothing. A short id that two issues share stays ambiguous (DEC-1).

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| issue-record-absence-meanings | Issue and document-reference records state the current meaning of each absent field | task | Issue records keep no superseded-shape tests, and each optional field's rustdoc gives its current absence meaning | superseded-test-deletion, current-absence-docs, store-canonical-rewrite, current-prose | REQ-02, REQ-03, REQ-11, REQ-12, REQ-13, INV-2.1, INV-2.2, INV-7, DEC-3, DEC-4, DEC-12 | touches 3, uncertain | — | — |
| gate-run-required-fields | Gate-run records require their verdict origin and evaluation stability on load | task | origin and evaluation_stability are required on load, the fidelity exemption is gone, and stored runs are canonical | superseded-test-deletion, current-absence-docs, store-canonical-rewrite | REQ-02, REQ-03, REQ-12, INV-2.3, INV-4, INV-5, INV-7, DEC-2, DEC-12 | touches 5 | — | — |
| unstructured-gate-run-wording | Gate runs without structured findings are described as a supported shape | task | Plain-text gate runs read as a current shape in code, rustdoc, prompts, and guides, with behaviour unchanged | current-prose | REQ-08, REQ-13, OD-1, INV-2.3 | touches 7 | — | gate-run-required-fields |
| container-label-short-id | Container-indirection labels resolve by exact short id | task | A container label resolves only when it equals one issue's short id, through a named domain predicate | superseded-test-deletion, short-id-container-match, current-prose | REQ-02, REQ-04, REQ-13, INV-2.4, INV-6, DEC-1 | touches 4 | — | — |
| template-bracket-branch-removal | Template application names no bracket shape from earlier versions | task | Template application keeps no planning-only bracket branch, and its prose names no superseded path | superseded-test-deletion, current-prose | REQ-02, REQ-05, REQ-13, INV-2.5, INV-2.8, DEC-7 | touches 6 | — | — |
| removed-surface-guards | Removed command surfaces leave no stub, hint branch, or absence test | task | The divergence stub, the tagged selector branch, and tests asserting removed surfaces fail are deleted | superseded-test-deletion | REQ-02, REQ-13, INV-2.6, DEC-5, DEC-8 | touches 13 | — | — |
| item-address-guard-tests | Item-address and binding tests assert current forms only | task | Tests of superseded binding or address forms are deleted, and item-module prose states the current design | superseded-test-deletion, current-prose | REQ-02, REQ-13, INV-2.4, DEC-5, DEC-6 | touches 4 | — | — |
| rule-prose-current | Rule declarations and default rules describe what each rule does today | task | Rule and validation prose states each rule's current behaviour, with validation output unchanged | superseded-test-deletion, current-prose | REQ-10, REQ-13, OD-3, INV-1, INV-2.4, DEC-5 | touches 6 | — | — |
| dangling-dependency-fixture-prose | Dangling dependencies and test fixtures are documented by current behaviour | task | Dangling-edge prose cites external edits, its tests build the state by external edit, and fixture wording states purpose | current-prose | REQ-07, REQ-09, REQ-13, OD-2, INV-1, INV-2.6, INV-2.7, DEC-9 | touches 12 | — | — |
| single-criteria-heading | Success Criteria is the only criteria heading | task | Content standards, standards scripts, concept docs, and stored issues use only the Success Criteria heading | store-canonical-rewrite, current-prose | REQ-11, REQ-12, REQ-13, OD-4, INV-1, INV-2.8, INV-2.9, INV-7, DEC-12 | touches 7 | — | — |
| scripts-docs-sweep | Data-conversion scripts and superseded documentation leave the live tree | task | Timestamp scripts and the claims-move procedure are deleted while remaining docs describe current behaviour | superseded-test-deletion, current-prose | REQ-06, REQ-13, INV-2.8, INV-2.9, INV-2.11, DEC-5, DEC-10 | touches 20, uncertain | — | — |
| cutover-audit | Canonical-cutover audit records each site's final disposition | task | An audit document lists each superseded-representation site with its disposition, methods, and remaining word occurrences | superseded-test-deletion, current-absence-docs, store-canonical-rewrite, current-prose, short-id-container-match | REQ-01, REQ-12, REQ-13, INV-1, INV-2.10, INV-2.11, DEC-11 | creates 1 | — | issue-record-absence-meanings, unstructured-gate-run-wording, container-label-short-id, template-bracket-branch-removal, removed-surface-guards, item-address-guard-tests, rule-prose-current, dangling-dependency-fixture-prose, single-criteria-heading, scripts-docs-sweep |

```mermaid
flowchart LR
    N0["issue-record-absence-meanings: Issue and document-reference records state the current meaning of each absent field"]
    N1["gate-run-required-fields: Gate-run records require their verdict origin and evaluation stability on load"]
    N2["unstructured-gate-run-wording: Gate runs without structured findings are described as a supported shape"]
    N3["container-label-short-id: Container-indirection labels resolve by exact short id"]
    N4["template-bracket-branch-removal: Template application names no bracket shape from earlier versions"]
    N5["removed-surface-guards: Removed command surfaces leave no stub, hint branch, or absence test"]
    N6["item-address-guard-tests: Item-address and binding tests assert current forms only"]
    N7["rule-prose-current: Rule declarations and default rules describe what each rule does today"]
    N8["dangling-dependency-fixture-prose: Dangling dependencies and test fixtures are documented by current behaviour"]
    N9["single-criteria-heading: Success Criteria is the only criteria heading"]
    N10["scripts-docs-sweep: Data-conversion scripts and superseded documentation leave the live tree"]
    N11["cutover-audit: Canonical-cutover audit records each site's final disposition"]
    N1 --> N2
    N0 --> N11
    N2 --> N11
    N3 --> N11
    N4 --> N11
    N5 --> N11
    N6 --> N11
    N7 --> N11
    N8 --> N11
    N9 --> N11
    N10 --> N11
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| DEC-1: container-label form (inv N1) | Chosen: exact 8-character short-id equality through one named predicate. Full ids and other prefix lengths report the unresolvable finding. The ambiguous-prefix test is rewritten or deleted, and the short-id collision test stays. Rejected: rejecting only the 36-character form, which special-cases the superseded form. |
| DEC-2: gate-run fields (N2) | Chosen: `origin` and `evaluation_stability` become required, the record-fidelity earlier-schema exemption and its test are deleted, and stored runs are rewritten to canonical bytes, with the former default written explicitly and `tree_dirty` dropped. Rejected: ruling a current meaning for their absence, which no writer produces. |
| DEC-3: unknown keys (N3) | Ignoring unknown keys on read (`IssueWire`, `GateRunResult`) is cross-version behaviour and out of scope. Only prose that justifies it by old records changes. |
| DEC-4: lifecycle timestamps and formats (N4) | The three timestamps stay optional. The worker verifies which absences current writers produce. A record no current writer produces, such as `0ab468ba`, is rewritten from the event log. `.md` references without `format` take the detected format. `content_format` absence means the configured default; `format` absence means no adapter recognised the file. |
| DEC-5: negative guards (N5) | Owner ruling: every test asserting that a removed form fails or is absent is deleted, and a current property it solely owns survives under a current name (`superseded-test-deletion`). This covers the projection test's removed metadata-form assertions, the cutover test's retired profile-error terms, and the policy-phrase `forbid` entries that exist only to keep a removed rule or form out of the docs. |
| DEC-6: item repair hint (N6) | The repair hint for `@/issue/<ref>/<self-id>` is current error help. Concurrent epic a03fc676 owns it; it and its tests stay. |
| DEC-7: P-only bracket (N7) | The branch and its test are deleted, and no replacement check is added. A planning-typed dependency takes the generic upstream move. The resulting second planning node is accepted. |
| DEC-8: hidden stubs (N8) | The `--divergence` stub and `TaggedSelector` are deleted with their tests. Only the error text for those inputs changes. |
| DEC-9: dual input forms (N9) | The declared positional-or-flag forms stay, and only the word "legacy" changes. |
| DEC-10: claims-move procedure (N10) | **Pending steward ruling** on the conflict with charter D-30. Assumed: delete the procedure and amend D-30. This lives in the docs-sweep terminal alone, and its Notes give the alternative criterion, so a different ruling changes only that terminal. |
| DEC-11: archived documents (N11) | The tracker store (`.jit/issues` descriptions, `.jit/docs`, `.jit/gate-runs`, `.jit/events.jsonl`), `dev/unowned/archive`, and `dev/benchmarks` raw logs count as archived documents for REQ-13. REQ-11 still rewrites the 54 stored `## Acceptance Criteria` headings. |
| DEC-12: store rewrite tooling | Rewrites use one-off tooling outside the repository that reproduces the writer's serialization. It runs on the terminal's own worktree data root with no concurrent jit writer, re-checks bytes before each replacement, writes atomically, and ends with whole-repository validation. Its tracker-only commit lands after a rebase onto current main, with the tooling re-run for records added since (`store-canonical-rewrite`). |
| Decomposition | The lead's twelve-terminal shape is kept. Each terminal is one module family or document set that one worker delivers in one cycle. The gate-run wording terminal depends on the gate-run fields terminal because both edit `GateRunResult` in `domain/types.rs`. The audit's dependency on the gate-run fields terminal is implied through that edge, which keeps the graph reduced. |
| Gates beyond the defaults | The three store-rewriting terminals and the audit also carry `repo-validate`, because REQ-12 requires whole-repository validation after each rewrite. The criteria-heading terminal carries no `cargo-ci` (no Rust changes) and carries both standards self-test gates, because it edits both standards scripts. The docs-sweep terminal carries `npm-ci` for its web UI comment. |
| Rebase risk with epic a03fc676 | That epic edits `cli.rs`, `output.rs`, `commands/gate_check.rs`, `commands/item.rs`, `commands/template.rs`, the dependency commands, and `docs/reference/cli-commands.md`. The affected terminals (gate-run wording, template branch, removed surfaces, item guards, dangling dependencies) state this in their Notes. Edits here are deletions and wording, so conflicts are textual. |
| Adopter stores | Requiring the gate-run fields and dropping the fidelity exemption makes any store holding older runs fail to load. This is accepted under `@/inv/canonical-cutover`; no migration is shipped. |
| Underivable store values | If a record lacks a value that no current writer omits and its event log holds none, the terminal stops and escalates instead of inventing one (`store-canonical-rewrite`). |
| Footprint overlaps | `domain/types.rs`, `docs/reference/storage-format.md`, `validation/graph.rs`, `docs/concepts/core-model.md`, `dev/TESTING.md`, and `.jit/issues` are shared by terminals that edit disjoint parts. Only the `GateRunResult` overlap is ordered. |

## Investigation sources

- [Investigation](investigation.md): methods, claim classification, the site
  inventory with dispositions, prior art, consumers, primitives, invariants, and
  store counts.
