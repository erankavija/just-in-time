# Plan: Keep issue documents at stable paths and give each CLI capability one command (bba2903f)

> **Diátaxis Type:** Reference

The issue graph under `bba2903f` is authoritative for scope, criteria and
dependencies. This plan records the design the issues share, the owner
decisions behind it, and the risks.

## Outcome

Issue documents live at one stable path inside the data root. Issue state
alone records lifecycle, so the machinery that relocates documents is deleted.
The CLI keeps one command per capability; wrappers over shell tools, duplicate
spellings, registry editors and stand-alone checkers are removed. Users and
agents follow one rule: save a document in the issue's directory.

## Shared contracts

### Issue document directory

- Path: `<data root>/docs/<short_id>-<slug>`; `<data root>/docs/<short_id>`
  for an issue without a slug.
- One optional configuration key replaces `<data root>/docs` with another
  repository-relative root. It is the only documentation path setting.
- Resolution is a pure function of the issue record and that key. It takes the
  issue alone, creates nothing, and is unaffected by title, labels, parent or
  state.
- The engine names the directory and lists it. It never writes, moves or
  deletes anything in it.

### Slug

- Optional input to single and batch issue creation; lowercase kebab-case;
  stored on the issue record.
- Creation without a slug succeeds and its output carries a hint to supply one.

### Document listing

- One computation returns the files in the issue's directory (owned) and the
  issue's explicit references (external), each labelled. The CLI, server and
  web UI are views over it.
- An explicit reference names a path outside the issue's own directory.

### Lifecycle

- No state transition touches a document or a document reference.
- `Archived` affects default listing visibility only.

### Command surface after the epic

| Group | Commands |
|---|---|
| `issue` | `create`, `batch-create`, `search`, `show`, `status`, `list`, `update`, `delete`, `claim`, `claim-next`, `reject` |
| `query` | `available`, `blocked`, `count`, `divergence` |
| `graph` | `deps`, `rdeps`, `tree` |
| `doc` | `dir`, `list`, `add`, `remove` |
| `gate` | `add`, `evaluate`, `fail`, `status` |
| `config` | `show`, `get` |
| `worktree` | `info`, `exec`, `store-divergence` |
| unchanged | `init`, `profile`, `apply`, `dep`, `claim`, `hooks`, `item` (minus `resolve`), `project`, `version`, `status`, `validate`, `recover`, `serve` |

Rules: no alias anywhere in the command tree; no top-level duplicate of a
grouped command; `issue list` is the only listing command and carries the
filters the removed `query` forms provided; `validate` reports configuration,
invariant-binding and document-link findings; `issue status` carries the
strict gate exit code.

## Work overview

```mermaid
graph TD
    E[bba2903f epic] --> W[f8077672 remove shell wrappers]
    E --> S[5e925051 one spelling per capability]
    E --> R[a69e3988 registries and checkers]
    E --> M[47f1f24a migrate this repository's docs]
    M --> A[0efc3ea2 remove archival]
    A --> D[ed7f6f5f stable document directories]
```

| Issue | Epic criteria |
|---|---|
| `ed7f6f5f` stable document directories | REQ-01 to REQ-04, REQ-12 |
| `0efc3ea2` remove archival | REQ-05, REQ-06, REQ-12, REQ-15 |
| `f8077672` remove shell wrappers | REQ-07, REQ-12, REQ-15 |
| `5e925051` one spelling per capability | REQ-08, REQ-09, REQ-12, REQ-15 |
| `a69e3988` registries and checkers | REQ-10, REQ-11, REQ-12, REQ-15 |
| `47f1f24a` migrate this repository's docs | REQ-13, REQ-14 |

## Decisions

| # | Decision | Rejected |
|---|---|---|
| D-1 | Documents default to `<data root>/docs/`, with one override key. Docs follow the issue across checkouts and stay out of default code searches. | A declared root with no default; a fixed path with no key. |
| D-2 | The slug is stored on the issue at creation. Git does not track an empty directory, so a directory cannot carry the choice to other checkouts. | Resolving by short-id prefix on disk; recomputing from the title; deriving from the membership label. |
| D-3 | Creation without a slug succeeds and hints. | Requiring a slug; deriving one silently from the title. |
| D-4 | `doc dir` prints only. | A `--create` flag; creating on every call; a `doc create` command. |
| D-5 | Explicit references remain for external documents only. | Removing references; keeping them as the authority for owned documents. |
| D-6 | `Archived` stays as a visibility-only state. | Removing the state in this epic. |
| D-7 | `issue list` plus filters is the listing spelling; `query` keeps computed views. | `query all` as the spelling; dissolving `query`. |
| D-8 | `query count` is the one rollup; children come from `graph deps`. | Keeping `issue progress` or `issue children`. |
| D-9 | Snapshot export, event tail and query, and the other shell wrappers are removed without replacement. | Keeping scoped snapshot bundles. |
| D-10 | Registry editors are removed; registries are TOML checked by `validate`. | Keeping `gate define`. |
| D-11 | This repository's issue-owned documents move once by a throwaway script. | Freezing the old tree; deleting finished work. |
| D-12 | One epic under v1.0, no planning bracket, with a new charter decision. | A separate planning bracket; shipping outside v1.0. |

D-2 replaces the earlier choice of prefix resolution, for the stated reason.

## Risks

- **RISK-1: shared command-declaration file.** The three independent removal
  issues all edit `crates/jit/src/cli.rs`, `output.rs` and the command
  reference. Land them one after another.
- **RISK-2: relocated store.** With the data root in its own repository, a
  document's relative link to code crosses repositories. Link checking must
  treat such a link as unresolvable-by-design or resolve it against the code
  checkout; `ed7f6f5f` and `a69e3988` settle which.
- **RISK-3: unknown entries in the data root.** Validation, recovery and the
  engine-owned ignore file must accept a populated `docs` directory;
  `ed7f6f5f` owns this.
- **RISK-4: web UI document views.** The server's document routes use history
  and diff. Removing the CLI commands must leave what the UI shows intact or
  remove the view deliberately; `f8077672` owns this.
- **RISK-5: overlap with `f368ce3d`.** That epic plans work on
  `permanent_paths` and the snapshot README, both deleted here. Its owner
  reconciles its scope after this epic lands.
- **RISK-6: adopters.** Repositories using archival, snapshot export or the
  removed spellings break on upgrade. No compatibility layer ships
  (`@/inv/canonical-cutover`); the changelog lists each removal with its
  replacement.
