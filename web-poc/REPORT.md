# Web UI 2.0 proof of concept: report

Measured on 2026-11-24 against `jit-server` 1.0.0 at commit 741271166, with no
Rust changes. The design is `dev/tasks/webui-2.md`. The PoC builds all three
display styles of its "Mockups" section in two stacks, and the decisions in
that draft override the mockups. How to run and validate the PoC is in
[README.md](README.md).

**Recommendation: Preact + htm, served without a build step.** The numbers
and the reasons follow.

## Data sets

| | This repository | gf2 |
|---|---|---|
| Issues in `/api/graph` | 2049 | 1451 |
| Issues in `/api/issues` (archived excluded) | 1998 | 1437 |
| Open issues | **5** (3 backlog, 2 ready) | 183 (98 ready, 61 backlog, 24 in progress) |
| Dependencies between open issues | 3 | 188 |

The draft counted 12 open issues in this repository on 2026-11-22. At
741271166 it has 5. gf2 is reported as numbers only. Its store was served from
a private copy and nothing derived from it is committed.

## Stacks compared

| Stack | Why it was chosen |
|---|---|
| **Preact 11 + htm 3** | The smallest component model with hooks and keyed DOM diffing. Tagged templates replace JSX, so the source runs in the browser as written. Contributors who know React can read it. |
| **Plain TypeScript** | The lower bound: no runtime dependency. Views are functions that return escaped HTML strings (`html.ts`, 20 lines), and one delegated listener per event type reads `data-*` attributes. esbuild bundles it. |

Solid and Svelte were not built, because each needs a compiler and so a build
step for any edit. Lit was not built, because shadow DOM gets in the way of the
shared stylesheet.

Both stacks import one set of stack-neutral modules in `shared/`, written as
JSDoc-typed ES modules. These are the view models (one per screen), the
layered DAG layout that replaces dagre, URL state, the API reads, and the CSS.
Each stack's code is rendering only. The two stacks produce the same DOM, so
the readability measurements apply to both.

## Measurements

### Size

| | Preact + htm | Plain TypeScript | Current `web/` |
|---|---|---|---|
| Runtime dependencies (transitive) | 2 (`preact`, `htm`) | 0 | 16 direct, 289 transitive |
| Dev dependencies (direct) | 4 (Biome, TypeScript, preact-render-to-string, esbuild for the release bundle) | 3 (Biome, TypeScript, esbuild) | — |
| Shipped files | 19 | 3 | 7 eager assets |
| Shipped bytes | 93.9 KB | 36.8 KB | 1079 KB eager JS + CSS |
| Shipped gzip bytes | 34.5 KB | 13.1 KB | 335 KB |

Preact ships its sources unminified, one file per module. Bundling and
minifying the same sources with esbuild gives 42.9 KB raw and 16.5 KB gzip.
The 34.5 KB is the cost of having no build step. After the phone layout and
the markdown descriptions (see below), the Preact stack ships 107.1 KB, or
39.0 KB gzip. With the release bundle (see the last section), it ships 3
files: 73.6 KB, or 26.4 KB gzip.

### Lines per view

These are non-blank, non-comment lines from `measure/metrics.mjs`.

| Screen | Preact view | TS view | Shared view model |
|---|---|---|---|
| 1 Timeline | 77 | 63 | `timeline.js` 66 |
| 2 Container in time | 73 | 58 | `container.js` 97 |
| 3 Open-work graph | 64 | 53 | `openwork.js` 40 |
| App shell (routing, bar, refresh, URL) | 101 | 151 + `html.ts` 20 | `params.js` 50, `api.js` 25 |
| **Stack total** | **315** | **345** | |

Shared modules used by more than one screen: `model.js` 157 (open work,
levels, coverage, grouping, and then the scene, since moved to `scene.js`), `layout.js` 126, `time.js` 133,
`brush.js` 14, `measure.js` 37, and `style.css` 108. Shared total: 853 lines.

### Render time

Medians on headless Chromium at 1440×900. The first render includes fetching
the snapshot. The re-render is a URL change followed by two animation frames.

| | Preact, this repo | Preact, gf2 | TS, this repo | TS, gf2 |
|---|---|---|---|---|
| First render (ms) | 220–245 | 190–207 | 188–202 | 152–172 |
| Re-render median (ms) | 65 | 65–66 | 32 (container 132) | 32 |

Preact's extra frame comes from its batched render scheduling. The TS stack
replaces the whole canvas with `innerHTML`, which costs 132 ms on this
repository's largest container (39 bars and their edges). Neither stack is slow
enough to matter at these sizes.

### Card threshold (screen 3)

**Definition.** Open issues are added as prefixes in dependency order
(`limit=k`). The threshold is the largest k at which every card title renders
at the minimum font size or larger, with no overlap and inside the window.
`shared/measure.js` reads the rendered DOM, and the effective font size
includes CSS transform scale. Card geometry scales with the font: a card is
16.5F × 4.75F, with gaps of 3F between layers and 0.75F within a layer.

| Viewport | 11 px | **12 px** | 13 px | 14 px |
|---|---|---|---|---|
| 1280×800 | 72 | 55 | 50 | 36 |
| 1440×800 | 72 | 66 | 50 | 45 |
| **1440×900** | 78 | **72** (60 top-to-bottom) | 55 | 50 |
| 1920×1080 | 118 | 118 | 98 | 91 |

These are gf2's thresholds, identical in both stacks. The table was re-measured
on the Preact stack after the phone-layout change, which wraps long layers;
the TS stack uses the same layout module. The wrap raised two cells:
1280×800 at 11 px went from 60 to 72, and top-to-bottom from 54 to 60. This
repository has 5 open issues; every cell is 5 and every card fits. 1440×800
approximates a 1440×900 window minus browser chrome.

- **The threshold is set by geometry, not by the data.** At 1440×900 and
  12 px it equals the card grid's capacity: 6 columns × 12 rows = 72. gf2's
  open DAG is shallow, so layers and the grid of unconnected issues fill the
  grid. Only at 1920×1080 does layer depth bind (118, against a capacity of
  120).
- **It is sensitive to both proposed defaults.** Going from 12 to 13 px drops
  it from 72 to 55 (−24 %). Losing 100 px of height to browser chrome drops it
  to 66.
- **Groups fit once long layers wrap.** At 1440×900 and 12 px, gf2's 4, 19,
  and 20 groups at its three container levels (counting Ungrouped) all fit.
  Before the wrap, the 20 groups at the deepest level did not (titles at
  10.8 px). A view that still does not fit, such as an expanded large group,
  now scrolls at full size instead of shrinking.

**Proposal.** Replace the fixed threshold with the layout's own answer: show
cards when the card layout fits at the minimum font size (layout `scale` = 1),
and groups otherwise. The layout computes this anyway (`layoutDag(...).scale`),
so the threshold needs no number of its own and follows window size and font
size (`@/inv/one-computation`). The PoC keeps a fixed default of 40 and the
`threshold` URL parameter only to measure.

### Grouping level

The default follows the owner's rule: the lowest declared container level at
which more than half of the open issues have a container, as the core's
resolved `parent` chain gives it; failing that, the best-covered level, ties
toward the lower level. A container level is any declared level except the
deepest, because the API does not expose `label_associations`.

| Level (declared types) | This repo: coverage of 5 open | gf2: coverage of 183 open | gf2 groups / Ungrouped / group edges |
|---|---|---|---|
| 1 (milestone) | **5 (100 %)**, default | 144 (79 %) | 3 / 39 / 4 |
| 2 (epic) | 2 (40 %) | **172 (94 %)**, default | 18 / 11 / 15 (weight 21) |
| 3 (story, planning, breakdown) | 0 (0 %) | 21 (11 %) | 19 / 162 / 20 |

The timeline applies the same rule over open issues. For this repository that
gives milestone lanes (two lanes). Computing coverage over the issues the
timeline shows (closed in range plus open) instead picks level 3, with 182
lanes. Neither matches the mockup's epic lanes; level 2 must be selected
through the switch. **The rule fits gf2 and fits this repository poorly while
it has 5 open issues.** The owner may want the timeline's default computed
over closed work in the range instead, at the levels that hold more than one
lane.

## Behaviour that separates the stacks

1. **The TS stack loses DOM state on every change.** A full `innerHTML`
   re-render resets scroll and focus. With the container plot scrolled to
   400 px, selecting a bar leaves Preact at 400 and resets the TS stack to 0.
   Each TS view would need hand-written scroll and focus restoration, or a
   keyed DOM diff, which Preact, hooks, and htm provide in 7.2 KB gzip.
2. **Interaction wiring in the TS stack is untyped.** Handlers are `data-*`
   strings that the shell dispatches in one delegated listener per event, so
   the compiler cannot check that a view's attribute has a handler. A drag
   gesture becomes module-level mutable state in the shell. This is why the
   TS shell has 151 lines against Preact's 101.
3. **The TS stack ships 2.6× fewer gzip bytes and has no dependencies.**
   Both stacks are an order of magnitude below the current UI (335 KB), so
   the difference does not decide.
4. **Preact runs from source.** Editing a view and reloading the page is the
   whole development loop. The TS stack needs esbuild between edit and
   reload.

## Recommendation

Use **Preact + htm without a build step in development**:

- vendored ESM files behind an import map;
- an esbuild bundle for release, the files `dist/` ships;
- JSDoc types checked by `tsc --checkJs`;
- view models and layout as plain modules, as in `shared/`.

Development runs the sources as they are, which keeps the "read one module,
copy its shape" loop intact. The owner chose to bundle for release and keep
the 60 KB bound: the release bundle ships 26.4 KB gzip, and the same sources
unbundled would ship 53.8 KB.

## The "hackable" bound

`measure/budget.test.mjs` enforces these numbers today against the Preact
stack. The rebuild keeps the test and its numbers.

| Bound | Value | PoC today |
|---|---|---|
| Runtime dependencies, transitive (on-demand renderers excluded) | ≤ 2 | 2 |
| Lines per view module (non-blank, non-comment) | ≤ 120 | ≤ 99 |
| Lines in the app shell | ≤ 160 | 115 |
| Lines per shared module (view model, layout, model) | ≤ 160 | ≤ 152 |
| Shipped bytes, gzip, all files in `dist/` (the release bundle) except on-demand renderers | ≤ 60 KB | 42.2 KB |
| On-demand renderers, gzip: JS, CSS, and fonts (KaTeX) | ≤ 400 KB | 340.2 KB |

The rebuild adds two structural checks:

- A view is one view module plus one view-model module, registered by one
  entry in a view table.
- A renderer is one module plus one entry in the renderer table.

A test asserts that each table entry resolves and that no other module names
a view or a renderer.

## Proposed success criteria for the rebuild

1. **Screens.** Timeline, container in time, open-work graph, results on an
   issue, and a container's artifacts are each implemented. Each view, each
   selected issue, and each opened artifact has a URL in the agreed address
   forms.
2. **Server reads.**
   - The viewer reads only the snapshot read, per-issue reads, document reads,
     and the change stream.
   - Blocked state, open state, and container membership at every declared
     level come from the core in the snapshot. The viewer computes geometry
     and time only.
   - A test fails if a viewer module walks `parent` chains or names a state
     other than for display.
3. **Live updates.**
   - Change events name issues and document files.
   - A regression test shows that an idle server emits no change event when
     it serves `/api/graph` or the snapshot.
   - The viewer subscribes to the stream and refetches only the named issues
     and files.
4. **Readability.**
   - The open-work graph shows cards exactly when the card layout fits at the
     minimum title size in the current viewport, and groups otherwise.
   - A browser test at 1440×900 shows cards at the grid capacity and groups at
     one issue more.
   - When even groups do not fit, the view scrolls and keeps titles at the
     minimum size.
   - The minimum size and the viewport are named constants, approved by the
     owner.
5. **Grouping.**
   - The default level follows the owner's rule, and the level switch is
     recorded in the URL.
   - Ungrouped is one group or lane, shown last, with its count.
   - Tests use a fixture with arbitrary type names. A check finds no type name
     from this repository's or gf2's configuration in the web sources.
6. **Time views.**
   - The axis is zoomable.
   - Bars have a minimum width of 6 px.
   - A bar without `claimed_at` starts at `first_ready_at`, then `created_at`,
     and is hatched.
   - Scroll and selection survive a re-render (browser test).
7. **Budget.** `budget.test.mjs` passes with the numbers above.
8. **Validation.** `npm run lint` (Biome and `tsc`), `npm test`
   (`node --test`), and a browser suite run in the `npm-ci` gate, replacing
   today's web validation line in `CLAUDE.md`.
9. **Cutover.**
   - `web/` and the endpoints the snapshot supersedes (`/api/graph`,
     `/api/issues`) are removed.
   - The Docker topology of `@/charter/D-10` serves the new files.

## Surprises in the API's shapes

1. **`/api/graph` nodes carry more than the draft lists:** `parent`,
   `children`, `cluster`, and `rank`, taken from the core's hierarchy
   resolution. `parent` made core-resolved grouping possible without
   `label_associations`.
2. **`/api/config/hierarchy` cannot say which levels are containers.** It
   drops `label_associations`, so the PoC treats every level but the deepest
   as a container level. Lanes are named by the container's title, because
   the membership label (such as `epic:separate-store`) cannot be identified.
3. **`/api/issues` excludes archived issues and `/api/graph` includes them**
   (2049 against 1998 here, 1451 against 1437 in gf2). A join by id leaves
   archived graph nodes without records. The PoC now also reads
   `/api/issues?state=archived` (see "Archived issues" below).
4. **`/api/issues` is the only source of timestamps, and it is heavy:**
   6.2 MB here and 4.7 MB in gf2, because it carries every description.
   `/api/graph` is 1.39 MB and 0.91 MB. The time views need 4 timestamps and
   gate times per issue.
5. **The same field has two names:** a graph node's title is `label`, and an
   issue record's is `title`. Edges are `{from, to}`, where `from` depends on
   `to`, and nothing in the shape says which way.
6. **No read says which states are terminal.** The viewer hard-codes
   `backlog`, `ready`, `in_progress`, and `gated` as open.
7. **Dependencies in `/api/issues` carry only `id` and `short_id`.** Titles
   and states need a join against the whole list.
8. **`gates_status` includes pending gates with an `updated_at`** (16 here,
   259 in gf2). A time view that plots gate times must filter by status.
9. **`/api/health` `project_name` is the checkout's directory name.** A
   worktree shows `poc-webui-2`.
10. **The server refuses a store that is its own Git repository unless the
    store sits in another Git checkout.** Serving a read-only copy of gf2's
    store required `git init` around it.
11. **The change stream reports the server's own reads** (known, see the
    draft). The PoC loads once and offers **Refresh**.
12. **Failures carried no error body** before 3a0f1a15a. Every route now
    answers a failure with `{"error": {code, message}}`. The PoC reads it in
    one place (`failure` in `shared/api.js`), and shows the server's
    message where it showed a bare failure: gate runs, the item page, item
    lists, documents and repository files, and the snapshot load. The PoC had
    no special case for empty 500 bodies to remove.

## Phone and foldable layout (Preact stack)

Added on the owner's report that the PoC looked poor on an Oppo Find N5, on
both the outer and the inner screen. The changes live in `shared/`, so the TS
stack inherits the CSS and the view models, but its views were not reworked.

- **Header.** It wraps and never leaves the screen. Controls are at least
  36 px tall on touch screens.
- **Side panels.** Below 900 px (`NARROW`), the "Now" column and the issue
  detail stack under the main content. Selecting a bar on a narrow screen
  scrolls the detail into view.
- **Timeline lanes.** They scroll sideways with a sticky label column. The
  track keeps at least 560 px, and axis ticks are computed for its real width.
- **Container plot.** It keeps at least 600 px and scrolls sideways. On touch
  screens, drag-to-zoom gives way to scrolling, and a "Zoom in" button joins
  "Zoom out" and "Reset". The histogram's range drag works by touch.
- **Graph.**
  - The graph is drawn at full size and scrolls when it does not fit, instead
    of shrinking below 12 px.
  - Narrow screens default to the top-to-bottom orientation, and cards narrow
    to fill whole columns.
  - The layout fills the cross axis first, wrapping long layers, and scrolls
    along the main axis.
- **Mobile browsers.** `text-size-adjust: 100%` stops font inflation, and the
  app height uses `100dvh`.

**Check.** `measure/responsive.mjs` checks every view under mobile emulation
(device scale factor 3, touch) at 360, 390, 412, 700, 760, and 800 px wide.
It checks for:
- sideways page scroll;
- header controls off screen;
- a squeezed main column;
- text below 12 px;
- overlapping titles;
- controls shorter than 36 px.

All 18 cases pass on this repository and on gf2. The Find N5's exact CSS
viewports were not known, so the check covers both ranges.

## Issue detail order and markdown

On the owner's decision, the detail pane shows, in order:
1. id, title, and one status line (state · assignee · priority);
2. the description, rendered as markdown;
3. "Depends on" and "Unblocks", each cut to 5 entries with "and N more";
4. time and labels, collapsed in a `<details>` element.

The markdown renderer is the PoC's own:
- `shared/markdown.js` (98 lines) parses headings, paragraphs, lists, fenced
  code, quotes, rules, pipe tables, inline code, strong, emphasis, links, and
  TeX math (see "Math" below), into data;
- `preact/src/markdown-view.js` (69 lines) renders it, so Preact escapes
  every text node except KaTeX's output;
- raw HTML stays text, and links other than web, relative, and fragment
  targets render as text;
- underscore emphasis is not parsed, because descriptions are full of
  identifiers such as `gates_status`.

The renderer costs 2.6 KB gzip and keeps the budget. Packaged renderers
would each add a third runtime dependency, which breaks the ≤ 2 bound. Both
also return HTML strings that would need a sanitizer:

| Renderer | gzip | Runtime dependencies after |
|---|---|---|
| `marked` 18.2.1 | 15.6 KB | 3 |
| `snarkdown` 2.0.0 | 1.0 KB | 3 |

The TS stack's detail pane keeps the old order.

## Gates in the issue detail

On the owner's decision, a Gates section follows "Depends on" and
"Unblocks":
- one row per entry of `gates_required`;
- the status comes from `gates_status`, and a gate with no entry there is
  pending;
- rows sort failed, then pending, then passed, in declared order within a
  status;
- each row shows the key, the status, and when the status last changed;
- opening a row shows that gate's latest run: result, exit code, time,
  duration, who ran it, and the findings summary or verdict.

`/api/issues/:id/gate-runs` is fetched once, when a row is first opened.
Opening two rows makes one request. `shared/gates.js` (26 lines) holds the
ordering and the latest-run choice, and `preact/src/gates-view.js` (35 lines)
renders them.

**Surprise.** Gate runs from `/api/issues/:id/gate-runs` carry `stdout`,
`stderr`, and `inputs_digest`, which the draft's comparison table lists as
CLI-only. `findings` is optional: 84 of 233 sampled runs here have it. A
failed review run without findings explains itself only in `stderr`, and the
PoC does not show `stderr`.

The detail-pane styles moved from `shared/style.css` (then 159 lines against
the 160 bound) to `shared/detail.css`, one stylesheet per concern. The Preact
stack ships 41.5 KB gzip with this section.

## Documents and artifacts (Preact stack)

On the owner's decision, the Preact stack displays documents in three places:
- a **Documents section** in the issue detail, after the description;
- a **document view** at `?view=doc&id=<short-id>&path=<path>#<fragment>`;
- an **Artifacts tab** on a container.

**Documents section.** It lists each `documents` entry with its label (the
address path when there is none) and `doc_type`. It shares one list component
with the Artifacts tab; see "Document lists" below.

**Document view.** "Copy address" copies `<short-id>/doc/<path>[#fragment]`.
Without the Clipboard API, as on plain HTTP off localhost such as a tailnet
address, it falls back to a hidden field. The file is read from
`/api/issues/:id/documents/:path/raw`, where `:path` is the repository-relative
path encoded as one segment (`/` as `%2F`).

**Renderer table** (`preact/src/renderers.js`). Adding a format means one
entry and one component. Each entry names its extensions, its declared
formats, whether it is shown from its URL, the fragments it accepts, and the
element a fragment scrolls to:

| Renderer | Fragment | Notes |
|---|---|---|
| markdown | `#<heading-slug>` | The description renderer; headings carry their slug as `id`. |
| csv | `#row-N`, the Nth data row after the header | `#` comment lines are skipped; at most 2000 rows are drawn. |
| image | none | Drawn from its URL. |
| html | passed through as the page's own hash | Sandboxed iframe (`allow-scripts allow-popups`) with full-screen and new-tab controls. The repository's reveal.js talk renders with its vendored assets through `/api/raw/*path`. |
| text | `#L10` or `#L10-L20` | The fallback. Clicking a line number selects it, and shift-click extends the range. |

- A file whose content type is not text is offered as a download.
- An unknown or stale fragment opens the file at the top with a visible
  notice.
- Pure helpers live in `shared/documents.js` (79 lines): the renderer choice,
  the CSV parser, the fragment parsers, heading slugs, addresses, and the
  subtree walk.

**Artifacts tab.** It lists the documents of the container and of every issue
under it, one group per issue. "Under it" follows the `children` that
`/api/graph` resolves. "Document lists" below covers its chips, folding, and
orders.

**Checks.**
- `measure/responsive.mjs` now also covers the Artifacts tab and a document:
  30 of 30 cases pass on each data set.
- Tests cover the renderer lookup, CSV comment skipping and quoting, the
  fragment forms, each renderer's fragment acceptance, addresses, and the
  subtree walk.
- The Preact stack ships 131.8 KB, or 49.2 KB gzip, within the 60 KB bound.

**Surprises.**
1. **Documents carry `origin`.** Both `/api/issues` and `/api/issues/:id`
   report `owned` or `external` on every entry (167 owned and 417 external
   here). The draft's "server documents lack `origin`" no longer holds at
   741271166.
2. **The declared `format` is unreliable.** 34 of 584 documents here and
   40 of 211 in gf2 declare `markdown` for other file types (JSON, shell,
   Python, Rust, TSV). The table therefore picks by extension and consults
   the format only for a path without one. 200 documents here carry no
   `format`, and `doc_type` is null on owned files.
3. **No read gives an issue's document directory.** The address needs the
   path below it. For an owned file, the PoC cuts the path after the segment
   that starts with the issue's short id (the `docs/<short-id>[-slug]/`
   layout). A linked file keeps its repository path, as the convention says.
   The rebuild needs the directory, or a directory-relative path, in the
   document listing.

## Container overview and gate output (Preact stack)

**Overview tab.** A container has Overview, Time, and Artifacts tabs.
- Overview shows the container's own detail through the same `IssueDetail`
  component (`preact/src/issue-detail.js`) that every other pane uses.
- Without a `tab` in the URL, a container opens on Artifacts when it or any
  issue under it has documents, and on Overview otherwise
  (`defaultTab` in `shared/container.js`).
- Clicking the container's title or id selects Overview.

**Gate output.**
- For an expanded gate row, the latest run shows the last 20 lines of its
  `stderr` in a scrollable monospace block, collapsed. It appears when the run
  failed or errored, or has no `findings`, and only when `stderr` is not
  empty (`stderrTail` in `shared/gates.js`).
- A "Show output" toggle holds the full `stdout` and `stderr`.
- The text renders as text nodes, never as HTML.
- An `errored` status sorts with `failed`.

`responsive.mjs` adds the Overview tab, and 36 of 36 cases pass on each data
set. The Preact stack ships 50.4 KB gzip.

## Clickable cards and the issue view (Preact stack)

- **Issue view.** `?view=issue&id=<short-id>` shows one issue's detail as a
  full-width page, the URL form of the draft's `/issue/<id>` address. It uses
  the same `IssueDetail` component as the container view, the Overview tab,
  and the graph. A container gets a "Container view" button, and an issue
  under another links to its parent.
- **Routing.** One table, `cardRoute` in `shared/routes.js`, says where each
  card kind leads:
  - a "Now" card, and a "Depends on" or "Unblocks" entry in any detail pane,
    open the issue view;
  - a graph issue card selects the issue (`sel` in the URL) and shows its
    detail beside the graph, or below it on a narrow screen, with a link to
    the issue page;
  - a group card expands or collapses its group.
- **Keyboard and copy.**
  - Each card is a stretched `<button>` with the issue id as a second button
    that copies the address (`<short-id>`). Both are reachable by Tab, and
    Enter works.
  - The same copy control sits on the id in every detail header and in the
    container header.
  - Dependency entries are links with real `href`s.
- **Graph sizing.** The graph's drawing area now sits in a sized wrapper, so
  scrolling no longer depends on absolutely positioned overflow.
- **Checks.**
  - `responsive.mjs` adds a graph selection and an issue page: 48 of 48
    cases pass on each data set.
  - A routing test sends each card kind through the URL state and checks the
    resulting view.
  - A view test checks that every card is a button and that each id is a
    copy control.
  - A re-run of the gf2 threshold scan after this change gives the same
    table as before.

**Budget.** The Preact stack ships 142.9 KB, or 53.8 KB gzip, against the
60 KB bound. Most of the 6 KB left goes to the next feature or two. The
largest share is unminified source, the cost of having no build step; an
esbuild bundle of the same sources would ship 22.8 KB of JavaScript plus
3.9 KB of CSS, gzip: about half. If the
rebuild keeps the bound, it either bundles for release or raises the bound
with that reason.

## Release bundle (Preact stack)

The owner chose to bundle for release and keep the 60 KB bound.

- **Development is unchanged.** `preact/index.html` runs `src/` and `shared/`
  through its import map, with no build step.
- **`npm run build` bundles.** esbuild 0.28.2, a new dev dependency, bundles
  and minifies `src/main.js` and the vendored runtime into `dist/app.js`, and
  both stylesheets into `dist/app.css`. `dist/index.html` is the development
  page without the import map, linking the two files. The build fails if the
  page changes shape so that the rewrite misses.
- **No source changed.** Runtime dependencies stay at 2.
- **Content-hashed names.** jit-server sent no `Cache-Control`, so browsers
  kept a stale bundle until a forced reload. The build now names the bundle
  `app.<hash>.js` and `app.<hash>.css`, with the first 10 hex digits of each
  file's SHA-256, and `dist/index.html` references those names. KaTeX lives
  under `dist/katex/<version>/` with a hashed module. Since 3a0f1a15a,
  `--web-dir` serves every file with `Cache-Control: no-cache`, so
  `index.html` revalidates; the hashed names keep a changed bundle from
  meeting an old cache entry.

| Shipped from `dist/` | Files | Bytes | Gzip |
|---|---|---|---|
| Unbundled copy (before) | 33 | 142.9 KB | 53.8 KB |
| Release bundle | 3 | 73.6 KB | 26.4 KB |

The bundle is 22.8 KB of JavaScript and 3.4 KB of CSS, gzip, plus the page.
`budget.test.mjs` measures `dist/` as before, so the bound now applies to the
bundle, with 33.6 KB of headroom at this commit. `responsive.mjs` passes 48 of 48 cases on
each data set against the bundled page.

## Item routes (server)

The Project screen reads declared items through four new routes in
`crates/server/src/routes.rs`. Each is a thin adapter over an existing core
read and serializes the core's response type.

| Route | Core read | Response |
|---|---|---|
| `GET /api/items?kind=<kind>` | `ItemOps::list_items` | `{count, items}`, as `jit item list --json` |
| `GET /api/items/search?q=<text>&kind=<kind>` | `ItemOps::search_items` | `{count, items}`, as `jit item search --json` |
| `GET /api/items/show?id=<address>` | `ItemOps::show_item` | as `jit item show --json` |
| `GET /api/config/item-kinds` | `domain::item::resolve_item_kinds` over the captured config | name, aliases, scope, source of truth, source, link namespaces |

- The address goes in a query parameter because an engine address contains
  slashes and the item routes share the `/items/` prefix.
- The kinds route has no CLI counterpart. The viewer needs each kind's scope
  for its tabs and its link namespaces for the linking issues, and no other
  read reports them.
- Four route tests in `routes.rs` check that each route serves the core's
  result, that an unknown item is 404, and that every declared kind is served
  with its scope and link namespaces.

Gaps in the core, recorded and left unfixed:

- **An item read returns only the id and the parsed text.** The exact source
  text is `#[serde(skip)]`, and a registry entry's other fields (an
  invariant's own kind or its enforcer) are dropped. `links` survives only for
  registry kinds that declare `link-fields`.
- **A malformed address was a server error.** `jit item show @/nope` failed
  with `GENERIC_ERROR`, so the route answered 500 instead of 400. Fixed on
  main (3a0f1a15a): it answers 400 `INVALID_ARGUMENT`, and another project's
  address answers 404 `ITEM_NOT_FOUND`. The item page shows the server's
  message under "Not an item address" or "No item".
- **No read lists the issues that link to an item.** The viewer derives them
  from labels in the snapshot (see the Project screen below), which is
  tracker semantics in the viewer (`@/inv/one-computation`).

## Project screen (Preact stack)

`?view=project` shows the store's declared vocabulary; `?view=item&id=<address>`
shows one declared item. Everything named comes from the store's
configuration: kinds from `[item_kinds]`, levels from the hierarchy, and
namespaces from the namespace registry.

- **Kind tabs.** One tab per declared kind: project kinds first, then issue
  kinds, each in name order. Without a `kind` parameter the first project kind
  opens. A project kind lists all its items. An issue kind lists nothing until
  searched, because this repository holds 7,086 requirements. Lists stop at
  200 entries and say how many there were.
- **Search.** The search box searches the open kind through
  `/api/items/search`, and the query is kept in the URL (`q`).
- **Item page.** It shows the address with a copy control (the engine's
  canonical form), the text as markdown, and the source: the owning issue,
  linked, or the kind's source file with its source of truth. It also shows
  registry `links`, when present, and the issues that link to the item.
  - A linking issue carries a label `<ns>:<address>`, where `<ns>` is one of
    the kind's link namespaces and the address names the item. Aliases are
    resolved, and an issue-scope address matches on a short-id prefix.
  - The engine's two-segment sugar is not matched.
- **Gate items.** When an item's kind reads a file named `gates.toml` (the
  gate registry, `@/charter/D-2`) and its self-id is a declared gate key, the
  page shows the gate's title, stage, mode, and checker from `/api/gates`. It
  also shows how many issues require the gate. Issues link to gates through
  `gates_required`, not labels, so "Linked from" is empty for gates.
- **From an issue.** The issue detail has a collapsed "Declared items"
  section. On first open it reads `/api/items/search?q=<short-id>` and keeps
  the items whose scope is that issue.
- **Reference panels.** The Hierarchy tab lists levels with their types and
  marks strategic types. The Namespaces tab lists each namespace's
  description, its uniqueness, and the kinds that link through it.

What the item page cannot show, because the core does not serve it (see
"Item routes" above):

- the item's exact source text, or its line in the source file;
- a registry entry's other fields, such as an invariant's own kind or its
  enforcer;
- the issues linking to an item, as the core computes them. The viewer
  matches labels itself, and a gate is tied to its registry by file name. A
  core read for an item's backlinks and its typed registry record would
  remove both.

Checks:

- 7 shared tests cover kind order and default, address parsing (aliases,
  scopes, sugar), linking issues, the gate match, required-by, hierarchy
  levels, and the list cap. A view test checks that an item row links its page
  and copies the canonical address.
- `responsive.mjs` adds the Project screen, both reference panels, and an item
  page: 72 of 72 cases pass on each data set.
- Budget: the release bundle ships 82.9 KB, or 29.1 KB gzip. The new screens
  are 66 lines (`project-view.js`) and 72 lines (`item-view.js`), and
  `shared/project.js` is 44 lines.

## Archived issues (Preact stack)

The viewer now shows archived issues. `/api/graph` already held their nodes,
and their children (done or rejected) were already in the records. What was
missing was the archived issues' own records, which `/api/issues` leaves out
by default. Without them, an archived container opened with an empty
Overview, its own documents were missing from Artifacts, and its documents
did not open.

- **Shape.** The snapshot load reads `/api/issues?state=archived` beside
  `/api/issues`: one more request to an existing route, with no server change.
  No switch was added. Archived issues are terminal like done ones, and the
  views already treat terminal issues by their timestamps. The rebuild's
  snapshot read (see "Proposed shape" in the draft) covers every issue and
  removes the second request.
- **Reaching them.** An archived container is a timeline lane once the range
  covers its closing date, and the lane opens its container view. Its Overview
  shows the issue detail with the state `archived`. It opens on Artifacts when
  it has documents.
- **HTML decks.** A deck opens full-width in the sandboxed frame. The server
  injects a `<base href>` under `/api/raw/`, so sibling stylesheets and
  `../figures/*.svg` resolve. The server needed no change for this.

Checks, on gf2 as numbers only:

- **Data.** 14 archived issues, all with children, 8 of them with documents.
  The 8 hold 9 HTML files.
- **Decks.** For each of the 8, the container view opens on Artifacts, the
  Overview shows `archived`, and the first HTML deck renders 1,400 px wide in
  a 1,440 px window. Every resource it requests under `/api/raw/` answers
  200: 2 stylesheets in each deck, plus 3 SVG figures in each of the 2 decks
  that have them. Every SVG renders.
- **Reachability.** At the default level, all 14 archived containers are
  lanes over the full time range, and 6 within the default range.
- **Tests.** A shared test feeds `loadSnapshot` a fake read and checks that an
  archived container's record arrives, and that its container view opens on
  Artifacts with an archived Overview.
- **Layout.** `responsive.mjs` passes 72 of 72 cases on this repository and on
  gf2. The release bundle ships 29.1 KB gzip.

## Structured documents: JSON, JSON Lines, TOML (Preact stack)

Three new entries in the renderer table share one collapsible-tree component,
`preact/src/tree-view.js`:

| Entry | Extensions | Parser |
|---|---|---|
| `json` | `.json` | `JSON.parse` |
| `jsonl` | `.jsonl`, `.ndjson` | one value per non-blank line; the root folds one entry per line |
| `toml` | `.toml` | `shared/toml.js`, written for the PoC (139 lines) |

- **Tree.** The root is open, and so is every node on the fragment's path.
  A branch shows its size (`{4}`, `[12]`) and draws its children only while
  open, at most 2,000 of them, with a count of the rest, as CSV caps its rows.
  Clicking a key selects its path as the fragment, so the copy-address control
  copies `…/evals.json#evals/0/prompt`.
- **Fragments.** A fragment is a path of object keys and array indexes from
  the root, such as `results/0/score`, with `/` and `%` in a key
  percent-encoded. An array index counts from 0, JSON Lines included. A path
  that names no node shows the stale-fragment notice.
- **Parse failures.** Text that does not parse renders through the text
  renderer under a notice, and its `#L10-L20` fragments keep working.
- **TOML fits the budget.** The reader handles tables, arrays of tables,
  dotted and quoted keys, all four string forms, numbers, booleans, arrays,
  and inline tables. Dates stay strings, and a key defined twice keeps its
  last value. Against Python's `tomllib` it gives the same values for all 55
  tracked TOML files in this repository and all 6 in the gf2 store.

Two findings:

- **The server labeled `.jsonl` `application/octet-stream`.** The document
  view used to offer such a file as a download, so it began reading any body
  that decodes as UTF-8 without NUL bytes as text (`decodeText` in
  `shared/documents.js`). Fixed on main (3a0f1a15a): `.jsonl` is
  `application/jsonl`. The sniffing stays, because the server types files by
  extension. 73 documents here and 16 in gf2 are text that arrives as
  `application/x-sh` or `application/octet-stream`: shell scripts,
  extensionless files, `.lean`, `.sage`, `.g`, and `.patch`.
- **The one `.jsonl` document in this repository is not JSON Lines.** It holds
  pretty-printed objects spread over many lines, so it renders as text under
  the notice.

Checks:

- 4 shared tests cover the TOML reader on a feature sample, malformed TOML,
  JSON Lines, and path fragments. 4 view tests cover the tree: root and
  fragment path open, one folded entry per JSON line, TOML, the text
  fallback, and the per-branch cap. A further test covers `decodeText`.
- In the browser, every JSON document (142 here, 20 in gf2) and every TOML
  document (29 here) renders as a tree. On each data set, a clicked leaf's
  path lands in the URL. After a reload it is marked and scrolled into view,
  with no stale notice.
- `responsive.mjs` adds a JSON document: 78 of 78 cases pass on each data
  set.
- Budget: the release bundle ships 88.0 KB, or 31.2 KB gzip, against the
  60 KB bound. Of the 2.1 KB gzip this change adds, most is the TOML reader.

## Document lists: roll-up, folding, order (Preact stack)

The owner has not decided on core document types. This change tests how far
collapsing and rolling up go without them. One component,
`DocList` in `preact/src/artifacts-view.js`, serves the Artifacts tab and the
issue detail's Documents. Its pure parts live in `shared/doclist.js`.

- **Kinds.** Each file's kind follows from the renderer that would show it:
  html is Pages, markdown is Markdown, image is Images, and csv, json, jsonl,
  and toml are Data. A file left to the text renderer is Styles when its
  extension is a style sheet or a web font (`css`, `scss`, `sass`, `less`,
  `woff`, `woff2`, `ttf`, `otf`), and Code otherwise. That rule is one small
  table next to `RENDERERS`.
- **Roll-up chips.** The chips count files per kind, such as
  `All 172 · Pages 2 · Markdown 102 · …`. A chip filters the list (`dkind` in
  the URL). The filter applies to files before folding, so a deck folder
  filtered to Pages shows the deck alone.
- **Issue groups.** Each issue is a two-line row. The first line is the
  original Artifacts heading, bold `<short-id> <title>` at 12 px with the id in
  monospace, after the disclosure marker. The second line is the roll-up,
  muted at 11 px, with the count first, such as
  `13 files · md 7, json 2, sh 2`. The marker sits in its own grid column, so
  every roll-up starts at the title's x. On narrow screens the title wraps and
  the roll-up stays below it; the whole row is the tap target. Folder rows use
  the same two lines, with `+ 3 styles` or `3 svg + 1 py` below the name.
  The roll-up's 11 px is under the 12 px floor that `responsive.mjs` holds for
  primary text, which the owner's "smaller" asks for. Every group
  starts closed, on the owner's decision. **The open state is in the URL**:
  `dtoggle` lists the short ids of the open groups. A list of 79 groups stays
  under 720 characters even with every group open. A single-issue list (the
  issue detail) has no group row.
- **Folder folding.** A file below the issue's own directory folds under its
  first folder there. Any other file folds under its directory.
  - A folder whose top level holds exactly one page (html or md) shows as that
    file, such as `presentation/talk.html + 3 styles`, and its other files
    fold under it.
  - Any other folder shows counts, such as `figures/ 3 svg + 1 py`.
  - A folder of one file shows as the file.
  - Folder open state is local to the page.
- **Order** (`dsort`):
  - **File type**, the default and the owner's priority: pages, markdown,
    images, data, code, styles. Within a group, files and folders sort by
    kind. A folder ranks by its page or, without one, by its highest-priority
    file. Groups holding a higher-priority kind come first; otherwise they
    keep the depth-first order.
  - **Issue created**: groups by issue `created_at`, newest first.
  - **Document added**: one flat list across issues, each row naming its
    issue, newest first, with folders folded. A file's time is its first
    commit, read from `/api/issues/:id/documents/:path/history`, one request
    per file, 6 at a time. The reads start only when this order is chosen and
    are cached for the page load. A file with no commit, or whose read fails,
    goes last, marked "undated".

**Findings.**

1. **"Document added" walks git history.** Each request runs `git log` over
   the file, so the cost grows with project history. A real version would
   break D-19 (`@/charter/D-19`). The rebuild needs an "added at" read from
   the core, listed with the documents.
2. **The dates describe the store, not the work.** 1,169 of the 1,250
   documents here date from 2026-11-21, the commit that moved area directories
   into issue directories. gf2's owned documents date from its store
   migration, not from when they were written. Any moved file dates from the
   move, because the history read does not follow renames. In gf2, 53 of 211
   documents have no history at all.
3. **Most groups are small.** On gf2's largest milestone, 71 of 79 groups
   hold at most 3 files. The first version opened those by default and showed
   164 rows for 172 files. The owner then chose closed groups, which show 79.

**gf2, largest milestone (172 documents under 79 issues), numbers only.**

| Measure | Value |
|---|---|
| Chips | All 172, Pages 2, Markdown 102, Images 3, Data 16, Code 43, Styles 6 |
| Rows, default (every group closed) | 79 |
| Clicks from the Artifacts tab to the HTML decks | 3 to see both: Pages, then the 2 groups that hold them; a 4th opens either |
| Document added: history requests | 172, one per file |
| Document added: time to sorted list | about 0.75 s (744 and 763 ms over two runs, 6 in flight) |
| Document added: entries after folding, undated | 147, 15 undated |

**Checks.**

- 6 shared tests cover folding placement, page and count folders, kind and
  extension roll-ups, both entry orders with undated last, group orders, and
  the first-commit read. 1 view test covers closed groups, `dtoggle` opening
  one, the filter, and the single-issue list. The URL
  round-trip test covers the three new parameters.
- `responsive.mjs` adds the Artifacts tab by date added, and checks the
  chips, group and folder rows, and the sort switch as tap targets. A further
  view opens every group and checks that each level's roll-ups start within
  1 px of one x and sit below their titles. 96 of 96
  cases pass on each data set (108 with the desktop pass added later).
- Budget: the release bundle ships 94.3 KB, or 33.3 KB gzip, against the
  60 KB bound. `artifacts-view.js` has 92 lines, and `shared/doclist.js` has 76.

## Math (Preact stack)

On the owner's decision, issue descriptions and markdown documents typeset TeX
math with KaTeX 0.16.47, the version in `web/`'s lockfile, loaded on demand.

- **Delimiters.** `$$…$$` and `\[…\]` are display math; `\(…\)` and `$…$` are
  inline. A line that opens with `$$` or `\[` starts a block that runs to the
  line holding its closer, so blank lines and `- x` lines stay inside the
  formula. Math inside a code span or fence stays code.
- **The `$` rule.** A single `$` opens math only before a non-space character,
  and only when it follows neither a word character nor a backslash. It closes
  only after a non-space character, and only when no word character follows.
  `\$` is a literal dollar. So "$5 and $10", "US$5-$10", "($5/$10)", and
  "$HOME/$PATH" stay text. This is Pandoc's rule, with word characters added
  on both sides. `web/`'s remark-math pairs any two dollars.
- **Loading.** Parsing finds math without KaTeX (`hasMath` in
  `shared/markdown.js`). The first `Markdown` that holds math imports `katex`
  through the import map, adds its style sheet beside the module, and
  re-renders. Until then, and for a formula KaTeX rejects, the TeX source shows
  in monospace; a rejected formula is marked, with KaTeX's message as its
  title. A page without math requests nothing extra.
- **Source: vendored.** `npm` pins `katex` exactly. The release build bundles
  its ES module into `dist/katex/<version>/katex.<hash>.js`, copies `katex.min.css`, and copies
  the 20 woff2 fonts. The woff and ttf files are left out because every
  supported browser takes woff2, the first source in each `@font-face`.
  `dist/index.html` keeps a one-entry import map, `katex` →
  that module. In development the import map points at
  `node_modules`. Vendoring keeps the server working offline, as D-10's Docker
  topology (`@/charter/D-10`) requires, and avoids a third-party origin. A
  pinned CDN would need the network and a content-security exception.
- **Bounds.** KaTeX is an on-demand renderer. `package.json` lists it under
  `onDemand`, so `metrics.mjs` leaves it out of the runtime dependencies and
  the shipped bytes, and measures `dist/katex/` apart:

| Part | Files | Bytes | Gzip |
|---|---|---|---|
| JS | 1 | 267.7 KB | 76.5 KB |
| CSS | 1 | 23.8 KB | 3.5 KB |
| Fonts (woff2, already compressed) | 20 | 259.8 KB | 260.3 KB |
| Total | 22 | 551.3 KB | 340.2 KB |

A page fetches only the fonts its formulas use: 3 on this repository's
heaviest page, 4 on gf2's. `budget.test.mjs` holds the total at 400 KB gzip as
its own figure.

**Counts, numbers only.**

| | This repository | gf2 |
|---|---|---|
| Issue descriptions (`/api/issues`) | 2,001 | 1,437 |
| Holding `$`, `\(`, or `\[` | 43 | 256 |
| Rendering math | 11 | 243 |
| Failing to parse | 0 | 0 |
| Math spans | 100 | 1,991 |
| Markdown documents read / with math | — | 133 / 52 |
| Their math spans / failing | — | 3,109 / 0 |

- The 13 gf2 descriptions that hold a delimiter character but render no math
  all use `$` for shell (`$tmp`, `"$@"`, `$(…)`, `$ ` prompts), in code spans
  or in prose. The brief's figure of 248 issues with math is 5 more than the
  243 here. The difference is likely shell cases that a looser rule would read
  as math.
- A scan of the 1,991 gf2 spans for shell-like text (quotes, flags, paths)
  found 7, all real math.

**Checks.**

- 3 shared tests cover the four delimiters, code spans, dollar amounts and
  escaped dollars staying text, and display blocks across blank and list-like
  lines. 1 view test covers the source shown before KaTeX loads.
- In the browser, the release build on this repository's heaviest math issue
  typesets 35 formulas and requests 1 JS, 1 CSS, and 3 font files, with no
  failed request. On gf2's heaviest it typesets 59 formulas and requests 4
  fonts. Development mode loads the same files from `node_modules`. An issue
  without math requests no KaTeX file.
- `responsive.mjs` adds the issue with the most math and waits for it to be
  typeset: 90 of 90 cases passed on each data set (96 with the open-groups
  view added later).
- Budget: the release bundle ships 95.9 KB, or 33.9 KB gzip, against the 60 KB
  bound.

## Main-column scrolling (Preact stack)

An owner-reported bug: a container's Time tab did not scroll above 900 px,
so the bottom issues could not be reached. `.main` clips (`overflow: hidden`)
and expects one child to scroll. On the Time tab, `.hscroll` was `flex: none`
and grew to the chart's full height, so the `.plot` inside it never overflowed.
The Overview's `.detail` and the Artifacts list had `overflow-y: auto` but, as
flex children without `min-height: 0`, they could also grow past the column.

- `.hscroll` now fills the rest of the column and scrolls both ways. Its axis
  is sticky at the top, so dates stay visible while the bars scroll.
- `.main > .detail` and `.main > .artifacts` fill the column and scroll
  themselves.
- Below 900 px nothing changes: the column stacks and `.view` scrolls the
  page.
- `responsive.mjs` adds a 1440 × 900 desktop pass over the timeline, the
  Time tab with and without a selected issue, Overview, and Artifacts (closed
  and with every group open). In every view, mobile and desktop, whose last
  row starts below the window, it resets the scroll positions and then scrolls
  only containers whose `overflow` is `auto` or `scroll`. The last row must
  then be the element hit at its centre. On the unfixed build, the desktop
  Time tab fails with and without a selection. After the fix, 108 of 108
  cases pass on each data set.
- **Full-width scroll containers.** The issue and item pages scrolled
  inside a box capped at 920 px. On a wide window, the scrollbar sat
  mid-screen, and a wheel over the empty strip to its right did nothing.
  The Project screen was capped at 1100 px in the same way. Each now spans
  the view, and its padding caps the reading column instead: 880 px, flush
  left, on the issue and item pages, and 1068 px, centred, on Project.
- `responsive.mjs` now checks that the scroll container of each of these
  views reaches the window's right edge, within 1 px:
  - views: issue, item, Project, and document;
  - widths: every mobile width, plus the desktop pass, which now includes
    these views.

  At 1407 px, the unfixed rule leaves the issue page's edge 487 px short of
  the window's. 124 of 124 cases pass on each data set.

## Links in markdown (Preact stack)

Two owner-approved fixes, found on a gf2 design document whose "Sources of
truth" table holds 11 relative links.

1. **Relative links resolved against the server root.** "plan.md" opened
   `http://host/plan.md` in a new tab, a 404. Links now resolve in
   `shared/links.js`:
   - A relative path resolves against the folder of the document that holds
     it, with `.` and `..` normalised; a `/`-rooted path resolves against the
     repository root.
   - A path that a listed document of an issue names opens that document's
     `?view=doc`, preferring the holding issue, in the same tab.
   - Any other path opens `?view=file&path=<repository path>`, a new view that
     reads `/api/raw/<path>` and draws it through the same renderer table, so
     code shows numbered lines, JSON and TOML show trees, markdown renders,
     images and HTML show as before, and fragments work as each renderer
     declares (`#L40`). A 404 shows "Not found: <path>". As in the document
     view, the fragment stays in the URL hash.
   - Markdown shown in either view resolves its own links against its file's
     folder.
   - `#heading` scrolls within the document; `@/…` opens `?view=item`;
     `http`, `https`, and `mailto` open a new tab. Other schemes, and paths
     that climb above the root, render as text marked unresolvable.
   - Ctrl-, shift-, and middle-click keep the browser's own behaviour, since
     every in-viewer link carries its real `?view=…` href.

   **What the core assumes.** `LinkValidator::resolve_target`
   (`crates/jit/src/document/link_validator.rs`) joins a relative target to
   `from_doc.parent()` and strips the leading `/` from a root-relative one,
   then normalises lexically with `EscapePolicy::Clamp`.
   `classify_link_target` drops the fragment, skips `#…` anchors, and treats
   any other scheme than `http(s)` as non-local. The core scans only
   documents (`ScannedContent::of`); it defines no base for issue
   descriptions. Their links therefore resolve against the repository root
   here. One difference is deliberate: the core clamps a path that climbs
   above the root to the root, and the viewer marks it unresolvable instead,
   as the brief asks.

   **A named exception.** The core already computes link targets, so this
   resolver is a PoC-only copy under `@/inv/one-computation`. The rebuild
   should read resolved targets from the core, for example as part of the
   document read. The core also locates a path in a store kept in its own
   repository (D-28, `@/charter/D-28`); the viewer's string join assumes one
   repository and would resolve such links wrongly.

2. **Backticks in link text.** `` [`plan.md`](plan.md) `` showed literal
   backticks. Link text now parses its own inline code, emphasis, and math
   into the link span.

**Checks.**

- 6 shared tests cover the resolver: a sibling, `..` up to the root, a rooted
  path, above the root, a fragment, an anchor, an `@/` address, absolute and
  `mailto` URLs, another scheme, a document listed by another issue with the
  holding issue preferred, and a description link. A parser test covers
  inline code and emphasis inside link text. A view test covers the rendered
  links (a document link, a file link, an unresolvable one, one external).
- In the browser on that gf2 document (release build, 1440 and 412 px), all
  12 links in its table render with their code spans. 6 open documents and
  6 open repository files, and every target answers 200. Clicking the
  sibling `plan.md` opens the document view, a `../../../crates/…` `.rs`
  link opens numbered lines, and a `.json` one opens a tree, all in the same
  tab. `#L12` on the `.rs` file is marked and in view. A missing path shows
  "Not found".
- `responsive.mjs` adds a repository file: 114 of 114 cases pass on each
  data set.
- Budget: the release bundle ships 35.2 KB gzip against the 60 KB bound.

## Item addresses as links (Preact stack)

No markdown link in either repository uses an `@/` href, so the `@/` link
handling above never fired. Addresses are written as mentions: bare in prose,
in backticks, and in labels such as `per:@/charter/D-11`. They now link.

- **Grammar.** The matcher in `shared/links.js` follows
  `docs/reference/item-addresses.md` and its normative parser,
  `parse_kind_segmented_address` in `crates/jit/src/domain/item.rs`. An
  address is `@`, an optional project name, and either `<kind>/<self-id>` or
  `issue/<short-id>/<kind>/<self-id>`, the latter with the bare `@`. Each
  segment is non-empty, and the address holds no `:`. Any other segment count
  is no address, so `@/inv/a/b` and `@acme/issue/…` stay text.
  - The core parses whole strings and scans no prose, so the token boundary
    is the viewer's choice. A segment is letters, digits, `_`, `+`, `-`, and
    inner `.`, so a trailing `.`, `,`, or `)` stays outside the link.
  - A mention preceded by a letter, digit, `@`, `.`, `/`, or `-` is not
    matched, so e-mail and path lookalikes stay text.
  - The kind segment is not checked against the declared kinds, so
    placeholders such as `@/kind/x` in prose link too. The item page then
    shows its not-found state.
- **Targets.** `@/issue/<short-id>` opens the issue. The core rejects that
  shape as an address, so this is the viewer's own convention. Any other
  address opens `?view=item&id=<address>`, whose not-found state covers an
  address the item read does not know.
- **Forms.** A bare address links in place. A code span that holds only an
  address links as a whole and keeps its code styling. An address inside link
  text stays text, so links never nest.
- **Labels.** The issue detail's labels and an item's link fields render
  through `LabelChips`. A label links its value when its namespace is in
  some declared kind's `link_namespaces` (read from
  `/api/config/item-kinds`, never named in code) and the value is an `@/…`
  address or a `<short-id>/<self-id>` sugar address.
- **A named exception.** The core already parses and validates addresses
  (`jit validate` reports `dangling-item-link`). This matcher is a PoC-only
  copy under `@/inv/one-computation`; the rebuild should get resolved
  addresses from the core.

Counts, numbers only. Across every non-archived description, the matcher
links 407 addresses here and 550 in gf2, of 416 and 552 `@/<a>/<b>`
candidates. The difference is shapes the grammar rejects.

**Checks.**

- 5 shared tests cover the matcher and label linking: bare mentions with
  trailing punctuation, a code span with only an address versus one with
  more, each grammar form (alias kind, issue item, `@/issue/<short-id>`, a
  named project) and rejected shapes, e-mail and path lookalikes, and labels
  in declared and undeclared namespaces, with the sugar form and a bare
  self-id. A view test covers the rendered links.
- In the browser (release build, 1440 and 412 px):
  - On this repository's issue 053b109e, `@/charter/D-11` in the description
    and the `per:` label each open the item page.
  - On gf2, an `@/issue/<short-id>` mention opens that issue.
  - In a gf2 document, 16 backticked addresses link, and the first opens its
    item page.
- `responsive.mjs`: 114 of 114 cases pass on each data set.
- Budget: the release bundle ships 35.8 KB gzip against the 60 KB bound.

## Graph hierarchy: types, frames, nested expansion (Preact stack)

The owner approved four changes after comparing the graph side by side with
the React graph on gf2:

- **Types are visible.** A group node's first meta token names its
  container's type, for example "epic · 22 open". A card shows its type
  before its state. When a row runs short of room, later tokens shrink first
  and the state shrinks last, with an ellipsis; the type never shrinks. Type
  names come from each node's `type` in `/api/graph`. No code names a type or
  an icon.
- **An expanded group is a frame.** A shaded box surrounds the group's
  members. Its header carries the container's short id, type, and title, and
  a collapse ×. Collapsing a frame also clears the keys of the frames nested
  inside it, so reopening it starts at the next level. The toolbar chips list
  the frames on screen, and a chip collapses its frame the same way.
- **Expansion nests one declared level at a time.** An expanded group at
  level *n* shows its members grouped at the next declared container level,
  as group nodes that can be expanded in turn. Members with no container at
  that level are cards, and so is the container itself. At the deepest
  container level every member is a card. The keys stay in `expand=` as
  `group:<id>`, nested ones included. A key whose parent group is collapsed
  has no effect.
- **Members stay together.** `shared/scene.js` lays out each frame's
  contents as their own DAG. The frame then becomes one node of its parent's
  DAG, sized to hold that layout under its header. `layoutDag` takes
  per-node sizes:
  - a layer or grid column is as wide as its widest node;
  - layers and grid columns wrap by extent rather than by count.

  In the parent DAG, an edge to a frame's member counts as an edge to the
  frame, but it is drawn to the member itself. `buildScene` and its nesting
  moved from `model.js` to `scene.js`. The TS stack uses the same scene but
  draws no frames.

Counts, numbers only, for gf2 grouped at level 1:

- **Before.** Expanding its largest milestone placed all 144 open members as
  loose cards in the main layout.
- **One level.** The same expansion now draws one frame holding 9 group
  nodes and 2 cards: the milestone and one member with no container at the
  next level.
- **Nested.** Also expanding the largest group inside that frame adds a
  nested frame of 64 cards.

Measured at 1440, 800, 412, and 360 px:

- no node straddles a frame border;
- no card's type is cut;
- the outer frame's × collapses both levels and removes `expand` from the URL.

**Checks.**

- Shared tests:
  - cards versus groups;
  - a deepest-level expansion into a frame of cards;
  - nested expansion, and a nested key under a collapsed group;
  - `frameKeys`.
- A layout property, over 100 random three-level stores in each
  orientation: each frame's members lie inside it, below its header, and
  every other node lies outside it.
- A view test covers the type-first tokens, the frame, and its collapse
  control.
- `responsive.mjs` adds a `nested` case. It expands the top-level container
  with the most children, together with that container's largest child
  container. It then checks that each node lies wholly inside or wholly
  outside each frame, and that no card type is cut.

**Follow-ups after a browser check on gf2.**

1. **The × follows the title.** The header reads short id, type, title, ×.
   The title is capped at 30 × the font, so the × stays near the frame's left
   edge. On gf2 at 1124 px, the × of a 3042 px frame now ends at x = 720
   instead of past x = 3000.
2. **No group of one.** A container whose only open member is itself is
   drawn as its own card, at every level. On gf2, 5 such containers inside
   one epic's frame are now cards.
3. **The open count stays whole.** A group node's state counts sit in one
   span that gives way first. The short id comes next, then the open count.
   The count can still be cut only when a declared type name alone fills
   the card.
4. **An expanded frame keeps its rank.** `layoutScene` used to order a
   frame's members as nodes first and frames last. Expanding a group
   therefore moved it to the end of its column. The scene now records one
   placement order for nodes and frames (`order`), so a frame takes its
   group node's place. On gf2, the group at rank 0 of its column stays at
   rank 0 when expanded.
5. **The × is tap-sized on phones.** On a narrow screen the frame header,
   and with it the ×, is at least 36 px tall and wide. The tap check now
   covers the ×.
6. **Nested frames on phones.** Before, each frame's padding cost an inner
   column, so a nested frame fell to one column. On a top-to-bottom phone
   layout, card widths now leave room for the padding of the deepest open
   frame, so every depth holds as many columns as the outermost frame:
   - 2 at 390 and 412 px;
   - 4 at 760 and 800 px;
   - 1 at 360 px, where two cards no longer fit beside a frame's padding.

   The graph never scrolls sideways at those widths.

**Checks added.**

- Shared tests:
  - a group of one becomes a card;
  - a property over 100 random stores per orientation: collapsing any frame
    leaves its siblings in the same reading order. It fails on the previous
    member order.
- In `responsive.mjs`, the `nested` case (now the largest child with open
  members) must also pass:
  - each frame's × lies inside the graph's visible box once its header
    scrolls into view;
  - no group of one;
  - no open count cut;
  - siblings in the same reading order with the innermost group collapsed;
  - no sideways scroll of the graph at phone widths.
- Every graph view also checks for groups of one and cut open counts.
- 124 of 124 cases pass on each data set. The release bundle ships 37.1 KB
  gzip.

## Short ids and hierarchy levels (Preact stack)

The owner approved two follow-ups to the graph work.

**Short ids never shrink.** A `.sid` keeps its full width wherever it
appears: on cards, group nodes, frame headers, the timeline's Now cards, and
the container header. Each short id is a fixed-length monospace token, so its
slot does not shrink. On a group node, the open count and the state counts are
now one text span. It is cut from its end, so the state counts give way
first and the open count only after them.

A card is never narrower than its meta line needs. `metaWidth` sizes that
line from the configuration: a short id, the longest declared type chip with
its icon, and "NNN open". It overestimates on purpose, at 0.6 em per
monospace character and 0.62 em per proportional character. The width is
both the card's minimum and the phone column minimum. A repository with
longer type names gets wider cards; nothing names a type.

**Levels use a channel apart from state.** State keeps the left bar and the
state word. Each declared level rank gets a tone. The rank comes from the
sorted values of `types` in `/api/config/hierarchy`. The deepest level is
neutral, and an undeclared type has no tone. The tone sets four things:

- a top band whose thickness falls by level: 4, 3, then 2 px, and none for
  the deepest level;
- the type chip's fill and border;
- the title weight: 650, 600, 550, then 400 for the deepest level;
- an expanded frame's border and tint. Nested frames therefore read by
  colour, for example rose milestone, then blue epic, then teal story.

The palette is fixed and assigned by rank, not by type. A repository with
other type names gets the same treatment level by level. The hues avoid the
state colours. Teal and violet sit next to the ready and gated colours, but
in a separate channel: a top band and a chip rather than the left bar.
Declared icons appear in the chip; with none declared, the chip shows only
the name.

A Levels legend in the toolbar opens to list each level's swatch, number,
types, and icons. It is built from the configuration.

Why this combination:

- A per-level node treatment is visible from across the screen, which a
  chip alone is not.
- A per-type hue in declared order would give gf2's 9 types 9 colours, and
  types on one level would look unrelated.
- A per-level hue keeps colour and level in step on cards, chips, frames,
  and the legend.

Contrast, computed against the card colour:

- every band is at least 6.3:1;
- chip text is at least 8.3:1;
- chip borders are at least 3.8:1.

The light theme (see the next sections) uses these light values.

**Frame headers** are opaque and sit above the edges, so a crossing edge no
longer runs through a title.

**Checks.**

- Shared tests: tones by declared rank, a neutral deepest level, an
  undeclared type, icons, legend rows, and a seven-level hierarchy.
- A view test covers the chip, the tone classes, and the single count text.
- `responsive.mjs` checks every view on both data sets at every width:
  - no `.sid` is cut, either by its own box or by a clipping ancestor;
  - no group's "N open" is cut, measured with a text range.
- It adds the nested graph at font 11 (desktop only, below the phones'
  12 px text floor) and at font 14.
- The desktop pass now covers the graph views with their frame, count,
  type, and rank checks.
- The legend's summary is in the tap check.
- 134 of 134 cases pass on each data set.
- Budget: the release bundle ships 38.1 KB gzip.

## Feed: the event log's tail (core and Preact stack)

The owner approved a Feed tab: a selected, styled tail of `.jit/events.jsonl`.
Before this, no route or CLI command read events, and
`IssueStore::read_events()` returned the whole log. The log is 27,912 events
(5.8 MB) here and 33,371 (7.0 MB) in gf2.

**Core: a main-branch candidate.**

- `domain::event_log::read_event_page` is one pure function. Given the log's
  length and a `read(start, len)` reader, it returns the newest `limit`
  committed records before a cursor, or before the log's committed end. It
  reads backwards in 16 KiB windows, so the bytes it reads are bounded by the
  page and one torn final line, never by the log's length (`@/charter/D-19`,
  `@/inv/history-independent-cost`).
- A cursor is the byte offset at which a committed record starts. A cursor
  anywhere else is refused, and the API answers 400 `INVALID_ARGUMENT`.
- Torn and blank lines follow `parse_known_events`: a final line without its
  newline is an uncommitted append and is skipped, which matches how appends
  publish (`@/inv/atomic-writes`).
- `IssueStore::read_event_page` implements it for both backends. The JSON
  store opens the file lock-free like `read_events` and reads with
  `read_exact_at`. The in-memory store slices its image without copying it.
  One conformance case runs both (`@/inv/shared-test-contracts`).
- `executor.events().page(limit, before)` caps a page at 500 events. A later
  `jit` CLI reader would call the same function.
- `GET /api/events?limit=N&before=<cursor>` answers
  `{"count", "events", "next"}`, with events newest first. The default
  `limit` is 100.

The cost check counts bytes rather than time. A page of 50, from the end and
from a cursor, reads the same number of bytes from logs of 2,000 and 20,000
records. The repository's cost-slope gate times CLI commands from the release
binary, so it does not cover a read that has no command yet. Other tests
cover:

- paging back through every record at limits 1, 7, 150, and 1000, with a torn
  tail, trailing blank lines, and neither;
- refused cursors: mid-record, after a torn tail, and past the end;
- a malformed record named by its byte offset when it falls in the page and
  never read when it does not;
- a server test that pages through the route and checks both 400 cases.

**Web: the Feed tab**, beside Timeline, Graph, and Project.

- **Rows.** Each row shows:
  - the time;
  - a type marker: gate passed and completed in the ready colour, gate failed
    and transition blocked in the blocked colour, a state change in the colour
    of its target state, created, and claimed;
  - the short id, never cut;
  - the title, from the snapshot;
  - a detail line: the state transition, gate key, fields changed,
    dependency counts, or published paths, plus the actor.

  Rows are grouped under day headers, and each row opens its issue page.
- **Selection.**
  - Event types are checkboxes over the types seen, with `issue_updated`
    hidden by default.
  - The issue filter matches a short-id prefix.
  - The container filter matches the container and every issue under it,
    through the snapshot's `parent` chain.
  - The gate and actor filters list the values seen.
  - Consecutive updates of one issue fold into one row ("5 updates"), with
    the union of the fields they changed.
  - All filters, and `edepth` (events read so far), live in the URL.
- **Live.** The tab subscribes to `/api/events/stream`. On each change
  signal it reads one head page and puts the new events on top. When more
  than one page of events is new, it starts again from the end. "Load older"
  raises `edepth` by 200. Reading events does not trigger change signals,
  measured with 3 page reads (snapshot reads still do, as noted earlier), so
  the subscription cannot loop.
- Issue names and hierarchy come from the snapshot. An event for an issue
  newer than the snapshot says so and suggests Refresh. Only the engine's
  event types are styled; nothing names a repository type.

**Measured, numbers only.**

- The first 200 events render in about 0.5 s on gf2 and 0.6 s here, at 1440
  and 412 px. They make 153 and 192 rows by default.
- An event written to a scratch copy of gf2 appeared at the top within
  0.23 s.
- At `edepth=400`, the tab read 400 events in two pages.

**Checks.**

- Shared tests cover the filters (default types, container, issue, gate,
  actor), folding, markers, days, facets, and the URL round trip.
- `responsive.mjs` adds the Feed at every width, including the desktop pass:
  - its "Load older" or start-of-log row is reachable;
  - its controls meet the tap check and its text the 12 px floor;
  - its scroll container reaches the window's edge.

  141 of 141 cases pass on each data set.
- Budget: the release bundle ships 40.4 KB gzip.

The server needs a restart for the new route.

### Feed follow-ups

After a browser check, the owner approved five fixes.

1. **Type filter.** Types open in a popover over the rows, so the filter row
   no longer reflows. Each type is a wrapping toggle chip labelled in words
   ("state changed", "gate passed") and coloured as its marker. A hidden type
   is struck through. All, None, and Default shortcuts sit below the chips.
2. **Paired events fold.** The log writes two pairs together: a completion
   with its change to done (946 of this repository's 1,018 changes to done
   sit beside one in the same second), and a claim with its change to in
   progress (884 pairs for 854 changes to in progress). Each pair of the same
   issue in the same second, in either order, is now one row named for the
   completion or claim, with the transition as its detail.
3. **Detail line.** It now starts at the title's x. A global `.sub` rule had
   added a 10 px margin; the Feed's class is now `.fsub`.
4. **Sparse filters.** A filter that matches fewer than a screenful (40) in
   the loaded window widens the read once, to 1,000 events, then stops. The
   feed then reads "N matches in the last M events · Load older", and only
   Load older reads further. Any filter counts, including types hidden beyond
   the default.
5. **Phones.** Below 900 px the controls collapse into one bar: a
   "Filters · N" button with the active-filter count, beside the match
   summary. It opens the controls as a panel that closes on Done or a tap
   outside. The desktop keeps the inline row. The controls moved to
   `feed-filters.js` (45 lines).

**Checks.**

- A shared test folds both pairs in either order and leaves a change to done
  five seconds later unfolded.
- In the browser, on both data sets:
  - every row's detail starts at its title's x;
  - opening the types popover leaves the filter row's height unchanged;
  - a sparse filter reads 1,000 events and stops;
  - the closed phone bar is 52 px tall;
  - an outside tap closes the panel.
- `responsive.mjs` adds two checks:
  - at desktop widths, each Feed row's detail line starts at its title's x;
  - at phone widths, the closed filter bar is at most 52 px, one line with
    padding.

**Reset.** A Reset button clears every Feed filter and the depth at once,
dropping their parameters from the URL. It shows only when something differs
from the start: the types, the issue, container, gate, or actor filter, or a
raised depth. It sits at the end of the inline filter row on the desktop. On
phones it sits in the closed bar beside "Filters · N", where the summary
truncates to make room, and in the open panel. Default still resets the types
only, and Escape closes the panel. The summary now says "1 match" and
"1 event". A view test renders the filters under eight parameter sets: Reset
appears exactly for the six that differ from the start, and applying it
leaves `?view=feed` for all of them. `responsive.mjs` adds a narrowed, deeper
Feed. Reset must be visible at every width, and on phones the closed bar
stays at most 52 px with it.

## Light theme (Preact stack)

The owner approved a light theme, added after the Feed so its styling was
done once.

- **Choosing a theme.** The page follows `prefers-color-scheme`. A toolbar
  menu offers System, Light, and Dark; the choice belongs to the viewer.
  - It sets `data-theme` on the root and is stored in `localStorage` inside a
    `try`, so the page renders the same when storage is unavailable.
  - It is not in the URL.
  - An explicit Dark choice overrides a light system preference and survives
    a reload (checked in Chromium).
- **Every colour is a token** in `shared/theme.css`, with a dark and a light
  set. The tokens cover:
  - surfaces, text, accent, and state colours;
  - graph edges, frames, the level tones with their border strengths, and
    chips;
  - timeline bars and spans;
  - markdown code and quotes, the JSON and TOML value colours, search hits,
    gate verdicts, and the Feed's markers;
  - the white paper behind images and frames.

  KaTeX inherits the text colour. The PoC has no syntax highlighting; code
  renders as plain text. The light set appears twice, once for the system
  preference and once for the explicit choice. A test keeps the two equal and
  checks that no other stylesheet holds a literal colour.
- **Dark changed where it failed 3:1.** Hairlines stay `--line`, which is
  decorative. Outlines of cards, chips, controls, and frames moved to a new
  `--border`, and graph and timeline edges to `--edge`. Both are #6b7385, at
  least 3:1 on every dark surface. The old values were #3a4150 and #5d6575,
  near 1.8:1. Timeline spans moved from #4a5263 to the same grey, and open
  spans from #8a5a2e to #b0703a. The level tones and everything else in dark
  are unchanged.
- **Contrast check.** `shared/theme.test.js` parses the tokens and computes,
  in both themes:
  - text pairs, at least 4.5:1: each text and state colour on each surface,
    text on the translucent hit and window fills, and bar labels on bars;
  - non-text pairs, at least 3:1: borders, edges, state bars, timeline bars
    and spans, level bands, and chip and frame borders, mixed the way the
    stylesheet mixes them.

  All pass.
- `responsive.mjs` now runs every case in both themes; the browser reports
  the preference. 282 of 282 cases pass on each data set.
- Budget: the release bundle ships 41.1 KB gzip. `theme.css` is 45 lines.

My Levels legend had reused the `.legend` class of the TS stack's timeline
legend; it is now `.levels`.

## One-line toolbar (Preact stack)

With three expand chips on gf2's graph at 1148 px, plus the theme menu, the
toolbar wrapped and Refresh dropped to a second line. The owner approved
keeping it to one line at every width:

- The project name, tabs, view summary, Group by, Levels, and the expand
  chips sit in one strip that scrolls sideways when it does not fit. It
  scrolls on phones, and on the desktop only with many chips. Group by is
  capped at 16 em.
- The issue count, the theme menu, and Refresh moved into a ⋯ menu at the
  right (`bar-menu.js`), which closes on a tap outside it.
- The Levels popover is now fixed under its button, because the scrolling
  strip would otherwise clip it.

On phones the tabs, Group by, and Levels are reached by scrolling the strip;
a 360 px bar has no room for all of them at once.

Measured on gf2 with the three chips, at widths from 360 to 1440 px:

- the bar is 44 px tall on the desktop and 49 px on phones;
- the page never scrolls sideways;
- the Levels popover and the menu stay inside the window.

`responsive.mjs` now checks every view, in both themes, for a toolbar at most
52 px tall, one line with its padding; the nested-graph cases bring their
chips. The menu button is in the tap check. The release bundle ships 42.2 KB
gzip.

## Screenshots

From this repository's data, Preact stack, 1440×900.

- [Timeline](screenshots/timeline.png), grouped at level 2 through the switch.
- [Container in time](screenshots/container.png): epic b80e3c70, with one
  issue selected.
- [Open-work graph, cards](screenshots/graph.png).
- [Open-work graph, groups](screenshots/graph-groups.png).
