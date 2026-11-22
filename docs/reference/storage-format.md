# Storage Format Reference

> **Diátaxis Type:** Reference

JIT stores its issue and configuration data in a data root, normally `.jit/`
at the repository root. Machine-local runtime state lives there too, gitignored.
Every record is repository data, committed with the store, except gate run
records under `gate-runs/`, which a repository may declare machine-local (see
[Gate Run Records](#gate-run-records)).
Multi-agent lease coordination lives under `.git/jit/`, or `.jit/control/` for
a store kept in its own Git repository (see
[The `.git/jit/` Control Plane](#the-gitjit-control-plane)).

Record fields and serialization are generated from the code that writes them
in [Storage Record Layout](storage-records.md).

## Directory Structure

```
.jit/
├── .gitignore        # Engine-owned ignore entries for the data root
├── index.json        # Format version and deletion tombstones
├── config.toml       # Repository configuration
├── gates.toml        # Gate registry definitions
├── templates.toml    # Graph template registry
├── rules.toml        # Validation rules
├── invariants.toml   # Invariants registry
├── config/
│   └── gate-presets/ # Gate presets: registry gate keys, one <name>.toml each
├── events.jsonl      # Append-only event log
├── issues/           # One JSON file per issue
│   └── <uuid>.json   # Issue data
├── gate-runs/        # Runs by issue; reusable verdicts by gate and inputs
│   ├── <issue-id>/
│   │   └── <run-id>.json
│   └── verdicts/<gate-key>/<inputs-digest>.json
├── schemas/          # JSON Schema files referenced by rules.toml
├── docs/             # Issue documents: one directory per issue
│   └── <short-id>-<slug>/
├── control/          # Machine-local control plane of a store repository
└── tmp/              # Machine-local scratch directory
    └── redo.record   # The pending redo record, while a mutation leaves one
```

`docs/` holds the documents issues own, one directory per issue (see
[Issue Document Directories](#issue-document-directories)).

The declaration files are `config.toml`, `gates.toml`, `templates.toml`,
`rules.toml`, `invariants.toml`, and each `*.json` file under
`config/gate-presets/`.

`templates.toml` is authored per project; `jit init` does not scaffold it.
`config.toml`, the empty `gates.toml`, the empty `invariants.toml`, and
`rules.toml` (with the rules the declared registry generates, and their
`schemas/` files) are scaffolded by `jit init`, so the `gate`, `invariant`, and
`rule` item kinds each resolve against a registry that exists before anything is
authored into it — the `rule` kind itself only once a `[item_kinds]` declaration
reaches the repository.

A live repository also carries gitignored, machine-local files directly under
`.jit/`: `server.log`, `server.pid.json`, a fixed set of lock files, `tmp/`,
for a data root that is its own repository's top level `control/` (see
[the control plane](#the-gitjit-control-plane)), and, for a data root inside a
checkout, `worktree.json` (see [Worktree Identity](#worktree-identity)). `server.pid.json` and `worktree.json`
are each replaced by a synced, uniquely named `*.tmp` stage file renamed over
them, followed by a directory sync, through a data root reached without
following symlinks. The data root's own `.gitignore` is derived state, not
authored: the engine composes its delimited engine-owned region, which excludes
the data-root lock set named below, `worktree.json`, `server.pid.json`,
`server.log`, the scratch directory `tmp/` (so a repository never commits a
pending redo record), the control directory `control/` in every layout, and
`gate-runs/` when gate run records are declared machine-local.
Initialization writes it and `jit validate --fix` restores it,
each preserving every line outside that region, and the repository's root
ignore file is neither read nor written. The store's fixed lock set under
`.jit/` is
`.repo-write.lock`, `.index.lock` and `.events.lock`; it is
independent of the number of issues. The control plane's `locks/claims.lock`
completes the fixed set, and each checkout over a relocated data root adds one
`worktree.lock` (see [Worktree Identity](#worktree-identity)). Every mutation
first takes the bootstrap lock, an advisory lock on the data root's parent
directory itself, opened read-only, so it creates nothing there.
The `.jit/` storage locks retain
their inodes for advisory-lock race safety; they are opened with
create-if-absent semantics and are not unlinked. The claims lock
`locks/claims.lock` retains its inode by the same rule: no jit command unlinks
or replaces it, and `jit recover` clears only the `.meta` of a lock no process
holds. An acquisition returns a lock only on the file now at its lock path: when the
entry or a containing directory was replaced before the lock was granted, it
locks the current file instead, and fails after a bounded number of such
replacements. A reentrant acquisition of a lock its caller already holds fails
when the held file was replaced. No lock and no
`worktree.json` write creates `.jit/`; `jit init` alone creates the data root.
Against an absent data root, acquiring `.repo-write.lock` and recording
`worktree.json` fail as repository-not-found, and the bootstrap lock on the
data root's parent is acquired without it. A shared read never makes write
access a precondition: where it cannot create or open the lock file for writing
it opens an existing one read-only, which still excludes a writer, and where no
regular lock file can be opened at all it reads without an advisory lock and
records a storage warning. Publication is atomic, so such a read still observes
a complete version rather than a partial one. An exclusive acquisition still
fails when it cannot open its lock file. The claims lock belongs to the separate
recovery-aware control plane described below.

Issue reads do not create per-issue lock files. A pending redo record lives in
the scratch directory `.jit/tmp/` as `redo.record` (see
[Publication and Recovery](#publication-and-recovery)). All of these are
runtime state, not part of the versioned data format.

Outside the data root, jit creates no machine-local file in the worktree. The
files it creates there are:

- `.gitattributes` at the worktree root, written by `jit init` in a Git
  worktree whose data root it contains; versioned.
- The files a repository declares for jit to write, such as projection and
  profile-package targets; versioned.
- The `.git/jit/` control plane and, for a data root outside every checkout,
  each checkout's `worktree.json` and `worktree.lock` under `<git dir>/jit/`;
  machine-local, inside the Git directory, never in the worktree.

Lease records live in the control plane: under `.git/jit/`, or under
`.jit/control/` for a store repository. See
[The `.git/jit/` control plane](#the-gitjit-control-plane) below.

### Issue Document Directories

`docs/<short-id>-<slug>/` is the directory an issue owns, or
`docs/<short-id>/` for an issue stored without a `slug`;
[`[documentation] root`](configuration.md#issue-document-directories) moves the
`docs/` root to a directory of the code checkout. The engine names these
directories and lists their files; it never writes, moves, or deletes anything
under `docs/`, and validation, recovery (including its sweep of stale `*.tmp`
files), and the engine-owned `.gitignore` region leave a populated `docs/` as
it is, so its files are repository data versioned with the store.

Document paths are spelled repository-relative: a path inside the data root
takes the logical `.jit/` prefix (`.jit/docs/<short-id>-<slug>/plan.md`)
wherever the data root lies, and every other path is relative to the code
checkout root. A relative link inside a document resolves against that
document's own location on disk. A document's file, and the
Git checkout its history and committed versions are read from, are those of
the root it lies in: with a data root in its own Git repository (see [Data and
Worktree Roots](#data-and-worktree-roots)), the default `docs/` lies in the
store repository, so a document's relative link resolves within the store
while a code path is reached through its checkout-relative spelling.

## Publication and Recovery

A repository mutation publishes through one **redo record**: the directories it
creates, the new contents of every file it writes, and the paths it removes, except
that the event log is the one file the record extends rather than replaces,
with new lines positioned at its committed length (`@/charter/D-17`). Every
redo record over an existing data root appends at least one event, so the log's
length counts every commit: a write that records no domain event, such as
`jit project render`, appends one `files_published` event
naming the paths it writes, and a record without an append is refused before it
commits. The mutation fails, before anything durable is written, if
any path it creates, writes, or removes changed since it read it. The record is
then written and synced under the scratch directory; that write is the
mutation's commit point. Application creates the directories, replaces each
other file through the temp-file and rename pattern (`@/inv/atomic-writes`),
removes the listed paths, extends the event log, and ends by removing the
record. `jit init` is the one publication outside the record: it builds an
absent data root in a synced stage directory and renames it into place without
replacing, refusing an occupied destination.

The [redo record implementation](../../crates/jit/src/storage/redo_record.rs)
defines the canonical format version as 2. A record with worktree operations
binds them to the committing session's absolute worktree-root path and
filesystem identity; a data-only record has no worktree binding. Before any
replay write, recovery verifies the original root without following symlinks.
If it is missing, moved, replaced, inaccessible, or symlinked, recovery fails
with a typed error and leaves the record intact without replaying any of its
operations. Recovery never substitutes a newly configured root. Data-only
records recover without a code root.

A command that changes the repository, and `jit recover`, opens a mutation
session, and a session that opens over a leftover record applies it before
serving the command. Application is idempotent, so an interrupted application
converges on the same state when repeated. A leftover record that does not
parse, including one whose own write was interrupted, is refused: the session
open fails with an error naming the record. Repository discovery, including
its fallback from a linked worktree to the primary checkout's store, recognizes
a pending record as well as an initialized `index.json`, so a repository whose
index a crash left unwritten still reaches recovery. Recovery completes the
older committed record before selecting a new worktree root or applying the
linked-checkout write policy to new work. It preserves the original event and
override audit; it does not authorize a new mutation or create another override
event. With no pending record, a policy refusal precedes mutation locks and
writes; with a pending record, only completion of that record may precede it.

A read through the read driver takes no writer lock and does not apply
redo records (`@/charter/D-25`). It counts only when no redo record was present
and the event log did not grow between its open and the end of its reads;
otherwise it retries. After bounded attempts it returns `RETRYABLE_CONFLICT`:
retry the read, and run `jit recover` if a pending redo record persists. These
commands read through the driver:

- `jit validate`, except `--fix` without `--dry-run` and `--leases`
- `jit issue batch-create --dry-run`
- `jit profile apply --dry-run` and `jit profile diff`
- `jit profile add --dry-run` and `jit profile pack --dry-run`
- the declarations of `jit graph tree`, `jit issue list --strategic`, `jit query divergence`, `jit item list`, `jit item search`,
  `jit item show`, `jit issue show`, `jit doc list`
  and `jit doc dir`
- the declarations of the server's `/graph`, `/config/hierarchy`,
  `/config/namespaces`, issue and document routes

Issue listings also admit one snapshot over every contributing data root before
serving it. Other read-only commands may read individual files as they stand,
which until a record is applied may be the state before the mutation or partly
applied.

## Issue JSON Schema

Each issue is stored as `issues/<uuid>.json`:

```json
{
  "id": "003f9f83-4e8a-4a5f-8e48-44f6f48a7c17",
  "title": "Issue title",
  "slug": "issue-title",
  "description": "Detailed description",
  "state": "ready",
  "priority": "normal",
  "assignee": "agent:copilot-1",
  "dependencies": ["<other-issue-uuid>"],
  "gates_required": ["tests", "code-review"],
  "gates_status": {
    "tests": {
      "status": "passed",
      "updated_by": "auto:executor",
      "updated_at": "2026-01-15T10:30:00Z",
      "run_id": "<gate-run-uuid>"
    }
  },
  "labels": ["type:task", "epic:auth", "component:backend"],
  "documents": [
    {
      "path": "docs/design.md",
      "doc_type": "design",
      "label": "Design Doc"
    }
  ],
  "context": {},
  "created_at": "2026-01-15T09:00:00Z",
  "updated_at": "2026-01-15T10:30:00Z",
  "first_ready_at": "2026-01-15T09:05:00Z",
  "claimed_at": "2026-01-15T09:30:00Z",
  "done_at": "2026-01-15T10:30:00Z"
}
```

### Field Reference

| Field | Type | Description |
|-------|------|-------------|
| `id` | UUID | Unique identifier; its shape and prefix resolution are specified in [Storage Record Layout](storage-records.md#issue-identifiers) |
| `title` | string | Short issue title |
| `slug` | string? | Lowercase kebab-case name of the issue's [document directory](#issue-document-directories), set at creation. Omitted from JSON when unset |
| `description` | string | Full description body; parsed per `content_format` |
| `state` | enum | `backlog`, `ready`, `in_progress`, `gated`, `done`, `rejected`, `archived` |
| `priority` | enum | `critical`, `high`, `normal`, `low` |
| `assignee` | string? | Format: `type:identifier` (e.g., `agent:copilot-1`) |
| `dependencies` | UUID[] | Issues that must reach an effective terminal state (done, rejected, or archived from one — see `archived_from`) before this one |
| `gates_required` | string[] | Gate keys from registry |
| `gates_status` | object | Per-gate status with timestamps; `run_id` names the gate run the status was projected from, the run every latest-run view shows, and is absent until a run is recorded |
| `labels` | string[] | Format: `namespace:value` |
| `content_format` | enum? | `markdown`, `html`, or `xml`; selects the parser for `description`. Absent inherits `[validation].content_format`, falling back to `markdown`. Omitted from JSON when unset |
| `documents` | object[] | Explicit references to documents outside the issue's own directory. Each holds `path` (repository-relative), `commit` (the pinned commit, `null` when unpinned), `label`, `doc_type`, and `format` (the id of the format adapter that recognised the document when it was referenced, omitted when none did) |
| `context` | object | Arbitrary metadata |
| `created_at` | timestamp | When the issue was created (RFC 3339) |
| `updated_at` | timestamp | When the issue was last modified (RFC 3339) |
| `first_ready_at` | timestamp? | When the issue FIRST entered `ready` (see below) |
| `claimed_at` | timestamp? | When the issue was FIRST claimed/assigned |
| `done_at` | timestamp? | When the issue FIRST reached `done` |
| `archived_from` | enum? | The state the issue held before entering `archived`, making `archived` terminality-preserving. Required while `state` is `archived`, absent otherwise; cleared on revive. Loading an `archived` record without it fails |

#### Gate fields in command output

The `gates_required` / `gates_status` split above is the **on-disk record
shape**. Three rules govern how it reaches a command's `--json` output:

- **Stored issue records use `gates_required` / `gates_status`.** Current members:
  `jit issue list --full`, `jit query available --full`, `jit issue search --full`;
  lifecycle confirmations from `jit issue reject`, `jit issue claim`, and
  `jit issue claim-next`; and `jit apply`'s `created_issues` map.
- **Projected issue views use a single `gates` array**, never the storage names.
  Current members: `jit issue create`, `jit issue show`,
  `jit issue show --summary`, and `jit issue status`.
- **Lean list summaries omit gate fields.** The default output of `jit issue list`,
  `jit query available`, `jit query blocked`, and `jit issue search` carries no
  gate list. A blocked listing may name a gate in a blocking reason. Consult
  `jit --schema` for each command's exact projection.

`jit query blocked` belongs to none of the record-shape rules: both its shapes (default, and the
reason-enriched `--full`) build on the lean summary projection and carry no
gate-list fields at all — a blocking gate appears only as a `blocked_reasons`
entry.

So reading `gates_required` from `jit issue show --json` finds nothing. `jit
--schema` declares, per command, which of the two shapes it emits; see
[`jit issue show`](cli-commands.md#inspecting-issues-jit-issue-show).

#### Lifecycle timestamps

`first_ready_at`, `claimed_at`, and `done_at` record when an issue first passed
each lifecycle milestone. They are written **once**, at the transition:

- `first_ready_at` — set the first time the issue enters `ready`, including
  creation in `ready`.
- `claimed_at` — set at the first claim or assignment.
- `done_at` — set the first time the issue reaches `done`. **Re-opening and
  re-completing does not overwrite it** ("first occurrence" semantics apply to
  all three).

Each field is **optional** and omitted from the JSON while the issue has not
reached its milestone:

- `first_ready_at` is unset while the issue has never entered `ready`, in any
  state except `ready`.
- `claimed_at` is unset while the issue has never had an assignee, in any state;
  an assigned issue always carries it.
- `done_at` is unset while the issue has never reached `done`, in any state
  except `done` and `archived` from `done`.

**Compatibility.** Two properties of the storage contract govern how readers and
writers treat record keys:

- **Unknown keys are ignored on read.** The issue record does not use serde
  `deny_unknown_fields`, so a reader parses a record that carries keys it does
  not declare, and treats a record omitting an optional field as unset. No
  reader misinterprets the data it parses, so an added optional field does not
  bump `schema_version`; the [format-version guard](#versioning) is reserved for
  changes that would make a reader misread existing data.
- **Unknown keys are not preserved on write.** The record captures no unknown
  keys — the struct declares an explicit field per key with no catch-all map — so
  any mutation triggers a full save that drops the keys the writer never parsed.

## Data and Worktree Roots

The data root holds issues and configuration. `JIT_DATA_DIR` selects it when
set; otherwise JIT discovers it from the invocation directory. Discovery walks
up to the nearest `.jit/` holding a store and stops at the first directory
with a `.git` entry, which a linked worktree has at its top level. When the
walk stops there without a store, one Git probe asks whether the directory is
in a linked worktree whose common directory is named `.git`. If so, the
primary checkout's `.jit/` is selected when it holds a store and is the top
level of its own Git repository, and the linked worktree's top level is the
code root. A `.jit/` the primary checkout tracks belongs to its branch and is
never selected. Without a match, the command fails with
`REPOSITORY_NOT_FOUND`, naming the primary checkout's `.jit/` when the probe
reached one. `jit serve` passes the selected store to the server it starts;
the standalone server takes its store from `--data-dir` and runs no
discovery. JIT classifies the selected data root by its Git checkout:

- **In a checkout**: the data root lies below the top level of a Git checkout,
  such as a `.jit/` the code repository tracks. That checkout supplies
  every Git fact.
- **Relocated**: the data root lies outside every checkout, or is the top level
  of its own Git repository, such as a `.jit/` store repository mounted in a
  code checkout and ignored by it. The Git checkout containing the invocation
  supplies the code root, branch and the checkouts `git worktree list` and
  `jit validate --leases` enumerate. The claims control plane and checkout
  identities live in the data root's `control/` for a store repository, and in
  the invoking code repository's Git directory for a data root outside every
  repository. JIT reads no history of a store repository. A relocated store belongs to no linked checkout,
  so the [linked-checkout write policy](configuration.md#write_policy) never
  refuses a write to it, and no primary-store read fallback or store divergence
  applies.

A store repository opened from a directory in no other Git checkout, such as
the store itself, fails with `REQUIRES_GIT`; the error names the store and the
invocation directory.

A separate worktree root can name the code checkout, including when the data
root is in a separate Git checkout:

```toml
[worktree]
root = ".."
```

`[worktree].root` and `JIT_WORKTREE_ROOT` accept absolute paths or paths relative
to the selected data root. The environment variable takes precedence, and
either one takes precedence over the derived root. With neither set, JIT uses
the top level of the Git checkout that supplies the Git facts. With no such
checkout, it uses the discovered `.jit/` parent when that is the selected data
root, or otherwise the invocation directory. A selected root must be an
existing directory outside the data root and cannot contain symlinks in its
ancestry. Invalid selections report the path and the setting that supplied it.

Initialization scaffolds worktree merge attributes only when the nested data root
and the code root belong to the same Git checkout. An independent data repository
does not cause initialization to write attributes in the outer code checkout.

Gate checkers run from the resolved code root joined with the checker's
`working_dir`, when configured. In a separate-store layout this root is the
invoking checkout's top level, including when invoked from a subdirectory.
Before evaluation, JIT compares the Git checkout containing the invocation
directory with the checkout containing the code root. Different checkout top
levels refuse evaluation with an invalid-argument error naming the invocation
directory and code root, before any checker starts or any gate run is recorded.
An invocation outside every Git checkout is not refused by this check.

Gate runs record the code checkout's commit and branch at checker launch and
are stored in the resolved data root, shared across its checkouts.
Worktree-relative documents also use the code checkout.
Claims coordination uses the data root's `control/` for a store repository and
the Git common directory of the invoking checkout for a data root outside every
repository, as [the control-plane reference](#the-gitjit-control-plane)
describes.

## Configuration File

`config.toml` controls repository behavior:

```toml
[version]
schema = 2

[type_hierarchy]
types = { milestone = 1, epic = 2, story = 3, task = 4 }
strategic_types = ["milestone", "epic"]

[validation]
default_type = "task"
```

The hierarchy's type names are repository-defined; `bug` and `enhancement` in
this repository's dogfood configuration are not `jit init` defaults. Individual
rules live in `rules.toml`; the `[validation].strictness` key globally modulates
which of their violations block operations. See
[Configuration Reference](configuration.md) for active options.

## Event Log Format

`.jit/events.jsonl`, under the data root, is the append-only event log. Each
line is one JSON object, newline-terminated, carrying a `type` tag, its own `id`
and a `timestamp`, with the remaining fields flat on the object; the
[CLI reference](cli-commands.md#event-log) shows how to read it with `tail` and
`jq`. Its serialization — JSON Lines, one
tagged record per line, with sample records — is specified in
[Storage Record Layout](storage-records.md#event-log-records); the tag
vocabulary, each tag's scope, and which tags carry an `issue_id` are the
generated [Event Log Tags](events.md) catalog.

The log's committed length is the end of its last newline-terminated line. A
final line without a terminating newline is an uncommitted append: readers ignore
it and the next event append, positioned at the committed length, overwrites it.
Blank lines are skipped. An unknown event tag or any other malformed
newline-terminated line, including a malformed middle line, fails the read
with an error naming the line.

## Gate Run Records

A recorded gate run lives at `gate-runs/<issue-id>/<run-id>.json`. The issue's
gate state names its latest run in `run_id`; latest-run views read that record
without scanning prior runs. A gate state without `run_id` has no latest run.
The gate state is the verdict and is repository data; the run record is the
evidence behind it. Run records are repository data unless
[`[storage].gate_run_records`](configuration.md#storage-section) declares them
`machine-local`; then `gate-runs/`, the verdict records under it included, is
listed in the data root's ignore region and stays on the machine that wrote it.
A reader of latest runs, such as `jit issue show` and `jit issue status`, reports a gate whose named run has no record with the
verdict from its gate state and that run id as `absent_run_id`. Whether the
absence is a defect is validation's decision: for repository-data run records
`jit validate` reports each such gate state as a `gate-run-reference` error,
and for machine-local ones it reports nothing and reads no record for it. Run
history, verdict reuse and gate evaluation treat an absent run record as no
recorded run.
The record's fields and serialization are specified in
[Storage Record Layout](storage-records.md#gate-run-records).
Checker location, checkout evidence and checkout-mismatch refusal follow
[Data and Worktree Roots](#data-and-worktree-roots).

### Verdict records

`gate-runs/verdicts/<gate-key>/<inputs-digest>.json` names the source issue and
run for a reusable verdict over the gate's declared inputs. The latest recorded
run that executed the checker and passed or failed replaces that key's record.
Reuse reads that record and the run it names. See
[Gate Verdict Records](storage-records.md#gate-verdict-records) for the fields.

## History Files

These paths hold history; the table names their readers.

| Path | Readers |
|------|---------|
| `.jit/events.jsonl` | `jit worktree store-divergence` reads the compared stores' logs; whole-repository `jit validate` and the `repository_validation` checker read the whole log for record fidelity |
| `.jit/gate-runs/` | `jit gate status <id> --all` or `--limit <N>` and the server's gate-run list (`GET /api/issues/:id/gate-runs`) read an issue's run history; whole-repository `jit validate` and `repository_validation` read every gate-run and verdict record for fidelity |
| `.jit/tmp/` | Can hold appended event bytes in `redo.record`; mutating commands and `jit recover` read a pending record to complete publication |
| `claims.jsonl` in [the control plane](#the-gitjit-control-plane) | None; no command reads claim history |

No other command reads history, and no file is derived from a history file.
Ordinary commands address current records by key, including named gate runs
and verdict records under `gate-runs/`, rather than scanning history. Issue
operations read only the event log's length and final line, without parsing a
record, to locate the committed append position and detect concurrent changes.

## Gate Registry

`gates.toml` stores gate definitions as a `[[gates]]` array of tables. Each
entry carries its own lowercase-kebab `key`, rather than being indexed as an
object field; a registry holding any other spelling fails to load:

```toml
[[gates]]
key         = "tests"
title       = "All Tests Pass"
description = "Run test suite"
stage       = "postcheck"
mode        = "auto"

[gates.checker]
type            = "exec"
command         = "cargo test"
timeout_seconds = 300

[gates.inputs]
roots   = ["Cargo.toml", "crates"]
exclude = ["crates/*/fixtures/**"]
```

`timeout_seconds` bounds an `exec` checker's run;
[Timeouts](../how-to/custom-gates.md#timeouts) describes how jit ends a checker
that reaches it.

The registry is edited by hand; an edit takes effect on the next command. Run
`jit validate` afterwards: a registry that fails to load, a duplicate key, and a
gate whose mode and checker disagree are `gate-definition` findings.

`[gates.inputs]` is optional. It names the repository files the checker reads,
as roots minus glob exclusions; an evaluation digests them and reuses a prior
run's verdict over the same digest instead of executing the checker again. A
gate that omits the table executes its checker on every evaluation. See
[Custom Gates](../how-to/custom-gates.md#declare-the-files-a-checker-reads).

## Validation Rules Registry

`rules.toml` stores the ruleset `jit validate` enforces, as a `[[rules]]` array
of tables. A rule pairs a selector (which issues it applies to) with an
assertion (what must hold); `severity` controls whether a violation blocks a
write or is advisory. Assertions that reference a raw JSON Schema point at a
file under `schemas/`.

The rule anatomy, selector predicates, assertion kinds, and worked examples are
documented in full in the
[Validation Rules how-to](../how-to/validation-rules.md).

## Graph Template Registry

`templates.toml` declares named, parameterized subgraphs that
`jit apply <template> <container>` instantiates onto a container issue: nodes
with anchors, roles, dependency edges, and optional document/label transforms.
Nothing in the mechanism is hardcoded; templates are entirely repository
configuration.

A template names gates rather than carrying them. Each name in a node's or
anchor's `gates` resolves, when the template is applied, to a gate preset or a
key in the [gate registry](#gate-registry); every key a preset names must be in
the registry, or the application reports it as an unmet prerequisite. A `rule_validation` gate in turn
names a rule in the [rules registry](#validation-rules-registry), so a gate
evaluating a configured rule runs only where that rule is declared. A
`templates.toml` is therefore one file of a configuration set rather than a
distribution unit: it travels with the gates and rules it names, in a
[profile package](profiles.md) or copied together with them by hand.

The template anatomy and a worked example are documented in
[Adopt the Planning Bracket](../how-to/adopt-planning-bracket.md); the
plan-before-fan-out concept it typically encodes is introduced in
[The Planning Bracket](../concepts/planning-bracket.md).

## Invariants Registry

`invariants.toml` declares project invariants as a `[[invariants]]` array of
tables. Each entry is a project-scoped addressable item at `@/invariant/<id>`
(see [Item Addresses](item-addresses.md)):

```toml
[[invariants]]
id          = "dag-acyclic"
statement   = "Cycle detection runs before every dependency operation; the graph stays acyclic."
kind        = "enforced"
enforced-by = "@/gate/cargo-ci"
```

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Self-id; the invariant's address is `@/invariant/<id>` |
| `statement` | string | The invariant's canonical statement |
| `kind` | enum | `enforced` (a named rule or gate mechanically guards it) or `advisory` (documented intent, not yet mechanically asserted) |
| `enforced-by` | string? | Address of the rule or gate that enforces it, when `kind = "enforced"` |

`jit validate` reports enforcement drift between this registry and the
rule/gate registries as `enforcement-drift` findings; `jit project render` projects it into a target document
via a `[projection.*]` table (see [Guarantees](../concepts/guarantees.md) for the
concept and an example projection target).

## The `.git/jit/` Control Plane

Multi-agent coordination state (claim leases and locks) lives in the **shared
control plane**, shared across every worktree that uses one store, because a
lease must be visible to every worktree racing to claim the same issue. Its
location follows the
[data root's layout](#data-and-worktree-roots):

- **A data root in a checkout**: `<common dir>/jit/` of that checkout's
  repository.
- **A data root that is the top level of its own repository**: the data root's
  `control/`, `.jit/control/` for a store mounted at `.jit/`. Every checkout
  mounting the store shares it, the data root's engine-owned ignore region lists
  it in every layout, and jit writes nothing under the code repository's Git
  directory: its Git invocations run with optional locks off, so none
  refreshes a checkout's index. jit reaches `control/` and every directory
  below it from the data root without following symlinks, so a linked
  `control` is refused and nothing is written through it. In every layout,
  each leaf of the control plane (lease records, `claims.seq`, `claims.jsonl`,
  locks and their `.meta` files, identities) is opened, created, appended,
  replaced and removed through its held directory without following a link,
  and recovery's sweeps walk it the same way; a Git directory location itself
  is opened following links.
- **A data root outside every repository**: `<common dir>/jit/` of the code
  repository holding the invoking directory.

`jit worktree info` reports the active location as `control_plane`.
`jit claim` requires the `git` executable on `PATH` and a Git repository for
this reason ([Git Optional](../concepts/guarantees.md#git-optional)): with
neither, it fails with exit code 10 rather than falling back to a
per-worktree lease store.

```
<control plane>/
├── leases/
│   └── {issue-id}.json  # The issue's lease; absent when it has none
├── claims.seq           # The last claim-log sequence number
├── claims.jsonl         # Append-only history of claim operations
├── locks/               # Advisory lock files guarding lease changes
│   └── claims.lock
└── worktrees/<key>/     # Checkout identities, in a store repository's control/
```

A lease names its holder's `worktree_id`, which
[Worktree Identity](#worktree-identity) defines. Over a relocated data root,
checkout identity files can sit in this directory, separate from the claims
state.

- **`leases/{issue-id}.json`**: the issue's lease. Each record carries
  `lease_id`, `issue_id`, `agent_id`, `worktree_id`, `branch`, `ttl_secs`,
  `acquired_at`, `expires_at`, and `last_beat`. A `ttl_secs` of `0` marks an
  indefinite lease, kept alive by `jit claim heartbeat` updating `last_beat`.
  Claim operations change a record under `locks/claims.lock` by writing a
  synced, uniquely named `*.tmp` stage file, renaming it over the record and
  syncing the directory, or by unlinking it; that rename or unlink commits the
  change. Other names in `leases/`, such as an interrupted operation's stage
  file, are not leases; `jit recover` removes stale stage files.
  `jit claim list` and `status` read the records without the lock.
- **`claims.seq`**: the last sequence number handed to `claims.jsonl`, as a
  decimal integer, advanced after each committed change and replaced the same
  way as a lease record.
- **`claims.jsonl`**: an append-only, newline-delimited history of claim
  operations (`Acquire`, `Renew`, `Heartbeat`, `Release`, `AutoEvict`,
  `ForceEvict`, and `Reclaim`, recorded when `jit recover` removes a stale
  indefinite lease), each entry carrying its `seq`. An operation appends its
  lines in one write after advancing `claims.seq`, so an interruption loses at
  most that operation's history lines and never a lease. No lease read or
  change reads it.
- **`locks/claims.lock`**: an advisory file lock serializing lease changes.

`jit claim` command usage (acquire, release, renew, heartbeat, status, list,
force-evict) is documented in the [Claim reference](claim.md).

## Worktree Identity

Each checkout has one stable `worktree_id`, recorded in a machine-local
`worktree.json` with its branch and top-level path. The file's location follows
the data root:

- **A data root in a checkout** has one owner and holds the file:
  `<data root>/worktree.json`. A copy reaching a linked checkout gets a new
  identity.
- **A data root outside every checkout**, invoked from a code checkout, can
  serve many checkouts, so each keeps its file in its own git directory:
  `<git dir>/jit/worktree.json`, beside the `worktree.lock` that serializes changes
  to it. `git rev-parse --absolute-git-dir` names that directory: the common
  directory for a primary checkout, `<common dir>/worktrees/<name>` for a linked
  one.
- **A data root that is the top level of its own repository**, invoked from a
  code checkout, keeps every checkout's file in its
  [control plane](#the-gitjit-control-plane):
  `<data root>/control/worktrees/<key>/worktree.json`, beside its
  `worktree.lock`, where `<key>` is derived from the checkout's canonical
  top-level path. A checkout at a new path, moved or newly added, gets a new
  identity.
- **A data root and an invocation both outside every checkout** have no checkout
  to identify and no claims to attribute; `jit worktree` and `jit claim` report the
  git requirement.

A relocated data root holds no identity, and ignores a `worktree.json` found in
it. `jit worktree info` reports the active file as `identity_file`.

Outside a store repository, a checkout found away from its recorded path
reports one relocation, keeps its id and records the new path. `git worktree move` keeps the linked checkout's git
directory and so its id; `git worktree remove` discards that directory and its
identity with it.

## Versioning

The repository's on-disk **format version** is the `schema_version` field in
`index.json`:

```json
{ "schema_version": 4, "deleted_ids": [] }
```

Issue membership is the `.json` files under `issues/`. `deleted_ids` holds
tombstones, which let a linked checkout's delete hide the primary checkout's
file. The first store that mentions an id decides, and within a store a file
wins over a tombstone.

The marker changes whenever an on-disk layout or interpretation changes, and a
binary accepts exactly one format. On startup every command that opens the
repository compares the marker against that format. On any other version,
older or newer, the binary refuses to operate and exits nonzero (exit code 10,
external-dependency family) with a single-line error naming both versions, so
an older binary and a newer one each refuse the other's repository. `jit`
performs no migration; moving a repository between formats is an explicit
rewrite made alongside installing the matching binary.

An index carrying any other field, such as `all_ids`,
fails validation.

`config.toml` separately records a `[version] schema` describing the
configuration-file layout:

```toml
[version]
schema = 2
```
