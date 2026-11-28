# crates/server/src/routes.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

I audited routes.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-src-routes/crates/server/src/routes.rs`). Part A uses the worktree’s line numbers at entry. Homes use final line numbers. `Partial` marks a retained line with a sentence deletion. The original missing-query and missing-path comments were already absent at entry.

There are no protected clap or `JsonSchema` derives in this file. The issue citation is intact. The code comparison and `git diff --check` passed. Builds and tests remain for the lead. The patch is uncommitted and unstaged.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
|1|//! API route definitions|keep|orientation||
|33|/// The HTTP status a failure of class `code` is reported with.|delete|restatement|restates|
|69|/// A failed request's classification: answered with the status its code maps|keep|contract||
|70|/// to and a body serialized as the CLI's `--json` error envelope.|keep|contract||
|86|/// Log `error` and classify it as the request's failure.|delete|restatement|restates|
|94|/// Run synchronous executor work outside Tokio's async workers.|keep|contract||
|110|/// Declares an extractor that reports a malformed request through [`reject`],|delete|restatement|restates|
|111|/// so the rejection answers with its classification like any failure.|delete|duplicate|routes.rs:68|
|144|/// Cancelled when the process starts shutting down, so live event streams|delete|duplicate|shutdown.rs:132|
|145|/// end instead of holding their connections through the drain deadline.|delete|duplicate|sse.rs:18|
|150|/// The state one request is served from: a request is one command, so|keep|invariant||
|151|/// its executor parses declarations through a memo of its own.|keep|invariant||
|176|/// Per-version repository capture and its projections.|keep|invariant||
|237|/// Refuse a method its route does not serve; axum adds the route's `Allow` head|keep|contract||
|253|/// An issue as served by the API: the stored record's fields, plus its|keep|contract||
|254|/// `short_id`, with each `dependencies` entry expanded to a [`DependencyRef`]|keep|contract||
|255|/// and `documents` holding the issue's document listing, the one `jit doc|keep|contract||
|256|/// list\` reports. The stored record keeps its own shape.|keep|contract (partial)||
|261|/// Domain-derived short id ([`IssueId::short_id`]).|delete|duplicate|domain/identity.rs:40|
|267|/// A dependency entry: the id and its short id, as `issue show --json` pairs th|keep|contract||
|299|/// An [`Issue`] serialized without its `dependencies` and `documents`, which|delete|duplicate|routes.rs:247|
|300|/// [`IssueResponse`] serves expanded.|delete|duplicate|routes.rs:247|
|323|/// List visible issues, or the explicitly requested state, with documents.|delete|duplicate|domain/queries.rs:48|
|355|/// Get single issue by ID, with its document listing.|delete|duplicate|routes.rs:247|
|372|/// Graph data for visualization: one node per issue, one edge per dependency.|keep|contract||
|373|///|keep|contract paragraph break||
|374|/// List envelope: `count` is the number of entries in `nodes`, the primary|keep|contract||
|375|/// collection. `edges` is a secondary collection, counted by its own length.|keep|contract||
|376|/// This matches [`jit::commands::GraphTreeResponse`], where `count` likewise|delete|duplicate|routes.rs:363|
|377|/// counts `nodes`.|delete|duplicate|routes.rs:363|
|385|/// One graph node: its display fields plus its DAG-resolved placement.|delete|restatement|restates|
|386|///|delete|separator|restates|
|387|/// `type` is the value of the node's `type:` label, resolved from repository|delete|duplicate|routes.rs:382|
|388|/// configuration rather than parsed by the client. `parent`, `children`,|delete|duplicate|graph/hierarchy.rs:32|
|389|/// `cluster`, and `rank` are flattened from [`NodeHierarchy`], the same|delete|duplicate|graph/hierarchy.rs:32|
|390|/// serialization `jit graph tree` emits, so a consumer never re-derives|delete|duplicate|graph/hierarchy.rs:32|
|391|/// containment.|delete|duplicate|graph/hierarchy.rs:32|
|402|/// The node's `type:` label value, or `null` when it carries none.|keep|contract||
|415|/// Responds with the [`GraphData`] list envelope: `count` entries in `nodes`,|delete|duplicate|routes.rs:363|
|416|/// plus the `edges` between them.|delete|duplicate|routes.rs:363|
|417|///|delete|separator|restates|
|418|/// Each node carries the canonical hierarchy resolved by the jit library|delete|duplicate|graph/hierarchy.rs:32|
|419|/// (`jit::graph::hierarchy::resolve_hierarchy`) over the repository's configure|delete|duplicate|graph/hierarchy.rs:219|
|420|/// type levels. Resolution is repository-wide, matching `jit graph tree` with n|keep|contract (partial)||
|421|/// root; a dependency cycle is reported as its conflict status.|keep|contract||
|478|/// Search query string|delete|restatement|restates|
|480|/// Maximum number of results (default: 50)|keep|contract||
|485|/// Use regex pattern matching|delete|duplicate|search.rs:74|
|502|/// Search issues and documents|delete|duplicate|routes.rs:499|
|527|// Each owned document and each worktree reference outside the data|keep|contract||
|528|// root, grouped by the root its file lies in, keyed by that file's|keep|contract||
|529|// root-relative path with its logical path beside it.|keep|contract||
|585|// Semantic matches have no source line or byte offsets.|keep|invariant||
|612|/// Get document content by path (without requiring issue ID)|delete|duplicate|routes.rs:584|
|613|///|delete|separator|restates|
|614|/// This endpoint allows accessing documents directly by their filesystem path,|keep|rationale||
|615|/// which is useful for opening documents from search results that may not be|keep|rationale||
|616|/// associated with a specific issue context.|keep|rationale||
|617|///|delete|separator|restates|
|618|/// Delegates I/O to `DocumentOps::read_path_bytes` so that filesystem/git|delete|duplicate|commands/document.rs:481|
|619|/// reads remain in the domain layer, not in the route handler.|delete|duplicate|commands/document.rs:481|
|639|/// Infer content type from the path, with a binary-safe fallback.|delete|restatement|restates|
|640|///|delete|separator|restates|
|641|/// `.jsonl` maps to `application/jsonl`, the type JSON Lines documents for|keep|rationale||
|642|/// itself, because `mime_guess` knows no type for it.|keep|rationale||
|663|/// Encode one URL path segment, including any slash in the input.|keep|contract||
|668|/// Example: `docs/presentations/deck.html` → `/api/raw/docs/presentations/`|delete|duplicate|routes.rs:633|
|669|/// The root case (`deck.html` with no parent dir) → `/api/raw/`|delete|duplicate|routes.rs:3653|
|688|/// Check whether a `<base` HTML element is present in a string, ignoring|keep|contract||
|689|/// occurrences that appear inside `<script>`, `<style>`, or `<!--` comment|keep|contract||
|690|/// blocks (plain string scan — no HTML parser dependency).|keep|contract||
|701|// unclosed comment — stop scanning|delete|restatement|restates|
|723|// Advance by one UTF-8 char, not one byte — slicing `lower[pos..]`|keep|rationale||
|724|// panics if `pos` falls inside a multi-byte character (e.g. non-ASCII|keep|rationale||
|725|// text in a &lt;title&gt;).|keep|rationale||
|731|/// Inject `<base href="...">` into an HTML string so that relative paths|delete|duplicate|routes.rs:788|
|732|/// resolve correctly when the document is served from a URL whose directory|delete|duplicate|routes.rs:788|
|733|/// doesn't match the source file's location.|delete|duplicate|routes.rs:788|
|734|///|delete|separator|restates|
|735|/// Inserts right after the opening `<head>` (or `<head …attrs…>`) tag.|keep|contract||
|736|/// Falls back to inserting after the opening `<html>` tag if there is no|keep|contract||
|737|/// `<head>`. Returns the string unchanged if:|keep|contract||
|738|/// - It already contains a real `<base>` element inside `<head>` (user intent w|keep|contract||
|739|///   Comments, `<script>`, and `<style>` blocks are skipped during this check.|delete|duplicate|routes.rs:652|
|740|/// - There is neither a `<head>` nor an `<html>` element (defensive — don't|keep|contract||
|741|///   corrupt non-HTML content that was accidentally routed here).|keep|contract||
|785|// Defense-in-depth policy for raw document responses. Permits same-origin,|keep|rationale||
|786|// HTTPS, and data: URLs for scripts/styles/images/fonts — enough for typical|keep|rationale||
|787|// user-authored HTML (reveal.js decks loading from jsdelivr, inline|keep|rationale||
|788|// initialization scripts) while blocking plain http:// resources and|keep|rationale||
|789|// restricting the origin otherwise.|keep|rationale||
|850|/// Get raw document bytes (issue-scoped variant)|delete|restatement|restates|
|851|///|delete|separator|restates|
|852|/// Verifies that `path` is a document of the requested issue, explicit or|delete|duplicate|commands/document.rs:382|
|853|/// derived, then serves its selected-version bytes from `document_content`.|delete|duplicate|commands/document.rs:412|
|854|/// Binary artifacts are served faithfully; HTML responses get a `<base href>`|delete|moved|routes.rs:788|
|855|/// injected so sibling assets resolve via `/api/raw/*path`.|delete|moved|routes.rs:789|
|875|/// Get raw document bytes (path-only variant)|delete|restatement|restates|
|876|///|delete|separator|restates|
|877|/// Delegates I/O to `DocumentOps::read_path_bytes` so persistence stays|delete|duplicate|commands/document.rs:481|
|878|/// in the domain layer.  Returns raw bytes with the inferred Content-Type and|delete|duplicate|routes.rs:799|
|879|/// CSP headers.  Binary files are served faithfully without UTF-8 conversion.|delete|duplicate|routes.rs:788|
|880|/// HTML responses get a `<base href>` injected so sibling assets resolve via|delete|duplicate|routes.rs:788|
|881|/// the wildcard `/api/raw/*path` route.|delete|duplicate|routes.rs:789|
|882|///|delete|separator|restates|
|883|/// Repo-root containment (rejecting empty/absolute/`..` paths and symlink|delete|duplicate|storage/path_errors.rs:17|
|884|/// escapes) is enforced by `JsonFileStorage::read_path_bytes`, which is|delete|duplicate|storage/capability_fs.rs:617|
|885|/// invariant-owning for this concern.  Invalid paths and out-of-repo escapes|delete|duplicate|storage/path_errors.rs:17|
|886|/// surface as `PathReadError::InvalidPath` / `PathReadError::OutsideRepoRoot`,|delete|duplicate|storage/path_errors.rs:17|
|887|/// both classified as invalid arguments.|delete|duplicate|output/failure.rs:1880|
|904|/// Get raw bytes for any repo-relative path (wildcard variant).|delete|duplicate|routes.rs:846|
|905|///|delete|separator|restates|
|906|/// Route: `GET /api/raw/*path`|delete|restatement|restates|
|907|///|delete|separator|restates|
|908|/// Serves arbitrary files from the repository working tree or a pinned git|keep|contract||
|909|/// commit.  This is primarily used so HTML documents can load sibling assets|keep|contract (partial)||
|910|/// (SVG figures, CSS, JS) via relative paths — the browser resolves those|delete|duplicate|routes.rs:788|
|911|/// paths against the `<base href>` injected by the HTML handlers above.|delete|duplicate|routes.rs:789|
|912|///|delete|separator|restates|
|913|/// Security: repo-root containment (rejecting empty/absolute/`..` paths and|delete|duplicate|storage/path_errors.rs:17|
|914|/// symlink escapes) is enforced by `JsonFileStorage::read_path_bytes`.  The|delete|duplicate|storage/capability_fs.rs:617|
|915|/// resulting `PathReadError::InvalidPath` / `PathReadError::OutsideRepoRoot`|delete|duplicate|storage/path_errors.rs:17|
|916|/// variants classify as invalid arguments.|delete|duplicate|output/failure.rs:1880|
|989|/// List gate run results for an issue (summaries without stdout/stderr for pass|delete|duplicate|output.rs:1403|
|1007|/// Get a single gate run result with full stdout/stderr|delete|duplicate|output.rs:1411|
|1107|/// The taxonomy the taxonomy-serving routes answer with, declared by this|delete|restatement|restates|
|1108|/// repository.|delete|restatement|restates|
|1205|/// The status the server reports for `error`, derived from its classification.|delete|restatement|restates|
|1266|/// A repository whose only gate run result is unreadable.|delete|restatement|restates|
|1347|/// A failure's body is its classification, serialized as the CLI's|delete|duplicate|routes.rs:68|
|1348|/// `--json` error envelope, whether a handler, an extractor, or the|delete|duplicate|routes.rs:68|
|1349|/// router's method check refused it.|delete|duplicate|routes.rs:1273|
|2128|// The container and leaf kinds this repository declares, read from the|delete|restatement|restates|
|2129|// declaration its configuration was rendered from.|delete|restatement|restates|
|2178|// The repository declares a default type, so an issue reaches the store|keep|rationale||
|2179|// without a `type:` label only when it is seeded rather than created.|keep|rationale||
|2245|// Note: may fail if ripgrep is not installed, which is acceptable|delete|duplicate|search.rs:8|
|2262|// duration_ms is always &gt;= 0 for u128, just verify it exists|delete|restatement|restates|
|2292|// REQ-05 (jit:0439da41): with the named bundles gone, a repository that|keep|evidence||
|2293|// declares no icons still receives the level-keyed defaults for every|keep|evidence||
|2294|// type it declared. Stated as the level-keying property rather than as|keep|evidence (partial)||
|2295|// an icon inventory, so the assertion holds for any taxonomy the fixture|delete|restatement|restates|
|2296|// declares: one icon per declared type, and two types share an icon|delete|restatement|restates|
|2297|// exactly when they share a level.|delete|restatement|restates|
|2335|// A file-backed storage with a config.toml carrying the taxonomy keys,|delete|setup narration|restates|
|2336|// so the response contract (mirror of CLI config show --json) stays|delete|test narration|restates|
|2337|// protected against drift.|delete|test narration|restates|
|2364|// Only the taxonomy (description/unique) is surfaced.|delete|restatement|restates|
|2413|// Paths resolve against the explicit RepositoryLayout worktree root,|delete|duplicate|storage/document_location.rs:3|
|2414|// independently of the process working directory.|delete|duplicate|storage/document_location.rs:45|
|2434|// Embedding `?key=val` directly in the URL string causes axum-test to|keep|rationale||
|2435|// percent-encode the `?`, which breaks route matching.|keep|rationale||
|2497|/// Writes `HTML_DOC` under `worktree` and links it to a new issue, whose id it|delete|restatement|restates|
|2722|// 4-byte sequence that is not valid UTF-8.|delete|setup narration|restates|
|2745|// Write binary fixture with a .dat extension (catches the text/plain fallback).|delete|setup and assertion narration|restates|
|2789|// Build a JsonFileStorage-backed server rooted at a tempdir and write|delete|setup narration|restates|
|2790|// the fixture HTML at a repo-relative path.  Absolute paths are no|delete|duplicate|storage/path_errors.rs:17|
|2791|// longer accepted by the storage layer (they surface as|delete|history|storage/path_errors.rs:17|
|2792|// PathReadError::InvalidPath → 400), so every test must use a|delete|duplicate|storage/path_errors.rs:21|
|2793|// repo-relative path.|delete|duplicate|storage/path_errors.rs:17|
|2853|/// Verify that the `get_document_by_path` endpoint returns 404 for a|delete|test restatement|restates|
|2854|/// missing file (relying on typed dispatch, not string-matching).|delete|test restatement|restates|
|2874|/// Verify that the `get_document_raw_by_path` endpoint returns 404 for a|delete|test restatement|restates|
|2875|/// missing file (relying on typed dispatch, not string-matching).|delete|test restatement|restates|
|2895|/// A directory is not an ordinary document file and is rejected as an|delete|duplicate|storage/capability_fs.rs:617|
|2896|/// unsafe path, not passed to `fs::read` as a server-side I/O failure.|delete|test restatement|routes.rs:2818|
|2971|// Use a relative path so the URL stays clean (no slashes in the segment).|delete|duplicate|routes.rs:3716|
|3468|`let html = r#"<html><head><base href="https://example.com/"></head><body></body>`|not-a-comment|URL literal||
|3546|`let svg_content = br#"<svg xmlns="http://www.w3.org/2000/svg"><circle r="5"/></s`|not-a-comment|URL literal||
|3608|// Axum normalizes `..` segments in the URL path before routing, so|delete|duplicate test rationale|routes.rs:3502|
|3609|// `/raw/foo/../bar` becomes `/raw/bar` at the routing layer — the `..`|delete|duplicate test rationale|routes.rs:3502|
|3610|// never reaches our handler.  The storage layer's repo-relative path|delete|duplicate|storage/path_errors.rs:17|
|3611|// validation acts as defence-in-depth for any `..` that does arrive;|delete|duplicate|storage/path_errors.rs:17|
|3612|// the HTTP-level invariant is already enforced by Axum.|delete|duplicate test rationale|routes.rs:3502|
|3613|//|delete|separator|restates|
|3614|// The normalised path `bar` doesn't exist, so the expected status is|keep|rationale||
|3615|// 404 (not 400).  Any 4xx response is acceptable; 400 from the storage|keep|rationale (partial)||
|3616|// validator would also be fine.|delete|assertion narration|restates|
|3665|/// Commit-pinned HTML also gets base-tag injection (same as working-tree reads)|delete|duplicate|routes.rs:788|
|3666|/// With a fake commit SHA the storage returns CommitNotFound → 404 on non-git|delete|duplicate error explanation|storage/path_errors.rs:14|
|3667|/// backends, so we only verify that we reach the injection code path when 200.|delete|test narration|restates|
|3710|`r#"<html><head><base href="https://cdn.example.com/"></head><body>hi</body></htm`|not-a-comment|URL literal||
|3743|`br#"<html><head><base href="https://cdn.example.com/"></head><body></body></html`|not-a-comment|URL literal||
|3785|/// Symlinks inside the repository that point outside the repo root must be|delete|duplicate|storage/path_errors.rs:25|
|3786|/// rejected with 400.  This guards against a scenario where an attacker or|delete|duplicate|storage/path_errors.rs:25|
|3787|/// misconfigured repo contains a symlink like `docs/secret -> /etc/passwd`.|delete|duplicate|storage/path_errors.rs:25|
|3823|/// A document linked at a path that is (or resolves through) a symlink to|delete|duplicate|storage/path_errors.rs:25|
|3824|/// a file outside the repo root must be rejected with 400 through the|delete|duplicate|storage/path_errors.rs:25|
|3825|/// issue-scoped raw endpoint.  The invariant lives in|delete|duplicate|storage/capability_fs.rs:617|
|3826|/// `JsonFileStorage::read_path_bytes` so every handler inherits it.|delete|duplicate|storage/capability_fs.rs:617|
|3839|// Symlink at a repo-root-level path (the issue-scoped route|keep|rationale||
|3840|// `/issues/:id/documents/:path/raw` treats `:path` as a single URL|keep|rationale||
|3841|// segment, so we use a non-nested doc path here).  Link the symlink|keep|rationale (partial)||
|3842|// as a document to an issue so the issue-scoped raw handler accepts|delete|setup narration|restates|
|3843|// the path lookup.|delete|setup narration|restates|

## Part B

Old lines refer to `9aee8fecb`. This includes the line that was absent at entry and restored at its original item.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
|33|/// The HTTP status a failure of class `code` is reported with.|restates|
|86|/// Log `error` and classify it as the request's failure.|restates|
|110|/// Declares an extractor that reports a malformed request through [`reject`],|restates|
|111|/// so the rejection answers with its classification like any failure.|home routes.rs:68|
|138|/// Shared application state|restates|
|145|/// Cancelled when the process starts shutting down, so live event streams|home shutdown.rs:132|
|146|/// end instead of holding their connections through the drain deadline.|home sse.rs:18|
|161|/// The [`AppState::for_request`] of the request being served.|restates|
|208|/// Create API routes|restates|
|245|/// Health check endpoint|restates|
|260|/// list\` reports. The stored record keeps its own shape.|restates|
|265|/// Domain-derived short id ([`IssueId::short_id`]).|home domain/identity.rs:40|
|303|/// An [`Issue`] serialized without its `dependencies` and `documents`, which|home routes.rs:247|
|304|/// [`IssueResponse`] serves expanded.|home routes.rs:247|
|327|/// List visible issues, or the explicitly requested state, with documents.|home domain/queries.rs:48|
|359|/// Get single issue by ID, with its document listing.|home routes.rs:247|
|380|/// This matches [`jit::commands::GraphTreeResponse`], where `count` likewise|home routes.rs:363|
|381|/// counts `nodes`.|home routes.rs:363|
|384|/// Number of entries in `nodes` (equals `nodes.len()`).|home routes.rs:363|
|386|/// One entry per issue in the repository.|home routes.rs:361|
|388|/// One entry per dependency edge between issues.|home routes.rs:361|
|392|/// One graph node: its display fields plus its DAG-resolved placement.|restates|
|393|///|restates|
|394|/// `type` is the value of the node's `type:` label, resolved from repository|home routes.rs:382|
|395|/// configuration rather than parsed by the client. `parent`, `children`,|home graph/hierarchy.rs:32|
|396|/// `cluster`, and `rank` are flattened from [`NodeHierarchy`], the same|home graph/hierarchy.rs:32|
|397|/// serialization `jit graph tree` emits, so a consumer never re-derives|home graph/hierarchy.rs:32|
|398|/// containment.|home graph/hierarchy.rs:32|
|402|/// Domain-derived short id ([`IssueId::short_id`]).|home domain/identity.rs:40|
|413|/// DAG-resolved parent, children, cluster, and rank.|home graph/hierarchy.rs:32|
|424|/// Get dependency graph|restates|
|425|///|restates|
|426|/// Responds with the [`GraphData`] list envelope: `count` entries in `nodes`,|home routes.rs:363|
|427|/// plus the `edges` between them.|home routes.rs:363|
|428|///|restates|
|429|/// Each node carries the canonical hierarchy resolved by the jit library|home graph/hierarchy.rs:32|
|430|/// (`jit::graph::hierarchy::resolve_hierarchy`) over the repository's configure|home graph/hierarchy.rs:219|
|431|/// type levels. Resolution is repository-wide, matching `jit graph tree` with n|home routes.rs:395|
|442|// Build node lookup for blocked state calculation|restates|
|446|// Resolve the hierarchy with the core resolver, over the repo's type levels.|home graph/hierarchy.rs:219|
|451|// Create nodes|restates|
|468|// Create edges|restates|
|491|/// Search query parameters|restates|
|494|/// Search query string|restates|
|499|/// Case-sensitive search|home search.rs:72|
|502|/// Use regex pattern matching|home search.rs:74|
|511|/// Search response|restates|
|520|/// Search issues and documents|home routes.rs:499|
|624|/// Query parameters for standalone document access|restates|
|631|/// Get document content by path (without requiring issue ID)|home routes.rs:584|
|632|///|restates|
|636|///|restates|
|637|/// Delegates I/O to `DocumentOps::read_path_bytes` so that filesystem/git|home commands/document.rs:481|
|638|/// reads remain in the domain layer, not in the route handler.|home commands/document.rs:481|
|647|// Convert bytes to String for the JSON response (lossy for binary files).|restates|
|659|/// Infer content type from the path, with a binary-safe fallback.|restates|
|660|///|restates|
|688|/// Compute the `/api/raw/<parent-dir>/` base href for an HTML file at `html_path`.|restore|
|689|///|restates|
|690|/// Example: `docs/presentations/deck.html` → `/api/raw/docs/presentations/`|home routes.rs:633|
|691|/// The root case (`deck.html` with no parent dir) → `/api/raw/`|home routes.rs:3653|
|693|// Determine the parent directory portion of the path.|restates|
|719|// Skip &lt;!-- ... --&gt; comment blocks.|home routes.rs:652|
|725|// unclosed comment — stop scanning|restates|
|728|// Skip &lt;script ... &lt;/script&gt; blocks.|home routes.rs:652|
|737|// Skip &lt;style ... &lt;/style&gt; blocks.|home routes.rs:652|
|746|// Check for a real &lt;base&gt; element.|restates|
|758|/// Inject `<base href="...">` into an HTML string so that relative paths|home routes.rs:788|
|759|/// resolve correctly when the document is served from a URL whose directory|home routes.rs:788|
|760|/// doesn't match the source file's location.|home routes.rs:788|
|761|///|restates|
|766|///   Comments, `<script>`, and `<style>` blocks are skipped during this check.|home routes.rs:652|
|772|// Find the opening &lt;head&gt; tag (case-insensitive).|restates|
|775|// Find the `>` that closes the opening tag.|restates|
|777|// position just after `>`|restates|
|779|// Check if there's already a real &lt;base&gt; element before &lt;/head&gt;.|home routes.rs:698|
|780|// Use the script/style/comment-aware helper to avoid false positives.|home routes.rs:652|
|800|// No &lt;head&gt; — try to insert after the &lt;html&gt; opening tag.|home routes.rs:696|
|814|// Neither &lt;head&gt; nor &lt;html&gt; found — return unchanged (defensive).|home routes.rs:699|
|825|/// Query parameters for document content|restates|
|831|/// Response for document content|restates|
|840|/// Get document content|restates|
|886|/// Get raw document bytes (issue-scoped variant)|restates|
|887|///|restates|
|888|/// Verifies that `path` is a document of the requested issue, explicit or|home commands/document.rs:382|
|889|/// derived, then serves its selected-version bytes from `document_content`.|home commands/document.rs:412|
|890|/// Binary artifacts are served faithfully; HTML responses get a `<base href>`|home routes.rs:788|
|891|/// injected so sibling assets resolve via `/api/raw/*path`.|home routes.rs:789|
|911|/// Get raw document bytes (path-only variant)|restates|
|912|///|restates|
|913|/// Delegates I/O to `DocumentOps::read_path_bytes` so persistence stays|home commands/document.rs:481|
|914|/// in the domain layer.  Returns raw bytes with the inferred Content-Type and|home routes.rs:799|
|915|/// CSP headers.  Binary files are served faithfully without UTF-8 conversion.|home routes.rs:788|
|916|/// HTML responses get a `<base href>` injected so sibling assets resolve via|home routes.rs:788|
|917|/// the wildcard `/api/raw/*path` route.|home routes.rs:789|
|918|///|restates|
|919|/// Repo-root containment (rejecting empty/absolute/`..` paths and symlink|home storage/path_errors.rs:17|
|920|/// escapes) is enforced by `JsonFileStorage::read_path_bytes`, which is|home storage/capability_fs.rs:617|
|921|/// invariant-owning for this concern.  Invalid paths and out-of-repo escapes|home storage/path_errors.rs:17|
|922|/// surface as `PathReadError::InvalidPath` / `PathReadError::OutsideRepoRoot`,|home storage/path_errors.rs:17|
|923|/// both classified as invalid arguments.|home output/failure.rs:1880|
|940|/// Get raw bytes for any repo-relative path (wildcard variant).|home routes.rs:846|
|941|///|restates|
|942|/// Route: `GET /api/raw/*path`|restates|
|943|///|restates|
|945|/// commit.  This is primarily used so HTML documents can load sibling assets|home routes.rs:788|
|946|/// (SVG figures, CSS, JS) via relative paths — the browser resolves those|home routes.rs:788|
|947|/// paths against the `<base href>` injected by the HTML handlers above.|home routes.rs:789|
|948|///|restates|
|949|/// Security: repo-root containment (rejecting empty/absolute/`..` paths and|home storage/path_errors.rs:17|
|950|/// symlink escapes) is enforced by `JsonFileStorage::read_path_bytes`.  The|home storage/capability_fs.rs:617|
|951|/// resulting `PathReadError::InvalidPath` / `PathReadError::OutsideRepoRoot`|home storage/path_errors.rs:17|
|952|/// variants classify as invalid arguments.|home output/failure.rs:1880|
|971|/// Response for document history|restates|
|978|/// Commit information|restates|
|987|/// Get document history|restates|
|1017|/// List all gate definitions from the registry|home commands/gate.rs:396|
|1024|/// Query parameters for gate runs|restates|
|1030|/// List gate run results for an issue (summaries without stdout/stderr for pass|home output.rs:1403|
|1048|/// Get a single gate run result with full stdout/stderr|home output.rs:1411|
|1062|/// Response for type hierarchy|restates|
|1070|/// Get type hierarchy configuration|restates|
|1091|/// Response for namespaces|restates|
|1103|/// Get namespace registry from configuration|restates|
|1133|/// SSE stream of change events|restates|
|1153|/// The taxonomy the taxonomy-serving routes answer with, declared by this|restates|
|1154|/// repository.|restates|
|1196|/// A request is one command: the server serves each through a|home routes.rs:144|
|1197|/// declaration memo of its own.|home routes.rs:145|
|1253|/// The status the server reports for `error`, derived from its classification.|restates|
|1314|/// A repository whose only gate run result is unreadable.|restates|
|1395|/// A failure's body is its classification, serialized as the CLI's|home routes.rs:68|
|1396|/// `--json` error envelope, whether a handler, an extractor, or the|home routes.rs:68|
|1397|/// router's method check refused it.|home routes.rs:1273|
|1480|/// An unreadable issue index fails id resolution as a server fault, not a missi|restates|
|1626|/// A stored issue that cannot be read is a server fault, not a missing issue.|restates|
|1877|// Create test issues|restates|
|2031|// Create issues with dependencies|restates|
|2104|/// The response body carries the `count` envelope field, and it counts|home routes.rs:363|
|2105|/// `nodes` rather than `edges` (which differ in number here).|home routes.rs:363|
|2135|// One edge over three nodes, so a `count` of edges could not pass.|restates|
|2156|/// Every node carries the core-resolved parent, children, cluster, rank, and|home graph/hierarchy.rs:32|
|2157|/// type value, so the client derives none of them.|home routes.rs:382|
|2185|// The container and leaf kinds this repository declares, read from the|restates|
|2186|// declaration its configuration was rendered from.|restates|
|2232|/// A node with no `type:` label reports a null type and an orphan resolution.|home routes.rs:382 and graph/hierarchy.rs:238|
|2283|// Should fail without query parameter|restates|
|2296|// Search for something that doesn't exist|restates|
|2305|// Note: may fail if ripgrep is not installed, which is acceptable|home search.rs:8|
|2322|// duration_ms is always &gt;= 0 for u128, just verify it exists|restates|
|2330|// This test verifies that search is restricted to issue documents|home routes.rs:499|
|2331|// by checking that get_issue_document_paths is called|restates|
|2332|// (implementation detail test - would need integration test for full verificati|history|
|2341|// If it doesn't panic or error, the issue-document logic is being used|restates|
|2358|// type it declared. Stated as the level-keying property rather than as|restates|
|2359|// an icon inventory, so the assertion holds for any taxonomy the fixture|restates|
|2360|// declares: one icon per declared type, and two types share an icon|restates|
|2361|// exactly when they share a level.|restates|
|2390|// Should return namespaces (at least defaults)|restates|
|2393|// Verify structure of namespace info|restates|
|2401|// A file-backed storage with a config.toml carrying the taxonomy keys,|restates|
|2402|// so the response contract (mirror of CLI config show --json) stays|restates|
|2403|// protected against drift.|restates|
|2430|// Only the taxonomy (description/unique) is surfaced.|restates|
|2453|// Should fail without path parameter|restates|
|2467|// Should return 404 for file that doesn't exist|restates|
|2478|// Set up a real tempdir acting as repo root with a .jit subdir.|restates|
|2482|// Write the fixture document at a subdirectory path relative to repo root.|restates|
|2483|// Paths resolve against the explicit RepositoryLayout worktree root,|home storage/document_location.rs:3|
|2484|// independently of the process working directory.|home storage/document_location.rs:45|
|2493|// Keep tempdir alive for the duration of the test.|restates|
|2505|// Use add_query_param so axum-test sends the query string correctly.|home routes.rs:2343|
|2513|// Assert 200 OK with matching content and content_type fields.|restates|
|2531|// ── infer_content_type unit tests ────────────────────────────────────────|restates|
|2570|// ── /api/issues/:id/documents/:path/raw tests ────────────────────────────|restates|
|2574|/// Writes `HTML_DOC` under `worktree` and links it to a new issue, whose id it|restates|
|2740|/// After base-tag injection, the body gains `<base href="/api/raw/">` right|home routes.rs:696|
|2741|/// after the opening `<html>` tag (fixture has no `<head>`).|home routes.rs:696|
|2753|// fixture: `<html><body>hello</body></html>` — no &lt;head&gt;, so injection|restates|
|2754|// happens after &lt;html&gt; → base href is "/api/raw/" (root, no parent dir).|home routes.rs:696|
|2777|// Verify the full CSP policy matches the spec-required value.|restates|
|2804|// 4-byte sequence that is not valid UTF-8.|restates|
|2827|// Write binary fixture with a .dat extension (catches the text/plain fallback).|restates|
|2837|// Keep tempdir alive.|restates|
|2854|// Body bytes must be identical to the original binary fixture.|restates|
|2869|// ── /api/documents/raw?path=... tests ────────────────────────────────────|restates|
|2875|// Build a JsonFileStorage-backed server rooted at a tempdir and write|restates|
|2876|// the fixture HTML at a repo-relative path.  Absolute paths are no|home storage/path_errors.rs:17|
|2877|// longer accepted by the storage layer (they surface as|home storage/path_errors.rs:17|
|2878|// PathReadError::InvalidPath → 400), so every test must use a|home storage/path_errors.rs:21|
|2879|// repo-relative path.|home storage/path_errors.rs:17|
|2903|// Verify Content-Type.|restates|
|2911|// Verify CSP matches the full specified policy.|restates|
|2919|// Verify exact body bytes are returned unchanged.|restates|
|2942|/// Verify that the `get_document_by_path` endpoint returns 404 for a|restates|
|2943|/// missing file (relying on typed dispatch, not string-matching).|restates|
|2953|// Repo-relative path (absolute paths are rejected as InvalidPath → 400).|home storage/path_errors.rs:21|
|2964|/// Verify that the `get_document_raw_by_path` endpoint returns 404 for a|restates|
|2965|/// missing file (relying on typed dispatch, not string-matching).|restates|
|2975|// Repo-relative path (absolute paths are rejected as InvalidPath → 400).|home storage/path_errors.rs:21|
|2986|/// A directory is not an ordinary document file and is rejected as an|home storage/capability_fs.rs:617|
|2987|/// unsafe path, not passed to `fs::read` as a server-side I/O failure.|home routes.rs:2818|
|2998|// Keep tempdir alive.|restates|
|3021|/// The standalone raw endpoint applies the same ordinary-file contract.|home storage/capability_fs.rs:617|
|3054|/// Linked document content also rejects a directory as an unsafe path.|home storage/capability_fs.rs:617|
|3065|// Use a relative path so the URL stays clean (no slashes in the segment).|home routes.rs:3716|
|3085|// Link the directory path as a document, storing the bad reference.|restates|
|3112|/// Every surface reporting an issue's documents reports one listing: the|home commands/document.rs:188|
|3113|/// files in the issue's document directory, then its external references.|home commands/document.rs:188|
|3237|/// Every issue document read accepts a file in the issue's document|home commands/document.rs:382|
|3238|/// directory that no reference names.|home commands/document.rs:382|
|3434|/// Linked raw document access applies the same ordinary-file contract.|home storage/capability_fs.rs:617|
|3526|// ── inject_base_href unit tests ───────────────────────────────────────────|restates|
|3546|// Must be immediately after the closing &gt; of the opening &lt;head ...&gt;|home routes.rs:695|
|3547|// position after &lt;html&gt;|restates|
|3548|// The first &gt; after &lt;head is what matters|home routes.rs:695|
|3555|// suppress unused warning|restates|
|3574|// Should return the original string unchanged.|restates|
|3580|// A `<base>` string appearing inside a &lt;script&gt; block is NOT a real|home routes.rs:652|
|3581|// `<base>` element — injection must still happen.|home routes.rs:698|
|3593|// A `<base>` string inside an HTML comment is not a real element.|home routes.rs:652|
|3614|// Plain text — no &lt;html&gt; or &lt;head&gt; element.|restates|
|3618|// Empty string.|restates|
|3624|// A fragment with only a DOCTYPE declaration and comments but no|home routes.rs:699|
|3625|// &lt;html&gt;/&lt;head&gt; tags. inject_base_href must return it unchanged.|home routes.rs:699|
|3636|// The cursor must stay on UTF-8 boundaries when &lt;head&gt; contains|home routes.rs:687|
|3637|// non-ASCII characters.|home routes.rs:687|
|3644|// Must be inserted right after &lt;head&gt;, not inside the title.|home routes.rs:695|
|3653|// ── GET /raw/*path integration tests ─────────────────────────────────────|restates|
|3725|// Axum normalizes `..` segments in the URL path before routing, so|home routes.rs:3502|
|3726|// `/raw/foo/../bar` becomes `/raw/bar` at the routing layer — the `..`|home routes.rs:3502|
|3727|// never reaches our handler.  The storage layer's repo-relative path|home storage/path_errors.rs:17|
|3728|// validation acts as defence-in-depth for any `..` that does arrive;|home storage/path_errors.rs:17|
|3729|// the HTTP-level invariant is already enforced by Axum.|home routes.rs:3502|
|3730|//|restates|
|3732|// 404 (not 400).  Any 4xx response is acceptable; 400 from the storage|restates|
|3733|// validator would also be fine.|restates|
|3751|// Same normalisation behaviour as the above test: `/raw/a/../b` → `/raw/b`.|home routes.rs:3502|
|3752|// The file doesn't exist, so we get 404.  Any 4xx is the invariant.|restates|
|3784|/// Commit-pinned HTML also gets base-tag injection (same as working-tree reads)|home routes.rs:788|
|3785|/// With a fake commit SHA the storage returns CommitNotFound → 404 on non-git|home storage/path_errors.rs:14|
|3786|/// backends, so we only verify that we reach the injection code path when 200.|restates|
|3794|// Pass a fake commit SHA; non-git storage will return 404.|home storage/path_errors.rs:14|
|3797|// Either 404 (commit not found) is expected for non-git storage.|home storage/path_errors.rs:14|
|3798|// If 200 were returned, body should contain the base tag (no skipping).|restates|
|3806|/// When the HTML already has a `<base>` tag, the response body is unchanged.|home routes.rs:698|
|3832|// HTML that already has its own &lt;base&gt; tag.|restates|
|3864|/// The /raw wildcard also preserves an existing &lt;base&gt; tag.|home routes.rs:698|
|3884|// ── compute_base_href unit tests ──────────────────────────────────────────|restates|
|3912|/// Symlinks inside the repository that point outside the repo root must be|home storage/path_errors.rs:25|
|3913|/// rejected with 400.  This guards against a scenario where an attacker or|home storage/path_errors.rs:25|
|3914|/// misconfigured repo contains a symlink like `docs/secret -> /etc/passwd`.|home storage/path_errors.rs:25|
|3923|// Create a file outside the repo that we'll try to reach via symlink.|restates|
|3927|// Create a symlink inside the repo pointing to the outside file.|restates|
|3941|// Keep tempdir + outside file alive.|restates|
|3953|/// A document linked at a path that is (or resolves through) a symlink to|home storage/path_errors.rs:25|
|3954|/// a file outside the repo root must be rejected with 400 through the|home storage/path_errors.rs:25|
|3955|/// issue-scoped raw endpoint.  The invariant lives in|home storage/capability_fs.rs:617|
|3956|/// `JsonFileStorage::read_path_bytes` so every handler inherits it.|home storage/capability_fs.rs:617|
|3966|// File outside the repo the attacker wants to read.|restates|
|3972|// segment, so we use a non-nested doc path here).  Link the symlink|restates|
|3973|// as a document to an issue so the issue-scoped raw handler accepts|restates|
|3974|// the path lookup.|restates|
|4021|/// Same invariant for the path-only `/documents/raw?path=...` handler:|home storage/path_errors.rs:25|
|4022|/// if the query path resolves through a symlink to a file outside the|home storage/path_errors.rs:25|
|4023|/// repo root, the storage layer must reject it with 400.|home storage/path_errors.rs:25|
|4035|// Symlink inside the repo pointing to the outside file.|restates|

## Edits:

Deletion numbers use the entry file. Restoration numbers use the final file. Totals count whole comment lines, with the six partially edited lines counted as kept.

```text
deleted L33
deleted L86
deleted L110
deleted L111
deleted L144
deleted L145
deleted L256
deleted L261
deleted L299
deleted L300
deleted L323
deleted L355
deleted L376
deleted L377
deleted L385
deleted L386
deleted L387
deleted L388
deleted L389
deleted L390
deleted L391
deleted L415
deleted L416
deleted L417
deleted L418
deleted L419
deleted L420
deleted L478
deleted L485
deleted L502
deleted L612
deleted L613
deleted L617
deleted L618
deleted L619
deleted L639
deleted L640
deleted L668
deleted L669
restored /// Compute the `/api/raw/<parent-dir>/` base href for an HTML file at `html_path`. at L633
deleted L701
deleted L731
deleted L732
deleted L733
deleted L734
deleted L739
restored /// Binary artifacts are served faithfully; HTML responses get a `<base href>` at L788
restored /// injected so sibling assets resolve via `/api/raw/*path`. at L789
deleted L850
deleted L851
deleted L852
deleted L853
deleted L854
deleted L855
deleted L875
deleted L876
deleted L877
deleted L878
deleted L879
deleted L880
deleted L881
deleted L882
deleted L883
deleted L884
deleted L885
deleted L886
deleted L887
deleted L904
deleted L905
deleted L906
deleted L907
deleted L909
deleted L910
deleted L911
deleted L912
deleted L913
deleted L914
deleted L915
deleted L916
deleted L989
deleted L1007
deleted L1107
deleted L1108
deleted L1205
deleted L1266
deleted L1347
deleted L1348
deleted L1349
deleted L2128
deleted L2129
deleted L2245
deleted L2262
deleted L2294
deleted L2295
deleted L2296
deleted L2297
deleted L2335
deleted L2336
deleted L2337
deleted L2364
deleted L2413
deleted L2414
deleted L2497
deleted L2722
deleted L2745
deleted L2789
deleted L2790
deleted L2791
deleted L2792
deleted L2793
deleted L2853
deleted L2854
deleted L2874
deleted L2875
deleted L2895
deleted L2896
deleted L2971
deleted L3608
deleted L3609
deleted L3610
deleted L3611
deleted L3612
deleted L3613
deleted L3615
deleted L3616
deleted L3665
deleted L3666
deleted L3667
deleted L3785
deleted L3786
deleted L3787
deleted L3823
deleted L3824
deleted L3825
deleted L3826
deleted L3841
deleted L3842
deleted L3843
kept: 62, deleted: 129, restored: 3
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 2401 | A file-backed storage with a config.toml carrying the taxonomy keys, so the response contract (mirror of CLI config show --json) stays protected against drift. | States a cross-surface response contract and the reason this test guards it; that parity is no longer stated. | `test_get_namespaces_exposes_taxonomy_only` |
| 3725 | Axum normalizes `..` segments in the URL path before routing, so `/raw/foo/../bar` becomes `/raw/bar` at the routing layer — the `..` never reaches our handler. | Specifies the routing-layer normalization and ordering that keep traversal segments from reaching the handler. | `test_get_raw_wildcard_rejects_path_traversal_dotdot` |
| 3727 | The storage layer's repo-relative path validation acts as defence-in-depth for any `..` that does arrive; the HTTP-level invariant is already enforced by Axum. | States the two-layer traversal guarantee and its defense-in-depth relationship. | `test_get_raw_wildcard_rejects_path_traversal_dotdot` |

LOST: 3

## Verbatim restorations applied

restored at L2250
restored at L3505
restored at L3507
restored: 3
