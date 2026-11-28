# 42e49d64 mechanical evidence at c139042d9, start commit c99fc88ee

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
HEAD: 8544
reduction: 2876
```

## Anchor check (comments whose next code line differs from the start commit)
```
crates/jit/src/commands/claim.rs:20: // Claims require git (`@/charter/D-4`).  -> next code now 'let checkout ='
crates/jit/src/commands/issue.rs:629: ///  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:630: /// A gate-blocked `--state done` that *also* carries field edits must still  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:631: /// persist those edits (they must not be silently dropped), while not  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:632: /// logging a spurious `gated -> gated` state-change event.  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:634: /// must be a no-op for the audit log and timestamp.  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:635: /// Providing an edit flag whose value matches the current value (e.g.  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:636: /// `--title <same>`) is a semantic no-op and must not bump `updated_at` or  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:637: /// emit an event on a gate-blocked `--state done` retry.  -> next code now 'pub fn update_issue_resolved('
crates/jit/src/commands/issue.rs:810: /// REQ-01: an issue assigned to X while its dependency was still open  -> next code now 'pub fn claim_issue('
crates/jit/src/commands/issue.rs:811: /// (leaving the issue Backlog and blocked) must be claimable by that SAME  -> next code now 'pub fn claim_issue('
crates/jit/src/commands/issue.rs:812: /// assignee once the dependency reaches a terminal state, instead of  -> next code now 'pub fn claim_issue('
crates/jit/src/commands/issue.rs:813: /// hard-failing with "already assigned". This is the assign-then-claim  -> next code now 'pub fn claim_issue('
crates/jit/src/commands/issue.rs:814: /// promotion sequence container stewardship produces.  -> next code now 'pub fn claim_issue('
crates/jit/src/commands/item.rs:146: // Project-scope (`@`) items first, then issue-scope items in short-id  -> next code now 'let mut items = Vec::new();'
crates/jit/src/commands/item.rs:147: // order, so both substrates surface through one list (REQ-01). The same  -> next code now 'let mut items = Vec::new();'
crates/jit/src/commands/item.rs:148: // `kind_filter` applies to both substrates.  -> next code now 'let mut items = Vec::new();'
crates/jit/src/repository_state/default_rules.rs:175: /// - A rule [`default_ruleset`] emits for `namespaces` with no counterpart is  -> next code now 'pub struct DefaultRuleMembershipDiff {'
crates/jit/src/repository_state/default_rules.rs:176: ///   in `to_add`.  -> next code now 'pub struct DefaultRuleMembershipDiff {'
crates/jit/src/repository_state/default_rules.rs:177: /// - An `origin = "default"` row absent from [`default_ruleset`] is in `to_drop`.  -> next code now 'pub struct DefaultRuleMembershipDiff {'
crates/jit/src/storage/claim_coordinator.rs:690: /// # Errors  -> next code now 'fn change_own_lease('
crates/jit/src/storage/claim_coordinator.rs:691: ///  -> next code now 'fn change_own_lease('
crates/jit/src/storage/repo_lock.rs:184: /// The returned guard retains the predecessor guard for its whole lifetime,  -> next code now 'pub fn acquire(self: &Arc<Self>) -> Result<RepoWriteGuard> {'
crates/jit/src/storage/repo_lock.rs:185: /// so callers cannot accidentally release the outer lock while the  -> next code now 'pub fn acquire(self: &Arc<Self>) -> Result<RepoWriteGuard> {'
crates/jit/src/storage/repo_lock.rs:186: /// repository lock remains held.  -> next code now 'pub fn acquire(self: &Arc<Self>) -> Result<RepoWriteGuard> {'
25 comment(s) anchored differently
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

## Enum and vocabulary pass (steward-directed, before re-review)

A lead pass compared every doc block on an enum, its variants, or a `wire_vocabulary!` type at the start commit with the final tree (`enum-pass` over the touched set). A deleted or truncated block that states more than the variant or type name is restored verbatim (`restore_enum_docs.py`, enum-aware so same-named variants map to their own enum). Kept deleted, as pure restatements of the name: "Collection key of [`X`]" docs; `GateRunField`'s per-variant JSON key names (the type's `as_str` owns them); "Acquire a new lease", "Renew an existing lease", "Release a lease explicitly", "Automatically evict expired lease" on `ClaimOp`; "The captured path was absent."/"A directory occupant."; "A local rule."/"A graph rule."/"A built-in validation pass."; "Leave the lease as it is."; "The input was empty."; the generic "Represents a validation issue…", "Errors that can occur during …" type summaries; `DependencyShapeMode::{Must, Should}` ("required"/"expected"); `ContainerMatch::Unique`. Also kept deleted: `Assertion::LabelUniqueness`'s semantics, the issue's named duplicate (rules.rs:638) of the validation/graph.rs essential. `AddressScope`'s doc is restored without its rollout narration sentence (ruling 8).

Anchor adjudication: each listed line was moved verbatim onto the item that owns its contract, as check (e) allows. Test-doc contracts now stand on `update_issue_resolved` and `claim_issue` (issue.rs). The "Claims require git (`@/charter/D-4`)" comment is in `claim_branch`. The membership-diff contract is on `DefaultRuleMembershipDiff`; the predecessor-guard retention is on `RepoWriteLock::acquire`; the list-order comment is on the `items` accumulator in `list_items`; the acyclic-batch rationale is on the `if acyclic` branch of `batch_drafts`. `change_own_lease` keeps only its `# Errors` section; its summary line restated the name. Two comments a pass had moved onto the wrong statement went back to their statements (claim.rs "Default to the current agent…" onto `let filter_agent`; profile.rs "Location as the caller supplied it." off the `ProfileResolutionError` type).
