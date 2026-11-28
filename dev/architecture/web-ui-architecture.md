# Web UI Architecture

The web UI in `web/` is a Preact + htm application, written as JSDoc-typed ES
modules and bundled by esbuild into `web/dist/`, which `jit-server` embeds.
[Using the Web UI](../../docs/how-to/web-ui.md) describes it for adopters; this
page is for contributors.

## Layers

- **`web/shared/`** — pure view models: they take what the API returned and
  the URL's parameters, and return what a view draws. They hold no state and
  read no DOM, so `node --test` covers them without a browser.
- **`web/src/`** — Preact views, one module per view, plus the shell
  (`main.js`), the cached loader (`load.js`), and the link module (`go.js`).
- **`crates/server/`** — the API the UI reads. Every computation with a home in
  the core stays there (`@/inv/one-computation`): scope selection
  (`jit::graph::scope`), what a reference or address leads to
  (`jit::document::link_destination`, `jit::domain::item::resolve_item_address`),
  and document ownership.

## Reads

The shell loads the open graph once per refresh (`GET /api/graph?scope=open`).
Each view then adds only the scoped reads it draws (`web/shared/reads.js`): the
timeline the records closed in its range and the completion histogram, a
container its subtree, an issue or document page one record and its
neighbourhood, the feed its event pages. No view reads the whole history
(`@/inv/history-independent-cost`). Markdown and labels ask `GET /api/resolve`
where their references lead. The server indexes each repository version once
(hierarchy, dependents, open set, completion order, link facts), so a scoped
read looks up only the records it selects.

## State

All view state lives in the URL (`web/shared/params.js`), so every view and
selection has an address; links carry it through `writeParams`, and a modified
click opens a new tab. The theme choice is the one value kept in
`localStorage`.

## Styling

Every colour, font, text size, letter spacing, spacing, and radius is a token in
`web/shared/theme.css`, inside the `jit-tokens` cascade layer; a repository's
`[web] theme` stylesheet, linked after the bundle, overrides them.
`web/shared/theme.test.js` fails on a literal of those kinds anywhere else, on
contrast below WCAG thresholds, and on a token the adopter guide does not list.
Issue states take their style from one definition, `web/shared/states.js` with
`states.css`; every view that shows a state, and its legend, uses it.

## Budget

`web/test/budget.test.js` bounds the runtime dependencies, the lines per module,
the gzip size of the shipped bundle, and, per renderer loaded on demand (KaTeX,
Mermaid), its eager part (the static import closure) plus its largest diagram
chunk (dynamically imported) at 400 KB. A page that mixes several diagram types
loads one chunk per type and can exceed that in total. The build leaves out the
Mermaid parts that would exceed the bound, and fails when one of those exclusions stops
applying. The npm-ci gate and the CI web job run the test after the build.
