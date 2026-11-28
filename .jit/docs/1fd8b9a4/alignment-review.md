# Alignment review of the web UI 2.0 proof of concept

An independent, read-only review of branch `poc/webui-2` against the repository's coding principles and invariants, done before the PoC replaces `web/`. Paths are relative to the branch root. Each finding was verified by reading the code.

## Verdict

The architecture fits: pure view models in `web-poc/shared/`, thin Preact views, and levels and types read from configuration with nothing hard-coded. The Rust event-page work (`read_event_page`, `GET /api/events`) is correct and respects the layer boundaries. The findings below must be resolved, or recorded here as cited exceptions with a tracked convergence condition, before integration.

## Blocking

- **B-1 Whole-history read on every load** (`@/inv/history-independent-cost`, `@/charter/D-19`). `web-poc/shared/api.js:112-121` fetches `/api/graph`, every issue record and the archived records on each refresh. Fix: scoped or paged server reads, as `/api/events` already does.
- **B-2 Client copies of core computations** (`@/inv/one-computation`). Link resolution and the address grammar (`web-poc/shared/links.js:61-110`), a second address parser (`web-poc/shared/project.js:53`), and the document directory guessed from the path (`web-poc/shared/documents.js:67-80`). Fix: the server returns resolved targets, addresses and document directories, and the copies are deleted.
- **B-3 Another project's data in the tree.** `web-poc/REPORT.md` carries another tracker's measurements. Fix: keep it out of the integrated tree.
- **B-4 Fixed card threshold against the design decision.** The design says the graph shows cards "whenever they fit… no fixed threshold". The threshold is at `web-poc/shared/scene.js:43` and `web-poc/shared/params.js:36-37`. The measurement settings `threshold`, `limit` and `font` are at `params.js:63-64,98`, and the PoC probes at `web-poc/preact/src/main.js:62,131` and in `web-poc/shared/measure.js`. Fix: implement the fit rule, including the step up a level, and remove the settings and probes.

## Should fix

- **S-1** The item-kinds route (`crates/server/src/routes.rs:1153`) copies a private helper from `crates/jit/src/commands/item.rs:121` and returns a bare array instead of the `{count, item_kinds}` envelope. Fix: one command method, wrapped in the envelope.
- **S-2** `EventRecordError` (`crates/jit/src/domain/event_log.rs:74`) repeats the variants of `EventLogError` (`:8`). Fix: nest it as `EventLogError { line, source }`.
- **S-3** Hand-built links skip `writeParams`, which drops `api`. They also break ctrl-click, because `preventDefault` runs on every click. Locations: `issue-view.js:22`, `graph-view.js:35`, `project-view.js:34`, `item-view.js:23,49`, `issue-detail.js:33`, `feed-view.js:91`. Fix: one shared href-and-follow helper.
- **S-4** Duplicated helpers. Each needs one owner:
  - open states: `model.js:39`, `time.js:138`, `openwork.js:75`;
  - the parent walk: `model.js:143`, `feed.js:27`, `time.js:160`;
  - `hierarchyLevels` and `containerLevels`;
  - label link parsing in `links.js:119` and `project.js:77`.
- **S-5** Theming covers colors only. Lengths and font stacks are literals: about 190 `px` values across the stylesheets, repeated font stacks, and inline styles in five views. Fix: font, size, radius and spacing tokens, checked by the theme test.
- **S-6** Stale comments: `api.js:1-4` (the change stream is read), and the "both stacks" wording in `model.js`, `markdown.js`, `documents.js` and `doclist.js`.
- **S-7** The "added" document sort makes one git-history request per document (`artifacts-view.js:27-46`). Fix: return the added date in the listing, or drop the sort.
- **S-8** "Open in a new tab" (`renderers.js:115`) loads raw HTML outside the iframe sandbox, and the CSP at `routes.rs:828` allows inline scripts. This predates the branch. Fix: the CSP `sandbox` directive on raw `text/html` responses.
- **S-9** Test ownership (`@/inv/orthogonal-tests`). The URL round trip is tested twice (`feed.test.js:51`, `views.test.js:34`). These tests assert several properties each: `doclist.test.js:37`, `project.test.js:16`, `documents.test.js:43` and `event_log.rs:398`.

## Nits

- `feed-view.js:36` repeats the server's page limit of 500.
- Overlong comments: `markdown.js:1-10` and `links.js:1-8,81-90`.
- 83 lines exceed 140 characters; Biome does not check formatting.
- Several exports are used only in their own module.
- Clickable `<span>`s cannot be reached by keyboard (`doc-view.js:61`, `timeline-view.js:49`).
- The `?api=` parameter can point the UI at any origin; drop it once the UI is served from the same origin as the API.
- `detail.css:77` gives a token a fallback, unlike every other rule.
- `groupBy` is quadratic: `model.js:220`, `links.js:49`.
- The page title still says "(Preact + htm)".

## Security that holds

- Markdown is parsed to data, and Preact escapes text.
- `javascript:` links are blocked.
- KaTeX, with `trust: false`, is the only raw-HTML sink.
- Gate output renders as text.
- The HTML iframe is sandboxed without `allow-same-origin`.

## Scaffolding

- **Keep** `web-poc/measure/budget.test.mjs`. Point it at the single stack and run it from the test script.
- **Drop** `web-poc/ts/`, `web-poc/screenshots/`, the other measurement scripts and their `playwright-core` dependency, `REPORT.md`, and the `preact/shared` symlink.

## Resolution

Each finding's resolution, with the commits on `poc/webui-2` that carry it.

- **B-1** resolved. The UI reads the open graph once per refresh and, per view, a scoped read: `GET /api/graph?scope=open|around|under`, `GET /api/issues?under=` and `?closed_after=&closed_before=` (brief), `GET /api/items?issue=`, and event pages that carry the nodes they name. The scope sets come from one core function (`jit::graph::scope::scope_ids`). The server indexes each capture once: the hierarchy over owned records with each node's dependents (`HierarchyResolution`), the open scope, the completion order (`CompletionOrder`), gate requirement counts, and the link facts (`LinkFacts`). A warm scoped read therefore looks up only the records it selects. A server test per scope shows its response does not grow with closed history outside it, and another shows a warm read builds no index and looks up the same records at any closed history.
  - **Cited exception:** the per-version capture. The first read after a write reads every issue record and builds the capture index, so it grows with history (`@/inv/history-independent-cost`). Convergence condition: `28c752b3` (milestone v1.1), a capture updated from the records a write changed.
  - **Cited exception:** `GET /api/completions`, the timeline's range chooser, answers first completions per UTC day over the whole history, so it grows with the days that saw a completion (`@/inv/history-independent-cost`). Convergence condition: `b14a4956` (milestone v1.1), a server-side weekly histogram bounded by a window.
- **B-2** resolved. `GET /api/resolve` answers where link destinations, prose `@`-tokens and labels lead, through one core module (`jit::document::link_destination`) that resolves paths as link validation does (`resolve_link_path`, shared) and addresses through the address grammar with each kind's id pattern. Document listings carry `address_path`; `/api/items/show` carries the linking issues and the gate an item declares. The browser's link resolution, address grammar, second address parser and directory guess are deleted. What an address names is decided by one function, `resolve_item_address`, which validation and link resolution share; each passes a lookup bounded by the key the address names, and an address naming no item is shown as dangling.
- **B-3** resolved. `web-poc/REPORT.md` is not in the integrated tree.
- **B-4** resolved. The graph lays the cards out at the card title size (the `--text-card` token) and shows them when nothing scrolls, else groups; when the default level's groups do not fit, it moves up to the next level that fits and the level switch says so. The `threshold`, `limit`, `font` and `orient` settings and the title probe are removed.
- **S-1** resolved. `ItemOps::kinds` is the one source of item kinds; `/api/config/item-kinds` answers `{count, item_kinds}`. `/api/issues` answers the list envelope too.
- **S-2** resolved. `EventLogError` is `{ line, source: EventRecordError }`.
- **S-3** resolved. One link module (`web/src/go.js`) builds every in-app link's URL with `writeParams` and leaves modified and middle clicks to the browser.
- **S-4** resolved. `web/shared/model.js` owns the open states, the parent walk (`ancestry`), the declared levels (`hierarchyLevels`) and `groupBy`; label-link parsing moved to the server with B-2.
- **S-5** resolved. `web/shared/theme.css` declares the font, text-size, spacing and radius tokens beside the colours, and `theme.test.js` fails on a literal of those kinds in any other stylesheet or in a component's inline style; the adopter guide lists every token, and a test keeps the list equal to the stylesheet.
- **S-6** resolved. The stale comments are rewritten, and no comment describes two stacks.
- **S-7** resolved. The "Document added" sort and its per-document history reads are removed.
- **S-8** resolved. Raw `text/html` responses carry the CSP `sandbox allow-scripts allow-popups`.
- **S-9** resolved. The URL round trip has one owning test, and the multi-property tests are split.
- **Nits** resolved: the client no longer repeats the server's page limit; `npm run lint` runs Biome's formatter at 140 columns (htm template bodies and comments stay outside it); module-private names are no longer exported; clickable spans are links or buttons; `?api=` is gone; the search field's panel token lost its fallback (the remaining `var()` fallbacks are the level variables, set only on toned elements); `groupBy` is linear; the page title is "jit".
- **Mermaid (REQ-07)**, an addition the review predates: a ```` ```mermaid ```` block renders through Mermaid 12.3.0, loaded only on a page with a diagram, at the strict security level with HTML labels off. A diagram that fails to render shows its source under a notice. The budget test bounds each on-demand renderer's eager part (the static closure of its entry, with its style sheets and fonts) plus its largest diagram chunk (the largest dynamically imported chunk and what it reaches) at 400 KB gzip. A page that mixes several diagram types loads one chunk per type and can exceed 400 KB in total. To keep each renderer within that bound, the build leaves out ELK layouts (diagrams fall back to dagre) and architecture diagrams (shown as source with a notice), and fails when either exclusion stops applying.
