# Web UI 2.0 proof of concept

Three read-only views over the current `jit-server` API, built twice to compare
stacks. The design is `dev/tasks/webui-2.md`; the results are in
[REPORT.md](REPORT.md).

| Directory | Contents |
|---|---|
| `shared/` | Stack-neutral view models, layout, URL state, API reads, and CSS, as JSDoc-typed ES modules. Both stacks import them unchanged. |
| `preact/` | Preact + htm views. No build step in development; `build` bundles and minifies the sources, runtime, and stylesheets into `dist/` with esbuild, and vendors KaTeX, loaded on demand for math, into `dist/katex/`. |
| `ts/` | Plain TypeScript views rendered as escaped HTML strings, with no runtime dependencies. `build` bundles with esbuild. |
| `measure/` | Headless-Chromium scripts for the card threshold, timings, screenshots, and size metrics, plus the size budget test. |

`preact/shared` and `ts/shared` are symlinks to `shared/`.

## Run

```sh
jit-server -d .jit -b 127.0.0.1:3010 &           # any store; the PoC only reads
python3 -m http.server 3020 --bind 127.0.0.1 -d web-poc &
# Preact without a build step:
xdg-open 'http://127.0.0.1:3020/preact/index.html?api=http://127.0.0.1:3010'
# A built stack:
xdg-open 'http://127.0.0.1:3020/ts/dist/index.html?api=http://127.0.0.1:3010'
```

`jit-server --web-dir web-poc/<stack>/dist` serves a built stack on the API's
own origin, so no `api` parameter is needed. The page loads once; **Refresh**
reloads. It does not subscribe to `/api/events/stream`, because the server's
watcher reports its own reads as changes.

URL parameters: `view` (`timeline`, `container`, `graph`, `feed`, `doc`, `file`, `issue`,
`project`, `item`), `level`, `from`, `to`, `id`, `sel`, `tab`, `path`,
`expand`, `kind`, `q`, `dkind`, `dsort`, `dtoggle`, the Feed's `ehide`, `eissue`,
`econt`, `egate`, `eactor`, and `edepth`, and, for measurement,
`threshold`, `font`, `orient`, and `limit`. An open document's fragment is the
URL hash. `expand` lists expanded groups as `group:<issue-id>`, nested ones
included; a nested key applies while its parent group is expanded.

## Validate

Run each command in `web-poc/preact` and in `web-poc/ts` after `npm ci`:

| Command | Checks |
|---|---|
| `npm run lint` | Biome lint of sources, shared modules, and tests, then `tsc` type checking (JSDoc for `shared/` and Preact). |
| `npm test` | `node --test`: the shared model suite and the stack's view tests. |
| `npm run build` | Writes `dist/`, the shipped files: an esbuild bundle in both stacks. |

Measurements, after both builds, in `web-poc/measure` after `npm ci`, with a
server per store and the static server above:

```sh
node --test budget.test.mjs                          # size budget
node metrics.mjs                                     # dependencies, lines, bytes
node threshold.mjs <page-url> <api-origin> [label]   # card threshold
node timing.mjs <page-url> <api-origin> [label]      # render times
node shot.mjs <url> <out.png> [width] [height]       # screenshot; MOBILE=1 emulates a phone
node responsive.mjs <page-url> <api-origin> [dir]    # phone and foldable check
```

`responsive.mjs` loads each view, the container tabs, a markdown and a JSON document, the Project panels, and an item page under mobile emulation (device scale factor
3, touch) at 360, 390, and 412 px wide (outer screens) and at 700, 760, and
800 px wide (inner screen of a foldable). It fails when:
- the page scrolls sideways;
- a header control leaves the screen;
- a side panel squeezes the main column;
- any text falls below 12 px;
- titles overlap;
- a control is shorter than 36 px.

The scripts drive `/usr/bin/chromium`; set `CHROMIUM` to use another binary.
