# a968e98c mechanical evidence at 75cfb585b, start commit 9aee8fecb

## Touched set (6 files)
- `crates/jit/src/errors.rs`
- `crates/jit/src/output.rs`
- `crates/jit/src/profile/package_archive.rs`
- `crates/jit/src/profile/package_capture.rs`
- `crates/jit/src/schema.rs`
- `crates/server/src/routes.rs`

## Token equivalence (REQ-07; comments and whitespace stripped)
```
$ token_equiv.py 9aee8fecb HEAD <touched>
token-equivalent
```

## (a) protected docs byte-identical by item, (b) citations retained
```
$ protected_check.py 9aee8fecb HEAD <touched>
clean
```

## (d) no new wording
```
$ novel_text.py 9aee8fecb HEAD <touched>
crates/jit/src/errors.rs:893: NEW WORDING: @/issue/30a3b5c1/requirement/REQ-01: the prefix contract is `to_error_message`'s.
crates/jit/src/output.rs:1096: sentence cut (each remaining sentence verbatim): `value` must be a serialized JSON object. The
1 line(s) of new wording
```

## REQ-03 module overview at most one paragraph
```
overviews ok
```

## (c) restatement scan (heuristic; every hit adjudicated below)
```
crates/jit/src/output.rs:446: Generic error (1)  ||  GenericError = 1,
crates/jit/src/output.rs:458: Permission denied (5)  ||  PermissionDenied = 5,
```

## REQ-08
```
$ { git ls-files -- crates/jit/src/output crates/jit/src/dispatch crates/jit/src/profile crates/server/src; git ls-files -- crates/jit/src | grep -E "^crates/jit/src/[^/]+\.rs$" | grep -v -E "/test_[^/]*\.rs$"; } | grep "\.rs$" | tr "\n" "\0" | xargs -0 grep -h -c -E "^\s*//" | awk "{s+=\$1} END {print s}"
start 9aee8fecb: 6048
HEAD: 5014
reduction: 1034
```

## REQ-09: `jit --schema` byte-identical

```
$ cmp schema-c99fc88ee.json schema-0bc32486c.json   # jit --schema from builds at each commit
(no output: identical)
sha256 08177d986bd0e8d8eb1cd20205fcd079f0eb782b3b6480b9f633f3b64495d901 at 9aee8fecb, c99fc88ee and 0bc32486c
```

## Touched-set rule (steward ruling 4)

Files without a named example are restored whole to `9aee8fecb` and are outside the touched set: `gate_presets.rs`, `labels.rs`, `search.rs`. `git diff 9aee8fecb HEAD` over them is empty. Every file holding a named example is in the touched set and has an exhaustive listing.

## Method (round 6)

1. One exhaustive pass per touched file (keep/delete with category for every comment, check (e) for every deletion since `9aee8fecb`), deletion and verbatim restoration only.
2. A second, independent auditor per file (gpt-6.2-sol, high), then an adversarial contract-loss screen per file (gpt-6-luna, xhigh, read-only) over every deletion since `9aee8fecb`.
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

## Rework after the round-6 review (steward-approved)

The review found three comments still restating or duplicating (output.rs:103, output.rs:416, errors.rs:893). A lead read of every unprotected single-line comment in the touched set added two more (schema.rs:13 "CLI version", schema.rs:16 "Available commands mapped by name"; plain `Serialize` structs). The first four are deleted. The errors.rs test comment now carries only its evidence pointer, `@/issue/30a3b5c1/requirement/REQ-01` (verified with `jit item show`). This is the one new wording under (d), steward-ruled. The prefix contract stands on `to_error_message`.
