# Plan: Share one tracker store kept in its own Git repository across checkouts (e6a31644)

> Planning node: 94bef7ec. Authoritative graph:
> [breakdown.json](breakdown.json).

## Outcome and criterion approach

The layout is derived from Git facts the layout probe already gathers (`separate-store-layout`, `primary-store-discovery`). The engine needs no new setting and no environment variable. It classifies a store repository as a store outside every checkout, reusing that class's tested semantics (`@/charter/D-18`, `@/inv/one-computation`). Skills take the store and code root from a Git-free `jit worktree info` (`worktree-roots-surface`, `script-store-location`), and their documents use base-relative paths (`skill-relative-paths`). Line citations refer to `ea266ed84`, the investigation's commit.

| Criterion | Approach | Evidence / open gap |
|---|---|---|
| REQ-01 | Primary checkout: classify the store repository and derive the code root from the invocation (`store-repository-layout`). Linked worktree: discovery fallback through the common directory (`linked-worktree-store-discovery`). | Investigation claim 1, E1, E3 |
| REQ-02 | Checker directory from the invocation; refusal before execution (`checkout-mismatch-refusal`). | Claim 2, E6, E7 |
| REQ-03 | `worktree-roots-surface`. | Claim 2, E5 |
| REQ-04 | The relocated-store class keeps identity in each code checkout's Git directory and enumerates code checkouts (`separate-store-layout`). | Claim 3, E4 |
| REQ-05 | Follows from store resolution plus the code checkout head; proven from both checkouts. | Claim 4, E8 |
| REQ-06 | `landing-store-commit`. | Claim 7 |
| REQ-07 | `pending-document-link` (DEC-08). | Claim 6 |
| REQ-08 | Root split in both standards scripts. | Claim 8 |
| REQ-09 | Landing, standards and manifest tool take the store from jit through a surface that works outside Git; the remaining scripts already do, or touch no tracker files. | §3.5 |
| REQ-10 | `skill-relative-paths`. | Claim 9, §3.4 |
| REQ-11 | New how-to citing the storage-format reference. | Claim 12, §3.7 |
| REQ-12 | Charter D-28 (DEC-03); the citation is the lead's label step after D-28 exists (DEC-12). | — |

## Shared architectural contracts

### `separate-store-layout` [plan-fixed] — Store repository resolved as a relocated store

A data root that is the top level of its own Git checkout is classified as a store outside every checkout. The store's own repository is ignored. The relocated checkout is the Git checkout containing the invocation directory (`RepositoryInvocation.current_dir`, `bootstrap.rs:24`), probed through the shared `LayoutContext` (`@/charter/D-21`). The class's existing semantics (`worktree_paths.rs:165-195`) then fix every consumer:

| Consumer | Result in this layout |
|---|---|
| `git_repository`, `git()` | false, `None`: the engine reads no store history |
| `common_dir`, `shared_jit` | the code repository's, so leases live in the code repository |
| `jit hooks install` (`dispatch/hooks.rs:7-11`) | refuses with `RequiresGit`, as for every store outside every checkout (DEC-15) |
| identity file (`worktree_identity.rs:195-205`) | `<code checkout git dir>/jit/worktree.json`, one per checkout |
| `holds_linked_store()` (`worktree_paths.rs:255`) and write stance (`bootstrap.rs:311-318`) | false: the shared store belongs to no linked checkout, so no checkout is refused |
| `is_worktree()`, `checkout_top_level()` (`:378-387`) | the code checkout's |
| `worktree info` `root_path`, `branch`, `is_main_worktree` (`commands/worktree.rs:151-158`) | the invoking code checkout, its branch, and whether it is the code repository's primary |
| `primary_data_root()` (`:427-436`), read fallback (`json.rs:806`, `:885`, `:1118`), store divergence | `None`: the shared store is the only store |
| `write_checkout()` enumeration: `worktree list` (`commands/worktree.rs:218-233`), lease validation (`validate.rs:1627`, `:1696-1714`) | the code repository's checkouts, each projected through `for_worktree_root` to its own identity |
| gate-registry guard (`commands/worktree.rs:108-126`) | skipped, as for every store with no `git()` |

Code root precedence is `JIT_WORKTREE_ROOT`, then `[worktree].root`, then the derived root: the relocated checkout's top level. An invocation in no checkout other than the store is a typed error naming both paths. The in-repository layout is unchanged. The non-Git external store has one change: a code root found inside a Git checkout becomes that checkout's top level (ba7aa27a REQ-05).

### `primary-store-discovery` [plan-fixed] — Linked worktree reaches the mounted store

Lexical discovery (`discovery.rs:52-63`, `:91-104`) is unchanged until it stops at a `.git` boundary without a store. Only then does one probe of that checkout, through the layout probe cache, ask for its common directory. When the common directory is named `.git`, its parent's `.jit` is selected only if that `.jit` holds a store, or a pending redo record in recovery, and is the top level of its own Git repository. An in-repository `.jit` in the primary is never selected (DEC-10). A failed probe leaves today's `REPOSITORY_NOT_FOUND`. The server runs no discovery (`crates/server/src/lib.rs:89-97`). `jit serve` hands it the store the CLI resolved (`commands/serve.rs:582`, `:626`), and the standalone binary keeps its explicit `--data-dir` (DEC-14).

### `worktree-roots-surface` [implementation-produced] — Git-free roots in `jit worktree info`

`jit worktree info` reports `data_root` and `code_root` in every repository, including one outside Git and one with no commit. There the Git-dependent fields (`worktree_id`, `branch`, `root_path`, `is_main_worktree`, `common_dir`) are null. `--field data_root` and `--field code_root` print bare paths. Existing fields keep their meaning wherever Git is available (DEC-06, DEC-13). Producer: `worktree-info-roots`.

### `checkout-mismatch-refusal` [plan-fixed] — Gate invocation from another checkout

Before any checker starts, gate evaluation compares the top level of the checkout containing the invocation directory with the code root's checkout top level. If they differ, it fails with a typed error naming both paths and records nothing. An invocation directory outside every checkout is not refused. Checker directories come from the invocation, never `std::env::current_dir()` (`gate_check.rs:1034-1036`).

### `pending-document-link` [plan-fixed] — Unresolved links where the store is not versioned with the code

An unpinned reference unresolved in both the working tree and `HEAD` is a warning finding naming the issue and path, in any issue state, exactly when the layout records a relocated worktree checkout (`WorktreePaths::checkout_git_dir()` is `Some`, `worktree_paths.rs:355-367`). The predicate is true in the separate-store layout, by `separate-store-layout`, and for a store outside every checkout invoked from a Git checkout. It is false for an in-repository store with or without Git, and for a `JIT_DATA_DIR` store invoked from outside every Git checkout. Where it is false, the reference fails as today. Pinned references are unchanged everywhere. The verdict reads the layout already computed and adds no Git reads (DEC-08).

### `landing-store-commit` [plan-fixed] — Landing in each layout

Inside the existing `jit worktree exec` body, `land.sh` reads the data root from `jit worktree info` and classifies it:

- Inside the code checkout: today's sync commit of `.jit`, then the merge.
- Top level of its own repository: `git -C <store>` stages every pending change except the machine-local list and commits it with the neutral sync message before the merge. Nothing is committed when nothing is pending, and nothing under `.jit` is committed in the code repository.
- Anywhere else: refused, naming the data root.

One machine-local list serves both layouts: `.*.lock`, `tmp/`, `worktree.json`, `server.log`, `server.pid.json`. The `JIT_DATA_DIR` refusal goes. A conflict aborts the merge and keeps the store commit, as the in-repository sync commit is kept (aeafc378).

### `script-store-location` [plan-fixed] — Skill scripts locate the store through jit

A skill script that calls jit or reads tracker files takes the store from `jit worktree info --field data_root`, and the code root from `--field code_root` when it needs one (`worktree-roots-surface`). Both work outside Git and before the first commit. The existing pattern is `dispatch-worker-worktree.sh:76`. Only fixtures that build their own repositories name `<checkout>/.jit`.

### `skill-relative-paths` [plan-fixed] — Base-relative skill paths

Skill documents name their own files relative to the skill's base directory (`scripts/land.sh`) and a sibling skill's files as `../<skill>/...`. Each `SKILL.md` states this once. Gate commands in `.jit/gates.toml` and profile install paths stay repository policy (DEC-09).

## Generated decomposition overview

<!-- jit:breakdown-overview:begin -->
| Key | Title | Type | Outcome | Contracts | Sources | Footprint | Landing | Depends on |
|---|---|---|---|---|---|---|---|---|
| store-repository-layout | A store kept in its own Git repository resolves as a relocated store | task | A store that is its own Git repository resolves like a relocated store, with the invoking checkout supplying code facts. | separate-store-layout | REQ-01, REQ-04, DEC-01, DEC-05, DEC-06, DEC-11 | touches 11 | — | — |
| worktree-info-roots | Worktree information reports the data root and code root without Git | task | Worktree information reports data root and code root outside Git and before the first commit. | worktree-roots-surface | REQ-03, REQ-09, DEC-06, DEC-13 | touches 7 | — | — |
| linked-worktree-store-discovery | A linked worktree without a store finds the store its primary checkout mounts | task | A linked worktree without .jit reaches the primary checkout's store repository through one cached Git probe. | primary-store-discovery, separate-store-layout | REQ-01, REQ-04, DEC-01, DEC-05, DEC-10, DEC-14 | touches 10 | — | store-repository-layout |
| gate-checkout-evidence | Gate checkers run in the invoking checkout and record its branch and commit | task | Checkers run in the invoking checkout, mismatched invocations are refused, and runs record the invoking branch and commit. | checkout-mismatch-refusal, separate-store-layout | REQ-02, REQ-05, DEC-01 | touches 9 | — | linked-worktree-store-discovery |
| pending-document-links | Unresolved document links warn when the store is not versioned with the code | task | Unresolved unpinned document links warn when the store is not versioned with the code, and fail otherwise. | pending-document-link, separate-store-layout | REQ-07, DEC-08 | touches 7 | — | store-repository-layout |
| store-resolution | Every checkout resolves one shared store with its own code root | story | The engine resolves one shared store repository from every checkout, each keeping its own code root. | — | REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-07, REQ-09 | — | — | gate-checkout-evidence, pending-document-links, worktree-info-roots |
| landing-store-commit | Landing commits a separate store's pending state as one neutral store commit | task | Landing makes one neutral store commit in the separate-store layout and none in the code repository. | landing-store-commit, script-store-location, worktree-roots-surface | REQ-06, REQ-09, DEC-02, DEC-07 | touches 3 | — | store-repository-layout, worktree-info-roots |
| standards-scripts-split-roots | Standards scan and fix take the code root and the store separately | task | The standards scripts read the store and the code root separately and run from a linked worktree without .jit. | script-store-location, worktree-roots-surface | REQ-08, REQ-09 | touches 4 | — | linked-worktree-store-discovery, worktree-info-roots |
| skill-paths-portable | Skill documents and scripts resolve paths wherever the skill is installed | task | Skill documents use base-relative script paths, and the manifest tool takes its configuration from the store jit resolves. | skill-relative-paths, script-store-location, worktree-roots-surface | REQ-09, REQ-10, DEC-09 | touches 20 | — | landing-store-commit, standards-scripts-split-roots |
| skill-portability | Bundled skills work in the separate-store layout and from any install location | story | The bundled skills work against a separate store and from any install location. | — | REQ-06, REQ-08, REQ-09, REQ-10 | — | — | skill-paths-portable |
| separate-store-charter-decision | Charter records the separate-store layout as its own storage decision | task | Charter decision D-28 records the separate-store layout and its landing-commit history. | — | REQ-12, DEC-02, DEC-03, DEC-12 | touches 2 | — | — |
| separate-store-guide | Adopter guide for a tracker store kept in its own Git repository | task | Adopters can mount, use, commit and gate a separate tracker store from one how-to guide. | separate-store-layout, landing-store-commit | REQ-11, DEC-04, DEC-15 | creates 1, touches 4 | — | gate-checkout-evidence, landing-store-commit, separate-store-charter-decision |
| adopter-guidance | Charter and adopter documentation describe the separate-store layout | story | The layout is recorded in the charter and documented for adopters. | — | REQ-11, REQ-12 | — | — | separate-store-guide |

```mermaid
flowchart LR
    N0["store-repository-layout: A store kept in its own Git repository resolves as a relocated store"]
    N1["worktree-info-roots: Worktree information reports the data root and code root without Git"]
    N2["linked-worktree-store-discovery: A linked worktree without a store finds the store its primary checkout mounts"]
    N3["gate-checkout-evidence: Gate checkers run in the invoking checkout and record its branch and commit"]
    N4["pending-document-links: Unresolved document links warn when the store is not versioned with the code"]
    N5["store-resolution: Every checkout resolves one shared store with its own code root"]
    N6["landing-store-commit: Landing commits a separate store's pending state as one neutral store commit"]
    N7["standards-scripts-split-roots: Standards scan and fix take the code root and the store separately"]
    N8["skill-paths-portable: Skill documents and scripts resolve paths wherever the skill is installed"]
    N9["skill-portability: Bundled skills work in the separate-store layout and from any install location"]
    N10["separate-store-charter-decision: Charter records the separate-store layout as its own storage decision"]
    N11["separate-store-guide: Adopter guide for a tracker store kept in its own Git repository"]
    N12["adopter-guidance: Charter and adopter documentation describe the separate-store layout"]
    N0 --> N2
    N2 --> N3
    N0 --> N4
    N3 --> N5
    N4 --> N5
    N1 --> N5
    N0 --> N6
    N1 --> N6
    N2 --> N7
    N1 --> N7
    N6 --> N8
    N7 --> N8
    N8 --> N9
    N3 --> N11
    N6 --> N11
    N10 --> N11
    N11 --> N12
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
| DEC-06 `worktree info` (lead) | Existing fields keep their 5046408a meaning: they name the coordination checkout. In this layout, as for every relocated store, that is the invoking code checkout (`separate-store-layout`). `code_root` is added. |
| DEC-07 ea1745ee (lead) | No dependency. The landing script excludes machine-local files itself, and machine-local files stay untracked noise in the store's status until ea1745ee lands. |
| DEC-08 REQ-07 mechanism (owner) | Chosen: (f), a warning whenever the store is not versioned with the code (`pending-document-link`). It covers every window: a document on an unlanded branch, a done issue whose branch has not landed, and a worktree branched before the document landed. It leaves the in-repository layout unchanged. Lasting cost: in shared-store layouts, a mistyped or deleted link never fails validation. Mitigation: each one is a named warning in validation output and JSON, so a gate or rule can act on it. Rejected: (c), a warning only for unfinished issues, which misses done-but-unlanded issues and documents that landed after a worktree branched, and makes a mistyped link on an unfinished in-repository issue only a warning. (a′) `jit doc add` records the commit at which the document exists: a living document then reads stale content until re-pinned, and an untracked document has no commit at add time. (b) resolving through any local branch redefines unpinned references and adds reads that scale with branch count (`@/inv/history-independent-cost`). |
| DEC-09 Skill paths (lead) | Base-relative paths; this repository's gate commands unchanged. |
| DEC-10 Discovery scope (lead) | The fallback accepts only a store repository. A linked worktree with no `.jit` in the in-repository layout must not write into the primary's branch copy. |
| DEC-11 Coordination root (lead) | Leases and identity use the code repository's Git directories, as for every relocated store (`separate-store-layout`). The store repository is Git data jit does not read. Rejected: classifying the store repository as the data checkout, with coordination under its common directory. That makes every code checkout, primary included, a linked store holder, so the default write stance refuses every mutation. It makes worktree listing and lease validation enumerate the store repository's worktrees, so each code-checkout lease reads as belonging to a worktree that no longer exists. And it points the primary-store fallback at the store itself. |
| DEC-15 Hooks (lead) | In this layout `jit hooks install` refuses, so no jit hook guards the store's commits. The shipped hook guards tracker paths in code-repository commits, and here the code repository holds none. No engine work; the adopter guide states it in one line. |
| DEC-13 Roots surface (lead) | `jit worktree info` becomes Git-optional for its root fields (`worktree-roots-surface`). Rejected: a new command, because an existing surface already reports `data_root` (`@/charter/D-18`). |
| DEC-14 Server launch (lead) | `jit serve` is the covered launch path. The standalone binary keeps its explicit `--data-dir` (default `./.jit`), because the server owns no discovery. |
| Parallel edits | `store-repository-layout` precedes discovery, gate and document-link work, which orders `bootstrap.rs`, `validate.rs` and the first edits of `storage-format.md`. Pairs still parallel: `gate-checkout-evidence` ∥ `pending-document-links` on `external_data_root_tests.rs` (separate test functions) and `CHANGELOG.md`; `worktree-info-roots` ∥ the other engine tasks on `CHANGELOG.md` only. The task that lands second rebases. `skill-paths-portable` runs after both script tasks because it edits their headers. |
| External overlap | f14fe734 changes `bootstrap.rs` path normalisation, and f368ce3d REQ-05 touches link classification. No edge; the task that lands second rebases. |

## Investigation sources

- [Investigation](investigation.md): observations E1–E9, claims, consumer inventories (§3), primitives (§4) and invariants (§6).
