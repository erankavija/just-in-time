# 42e49d64 mechanical evidence at b42a6c924, start commit c99fc88ee

## Touched set (17 files)
- `crates/jit/src/commands/batch_create.rs`
- `crates/jit/src/commands/claim.rs`
- `crates/jit/src/commands/gate_check.rs`
- `crates/jit/src/commands/graph.rs`
- `crates/jit/src/commands/issue.rs`
- `crates/jit/src/commands/item.rs`
- `crates/jit/src/commands/mod.rs`
- `crates/jit/src/commands/profile.rs`
- `crates/jit/src/commands/serve.rs`
- `crates/jit/src/repository_state/default_rules.rs`
- `crates/jit/src/repository_state/image.rs`
- `crates/jit/src/storage/claim_coordinator.rs`
- `crates/jit/src/storage/contention_probe.rs`
- `crates/jit/src/storage/json.rs`
- `crates/jit/src/storage/memory.rs`
- `crates/jit/src/storage/reference.rs`
- `crates/jit/src/storage/repo_lock.rs`

## Token equivalence (REQ-07; comments and whitespace stripped)
```
$ token_equiv.py c99fc88ee HEAD <touched>
token-equivalent
```

## (a) protected docs byte-identical by item, (b) citations retained
```
$ protected_check.py c99fc88ee HEAD <touched>
(b) crates/jit/src/commands/item.rs: citations removed: @/gate, @/gate/coverage-preview, @/inv, @/rule/coverage-preview
(b) crates/jit/src/commands/mod.rs: citations removed: @/inv
2 problem(s)
```

## (d) no new wording
```
$ novel_text.py c99fc88ee HEAD <touched>
no new wording
```

## REQ-03 module overview at most one paragraph
```
overviews ok
```

## (c) restatement scan (heuristic; every hit adjudicated below)
```
crates/jit/src/commands/claim.rs:423: Number of expired leases evicted  ||  pub expired_leases_evicted: usize,
crates/jit/src/commands/graph.rs:21: Issue ID  ||  pub id: IssueId,
crates/jit/src/commands/graph.rs:29: Priority  ||  pub priority: Priority,
crates/jit/src/commands/issue.rs:20: Gate key.  ||  pub key: GateKey,
crates/jit/src/commands/issue.rs:22: Gate status.  ||  pub status: crate::domain::GateStatus,
```

## REQ-08
```
$ git ls-files -z -- crates/jit/src/commands crates/jit/src/storage crates/jit/src/repository_state | xargs -0 grep -h -c -E "^\s*//" | awk "{s+=\$1} END {print s}"
start c99fc88ee: 11420
HEAD: 8441
reduction: 2979
```

## REQ-09: `jit --schema` byte-identical

```
$ cmp schema-c99fc88ee.json schema-0bc32486c.json   # jit --schema from builds at each commit
(no output: identical)
sha256 08177d986bd0e8d8eb1cd20205fcd079f0eb782b3b6480b9f633f3b64495d901 at 9aee8fecb, c99fc88ee and 0bc32486c
```

## Touched-set rule (steward ruling 4)

Files without a named example are restored whole to `c99fc88ee` and are outside the touched set: `commands/bulk_update.rs`, `commands/gate.rs`, `commands/project.rs`, `repository_state/materialize.rs` (with `commands/template_expand.rs` and the other earlier restorations). `git diff c99fc88ee HEAD` over them is empty. Every file holding a named example is in the touched set and has an exhaustive listing.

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

A lead read of every unprotected single-line comment in the touched set deleted `storage/claim_coordinator.rs` "/// Automatically evict expired lease" on `AutoEvict` (restates the variant; the enum derives no protected trait).

## Rework after the round-6 review (steward-approved)

The review found ten trailing commas added (REQ-07 permits only removals). Deleting the docs on struct-like enum variants had let rustfmt expand those variants onto several lines. The token check now accepts only commas that the head removes. Seven variant docs are restored verbatim, and rustfmt keeps the variants on one line:

| item | doc | category |
|---|---|---|
| `BatchValidationProblem::DuplicateKey` | A `key` value appears on more than one entry. | contract (the condition reported); keeps layout (REQ-07) |
| `BatchValidationProblem::UnknownDependency` | An entry's `depends_on` names a key not defined anywhere in the file. | contract (the lookup scope is the file); keeps layout |
| `BatchValidationProblem::Cycle` | The symbolic `depends_on` graph contains a cycle (the keys forming it). | contract (what `keys` holds); keeps layout |
| `BatchValidationProblem::UnknownGate` | An entry requires a gate key absent from the gate registry. | contract (checked against the gate registry); keeps layout |
| `ServeOutcome::AlreadyRunning` | A live server was already running — caller should print its info. | contract (the caller's duty); keeps layout |
| `ForegroundOutcome::AlreadyRunning` | A live server was already running; nothing was spawned. | contract (no spawn happened); keeps layout |
| `StopOutcome::Stopped` | Server was killed successfully. | contract: a live server was found and killed, as opposed to `NotRunning`, where none was present (REQ-05); keeps layout (REQ-07) |
