# Threat model: the Preact web UI replacement (`1fd8b9a4`)

Precheck threat model for the `security-review` gate. It covers the gate's six areas against what this issue adds or changes: the embedded UI, the repository theme stylesheet, scoped and resolved server reads, Mermaid rendering, and the raw-document CSP. It also fixes the constraints the implementation must satisfy.

The trust boundary: `jit-server` serves one repository to a browser on the same machine or network. Repository content (issue text, documents, configuration) is semi-trusted. A collaborator wrote it, and it is rendered in the viewer's browser, so it must never run script in the UI's origin.

## 1. Path containment

- The theme key `[web] theme` names a repository-relative path. The server reads it through the store's confined repository read (`IssueStore::read_path_bytes`), the same read raw documents use, which refuses paths outside the repository root (`PathReadError::OutsideRepoRoot`). No new path check is written. A `starts_with` comparison on a joined path is not acceptable.
- An absolute path, a `..` that leaves the root, or a missing file is reported as a configuration error by `jit validate` and by the theme route. The UI then falls back to the built-in theme.
- Server-side link resolution (B-2) returns targets the core resolves. The web never builds a filesystem path from an address.
- The embedded UI is served from compiled-in assets. `--web-dir` keeps its existing traversal refusal in `web_ui.rs`.

## 2. Symlink and junction races

- The confined read opens without following symlinks, beneath an anchored root (`storage/capability_fs.rs`). A theme path that is a symlink out of the repository is refused by the open. A test covers it.
- The theme file is read per request with no check-then-open, so no time-of-check to time-of-use gap opens.

## 3. Redo records, publication and replay

- This issue adds no mutation. All new routes are reads over the server's cached capture, so redo-record publication and replay are unchanged.
- The event-page read stays lock-free and ignores a torn final line, which is an uncommitted append (D-22).

## 4. Untrusted content

- **Theme stylesheet.** It is CSS, served as `text/css` with `X-Content-Type-Options: nosniff` and linked with `<link rel="stylesheet">`. CSS cannot run script in current browsers. It can restyle or hide UI and load remote fonts or images (a tracking pixel). That is accepted, as the repository author already controls the content the UI shows. The UI page carries a CSP with `script-src 'self'` plus the hash of its own import map, so no stylesheet or document can add script.
- **Mermaid.** It is initialised with `securityLevel: 'strict'` and `htmlLabels: false`, which encodes HTML tags in labels and disables click handlers. At that level Mermaid passes the SVG it generates through DOMPurify before the UI inserts it, and the page CSP blocks any inline script. A diagram that fails to render shows the source as text through Preact, which escapes it.
- **KaTeX** keeps `trust: false`. Markdown is still parsed to data and rendered by Preact, so text is escaped. `javascript:` links stay blocked.
- **Raw HTML documents (S-8).** Raw `text/html` responses gain the CSP `sandbox` directive (without `allow-same-origin`). A document opened in a new tab then runs in an opaque origin, so its scripts cannot read the API with the viewer's origin.
- **Query parameters.** The `?api=` parameter is removed (review nit), so a crafted link cannot point the UI at a foreign origin. Paging cursors are parsed as digits only, and a bad cursor is a 400.

## 5. Dependency risk

- Runtime dependencies: `preact`, `htm` and `katex` today, plus `mermaid` (on demand). All are exact-pinned in `package-lock.json` and installed with `npm ci`.
- Mermaid brings a large transitive tree (d3, dagre, dompurify). It is loaded only on a page with a diagram, never in the main bundle. The owner set its budget: each renderer's eager part plus its largest diagram chunk stays within 400 KB gzip, and the build leaves out ELK layouts and architecture diagrams to keep it there. A page that mixes several diagram types can exceed 400 KB in total.
- `npm audit` runs in the security-audit workflow over `web/`, as it does for the old UI. The removed React tree takes its advisories with it.
- Build-only tools (esbuild, Biome, TypeScript, preact-render-to-string) are dev dependencies. `playwright-core` is removed.

## 6. Secrets

- The UI stores only the theme choice, in `localStorage`. It sends no credentials and calls no third-party service. Mermaid and KaTeX are bundled, with no CDN fetch.
- No gf2 or other foreign tracker data enters the repository: fixtures are synthetic, and screenshots stay in the session scratchpad.

## Constraints on the implementation

1. The theme read goes through `read_path_bytes`. Tests cover inside, outside, symlink escape and absent.
2. Mermaid is initialised strict, with HTML labels off, and loaded on demand only.
3. Raw `text/html` responses carry `sandbox`. A server test asserts it.
4. The UI page is served with a CSP of `script-src 'self'`, whose only inline script is the import map, allowed by its hash; a server test asserts it.
5. The theme stylesheet is served as `text/css` with `nosniff`.
