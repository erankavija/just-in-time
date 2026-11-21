# Plan: Take engine vocabulary and test switches only from declarations and caller inputs (f368ce3d)

> **Diátaxis Type:** Reference

> Planning node: 3204f6a5. Authoritative graph:
> [breakdown.json](breakdown.json). Facts verified at `ecf4712cb`.

## Outcome and criterion approach

Every instance the [investigation](investigation.md) classifies as
valid-and-open is rebound to a declaration or deleted (`@/charter/D-18`). The
graph is a flat task list under the epic: eight terminals in disjoint consumer
families with no edge among them. Six are settled. The two branch-comparison
terminals form a separate section that follows a69e3988 and is drafted for
deletion pending the owner ruling in D2.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | Union of the per-site terminals and sweep item S2. The link-validator path list (C5) is deleted by a69e3988 (D4). S1, S4 and C22 are exempt (D5). | Investigation §1, §3.1 |
| REQ-02 | `reason-namespace-role` on the namespace declaration. | C1, C2, §3.2 |
| REQ-04 | `container-criteria-token` over the existing item extraction. | C3, C4, §3.3, §4 |
| REQ-06 | The malformed-label error names no namespace (D10). | C6, §3.5 |
| REQ-07 | Fallback deleted; the pure query already returns empty for no types. | C7, §3.6 |
| REQ-08 | `strategic-cluster-selection`. | C8, §3.7 |
| REQ-10 | Already met (C11, C14, C16, §3.10); the drift-check terminal carries the standing property (D6). | §1 REQ-10 |
| REQ-11 | `branch-comparison-removal`. | C13, C17-C20, §3.9 |
| REQ-12 | The prose leaves with the code it describes. | §1 REQ-12 |
| REQ-13 | Each rebinding terminal owns its differing-declaration and none-declared tests (D8). Deleted sites have nothing to test. | §1 REQ-13 |

## Shared architectural contracts

### `reason-namespace-role` [plan-fixed] — Rejection-reason namespace role

`[namespaces.<ns>] role = "rejection-reason"`: an optional field on
`NamespaceConfig` (`config.rs`), carried to `LabelNamespace`
(`domain/types.rs`). The role vocabulary is one semantic type with the single
wire token `rejection-reason` (`@/inv/semantic-types`). `issue reject --reason`
writes `<ns>:<reason>` for the unique declaring namespace, resolved from the
captured declarations the rejection is written against
(`@/inv/derived-state-coherence`). Zero declaring namespaces: error naming the
missing declaration. Two or more: error naming each. Both write nothing.
Declared by the `jit-default` profile's `resolution` entry and by this
repository's `.jit/config.toml`.

### `container-criteria-token` [plan-fixed] — `{container.criteria}` expansion

`{container.criteria}` replaces `{container.hard_criteria}` with no alias. It
expands to the container's addressable items, extracted through
`domain/item.rs`, of every item kind with `scope = "issue"` and a non-empty
`markers` list. Each kind is scanned in its declared `section`; an item is
kept when it carries one of that kind's markers, and a marked line with no
id-pattern match is prose. Items render as their source text, one per line, in
description order. No such kind declared: empty string.

### `strategic-cluster-selection` [plan-fixed] — Web cluster container

The primary cluster container type is the served strategic type
(`GET /config/hierarchy` → `strategic_types`) with the greatest served level
among types present in the graph. The sub-cluster level is the next greater
level in the served level map. No strategic type served, or none present: no
clustering.

### `branch-comparison-removal` [plan-fixed] — No product branch comparison

The product performs no branch comparison and holds no base-branch name.
a69e3988 removes the gate-registry guard with the gate definition commands;
this epic removes `validate --branch-drift` and the shipped pre-commit hook
with `jit hooks install`. `GitCheckout::compare_with_base` goes with its last
caller. No configuration key is added.

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| reject-reason-declared-namespace | Record rejection reasons under the namespace declared for that role | task | issue reject --reason records under the declared rejection-reason namespace and refuses when none is declared | reason-namespace-role | REQ-01, REQ-02, REQ-13, C1, C2, D1 | touches 18, uncertain | — | — |
| container-criteria-token | Expand the container criteria token from declared item-kind markers | task | {container.criteria} expands declared-marker items of the container; the hard_criteria token is gone | container-criteria-token | REQ-01, REQ-04, REQ-13, C3, C4, D3 | touches 6, uncertain | — | — |
| label-error-without-namespace-guess | Report a malformed label without guessing a namespace | task | A malformed label error states the namespace:value form and names no namespace | — | REQ-01, REQ-06, REQ-13, C6, D10 | touches 2 | — | — |
| strategic-filter-declared-types | Answer the strategic filter from declared strategic types alone | task | issue list --strategic returns declared strategic types only, empty when none is declared | — | REQ-01, REQ-07, REQ-13, C7 | touches 5 | — | — |
| web-cluster-declared-strategic-types | Cluster the web graph on the declared strategic types | task | The web graph clusters on the served strategic types with no level literal | strategic-cluster-selection | REQ-01, REQ-08, REQ-13, C8, C9, D7 | touches 10 | — | — |
| init-identity-unborn-head | Record no worktree identity on an unborn branch instead of a fabricated main | task | Init records no worktree identity on an unborn branch rather than the literal main | — | REQ-01, S2, D5 | touches 3, uncertain | — | — |
| remove-branch-drift-check | Remove the branch-drift check that compares against a hardcoded base | task | validate has no branch-drift check and no production source names a base branch | branch-comparison-removal | REQ-01, REQ-10, REQ-11, REQ-12, C11, C12, C13, C14, C15, C16, C17, C18, C19, C21, D2, D6 | touches 14 | — | — |
| remove-pre-commit-hook | Remove the shipped pre-commit hook and its install command | task | The product ships no pre-commit hook and no hooks command; the charter records the retirement | branch-comparison-removal | REQ-01, REQ-11, REQ-12, C20, S7, D2 | touches 11, uncertain | — | — |

```mermaid
flowchart LR
    N0["reject-reason-declared-namespace: Record rejection reasons under the namespace declared for that role"]
    N1["container-criteria-token: Expand the container criteria token from declared item-kind markers"]
    N2["label-error-without-namespace-guess: Report a malformed label without guessing a namespace"]
    N3["strategic-filter-declared-types: Answer the strategic filter from declared strategic types alone"]
    N4["web-cluster-declared-strategic-types: Cluster the web graph on the declared strategic types"]
    N5["init-identity-unborn-head: Record no worktree identity on an unborn branch instead of a fabricated main"]
    N6["remove-branch-drift-check: Remove the branch-drift check that compares against a hardcoded base"]
    N7["remove-pre-commit-hook: Remove the shipped pre-commit hook and its install command"]
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| D1 reason namespace (REQ-02) | Chosen: `role` field on the namespace declaration, carried by existing profile namespace entries. Rejected: a separate binding table (new profile target, more mechanism, `@/charter/D-18`); deleting `--reason` (contradicts REQ-02). |
| D2 branch comparisons (REQ-11, REQ-12) | Drafted, pending the owner: delete both remaining comparisons, as REQ-11's last sentence permits. The drift check wraps `git merge-base --is-ancestor`, and the hook's only function is the comparison, so the hook and `jit hooks install` go, which amends `@/charter/D-24` and needs a `@/charter/D-9` capability judgement. Steward direction 2026-11-21: draft for deletion, separated from the six settled terminals. Alternative if the owner keeps a surface: `[worktree] base_branch` read by drift and, through a new `jit config get` leaf, by the hook; the `branch-comparison-removal` contract and its two terminals are then replaced and plan review reruns. |
| D3 token name (REQ-04) | Steward ruling 2026-11-21: `{container.criteria}`, no alias; REQ-04 amended. |
| D4 permanent links (former REQ-05) | Steward ruling 2026-11-21: REQ-05 removed. `permanent_paths` no longer exists (C24) and a69e3988 deletes link permanence with its path list; no terminal here. |
| D5 sweep (REQ-01) | In scope: S2 (init records no identity on an unborn `HEAD`). S7 leaves with the hook. Done: S3, S5, S6. Exempt: S1 (a document label is outside REQ-01's categories), S4 (illustrative help prose; the reject help changes with REQ-02), C22 mechanism vocabulary. |
| D6 REQ-10 | Already met. The drift-check terminal carries a standing criterion that no production source reads an environment variable as a test switch. |
| D7 web cluster (REQ-08) | Chosen: served `strategic_types`. Rejected: the served per-node `cluster`, which names the topmost container and would collapse a graph with one milestone into one cluster. |
| D8 REQ-13 tests | Each rebinding terminal owns its two tests (`@/inv/orthogonal-tests`); no test terminal. |
| D9 snapshot README (former REQ-09) | Steward ruling 2026-11-21: REQ-09 removed; snapshot export is deleted (C10). |
| D10 label suggestion (REQ-06) | Chosen: the error states the `namespace:value` form and names no namespace, which names only declared ones. Rejected: threading the namespace registry into filter parsing, which loads configuration before argument parsing to decorate one error (`@/charter/D-18`). |
| External dependency: a69e3988 (bba2903f, in progress) | Approved by the steward 2026-11-21. Re-homed onto `remove-branch-drift-check` and `remove-pre-commit-hook`: it deletes the guard, the gate definition commands and the last other caller of the comparison primitive, and rewrites `cli.rs`, `commands/validate.rs` and the command reference. |
| Overlap with bba2903f | a69e3988 also edits `cli.rs`, `docs/reference/cli-commands.md`, `config.rs` rustdoc and profile manifests. `reject-reason-declared-namespace`, `strategic-filter-declared-types` and `init-identity-unborn-head` touch those files and are sequenced after it or rebase onto it. |
| Overlap with 16c53cc2 | 4827ea01 and 466b103b edit `templates.rs`, `commands/template_expand.rs` and `commands/template.rs`: `container-criteria-token` follows them. 3788798d edits `commands/issue.rs` and `commands/mod.rs`: `reject-reason-declared-namespace` follows it. 93c58b0d rewrites `graph/hierarchy.rs`: the rustdoc paragraph of `web-cluster-declared-strategic-types` follows it. |
| Other overlap | cd1da611 (in progress) adds `{container.slug}` to `InterpolationContext`; `container-criteria-token` rebases onto it. |

## Investigation sources

- [Investigation](investigation.md): claim classification C1-C24, sweep S1-S7, consumer inventories §3, primitives §4 and overlaps §7 remain there; its §8 open decisions carry this table's numbering.
