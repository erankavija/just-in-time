# Web UI 2.0

Draft task. It collects the design direction, mockups, and evidence for a
rebuilt web UI. Its open questions were answered on 2026-11-24; it is ready to
become a jit issue.

## Goal

The web UI is a read-only, live viewer of a jit store for a human. It answers
three questions at a glance: what happened and when, what is open and what
blocks it, and what the work produced.

## Principles

- **Artifact display is first-class.** The files the work produced are as
  prominent as issue text. An issue that has artifacts opens on them, and a
  container also gathers its descendants' artifacts. The viewer renders each
  file by its type; it does not plot data or decide which files are closeout
  material. The work produces its own figures and presentations.
- **Simple and hackable.** A contributor can add a view or a renderer by
  reading one small module and copying its shape. Each view is a plain function
  of the data the server returns.
- **Read-only with live updates.** Mutations stay with the CLI
  (`@/charter/D-23`).
- **Domain-agnostic** (`@/inv/domain-agnostic`). The viewer knows files, issue
  types, and labels as the repository declares them. It has no knowledge of any
  adopter's subject matter.
- **Everything shown has an address.** An issue, a part of it, an artifact, and
  a part of an artifact each have one short address that a human copies from
  the UI and an agent reads without the UI.
- **Groups follow the declared hierarchy.** Lanes, rollups, and container
  views group by the type levels the repository declares in
  `[type_hierarchy]`, at any depth. This draft says "epic" and "milestone"
  because this repository and gf2 declare those types; the viewer knows only
  levels.
- **Time for the past, dependencies for the future.** Closed work is laid out
  on a real time axis. Open work is laid out by dependency.

## Mockups

Canvas: <https://claude.ai/artifact/8UnrGyRqeayb4kaiYSEhRq> (private to the
owner). Each screen is drawn from real tracker data, once from this repository
and once from gf2.

### Three display styles

1. **Timeline.** A weekly completions histogram over the whole history with a
   draggable range window. Below it, one lane per epic with a mark per day
   sized by issues closed. A "Now" column lists open work.
2. **Epic in time.** One epic's issues as bars from claim to close on a real
   clock, with dependencies drawn as lines between bars. A long line is waiting
   time. The detail pane shows an issue's created, ready, claimed, gate, and
   done times.
3. **Open-work graph.** The dependency DAG limited to unfinished issues. Closed
   dependencies fold into a count on each card.

### Two artifact screens

These two screens predate the 2026-11-24 decisions. The CSV plot and the
Closeout tab are dropped; each screen becomes file rendering by type.

4. **Simulation results on the issue.** The issue opens on a Results tab. A
   stored CSV is plotted with its reference point, its rows sit under the plot,
   and the stored figure sits beside it.
5. **Epic closeout.** The epic gets a Closeout tab holding its presentation
   inline, with full-screen and new-tab controls, an outline, the figures, and
   result tables.

## Evidence

Measured on 2026-11-22.

### Current web UI

- The dependency-rank graph is unreadable at this repository's size (2023
  issues, 3177 edges). Fit-view draws nodes about 10 px wide.
- The graph shows history: 1853 issues are done and 12 are open. Nothing makes
  open work stand out.
- `/api/graph` nodes carry no timestamps. Issue files have `created_at`,
  `first_ready_at`, `claimed_at`, `done_at`, and per-gate `updated_at`.
- A selected issue or document has no URL.
- The page refetches the 1.37 MB graph once per second, following the change
  event stream. The server's own reads feed its watcher. Reproduced on
  2026-11-23: an idle server emitted no `change` events in 4 s, and one
  `GET /api/graph` emitted one. notify 8.2.0's inotify backend watches
  `OPEN` and reports read-only opens and closes as `Access` events.
  `is_graph_relevant` (`crates/server/src/watcher.rs`) filters by path only, so
  each read of an issue file counts as a change. The cycle is: the client
  fetches `/api/graph`, the server opens the issue files, the watcher bumps the
  version, the client fetches again.
- Search in the UI showed "Searching… 0 results" for about nine seconds while
  the API answered the same query in 0.1 s.
- The footer shows `api: localhost:3000` on any port.

### Server responses against the CLI's

Measured on 2026-11-23 against this repository. The server returns stored
issue records and its own structures. The CLI returns projected views in list
envelopes.

| Read | Server | CLI | Difference |
|---|---|---|---|
| One issue | `/api/issues/:id` | `jit issue show --json` | Server: stored `gates_required` and `gates_status`. CLI: a `gates` list (`key`, `status`, `exit_code`, `last_run_at`), `unmet_dependencies`, and dependencies resolved to `title`, `state`, `priority`, `assignee`, and `labels`. Server documents lack `origin` (owned or linked). |
| Issue list | `/api/issues` | `jit issue list --json` | Server: a bare array of full records, timestamps and descriptions included. CLI: `{count, issues}` with summary fields and no timestamps. |
| Search | `/api/search` | `jit issue search --json` | Different capabilities. Server: per-line text matches over issues and documents (`path`, `line_number`, `line_text`) with `total` and `duration_ms`. CLI: matching issues as summaries in `{count, issues}`. |
| Graph | `/api/graph` | `jit graph tree --json` | Server nodes add `label` (for title), `labels`, `state`, `priority`, `assignee`, and `blocked`, plus a separate `edges` list. CLI nodes carry `title` and `type` only. Neither carries timestamps. |
| Gate runs | `/api/issues/:id/gate-runs` | `jit gate status <id> --all --json` | Server: a bare array. CLI: `{count, results}`, adding `inputs_digest`, `stdout`, and `stderr`. |
| Gate registry | `/api/gates` | none | The CLI has no gate-listing read. `jit config show --json` omits gates. |
| Hierarchy | `/api/config/hierarchy` | `type_hierarchy` of `jit config show --json` | The server drops `label_associations`, which grouping by declared level needs. |
| Namespaces | `/api/config/namespaces` | `namespaces` of `jit config show --json` | Same source. |

Each CLI response also carries a human `message` field, which the server's do
not. Documents, raw files, document history, and the change stream have no CLI
counterpart.

### Artifact display today

- Documents open in a modal about 730 px wide, from a list at the bottom of the
  issue detail pane.
- The renderer registry covers HTML (sandboxed iframe), images, CSV, markdown,
  and text/code.
- The CSV table parses `#` comment lines as data rows.
- A reveal.js closeout talk renders correctly through `/api/raw/…`, relative
  assets included.
- Nothing plots a CSV. An epic has no view that gathers its artifacts.

### gf2 as a second data set

gf2 has 1451 issues with 183 open.

- The timeline lanes hold. The "Now" column needs counts per epic, because 24
  in-progress and 98 ready issues do not fit as cards.
- The open-work graph needs a rollup: 183 cards become 21 epic and milestone
  groups with 24 lines between them. 151 of the 188 dependencies between open
  issues stay inside one group, so the expanded view of a group carries most of
  the value. That view is not drawn yet.
- 300 issues have neither `claimed_at` nor `done_at`, and 52 are done with no
  `claimed_at`. The time views need a fallback for a bar with no start.
- Claim-to-done runs from a median of 2.2 hours to 1339 hours. The epic view
  needs a zoomable axis and a minimum bar width.
- 24 open issues carry no epic label.
- gf2 removed its result figures and closeout talks from the code tree. No gf2
  issue links a PNG, SVG, or HTML file today.

## Decisions

- **Artifacts live in the store.** Result graphs and closeout presentations are
  kept under the issue's document directory in the store, where they survive
  code-tree cleanups and resolve from every checkout.
- **v1.0 is unaffected.** This work is post-1.0.
- **Epic `13c69884` is rejected** (`resolution:wont-fix`, 2026-11-23). The
  viewer stays read-only and mutations stay with the CLI.
- **A time bar with no `claimed_at` starts at `first_ready_at`**, then at
  `created_at` if that is missing too. The inferred part of the bar is drawn
  hatched.
- **The viewer starts as a proof of concept on a smaller stack** than React,
  React Flow, and dagre. The proof of concept chooses the stack and sets the
  measurable "hackable" bound.

Answered by the owner on 2026-11-24:

- **The open-work graph shows issue cards up to a threshold** of open issues
  and groups above it. The proof of concept measures the threshold: the
  largest count that stays readable at a standard window size, on this
  repository and gf2.
- **The viewer neither plots data nor marks closeout material.** Both put
  subject-specific judgement in the viewer. A CSV renders as a table; a figure
  or presentation the work produced renders as itself.
- **A container's Artifacts tab** lists its own files and those of every issue
  under it in the declared hierarchy, grouped by issue.
- **Issues with no container at the grouping level** appear in one
  "Ungrouped" lane or group, shown last with a count.
- **The proof of concept compares stacks.** It builds one view in two smaller
  stacks and picks by measured size and readability.
- **Change events name the changed issues and the changed document files.**
  An open artifact reloads when its file changes.
- **An address names the current file.** Earlier versions stay in git and in
  the document-history read.
- **Each renderer declares the fragment forms it understands** in its registry
  entry. An unknown or stale fragment opens the file at the top with a visible
  notice.

## Addressing convention

Agreed with the owner on 2026-11-22. The convention is a web UI and
documentation matter. The engine's item-address grammar stays as it is.

### Forms

`<id>` is an issue's short id.

| Thing | Address | Example |
|---|---|---|
| Issue | `<id>` | `e4849f07` |
| Declared item | the engine's item address, unchanged | `@/issue/e4849f07/requirement/REQ-01`, `@/inv/dag-acyclic` |
| Built-in field | `@/issue/<id>/field/<name>` | `@/issue/e4849f07/field/description` |
| Description section | `@/issue/<id>/section/<heading-slug>` | `@/issue/e4849f07/section/success-criteria` |
| Gate status on an issue | `@/issue/<id>/gate/<key>` | `@/issue/e4849f07/gate/cargo-ci` |
| Artifact | `@/issue/<id>/doc/<path>` | `@/issue/e4849f07/doc/results/curve_1_2_16qam.csv` |
| Part of an artifact | artifact address, `#`, fragment | `@/issue/6efb756b/doc/talk.html#slide-12` |

- `field`, `section`, `gate`, and `doc` are segments the convention reserves,
  as the engine reserves `issue`. When a repository declares an issue-scoped
  kind with one of these names, the declared kind wins and the UI reports the
  clash.
- A field name is a key of `jit issue show <id> --json`.
- An artifact's `<path>` is its path under the issue's document directory. A
  file the issue links from elsewhere uses the linked path. Everything after
  `doc/` is the path, slashes included. An owned file and a linked file with
  the same path clash, and the UI reports it.
- The file stem is an accepted input alias when exactly one artifact of the
  issue has it: `@/issue/e4849f07/doc/curve_1_2_16qam`. The UI always copies
  the full path.
- Fragments follow URL habits: `#slide-12` in a presentation, `#row-6` in a
  table, `#<heading-slug>` in markdown, `#L10-L20` in text and code. Each
  renderer declares the forms it accepts.

### Resolving an address without the UI

One reference table maps each form to the existing CLI read that returns it.
Agent instructions cite that table.

| Form | Read |
|---|---|
| `<id>` | `jit issue show <id> --json` |
| Declared item | `jit item show <address>` |
| `field/<name>` | key `<name>` of `jit issue show <id> --json` |
| `section/<heading-slug>` | that heading's text within `description` |
| `gate/<key>` | `jit gate status <id> <key> --json` |
| `doc/<path>` | the file at `<path>` under `jit doc dir <id>`, or the linked path `jit doc list <id>` reports |
| `#<fragment>` | the named part of that file |

### In the web UI

- A copy-address control sits on the issue id in every card and header, on
  each description section heading, on each item row, on each gate, on every
  entry of a file list, and in the header of an open artifact.
- A selection inside an artifact offers the same control: the current slide, a
  selected table row, a heading, a selected line range.
- The control copies the address alone. For a declared item it copies the
  engine's canonical form.
- A URL mirrors the address with the `@` dropped:
  `/issue/6efb756b/doc/talk.html#slide-12`. Pasting an address into the search
  box opens it.
- Views (a timeline range, an epic's time view, a graph scope) have URLs and no
  copy-address control.

## Proposed shape

These are proposals for the planning pass.

- **Surfaces.** The store format is the contract for data at rest; only git
  and the core library read it. The CLI is the agents' interface
  (`@/charter/D-23`): it owns every mutation and the reads scoped to the keys
  an agent names (`@/charter/D-19`). The server is the transport a browser
  needs, because a browser cannot run a process, read a file, or watch a
  directory. It is one process per repository and a thin HTTP adapter over
  the core library.
- **Response types.** Server responses serialize core response types. A read
  with a CLI counterpart uses the same type as the CLI, and the CLI adds only
  its `message` field. The viewer derives no tracker semantics itself:
  blocked state, unmet dependencies, and hierarchy grouping come from the core
  (`@/inv/one-computation`). This answers the response-shape question; the
  planning pass ratifies it.
- **Snapshot read.** The whole-store read is server-only, because it grows with
  the store by definition. It is built on the core's `query_listing` and
  returns summary fields and timestamps for every issue, without descriptions.
  Full records are read per issue on demand.
- **Change stream.** Each change event names the issues and document files
  that changed, so the viewer updates those instead of refetching the
  snapshot.
- **Views.** Timeline, epic in time, and open-work graph are three views over
  one loaded data set. Each has a URL, as does a selected issue and an opened
  artifact.
- **Renderer registry.** One small table maps a file type to a renderer and
  the fragment forms it accepts. A new artifact type is one entry and one
  component.
- **Worktrees.** With a separate store (`@/charter/D-28`, `@/charter/D-30`) the
  viewer shows which checkout holds each claim from the one data root.

## Follow-up work

Found while comparing the server with the CLI. Each item stands apart from the
viewer rebuild.

- **Watcher defect.** The server counts its own reads as changes (see
  Evidence).
- **Server differences to converge** (`@/inv/convention-convergence`):
  - Server issue documents lack `origin`.
  - `/api/config/hierarchy` drops `label_associations`.
  - Server list reads return bare arrays; they adopt the `{count, <collection>}`
    envelope.
  - Which documents are searchable is decided in `crates/server/src/routes.rs`.
    The rule moves into the core (`@/inv/architecture-dependency-direction`).
- **CLI gaps for agents:**
  - A gate registry read. Agents read `gates.toml` by hand today. The cheapest
    form is the gates in `jit config show --json`, over the same registry read
    the server uses.
  - Document search, once its rule is in the core. With the store in its own
    repository (`@/charter/D-28`) an agent cannot grep it.
- **Viewer needs, not CLI gaps.** Timestamps in CLI list reads, raw files,
  document history, change notification, and state on graph nodes. Agents get
  each per issue from existing reads.

## Not drawn yet

- The expanded view of one group in the open-work graph.
- The "Around one issue" and "One epic" scopes of the graph.
- Light theme.
- Behaviour at phone width.
