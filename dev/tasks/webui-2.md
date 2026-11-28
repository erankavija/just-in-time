# Web UI 2.0

Draft task. It collects the design direction, mockups, and evidence for a
rebuilt web UI. A proof of concept comes first, on a branch and without a jit
issue; the rebuild is planned from its report.

gf2 is a second repository tracked with jit, used here as a second data set.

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
and once from gf2. The canvas stays private because it shows gf2 data; the
descriptions below are the specification.

### Three display styles

1. **Timeline.** A weekly completions histogram over the whole history with a
   draggable range window. Below it, one lane per container at the grouping
   level, with a mark per day sized by issues closed. A "Now" column lists
   open work.
2. **Container in time.** One container's issues as bars from claim to close
   on a real clock, with dependencies drawn as lines between bars. A long line
   is waiting time. The detail pane shows an issue's created, ready, claimed,
   gate, and done times.
3. **Open-work graph.** The dependency DAG limited to unfinished issues. Closed
   dependencies fold into a count on each card.

### Two artifact screens

The canvas draws a CSV plot and a Closeout tab on these screens; both are
dropped (see Decisions). The screens as decided:

4. **Results on an issue.** The issue opens on its artifacts. A stored CSV
   renders as a table and the stored figure renders beside it.
5. **A container's artifacts.** The container's Artifacts tab lists its own
   files and its descendants', grouped by issue. An HTML presentation renders
   inline with full-screen and new-tab controls.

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
| One issue | `/api/issues/:id` | `jit issue show --json` | Server: stored `gates_required` and `gates_status`. CLI: a `gates` list (`key`, `status`, `exit_code`, `last_run_at`), `unmet_dependencies`, and dependencies resolved to `title`, `state`, `priority`, `assignee`, and `labels`. Both carry each document's `origin` (`owned` or `external`). |
| Issue list | `/api/issues` | `jit issue list --json` | Server: a bare array of full records, timestamps and descriptions included. CLI: `{count, issues}` with summary fields and no timestamps. |
| Search | `/api/search` | `jit issue search --json` | Different capabilities. Server: per-line text matches over issues and documents (`path`, `line_number`, `line_text`) with `total` and `duration_ms`. CLI: matching issues as summaries in `{count, issues}`. |
| Graph | `/api/graph` | `jit graph tree --json` | Server nodes add `label` (for title), `labels`, `state`, `priority`, `assignee`, and `blocked`, plus a separate `edges` list. CLI nodes carry `title` and `type` only. Neither carries timestamps. |
| Gate runs | `/api/issues/:id/gate-runs` | `jit gate status <id> --all --json` | Server: a bare array. CLI: `{count, results}`. Both carry `inputs_digest`, `stdout`, `stderr`, and `findings` when a run has them; the server omits them when they are empty. |
| Gate registry | `/api/gates` | `jit item list --kind gate --json` | The CLI read exists where the repository declares the `gate` item kind, as the `jit init` scaffold does. It returns each gate's key and description; the server adds `checker`, `mode`, `stage`, `priority`, and `version`. |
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
- An epic has no view that gathers its artifacts.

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
- Claim-to-done runs from a median of 2.2 hours to 1339 hours. The container
  view needs a zoomable axis and a minimum bar width.
- 24 open issues carry no epic label.
- gf2 removed its result figures and closeout talks from the code tree. No gf2
  issue links a PNG, SVG, or HTML file today.

## Decisions

Owner decisions of 2026-11-22 to 2026-11-24.

### Scope

- **v1.0 is unaffected.** This work is post-1.0.
- **Epic `13c69884` is rejected** (`resolution:wont-fix`, 2026-11-23). The
  viewer stays read-only and mutations stay with the CLI.
- **The proof of concept comes first,** on a branch and without a jit issue.
  The rebuild is planned from its report, which sets the rebuild's success
  criteria.
- **Cutover removes the old UI.** When the new viewer lands, the current `web/`
  application and the server endpoints the new shape supersedes are removed
  (`@/inv/canonical-cutover`).
- **The infrastructure change is accepted.** A new stack may change the
  `npm-ci` gate, the web validation line in `CLAUDE.md`, and the Docker
  topology of `@/charter/D-10`.

### Stack

- **The viewer is built on Preact with htm, without a build step in
  development**, chosen from the proof of concept's comparison with plain
  TypeScript (see "Proof of concept").
- **Releases ship an esbuild bundle.** Unbundled source left about 6 KB of the
  size bound after three screens; the same code bundles to about 27 KB.
- **The "hackable" bound** is at most 2 runtime dependencies, 120 lines per
  screen, 160 lines for the page frame and for each shared module, and 60 KB
  gzipped for the release bundle. A test enforces it.

### Views

- **Lanes and groups default to the most-covered container level:** the
  lowest declared container level at which more than half of the open issues
  have a container. If no level reaches half, the level with the highest
  coverage is used, with ties going to the lower level. A level switch in the
  view selects another declared level, and the URL records the choice. On gf2
  the literal lowest level left 162 of 183 open issues ungrouped; the
  most-covered level leaves 11. The timeline applies the same rule over open
  issues, so its lanes and the graph's groups agree.
- **Membership comes from the core's hierarchy resolution.** An issue with no
  container at the grouping level, as the core resolves it, appears in one
  "Ungrouped" lane or group, shown last with a count.
- **The open-work graph shows issue cards whenever they fit** at the minimum
  title size, and groups otherwise. There is no fixed threshold.
- **When the groups do not fit either,** the graph moves up to the next
  container level that fits and says so in the level switch.
- **The "Now" column shows counts per group** when its cards do not fit.
- **The viewer works at phone and foldable widths.** Below a breakpoint,
  side panels stack under the main content, the header wraps, and time views
  scroll sideways instead of squeezing.
- **The container-in-time view has a zoomable time axis and a minimum bar
  width.**
- **Issue detail leads with content.** Id, title, and a one-line status
  (state, assignee, priority) come first, then the description rendered as
  markdown, then dependencies and dependents, then gates. Times and labels
  follow, collapsed by default. This overrides the mockup, which put the
  description last.
- **Issue detail lists the required gates,** one row per gate with its
  status: failed first, then pending, then passed. A required gate with no
  status is pending. A row expands to the gate's latest run: result, time,
  duration, and the findings summary or verdict. A failed run, or one without
  findings, also shows the tail of its `stderr`; its full output is one toggle
  away.
- **Issue detail lists the issue's documents** after the description. Opening
  one shows it full-width at its address URL, rendered through the renderer
  registry, with a copy-address control.
- **A time bar with no `claimed_at` starts at `first_ready_at`**, then at
  `created_at` if that is missing too. The inferred part of the bar is drawn
  hatched.

### Artifacts

- **Artifacts live in the store.** The files the work produced are kept under
  the issue's document directory in the store, where they survive code-tree
  cleanups and resolve from every checkout.
- **The viewer neither plots data nor marks closeout material.** Both put
  subject-specific judgement in the viewer. A CSV renders as a table without
  its `#` comment lines; a figure or presentation the work produced renders as
  itself.
- **A container's Artifacts tab** lists its own files and those of every issue
  under it in the declared hierarchy, grouped by issue.
- **A container's Overview tab** shows the container's own issue detail. A
  container opens on Artifacts when it or a descendant has any, and on
  Overview otherwise.

### Live updates and addresses

- **Change events name the changed issues and the changed document files.**
  An open artifact reloads when its file changes.
- **An address names the current file.** Earlier versions stay in git and in
  the document-history read.
- **Addresses point at existing reads.** No new read or resolver is added for
  them; each form maps onto an existing `jit issue`, `jit gate`, or `jit doc`
  read.

## Addressing convention

Agreed with the owner on 2026-11-22 and revised on 2026-11-24. The convention
is a web UI and documentation matter. The engine's item-address grammar stays
as it is, and `jit item show` resolves only engine addresses.

### Forms

`<id>` is an issue's short id. A part of an issue carries no `@/` prefix, so it
cannot be mistaken for an engine address. The engine's sugar form
`<id>/<self-id>` has two segments; every form below has at least three.

| Thing | Address | Example |
|---|---|---|
| Issue | `<id>` | `1fd8b9a4` |
| Declared item | the engine's item address, unchanged | `@/issue/1fd8b9a4/requirement/REQ-01`, `@/inv/dag-acyclic` |
| Built-in field | `<id>/field/<name>` | `1fd8b9a4/field/description` |
| Description section | `<id>/section/<heading-slug>` | `1fd8b9a4/section/success-criteria` |
| Gate status on an issue | `<id>/gate/<key>` | `1fd8b9a4/gate/cargo-ci` |
| Artifact | `<id>/doc/<path>` | `1fd8b9a4/doc/results/curve_1_2_16qam.csv` |
| Part of an artifact | artifact address, `#`, fragment | `1fd8b9a4/doc/results/curve_1_2_16qam.csv#row-6` |

- A field name is a key of `jit issue show <id> --json`.
- An artifact's `<path>` is its path under the issue's document directory. A
  file the issue links from elsewhere uses the linked path. Everything after
  `doc/` is the path, slashes included. An owned file and a linked file with
  the same path clash, and the UI reports it.
- The file stem is an accepted input alias when exactly one artifact of the
  issue has it: `1fd8b9a4/doc/curve_1_2_16qam`. The UI always copies the full
  path.
- The viewer defines fragments only for formats it renders itself: `#row-6` in
  a table, `#<heading-slug>` in markdown, `#L10-L20` in text and code. Each
  renderer declares the forms it accepts. For an HTML artifact the fragment
  passes through to the page as its own URL hash, and the page interprets it.

### Resolving an address without the UI

Each form maps to an existing CLI read. The rebuild gives this table one home
in `docs/reference/`, and agent instructions cite it there; the table below is
its seed.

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
- A selection inside an artifact the viewer renders offers the same control:
  a selected table row, a heading, a selected line range.
- The control copies the address alone. For a declared item it copies the
  engine's canonical form.
- URLs use reserved prefixes: `/issue/<address>` for an issue or a part of it
  (`/issue/1fd8b9a4/doc/results/curve_1_2_16qam.csv#row-6`), `/item/<address>`
  for a declared item, and `/view/...` for views. Pasting an address into the
  search box opens it.
- Views (a timeline range, a container's time view, a graph scope) have URLs
  and no copy-address control.
- An unknown or stale fragment opens the file at the top with a visible
  notice.

## Proposed shape

These are proposals for the planning pass.

- **Surfaces.** The store format is the contract for data at rest; tracker
  semantics are derived from it only by the core library. The CLI is the
  agents' interface (`@/charter/D-23`): it owns every mutation and the reads
  scoped to the keys an agent names (`@/charter/D-19`). The server is the
  transport a browser needs, because a browser cannot run a process, read a
  file, or watch a directory. It is one process per repository and a thin
  HTTP adapter over the core library.
- **Response types.** Server responses serialize core response types. A read
  with a CLI counterpart uses the same type as the CLI, and the CLI adds only
  its `message` field. Where the two differ today, the CLI's projected form
  wins and fields only the viewer needs are added to the core type. The viewer
  derives no tracker semantics itself: blocked state, unmet dependencies, and
  hierarchy grouping come from the core (`@/inv/one-computation`).
- **Snapshot read.** The whole-store read is server-only, because it grows with
  the store by definition. It is built on the core's `query_listing` and
  returns, for every issue, summary fields, timestamps, dependency edges,
  core-derived blocked state, and hierarchy membership, without descriptions.
  It replaces `/api/graph` and `/api/issues`. Full records are read per issue
  on demand.
- **Change stream.** Each change event names the issues and document files
  that changed, so the viewer updates those instead of refetching the
  snapshot.
- **Views.** Timeline, container in time, and open-work graph are three views
  over the snapshot. Each has a URL, as does a selected issue and an opened
  artifact.
- **Renderer registry.** One small table maps a file type to a renderer and
  the fragment forms it accepts. A new artifact type is one entry and one
  component.

## Proof of concept

Built on the local branch `poc/webui-2` (head `0382082a7`, not pushed), with
no jit issue. It builds the three display styles in Preact with htm and in
plain TypeScript, against the current server API, with no Rust or `web/`
changes. Its report is `web-poc/REPORT.md` on that branch. Completed on
2026-11-24.

| | Preact + htm | Plain TypeScript | Current `web/` |
|---|---|---|---|
| Runtime dependencies | 2 | 0 | 289 transitive |
| Shipped, gzipped | 34.5 KB | 13.1 KB | 335 KB |
| Lines: timeline / container / graph | 77 / 73 / 64 | 63 / 58 / 53 | |

- The TypeScript stack redraws by replacing the page's HTML, which loses
  scroll position and focus. Selecting a bar reset the container view's
  scroll from 400 px to 0.
- The measured card threshold on gf2 at 1440×900 and 12 px was 72, the card
  grid's capacity. It moved to 55 at 13 px and to 118 at 1920×1080, which is
  why the decision uses fit rather than a number.
- At gf2's deepest container level the group view did not fit at 1440×900
  either: titles shrank to 10.8 px.

## Work found along the way

### Prerequisites of the rebuild

The rebuild depends on each of these. The proof of concept does not.

- **Watcher defect.** The server counted its own reads as changes (see
  Evidence). Fixed under `jit:1fd8b9a4`: the watcher ignores read-only access
  events.
- **Change events name issues and files.** Required by "Change stream".
- **Snapshot read.** Required by every view.
- **Response-type convergence** (`@/inv/convention-convergence`), each read
  serializing one core type:
  - One issue: `gates_required`/`gates_status` against the CLI's `gates`
    list.
  - Gate runs: a bare array against the CLI's `{count, results}`.
  - Graph nodes against `jit graph tree` nodes, until the snapshot replaces
    `/api/graph`.
  - `/api/config/hierarchy` drops `label_associations`, which grouping by
    declared level needs.

### Independent follow-ups

- **Document listings name no document directory.** An artifact address is
  relative to the issue's document directory, but no read returns that
  directory or a directory-relative path. The proof of concept infers it from
  the `docs/<short-id>[-slug]/` layout as a stopgap. The rebuild needs it in
  the listing.
- **Declared document formats are unreliable.** 34 of 584 documents here and
  40 of 211 in gf2 declare `markdown` for JSON, shell, Python, Rust, or TSV
  files. The proof of concept picks a renderer by extension and uses the
  declared format only for a path without one.

- **API findings from the proof of concept**, listed in its report and not
  yet reproduced here:
  - `/api/issues` leaves out archived issues; `/api/graph` includes them.
  - The only timestamp source, `/api/issues`, is 6.2 MB on this repository.
  - The server refused a store kept in its own Git repository unless that
    store sat inside another Git checkout.

- **List envelope.** Server list reads return bare arrays; they adopt the
  `{count, <collection>}` envelope.
- **Document search rule in the core.** Which documents are searchable is
  decided in `crates/server/src/routes.rs`. The rule moves into the core
  (`@/inv/architecture-dependency-direction`), and the CLI can then offer
  document search. With the store in its own repository (`@/charter/D-28`) an
  agent cannot grep it.
- **Gate registry detail.** `jit item list --kind gate` gives each gate's key
  and description. An agent choosing a gate also needs its checker, mode, and
  stage, which today it reads from `gates.toml` by hand.

### Viewer needs that are not CLI gaps

- Timestamps and node state: agents read them per issue with `jit issue show`
  and `jit issue status`.
- Raw files and document history: agents use `jit doc dir`, the filesystem,
  and git.
- Change notification: a turn-based agent does not need it.

## Not drawn yet

- The expanded view of one group in the open-work graph.
- The "Around one issue" and "One container" scopes of the graph.
- The level switch for lanes and groups.
- Light theme.
