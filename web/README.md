# Web UI

The `jit-server` web UI: Preact + htm views over pure view models, written as JSDoc-typed ES modules. `jit-server` embeds `dist/` when it is compiled.

| Directory | Contents |
|---|---|
| `src/` | Views and the application shell. |
| `shared/` | View models, layout, URL state, API reads, and stylesheets, with their tests. |
| `test/` | View tests rendered to strings, and the size budget. |

## Develop

Development needs no build: `index.html` runs the sources through its import map.

```sh
npm ci
jit-server --web-dir web        # the sources, unbuilt
jit-server --web-dir web/dist   # the production build
```

The URL holds the view state; `shared/params.js` declares every parameter.

## Validate

| Command | Checks |
|---|---|
| `npm test` | `node --test`: the shared model suite and the view tests. |
| `npm run lint` | Biome formatting and lint of sources, shared modules and tests, then `tsc` type checking. |
| `npm run build` | Writes `dist/`: an esbuild bundle with content-hashed names, and KaTeX and Mermaid vendored for on-demand loading. |
| `npm run budget` | After a build: runtime dependencies, lines per module, and gzip bytes shipped and loaded on demand per page. |
