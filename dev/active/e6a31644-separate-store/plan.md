# Plan: Share one tracker store kept in its own Git repository across checkouts (e6a31644)

> Planning node: 94bef7ec. Authoritative graph:
> [breakdown.json](breakdown.json).

## Outcome and criterion approach

The layout is derived from Git facts the layout probe already gathers (`separate-store-layout`, `primary-store-discovery`). The engine needs no new setting and no environment variable, and it reuses the relocated-checkout identity path built for external stores (`@/charter/D-18`, `@/inv/one-computation`). Skills take the store and code root from jit (`script-store-location`), and their documents use base-relative paths (`skill-relative-paths`). Line citations refer to `ea266ed84`, the investigation's commit.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | Primary checkout: classify the store repository and derive the code root from the invocation (`store-repository-layout`). Linked worktree: discovery fallback through the common directory (`linked-worktree-store-discovery`). | Investigation claim 1, E1, E3 |
| REQ-02 | Checker directory from the invocation; refusal before execution (`checkout-mismatch-refusal`). | Claim 2, E6, E7 |
| REQ-03 | `code-root-field`. | Claim 2, E5 |
| REQ-04 | Separate-store layout fills the relocated checkout, so identity moves to each code checkout's Git directory. | Claim 3, E4 |
| REQ-05 | Follows from store resolution plus the code checkout head; proven from both checkouts. | Claim 4, E8 |
| REQ-06 | `landing-store-commit`. | Claim 7 |
| REQ-07 | `pending-document-link` (DEC-08). | Claim 6 |
| REQ-08 | Root split in both standards scripts. | Claim 8 |
| REQ-09 | Landing, standards and manifest tool take the store from jit; the remaining scripts already do or touch no tracker files. | §3.5 |
| REQ-10 | `skill-relative-paths`. | Claim 9, §3.4 |
| REQ-11 | New how-to citing the storage-format reference. | Claim 12, §3.7 |
| REQ-12 | Charter D-28 (DEC-03); the citation is the lead's label step after D-28 exists (DEC-12). | — |

## Shared architectural contracts

### `separate-store-layout` [plan-fixed] — Store repository mounted in a code checkout

The data root is classified as a separate store when it is the top level of its own Git checkout. The data and coordination authority is the store repository: `git()`, the common directory and `shared_jit` (leases). The code root is the top level of the Git checkout that contains the invocation directory (`RepositoryInvocation.current_dir`, `bootstrap.rs:24`), recorded as the relocated worktree checkout. `identity_file`, `code_checkout()` and gate evidence therefore follow the invoking checkout (`worktree_identity.rs:195-205`, `worktree_paths.rs:355-367`). Precedence: `JIT_WORKTREE_ROOT`, then `[worktree].root`, then the derived root. An invocation in no checkout other than the store is a typed error naming both paths. The in-repository layout and the non-Git external store keep their classification. The only change to the external store is that a code root found inside a Git checkout becomes that checkout's top level (ba7aa27a REQ-05). Git is reached only through the shared `LayoutContext` probe (`@/charter/D-21`).

### `primary-store-discovery` [plan-fixed] — Linked worktree reaches the mounted store

Lexical discovery (`discovery.rs:52-63`, `:91-104`) is unchanged until it stops at a `.git` boundary without a store. Only then does one cached probe of that checkout ask for its common directory. When the common directory is named `.git`, its parent's `.jit` is selected only if that `.jit` holds a store, or a pending redo record in recovery, and is the top level of its own Git repository. An in-repository `.jit` in the primary is never selected (DEC-10). A failed probe leaves today's `REPOSITORY_NOT_FOUND`. The server uses the same entry point.

### `code-root-field` [plan-fixed] — `jit worktree info` code root

`WorktreeInfo` gains `code_root`, the resolved code root as an absolute path, selectable with `--field code_root`. Existing fields keep their meaning: they name the coordination checkout, as ruled in 5046408a (DEC-06).

### `checkout-mismatch-refusal` [plan-fixed] — Gate invocation from another checkout

Before any checker starts, gate evaluation compares the top level of the checkout containing the invocation directory with the code root's checkout top level. If they differ, it fails with a typed error naming both paths and records nothing. An invocation directory outside every checkout is not refused. Checker directories come from the invocation, never `std::env::current_dir()` (`gate_check.rs:1034-1036`).

### `pending-document-link` [plan-fixed] — Unresolved links of unfinished issues

An unpinned reference unresolved in both the working tree and `HEAD` on an issue in backlog, ready, in progress or gated is a warning finding naming the issue and path. On done, rejected or archived issues it fails as today, and pinned references are unchanged. The verdict derives from captured issue state and adds no Git reads.

### `landing-store-commit` [plan-fixed] — Landing in each layout

Inside the existing `jit worktree exec` body, `land.sh` reads the data root from `jit worktree info` and classifies it:

- Inside the code checkout: today's sync commit of `.jit`, then the merge.
- Top level of its own repository: `git -C <store>` stages every pending change except the machine-local list and commits it with the neutral sync message before the merge. Nothing is committed when nothing is pending, and nothing under `.jit` is committed in the code repository.
- Anywhere else: refused, naming the data root.

One machine-local list serves both layouts: `.*.lock`, `tmp/`, `worktree.json`, `server.log`, `server.pid.json`. The `JIT_DATA_DIR` refusal goes. A conflict aborts the merge and keeps the store commit, as the in-repository sync commit is kept (aeafc378).

### `script-store-location` [plan-fixed] — Skill scripts locate the store through jit

A skill script that calls jit or reads tracker files takes the store from `jit worktree info --field data_root`, and the code root from `--field code_root` when it needs one. The existing pattern is `dispatch-worker-worktree.sh:76`. Only fixtures that build their own repositories name `<checkout>/.jit`.

### `skill-relative-paths` [plan-fixed] — Base-relative skill paths

Skill documents name their own files relative to the skill's base directory (`scripts/land.sh`) and a sibling skill's files as `../<skill>/...`. Each `SKILL.md` states this once. Gate commands in `.jit/gates.toml` and profile install paths stay repository policy (DEC-09).

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| store-repository-layout | A store kept in its own Git repository takes the invoking checkout as its code root | task | A store that is its own Git repository resolves with the invoking checkout as code root and a per-checkout identity. | separate-store-layout, code-root-field | REQ-01, REQ-03, REQ-04, DEC-01, DEC-05, DEC-06, DEC-11 | touches 13 | — | — |
| linked-worktree-store-discovery | A linked worktree without a store finds the store its primary checkout mounts | task | A linked worktree without .jit reaches the primary checkout's store repository through one cached Git probe. | primary-store-discovery, separate-store-layout | REQ-01, DEC-01, DEC-05, DEC-10 | touches 8 | — | store-repository-layout |
| gate-checkout-evidence | Gate checkers run in the invoking checkout and record its branch and commit | task | Checkers run in the invoking checkout, mismatched invocations are refused, and runs record the invoking branch and commit. | checkout-mismatch-refusal, separate-store-layout | REQ-02, REQ-05, DEC-01 | touches 7 | — | linked-worktree-store-discovery |
| pending-document-links | Unresolved document links of unfinished issues do not fail validation | task | Unresolved unpinned document links on unfinished issues are warnings; on finished issues they still fail. | pending-document-link | REQ-07, DEC-08 | touches 6 | — | — |
| store-resolution | Every checkout resolves one shared store with its own code root | story | The engine resolves one shared store repository from every checkout, each keeping its own code root. | — | REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-07 | — | — | gate-checkout-evidence, pending-document-links |
| landing-store-commit | Landing commits a separate store's pending state as one neutral store commit | task | Landing makes one neutral store commit in the separate-store layout and none in the code repository. | landing-store-commit, script-store-location | REQ-06, REQ-09, DEC-02, DEC-07 | touches 3 | — | store-repository-layout |
| standards-scripts-split-roots | Standards scan and fix take the code root and the store separately | task | The standards scripts read the store and the code root separately and run from a linked worktree without .jit. | script-store-location, code-root-field | REQ-08, REQ-09 | touches 4 | — | linked-worktree-store-discovery |
| skill-paths-portable | Skill documents and scripts resolve paths wherever the skill is installed | task | Skill documents use base-relative script paths, and the manifest tool takes its configuration from the store jit resolves. | skill-relative-paths, script-store-location | REQ-09, REQ-10, DEC-09 | touches 20 | — | landing-store-commit, standards-scripts-split-roots |
| skill-portability | Bundled skills work in the separate-store layout and from any install location | story | The bundled skills work against a separate store and from any install location. | — | REQ-06, REQ-08, REQ-09, REQ-10 | — | — | skill-paths-portable |
| separate-store-charter-decision | Charter records the separate-store layout as its own storage decision | task | Charter decision D-28 records the separate-store layout and its landing-commit history. | — | REQ-12, DEC-02, DEC-03, DEC-12 | touches 2 | — | — |
| separate-store-guide | Adopter guide for a tracker store kept in its own Git repository | task | Adopters can mount, use, commit and gate a separate tracker store from one how-to guide. | separate-store-layout, landing-store-commit | REQ-11, DEC-04 | creates 1, touches 4 | — | gate-checkout-evidence, landing-store-commit, separate-store-charter-decision |
| adopter-guidance | Charter and adopter documentation describe the separate-store layout | story | The layout is recorded in the charter and documented for adopters. | — | REQ-11, REQ-12 | — | — | separate-store-guide |

```mermaid
flowchart LR
    N0["store-repository-layout: A store kept in its own Git repository takes the invoking checkout as its code root"]
    N1["linked-worktree-store-discovery: A linked worktree without a store finds the store its primary checkout mounts"]
    N2["gate-checkout-evidence: Gate checkers run in the invoking checkout and record its branch and commit"]
    N3["pending-document-links: Unresolved document links of unfinished issues do not fail validation"]
    N4["store-resolution: Every checkout resolves one shared store with its own code root"]
    N5["landing-store-commit: Landing commits a separate store's pending state as one neutral store commit"]
    N6["standards-scripts-split-roots: Standards scan and fix take the code root and the store separately"]
    N7["skill-paths-portable: Skill documents and scripts resolve paths wherever the skill is installed"]
    N8["skill-portability: Bundled skills work in the separate-store layout and from any install location"]
    N9["separate-store-charter-decision: Charter records the separate-store layout as its own storage decision"]
    N10["separate-store-guide: Adopter guide for a tracker store kept in its own Git repository"]
    N11["adopter-guidance: Charter and adopter documentation describe the separate-store layout"]
    N0 --> N1
    N1 --> N2
    N2 --> N4
    N3 --> N4
    N0 --> N5
    N1 --> N6
    N5 --> N7
    N6 --> N7
    N7 --> N8
    N2 --> N10
    N5 --> N10
    N9 --> N10
    N10 --> N11
```
<!-- jit:breakdown-overview:end -->

## Material risks and owner decisions

| Risk / decision | Resolution and rationale |
|---|---|
| DEC-01 Layout (owner) | Separate-store layout supported fully; in-repository layout unchanged. |
| DEC-02 Store history (owner) | One store commit per landing, made by the landing script under the write lock. Rejected: a per-mutation engine commit and a post-mutation hook. Each costs time proportional to record count (`@/inv/history-independent-cost`) and adds a second interruptible step after atomic publication. |
| DEC-03 Charter (owner) | New D-28 beside D-1; D-1 unchanged. |
| DEC-12 D-28 citation (lead) | The manifest carries no `per:@/charter/D-28` label, because a label naming a missing item fails whole-repository validation. Once `separate-store-charter-decision` is done, the lead adds `per:@/charter/D-28` to the container and to the layout, discovery, gate, document-link, landing, standards, skill-path and guide terminals and the three stories. Rejected: writing D-28 before breakdown, which implements planned work during planning. |
| DEC-04 Scope (owner) | Event-log rotation and an engine landing hold are out of scope; the landing gate is a documented pattern. |
| DEC-05 ba7aa27a (lead) | Superseded; the lead rejects it after creation. Its code-repository setting naming the data root is replaced by derivation from the mount. Its other criteria carry over: `JIT_DATA_DIR` precedence, invoking-checkout code root, checker evidence, subdirectory top level, typed error naming the path, unchanged default layouts and storage-format reference. They land in `store-repository-layout`, `linked-worktree-store-discovery` and `gate-checkout-evidence`. |
| DEC-06 `worktree info` (lead) | Existing fields kept; `code_root` added. |
| DEC-07 ea1745ee (lead) | No dependency. The landing script excludes machine-local files itself, and machine-local files stay untracked noise in the store's status until ea1745ee lands. |
| DEC-08 REQ-07 mechanism (lead) | Chosen: option (c), a warning for unfinished issues. It is derived from state already captured, matches what an in-flight branch document means, and changes nothing in the in-repository layout, where the record and document share a branch. Rejected: (a) pinning, which leaves the criterion to author discipline; (b) resolving through any branch, which redefines unpinned references and adds reads that scale with branch count. |
| DEC-09 Skill paths (lead) | Base-relative paths; this repository's gate commands unchanged. |
| DEC-10 Discovery scope (lead) | The fallback accepts only a store repository. A linked worktree with no `.jit` in the in-repository layout must not write into the primary's branch copy. |
| DEC-11 Coordination root (lead) | Leases stay in the store repository's common directory, following the 5046408a data-authority rule. In this layout `jit hooks install` targets the store repository (investigation §3.8); no criterion covers it. |
| Parallel edits | Edges order the shared `bootstrap.rs`, `external_data_root_tests.rs` and `storage-format.md`. `pending-document-links` runs in parallel and touches only validation files and `cli-commands.md`. `skill-paths-portable` runs after both script tasks because it edits their headers. |
| External overlap | f14fe734 changes `bootstrap.rs` path normalisation, and f368ce3d REQ-05 touches link classification. No edge; the task that lands second rebases. |

## Investigation sources

- [Investigation](investigation.md): observations E1–E9, claims, consumer inventories (§3), primitives (§4) and invariants (§6).
