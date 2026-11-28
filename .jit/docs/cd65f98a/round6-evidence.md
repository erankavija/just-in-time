# cd65f98a mechanical evidence at c139042d9, start commit c99fc88ee

## Touched set (9 files)
- `crates/jit/src/declarations/rules.rs`
- `crates/jit/src/domain/item.rs`
- `crates/jit/src/domain/queries.rs`
- `crates/jit/src/domain/type_taxonomy.rs`
- `crates/jit/src/domain/types.rs`
- `crates/jit/src/graph/hierarchy.rs`
- `crates/jit/src/graph/mod.rs`
- `crates/jit/src/validation/graph.rs`
- `crates/jit/src/validation/report.rs`

## Token equivalence (REQ-07; comments and whitespace stripped)
```
$ token_equiv.py c99fc88ee HEAD <touched>
token-equivalent
```

## (a) protected docs byte-identical by item, (b) citations retained
```
$ protected_check.py c99fc88ee HEAD <touched>
(b) crates/jit/src/domain/item.rs: citations removed: @/definition/State, @/invariant/atomic-writes
1 problem(s)
```

## (d) no new wording
```
$ novel_text.py c99fc88ee HEAD <touched>
crates/jit/src/domain/type_taxonomy.rs:1: NEW WORDING: Pure validation of configured issue-type labels and their membership labels; dependency
crates/jit/src/domain/type_taxonomy.rs:2: NEW WORDING: graph containment is handled by [`crate::graph::hierarchy`]. Dependencies are not
crates/jit/src/domain/type_taxonomy.rs:3: NEW WORDING: restricted by type: any issue may depend on any other.
crates/jit/src/graph/hierarchy.rs:1: NEW WORDING: Canonical hierarchy resolution over the dependency DAG. Each node's `parent` is its
crates/jit/src/graph/hierarchy.rs:2: NEW WORDING: nearest dominating container, `children` is the inverse of `parent`, `cluster` is the
crates/jit/src/graph/hierarchy.rs:3: NEW WORDING: topmost container of its parent chain (a root container is its own), and `rank` is its
crates/jit/src/graph/hierarchy.rs:4: NEW WORDING: longest dependency path to a sink. [`resolve_hierarchy`] states the full rules and edge
crates/jit/src/graph/hierarchy.rs:5: NEW WORDING: cases.
8 line(s) of new wording
```

## REQ-03 module overview at most one paragraph
```
overviews ok
```

## (c) restatement scan (heuristic; every hit adjudicated below)
```
crates/jit/src/declarations/rules.rs:604: The `scope` of a `label-reference` assert.  ||  pub enum LabelReferenceScope {
crates/jit/src/domain/queries.rs:561: `issue`'s dependencies that resolve to an issue, keyed by id.  ||  pub fn resolve_dependencies(&self, issue: &Issue) -> HashMap<IssueId, 
crates/jit/src/domain/types.rs:776: Issue ID  ||  pub issue_id: IssueId,
crates/jit/src/domain/types.rs:984: Gate run status  ||  pub enum GateRunStatus {
```

## REQ-08
```
$ git ls-files -z -- crates/jit/src/domain crates/jit/src/graph crates/jit/src/validation crates/jit/src/declarations crates/jit/src/document crates/jit/src/query_engine | xargs -0 grep -h -c -E "^\s*//" | awk "{s+=\$1} END {print s}"
start c99fc88ee: 6498
HEAD: 4461
reduction: 2037
```

## Anchor check (comments whose next code line differs from the start commit)
```
anchors ok
```

## REQ-09: `jit --schema` byte-identical

```
$ cmp schema-c99fc88ee.json schema-0bc32486c.json   # jit --schema from builds at each commit
(no output: identical)
sha256 08177d986bd0e8d8eb1cd20205fcd079f0eb782b3b6480b9f633f3b64495d901 at 9aee8fecb, c99fc88ee and 0bc32486c
```

## Touched-set rule (steward ruling 4)

Files without a named example are restored whole to `c99fc88ee` and are outside the touched set: `validation/{engine,local,desugar,mod,strictness}.rs`, `domain/mod.rs`. `git diff c99fc88ee HEAD` over them is empty. Every file holding a named example is in the touched set and has an exhaustive listing.

## Method (round 6)

1. One exhaustive pass per touched file (keep/delete with category for every comment, check (e) for every deletion since `c99fc88ee`), deletion and verbatim restoration only.
2. A second, independent auditor per file (gpt-6.2-sol, high), then an adversarial contract-loss screen per file (gpt-6-luna, xhigh, read-only) over every deletion since `c99fc88ee`.
3. The lead adjudicated every screen item: restored verbatim, or rejected with the reason recorded in the file's listing.
4. Sentence-start fragments left by sentence deletions were rewrapped with words and order unchanged (commit 59e5923b5); rustfmt layout after removals (c330a79df). Where rustfmt would have changed code tokens, the removed comment was kept instead (validation/graph.rs gate-recency closure, schema.rs `ArgAction::Append` arm).

## Adjudications

- (a) The protected-item check reads `#[derive(...)]` lines. `output::ExitCode` derives `JsonSchema` through `#[cfg_attr(test, derive(JsonSchema))]`; its rustdoc is byte-identical to `9aee8fecb` (diffed by item), so the scan hits "Generic error (1)" and "Permission denied (5)" are `excluded`.
- (c) The restatement scan is heuristic. Every remaining hit is a doc comment on a `JsonSchema`-derived item (excluded, ruling 2), except `domain/queries.rs:560`, which states which dependencies are returned (only those resolving to an issue) and the keying, a contract the signature does not show.
- (b) Accepted exceptions (steward): the `@/inv` token inside the removed commands/mod.rs "PERMANENT … interim shim" narration, which names no item; the example addresses in commands/item.rs test comments (`@/rule/coverage-preview`, `@/gate/<key>`, `@/inv/...`). `domain/item.rs`'s `@/definition/State` and `@/invariant/atomic-writes` are string data inside a removed rustdoc example, not citations; that example's behavior is owned by `test_index_project_sources_pools_registry_and_markdown` and `test_load_toml_scope_items_maps_fields_and_links`. Every jit short id and every citation naming a real item remains.
- (d) The only new wording is steward-ruled: the graph/hierarchy.rs overview (ruling 7, with its accepted "(a root container is its own)" correction) and the domain/type_taxonomy.rs overview (the REQ-06 correction). Every other changed line is a verbatim substring of the start commit's comments, or a line from which whole sentences were deleted.
- Removed rustdoc examples (REQ-07): domain/item.rs (2, the named examples at :1307 and :1391) are owned by the two tests above; validation/graph.rs (1, the named example at :227) by `test_dependency_shape_violated`; commands/batch_create.rs (1, the named example at :277) by `test_batch_create_valid_creates_issues_and_edges`.

## Per-file listings

`round6-listings/<file>.md`: the exhaustive audit tables, the contract-loss screen, the restorations applied, and the lead's adjudications.

## Check (a) detector

The protected-item check detects single-line, multi-line and `cfg_attr` derives of `JsonSchema` and the clap traits. Two multi-line `JsonSchema` derives sit in the touched sets (`repository_state::image::FileMode`, `domain::State`). Both are byte-identical to `c99fc88ee`, diffed by item.

## Pre-review lead sweep

A lead read of every unprotected single-line comment in the touched set found no remaining pure restatement.

## Enum and vocabulary pass (steward-directed, before re-review)

A lead pass compared every doc block on an enum, its variants, or a `wire_vocabulary!` type at the start commit with the final tree (`enum-pass` over the touched set). A deleted or truncated block that states more than the variant or type name is restored verbatim (`restore_enum_docs.py`, enum-aware so same-named variants map to their own enum). Kept deleted, as pure restatements of the name: "Collection key of [`X`]" docs; `GateRunField`'s per-variant JSON key names (the type's `as_str` owns them); "Acquire a new lease", "Renew an existing lease", "Release a lease explicitly", "Automatically evict expired lease" on `ClaimOp`; "The captured path was absent."/"A directory occupant."; "A local rule."/"A graph rule."/"A built-in validation pass."; "Leave the lease as it is."; "The input was empty."; the generic "Represents a validation issue…", "Errors that can occur during …" type summaries; `DependencyShapeMode::{Must, Should}` ("required"/"expected"); `ContainerMatch::Unique`. Also kept deleted: `Assertion::LabelUniqueness`'s semantics, the issue's named duplicate (rules.rs:638) of the validation/graph.rs essential. `AddressScope`'s doc is restored without its rollout narration sentence (ruling 8).
