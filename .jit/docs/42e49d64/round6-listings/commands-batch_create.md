# crates/jit/src/commands/batch_create.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

The line numbers in this table refer to batch_create.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-batch-create/crates/jit/src/commands/batch_create.rs`) at the start of the audit. Home references use current line numbers. I verified that the code bytes and both `JsonSchema` declarations match `c99fc88ee`. `git diff --check` passed. Builds and tests were deferred to the lead.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! Declarative batch issue creation with dependency wiring from a JSON file. | keep | orientation | — |
| 10 | /// Issues reference each other through symbolic `key`s in [`depends_on`], which | delete | Field owns the reference contract | batch_create.rs:53 |
| 11 | /// are resolved to created issue ids only after all issues exist. The `type` | delete | Stale resolution timing. Type contract restored at the field | batch_create.rs:42 |
| 12 | /// field is applied as a `type:<t>` label; when omitted, the project's configur | delete | Field schema owns the label and default | docs/reference/cli-commands.md:833 |
| 13 | /// default type is used (the same convenience `create_issue` applies). | delete | Configuration owns the fallback | docs/reference/configuration.md:131 |
| 14 | /// | delete | Separator for removed prose | restates |
| 15 | /// [`depends_on`]: BatchIssueDef::depends_on | delete | Link definition for removed prose | restates |
| 16 | /// | delete | Separator for removed prose | restates |
| 17 | ```` /// ```rust ```` | keep | doctest | — |
| 18 | /// use jit::commands::BatchIssueDef; | keep | doctest | — |
| 19 | /// | keep | doctest | — |
| 20 | /// let json = r#"{ | keep | doctest | — |
| 21 | ///   "key": "api", | keep | doctest | — |
| 22 | ///   "title": "Design the API", | keep | doctest | — |
| 23 | ///   "type": "story", | keep | doctest | — |
| 24 | ///   "priority": "high", | keep | doctest | — |
| 25 | ///   "labels": ["component:core"], | keep | doctest | — |
| 26 | ///   "gates": ["code-review"], | keep | doctest | — |
| 27 | ///   "depends_on": ["spec"] | keep | doctest | — |
| 28 | /// }"#; | keep | doctest | — |
| 29 | /// let def: BatchIssueDef = serde_json::from_str(json).unwrap(); | keep | doctest | — |
| 30 | /// assert_eq!(def.key, "api"); | keep | doctest | — |
| 31 | /// assert_eq!(def.title, "Design the API"); | keep | doctest | — |
| 32 | /// assert_eq!(def.r#type.as_deref(), Some("story")); | keep | doctest | — |
| 33 | /// assert_eq!(def.depends_on, vec!["spec".to_string()]); | keep | doctest | — |
| 34 | /// | keep | doctest | — |
| 35 | /// // Only `key` and `title` are required; the rest default. | keep | doctest | — |
| 36 | /// let minimal: BatchIssueDef = | keep | doctest | — |
| 37 | ///     serde_json::from_str(r#"{ "key": "x", "title": "Minimal" }"#).unwrap(); | keep | doctest | — |
| 38 | /// assert_eq!(minimal.description, ""); | keep | doctest | — |
| 39 | /// assert!(minimal.r#type.is_none()); | keep | doctest | — |
| 40 | /// assert!(minimal.depends_on.is_empty()); | keep | doctest | — |
| 41 | ```` /// ``` ```` | keep | doctest | — |
| 42 | /// The type also *serializes* so it doubles as the output shape of `jit graph | delete | Obsolete export command | history |
| 43 | /// export --format batch`: the export is the exact array batch creation | delete | Obsolete export command | history |
| 44 | /// consumes, giving schema symmetry (the batch-create inverse). Defaultable | delete | Obsolete export claim and serialization attribute restatement | history |
| 45 | /// fields are skipped when empty so a serialized def re-parses identically to a | delete | Repeats serialization attributes | restates |
| 46 | /// hand-written one. | delete | Repeats serialization attributes | restates |
| 49 | /// Symbolic key, unique within the file. Other entries reference it via | keep | contract | batch_create.rs:37 |
| 50 | /// `depends_on`. | delete | Dependency field owns the reference contract | batch_create.rs:53 |
| 52 | /// Issue title (required). | delete | Repeats field and deserialization requirement | restates |
| 58 | /// Priority. Defaults to `normal`. | keep | contract | batch_create.rs:45 |
| 61 | /// Additional labels in `namespace:value` format. | delete | Default rule owns label format | crates/jit/src/repository_state/default_rules.rs:29 |
| 64 | /// Quality gate keys to require; each must exist in the gate registry. | keep | contract | — |
| 67 | /// Symbolic `key`s of other entries in the same file this issue depends on. | keep | contract | — |
| 72 | /// Opaque authoring metadata accepted from planning manifests. It is never | keep | contract | — |
| 73 | /// interpreted, stored on an issue, or included in batch export. | keep | contract | — |
| 78 | /// A single pre-validation problem, attributed to the offending entry/entries. | delete | Repeats enum and variant payloads | restates |
| 81 | /// A `key` value appears on more than one entry. | delete | Repeats `DuplicateKey` | restates |
| 83 | /// An entry's `depends_on` names a key not defined anywhere in the file. | delete | Dependency field owns same-file resolution | batch_create.rs:53 |
| 85 | /// An entry's coverage-credit label references (`{<key>.short_id}`) a key | keep | contract | — |
| 86 | /// not defined anywhere in the file. | keep | contract | — |
| 92 | /// The symbolic `depends_on` graph contains a cycle (the keys forming it). | delete | Repeats `Cycle` and its `keys` field | restates |
| 94 | /// An entry's type is not a known type in the project's type hierarchy. | keep | contract | — |
| 96 | /// An entry requires a gate key absent from the gate registry. | delete | Gate field owns registry requirement | batch_create.rs:50 |
| 98 | /// An entry's FINAL issue shape would be rejected by the same write-time | keep | contract | — |
| 99 | /// validation [`create_issue`](crate::commands::IssueOps::create_issue) | keep | contract | — |
| 100 | /// runs (label format, namespace-uniqueness such as a single `type:*`, and | keep | contract | — |
| 101 | /// every other enforcing local rule). | keep | contract | — |
| 103 | /// An entry whose final type is breakable has no `slug` field. | keep | contract | — |
| 146 | /// Pre-validation failed: ZERO issues were created. | keep | contract | — |
| 147 | /// | delete | Unneeded paragraph separator | restates |
| 148 | /// Carries EVERY offending entry discovered (validation collects all problems | keep | contract | — |
| 149 | /// rather than stopping at the first). Maps to exit code 2 (`InvalidArgument`). | keep | contract | Exit-code sentence at crates/jit/src/output/failure.rs:465 |
| 152 | /// Every pre-validation problem found, in discovery order. | keep | contract | — |
| 170 | /// A stated `depends_on` edge the final graph implies through other edges, | keep | excluded | — |
| 171 | /// left unwritten. Endpoints are entry keys; `reason` names the implying path. | keep | excluded | — |
| 179 | /// Successful outcome of a batch create: the symbolic `key` to created issue id | delete | Field owns the result format | batch_create.rs:161 |
| 180 | /// map, in input order. | delete | Field owns input ordering | batch_create.rs:161 |
| 187 | /// Successful validation-only result for `batch-create --dry-run`. | keep | excluded | — |
| 190 | /// Always true for a successful validation result. | keep | excluded | — |
| 192 | /// Distinguishes this result from creation output. | keep | excluded | — |
| 194 | /// Number of validated issue definitions. | keep | excluded | — |
| 196 | /// Number of validated symbolic dependency edges. | keep | excluded | — |
| 198 | /// Semantic keys in input order. | keep | excluded | — |
| 200 | /// Stated edges creation would leave unwritten because another path implies the | keep | excluded | — |
| 211 | /// Run native batch pre-validation without allocating ids or writing state. | keep | contract | — |
| 232 | /// Create a batch of issues with symbolic dependency wiring from declarative | delete | Repeats method and input type | restates |
| 233 | /// definitions. | delete | Repeats input type | restates |
| 234 | /// | delete | Separator for removed prose | restates |
| 235 | /// Runs FULL pre-validation (duplicate/unknown keys, unknown `depends_on` | keep | contract | — |
| 236 | /// references, cycle detection over the symbolic graph, type/label/gate | keep | contract | — |
| 237 | /// validity) BEFORE any write. On any validation failure it | keep | contract | batch_create.rs:213 |
| 238 | /// returns a [`BatchValidationError`] enumerating every offender and creates | delete | Error type owns failure guarantee | batch_create.rs:127 |
| 239 | /// ZERO issues. On success it finalizes every issue and dependency edge into | delete | Error and mutation intent own these guarantees | crates/jit/src/repository_state/mutation.rs:360 |
| 240 | /// one recoverable delta, returning the `{key: id}` map. Edges are written | delete | CLI contract states publication, result and edge derivation together | crates/jit/src/cli.rs:630 |
| 241 | /// through the derivation `jit dep add` uses, so a stated edge another path | delete | Shared derivation covered by CLI contract | crates/jit/src/cli.rs:631 |
| 242 | /// implies is left unwritten and reported in | delete | Skipped edge type owns this property | batch_create.rs:150 |
| 243 | /// [`skipped`](BatchCreateOutcome::skipped). | delete | Repeats output field and CLI contract | crates/jit/src/cli.rs:631 |
| 244 | /// | delete | Separator for removed prose | restates |
| 245 | /// - **Publication is atomic.** Each draft carries the id the mutation context | delete | Mutation owns publication and identity | crates/jit/src/repository_state/mutation.rs:3 |
| 246 | ///   derived for its entry, its dependencies resolved to those ids, and its | delete | Batch intent owns publication with resolved intra-batch dependencies | crates/jit/src/repository_state/mutation.rs:360 |
| 247 | ///   derived readiness; the finalizer publishes issues and audit events in one | delete | Finalizer owns publication with audit events | crates/jit/src/repository_state/mutation.rs:11 |
| 248 | ///   recoverable repository delta. | delete | Finalizer owns the redo-record guarantee | crates/jit/src/repository_state/mutation.rs:11 |
| 315 | /// Plan a batch: collect EVERY pre-validation problem (does not stop at the | delete | Error type owns exhaustive collection | batch_create.rs:128 |
| 316 | /// first; empty when the whole batch is valid) together with the drafts and | delete | Repeats error contract and plan fields | batch_create.rs:128 |
| 317 | /// skipped edges of the one edge derivation. | delete | Repeats plan fields and shared edge report | crates/jit/src/commands/dependency.rs:629 |
| 318 | /// | delete | Separator for removed prose | restates |
| 319 | /// Reads the gate registry and config (type hierarchy) once for the batch. | delete | Captured declarations own the single-parse contract | crates/jit/src/repository_state/mod.rs:278 |
| 320 | /// Each entry is validated as the issue with its position's id in `ids`. | keep | contract | — |
| 341 | // 3. Cycle detection over the symbolic graph (only over edges whose | delete | Keyed graph owns cycle semantics | crates/jit/src/graph/keyed.rs:12 |
| 342 | //    endpoints are both defined, so missing-ref problems aren't | delete | Keyed graph owns missing-key handling | crates/jit/src/graph/keyed.rs:16 |
| 343 | //    double-reported as cycles). | delete | Keyed graph owns missing-key handling | crates/jit/src/graph/keyed.rs:16 |
| 361 | //  Each known key | delete | Domain resolver owns the substitution | crates/jit/src/domain/key_reference.rs:3 |
| 362 | //     resolves to its entry's short id, so write validation below sees the | delete | Domain resolver owns substitution and write validation owns final shape | batch_create.rs:79 |
| 363 | //     final label shape. A cyclic batch is rejected, so its drafts keep | delete | Cyclic-draft rationale moved to the branch it explains | batch_create.rs:479 |
| 364 | //     the stated edges. | delete | Cyclic-draft rationale moved to the branch it explains | batch_create.rs:480 |
| 404 | // Type validity: only enforced when the project configures a type | delete | Conditional check documented in batch validation rules | docs/reference/cli-commands.md:881 |
| 405 | // hierarchy; an empty set means any type is accepted. (The write-time | keep | rationale | batch_create.rs:358 |
| 406 | // `type-hierarchy-known` rule (origin = "default") only WARNS, so this | keep | rationale | — |
| 407 | // explicit check is what makes an unknown type a blocking | keep | rationale | — |
| 408 | // pre-validation error.) | keep | rationale | — |
| 427 | // This derivation does not save; a blocking finding is returned as an | delete | Narrates validation call and error mapping | restates |
| 428 | // error whose message we attribute to this entry's key. | delete | Repeats the error construction | restates |
| 470 | /// Each entry's draft at its position's id in `ids`, or the label key | delete | Planner owns positional validation | batch_create.rs:280 |
| 471 | /// references it leaves unresolved, with the stated edges the graph implies. | delete | Label resolver owns the failure payload. Edge report owns implied edges | batch_create.rs:637 |
| 472 | /// | delete | Separator for removed prose | restates |
| 473 | /// Edges go through the one dependency-add derivation over a candidate graph | delete | Dependency helper owns the candidate-graph operation | crates/jit/src/commands/dependency.rs:667 |
| 474 | /// of `issues` plus the drafts (skipped when the batch is not `acyclic`, which | delete | Repeats candidate inputs. Cyclic exception has a home | batch_create.rs:479 |
| 475 | /// the caller rejects). Readiness is derived over the written graph, so write | keep | rationale | batch_create.rs:421 |
| 476 | /// validation sees the persisted shape. | keep | rationale | — |
| 538 | // Implying paths follow entry order, so they never depend on the ids | keep | invariant | — |
| 539 | // generated for the entries. | keep | invariant | — |
| 593 | /// Build the `Backlog` candidate [`Issue`] for an entry as | delete | Repeats constructor and draft state | restates |
| 594 | /// [`create_issue`](crate::commands::IssueOps::create_issue) assembles it: | delete | Stale equivalence with single-issue label assembly | history |
| 595 | /// the config default `type:<t>` label applied when the entry carries no | delete | Configuration owns the fallback | docs/reference/configuration.md:131 |
| 596 | /// `type:` label, and the requested priority / gates / labels. | delete | Fallback documented at configuration. Remaining fields repeat assignments | docs/reference/configuration.md:131 |
| 625 | /// The label namespaces in which a `{<key>.short_id}` reference resolves: | delete | Resolver owns the namespace restriction | crates/jit/src/domain/key_reference.rs:26 |
| 626 | /// those that credit an issue-scoped item under the captured declarations. | delete | Shared namespace function owns eligibility | crates/jit/src/validation/graph.rs:121 |
| 673 | /// An entry's draft, or the `(label, missing key)` references it leaves | delete | Label resolver owns the error tuple | batch_create.rs:637 |
| 674 | /// unresolved. | delete | Label resolver owns unresolved references | batch_create.rs:637 |
| 697 | /// `def`'s labels with every manifest-key reference in a `credit` namespace | keep | contract | — |
| 698 | /// resolved through `issue_id_of`, or every `(label, missing key)` that does no | keep | contract | — |
| 699 | /// resolve. | keep | contract | — |
| 836 | // The `type` field plus an explicit `type:*` label yields two `type:` | delete | Repeats fixture and test name | restates |
| 837 | // labels, which write-time namespace-uniqueness validation rejects | delete | Default rule owns uniqueness enforcement | crates/jit/src/repository_state/default_rules.rs:38 |
| 838 | // (`namespace-unique-type`, origin = "default"), a write-time-only | delete | Default rules own rule identity and enforcement | crates/jit/src/repository_state/default_rules.rs:25 |
| 839 | // violation the batch's validation report must include. | delete | Repeats the assertion | restates |
| 851 | // Two distinct kinds the fixture repository declares, read from the | delete | Repeats setup using two levels from the configured taxonomy | restates |
| 852 | // declaration it was configured from. | delete | Repeats fixture setup | restates |
| 886 | // The fixture repository declares a type hierarchy, so type validity | delete | Repeats test name and setup | restates |
| 887 | // is enforced against it. | delete | Repeats test name and assertion | restates |

## Part B

Old line numbers are from `c99fc88ee`. `history` includes obsolete claims. The creation example at old L277 is covered by `test_batch_create_valid_creates_issues_and_edges`, which exercises creation, symbolic-ID lookup and the stored dependency. The JSON-file invocation is covered by the CLI test of the same name. Command test (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-batch-create/crates/jit/src/commands/batch_create.rs:857`) · CLI test (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-batch-create/crates/jit/tests/cli_issue/batch_create_tests.rs:38`)

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | //! | restates |
| 3 | //! This module backs `jit issue batch-create --from-json <file>`: one | home crates/jit/src/cli.rs:625 |
| 4 | //! declarative array of issue definitions that reference each other by symbolic | home crates/jit/src/cli.rs:625 |
| 5 | //! FULLY pre-validated (duplicate/unknown keys, unknown `depends_on` references | home batch_create.rs:211 |
| 6 | //! cycle detection over the symbolic graph, type/label/gate validity) | home batch_create.rs:211 |
| 7 | //! BEFORE any write, so a malformed batch never leaves partially-created | home batch_create.rs:213 and batch_create.rs:127 |
| 8 | //! issues behind. | home batch_create.rs:127 |
| 9 | //! | restates |
| 10 | //! ## Atomicity | restates |
| 11 | //! | restates |
| 12 | //! - **Pre-validation** is atomic: on ANY validation failure ZERO issues are | home batch_create.rs:127 |
| 13 | //!   created and a [`BatchValidationError`] enumerating every offending entry i | home batch_create.rs:128 |
| 14 | //!   returned (mapped to exit code 2, `InvalidArgument`). | home crates/jit/src/output/failure.rs:465 |
| 15 | //! - **Publication is atomic.** Each draft carries the id the mutation context | home crates/jit/src/repository_state/mutation.rs:3 and crates/jit/src/repository_state/mutation.rs:11 |
| 16 | //!   derived for its entry, its dependencies resolved to those ids, and its | home crates/jit/src/repository_state/mutation.rs:293 and crates/jit/src/repository_state/mutation.rs:360 |
| 17 | //!   derived readiness; the finalizer publishes issues and audit events in one | home batch_create.rs:421 and crates/jit/src/repository_state/mutation.rs:11 |
| 18 | //!   recoverable repository delta. | home crates/jit/src/repository_state/mutation.rs:11 |
| 27 | /// One issue definition in a batch-create file. | restates |
| 28 | /// | restates |
| 29 | /// Issues reference each other through symbolic `key`s in [`depends_on`], which | home batch_create.rs:53 |
| 30 | /// are resolved to created issue ids only after all issues exist. The `type` | history for resolution timing. home batch_create.rs:42 for the type sentence |
| 31 | /// field is applied as a `type:<t>` label; when omitted, the project's configur | home docs/reference/cli-commands.md:833 |
| 32 | /// default type is used (the same convenience `create_issue` applies). | home docs/reference/configuration.md:131 |
| 33 | /// | restates |
| 34 | /// [`depends_on`]: BatchIssueDef::depends_on | restates |
| 35 | /// | restates |
| 36 | /// # Examples | restates |
| 37 | /// | restates |
| 63 | /// The type also *serializes* so it doubles as the output shape of `jit graph | history |
| 64 | /// export --format batch`: the export is the exact array batch creation | history |
| 65 | /// consumes, giving schema symmetry (the batch-create inverse). Defaultable | history for the obsolete export. Serialization fragment restates attributes |
| 66 | /// fields are skipped when empty so a serialized def re-parses identically to a | restates |
| 67 | /// hand-written one. | restates |
| 70 | /// Symbolic key, unique within the file. Other entries reference it via | home batch_create.rs:37 and batch_create.rs:53 |
| 71 | /// `depends_on`. | home batch_create.rs:53 |
| 73 | /// Issue title (required). | restates |
| 75 | /// Issue description body. Defaults to the empty string. | home batch_create.rs:31 |
| 78 | /// Issue type, applied as a `type:<t>` label. Defaults to the project's | restore first sentence at batch_create.rs:42. Default at docs/reference/cli-commands.md:833 |
| 79 | /// configured default type when omitted. | home docs/reference/cli-commands.md:833 |
| 82 | /// Priority. Defaults to `normal`. | home batch_create.rs:45 |
| 85 | /// Additional labels in `namespace:value` format. | home crates/jit/src/repository_state/default_rules.rs:29 |
| 94 | /// Document directory slug stored on the issue. | restates |
| 103 | /// A single pre-validation problem, attributed to the offending entry/entries. | restates |
| 104 | /// | restates |
| 105 | /// Collected exhaustively (validation does not stop at the first problem) and | home batch_create.rs:128 |
| 106 | /// rendered together by [`BatchValidationError`]. | home batch_create.rs:143 |
| 109 | /// A `key` value appears on more than one entry. | restates |
| 111 | /// An entry's `depends_on` names a key not defined anywhere in the file. | home batch_create.rs:53 |
| 120 | /// The symbolic `depends_on` graph contains a cycle (the keys forming it). | restates |
| 124 | /// An entry requires a gate key absent from the gate registry. | home batch_create.rs:50 |
| 129 | /// every other enforcing local rule). Catching this before finalization gives | home batch_create.rs:82 and batch_create.rs:128 |
| 130 | /// callers a complete, entry-attributed validation report. | home batch_create.rs:128 |
| 176 | /// | restates |
| 178 | /// rather than stopping at the first). Maps to exit code 2 (`InvalidArgument`). | home batch_create.rs:129 and crates/jit/src/output/failure.rs:465 |
| 208 | /// Successful outcome of a batch create: the symbolic `key` to created issue id | home batch_create.rs:161 |
| 209 | /// map, in input order. | home batch_create.rs:161 |
| 212 | /// `{key: full_id}` pairs in the order the entries appeared in the file. | restore at batch_create.rs:161 |
| 214 | /// Stated edges left unwritten because another path implies them. | home batch_create.rs:150 |
| 236 | /// Materialize the `{key: id}` pairs as a map for `--json` output and lookup. | restates |
| 264 | /// Create a batch of issues with symbolic dependency wiring from declarative | restates |
| 265 | /// definitions. | restates |
| 266 | /// | restates |
| 269 | /// validity) BEFORE any write. On any validation failure it | home batch_create.rs:213 and batch_create.rs:127 |
| 270 | /// returns a [`BatchValidationError`] enumerating every offender and creates | home batch_create.rs:127 |
| 271 | /// ZERO issues. On success it finalizes every issue and dependency edge into | home batch_create.rs:127 and crates/jit/src/repository_state/mutation.rs:360 |
| 272 | /// one recoverable delta, returning the `{key: id}` map. Edges are written | home crates/jit/src/cli.rs:630 |
| 273 | /// through the derivation `jit dep add` uses, so a stated edge another path | home crates/jit/src/cli.rs:631 |
| 274 | /// implies is left unwritten and reported in | home crates/jit/src/cli.rs:631 |
| 275 | /// [`skipped`](BatchCreateOutcome::skipped). | home crates/jit/src/cli.rs:631 |
| 276 | /// | restates |
| 277 | /// # Examples | home batch_create.rs:857 |
| 278 | /// | home batch_create.rs:857 |
| 279 | ```` /// ```no_run ```` | home batch_create.rs:857 |
| 280 | /// use jit::commands::{BatchIssueDef, CommandExecutor}; | home batch_create.rs:857 |
| 281 | /// use jit::storage::JsonFileStorage; | home crates/jit/tests/cli_issue/batch_create_tests.rs:38 |
| 282 | /// | home batch_create.rs:857 |
| 283 | /// # fn example(directory: &std::path::Path) -> anyhow::Result<()> { | home batch_create.rs:857 |
| 284 | /// let executor = CommandExecutor::new(JsonFileStorage::new(directory.join(".ji | home crates/jit/tests/cli_issue/batch_create_tests.rs:38 |
| 285 | /// let defs = vec![ | home batch_create.rs:857 |
| 286 | ///     BatchIssueDef { | home batch_create.rs:857 |
| 287 | ///         key: "spec".into(), | home batch_create.rs:857 |
| 288 | ///         title: "Write the spec".into(), | home batch_create.rs:857 |
| 289 | ///         description: String::new(), | home batch_create.rs:857 |
| 290 | ///         r#type: Some("story".into()), | home crates/jit/tests/cli_issue/batch_create_tests.rs:38 |
| 291 | ///         priority: None, | home batch_create.rs:857 |
| 292 | ///         labels: vec![], | home batch_create.rs:857 |
| 293 | ///         gates: vec![], | home batch_create.rs:857 |
| 294 | ///         depends_on: vec![], | home batch_create.rs:857 |
| 295 | ///         slug: None, | home batch_create.rs:857 |
| 296 | ///         planning: None, | home batch_create.rs:857 |
| 297 | ///     }, | home batch_create.rs:857 |
| 298 | ///     BatchIssueDef { | home batch_create.rs:857 |
| 299 | ///         key: "impl".into(), | home batch_create.rs:857 |
| 300 | ///         title: "Implement it".into(), | home batch_create.rs:857 |
| 301 | ///         description: String::new(), | home batch_create.rs:857 |
| 302 | ///         r#type: Some("task".into()), | home crates/jit/tests/cli_issue/batch_create_tests.rs:38 |
| 303 | ///         priority: None, | home batch_create.rs:857 |
| 304 | ///         labels: vec![], | home batch_create.rs:857 |
| 305 | ///         gates: vec![], | home batch_create.rs:857 |
| 306 | ///         depends_on: vec!["spec".into()], | home batch_create.rs:857 |
| 307 | ///         slug: None, | home batch_create.rs:857 |
| 308 | ///         planning: None, | home batch_create.rs:857 |
| 309 | ///     }, | home batch_create.rs:857 |
| 310 | /// ]; | home batch_create.rs:857 |
| 311 | /// let outcome = executor.issues().batch_create_from_json(defs).unwrap(); | home batch_create.rs:870 |
| 312 | /// println!("spec -> {}", outcome.as_map()["spec"]); | home batch_create.rs:871 |
| 313 | /// # Ok(()) | home batch_create.rs:857 |
| 314 | /// # } | home batch_create.rs:857 |
| 315 | ```` /// ``` ```` | home batch_create.rs:857 |
| 382 | /// Plan a batch: collect EVERY pre-validation problem (does not stop at the | home batch_create.rs:128 |
| 383 | /// first; empty when the whole batch is valid) together with the drafts and | home batch_create.rs:128 |
| 384 | /// skipped edges of the one edge derivation. | home crates/jit/src/commands/dependency.rs:629 |
| 385 | /// | restates |
| 386 | /// Reads the gate registry and config (type hierarchy) once for the batch. | home crates/jit/src/repository_state/mod.rs:278 |
| 396 | // 1. Duplicate keys (each duplicated key reported once). | restore at batch_create.rs:289 |
| 407 | // The set of defined keys, for resolving `depends_on` references. | restates |
| 410 | // 3. Cycle detection over the symbolic graph (only over edges whose | home crates/jit/src/graph/keyed.rs:12 |
| 411 | //    endpoints are both defined, so missing-ref problems aren't | home crates/jit/src/graph/keyed.rs:16 |
| 412 | //    double-reported as cycles). | home crates/jit/src/graph/keyed.rs:16 |
| 430 | // 2a. Unknown keys referenced by coverage-credit labels. Each known key | home batch_create.rs:68 and crates/jit/src/domain/key_reference.rs:3 |
| 431 | //     resolves to its entry's short id, so write validation below sees the | home crates/jit/src/domain/key_reference.rs:3 and batch_create.rs:79 |
| 432 | //     final label shape. A cyclic batch is rejected, so its drafts keep | restore cyclic-draft sentence at batch_create.rs:479 |
| 433 | //     the stated edges. | restore at batch_create.rs:480 |
| 448 | // 2b. Unknown `depends_on` references. | restates |
| 460 | // 4-7. Per-entry field validity: type, gates, and the | restates |
| 461 | //       FULL write-time validation against each entry's final issue shape. | home batch_create.rs:79 |
| 476 | // Type validity: only enforced when the project configures a type | home docs/reference/cli-commands.md:881 |
| 477 | // hierarchy; an empty set means any type is accepted. (The write-time | home docs/reference/cli-commands.md:881 and batch_create.rs:358. Empty-set claim was stale |
| 499 | // FULL write-time validation against the FINAL issue shape, exactly | home batch_create.rs:79 |
| 500 | // as `create_issue` assembles and validates it (label format, | home batch_create.rs:79 |
| 501 | // namespace-uniqueness like a single `type:*`, every enforcing local | home batch_create.rs:81 |
| 502 | // rule). This is what catches write-time-only violations BEFORE any | home batch_create.rs:79 and batch_create.rs:213 |
| 503 | // publication, so all entry-attributed problems are reported together. | home batch_create.rs:128 |
| 504 | // This derivation does not save; a blocking finding is returned as an | restates |
| 505 | // error whose message we attribute to this entry's key. | restates |
| 547 | /// Each entry's draft at its position's id in `ids`, or the label key | home batch_create.rs:280 and batch_create.rs:637 |
| 548 | /// references it leaves unresolved, with the stated edges the graph implies. | home batch_create.rs:637 and crates/jit/src/commands/dependency.rs:629 |
| 549 | /// | restates |
| 550 | /// Edges go through the one dependency-add derivation over a candidate graph | home crates/jit/src/commands/dependency.rs:667 |
| 551 | /// of `issues` plus the drafts (skipped when the batch is not `acyclic`, which | home batch_create.rs:479 |
| 552 | /// the caller rejects). Readiness is derived over the written graph, so write | home batch_create.rs:479 and batch_create.rs:421 |
| 670 | /// Build the `Backlog` candidate [`Issue`] for an entry as | restates |
| 671 | /// [`create_issue`](crate::commands::IssueOps::create_issue) assembles it: | history |
| 672 | /// the config default `type:<t>` label applied when the entry carries no | home docs/reference/configuration.md:131 |
| 673 | /// `type:` label, and the requested priority / gates / labels. | home docs/reference/configuration.md:131. Remaining fields restate assignments |
| 675 | // Assemble labels as the write path does: the `type` field becomes a | home batch_create.rs:42 |
| 676 | // `type:<t>` label, followed by the entry's explicit labels. | home batch_create.rs:42. Label ordering restates the chain |
| 685 | // Apply the configured default type when no `type:*` label is present | home docs/reference/configuration.md:131 |
| 686 | // (mirrors create_issue's write-time convenience). | home docs/reference/configuration.md:131 |
| 706 | /// The label namespaces in which a `{<key>.short_id}` reference resolves: | home crates/jit/src/domain/key_reference.rs:26 |
| 707 | /// those that credit an issue-scoped item under the captured declarations. | home crates/jit/src/validation/graph.rs:121 |
| 754 | /// An entry's draft, or the `(label, missing key)` references it leaves | home batch_create.rs:637 |
| 755 | /// unresolved. | home batch_create.rs:637 |
| 758 | /// The drafts of a batch and the stated edges its graph implies. | restates |
| 764 | /// A batch's pre-validation problems with what creation would write. | restates |
| 771 | /// The ids `context` derives for a batch of `count` created issues, in entry | home crates/jit/src/repository_state/mutation.rs:293 |
| 772 | /// order. | home crates/jit/src/repository_state/mutation.rs:293 |
| 900 | // Full write-time validation reports malformed labels as | home batch_create.rs:79 |
| 901 | // `WriteValidation` problems (`label-format`, origin = "default"). | home batch_create.rs:79 and crates/jit/src/repository_state/default_rules.rs:29 |
| 923 | // The `type` field plus an explicit `type:*` label yields two `type:` | restates |
| 924 | // labels, which write-time namespace-uniqueness validation rejects | home crates/jit/src/repository_state/default_rules.rs:38 |
| 925 | // (`namespace-unique-type`, origin = "default"), a write-time-only | home crates/jit/src/repository_state/default_rules.rs:25 |
| 926 | // violation the batch's validation report must include. | restates |
| 938 | // Two distinct kinds the fixture repository declares, read from the | restates |
| 939 | // declaration it was configured from. | restates |
| 973 | // The fixture repository declares a type hierarchy, so type validity | restates |
| 974 | // is enforced against it. | restates |
| 1029 | // Both issues exist. | restates |
| 1033 | // The edge impl -> spec was wired. | restates |
| 1262 | let defs = vec![def("a", &[]), def("a", &[])]; // duplicate key | restates |
| 1265 | // Zero issues created. | restates |

## Edits:

Deletion lines use the audit-start numbering. L49, L58, L149, L237, L405 and L475 identify sentence deletions on retained lines. Restoration lines use current numbering.

- deleted L10
- deleted L11
- deleted L12
- deleted L13
- deleted L14
- deleted L15
- deleted L16
- deleted L42
- deleted L43
- deleted L44
- deleted L45
- deleted L46
- deleted L49
- deleted L50
- deleted L52
- deleted L58
- deleted L61
- deleted L78
- deleted L81
- deleted L83
- deleted L92
- deleted L96
- deleted L147
- deleted L149
- deleted L179
- deleted L180
- deleted L232
- deleted L233
- deleted L234
- deleted L237
- deleted L238
- deleted L239
- deleted L240
- deleted L241
- deleted L242
- deleted L243
- deleted L244
- deleted L245
- deleted L246
- deleted L247
- deleted L248
- deleted L315
- deleted L316
- deleted L317
- deleted L318
- deleted L319
- deleted L341
- deleted L342
- deleted L343
- deleted L361
- deleted L362
- deleted L363
- deleted L364
- deleted L404
- deleted L405
- deleted L427
- deleted L428
- deleted L470
- deleted L471
- deleted L472
- deleted L473
- deleted L474
- deleted L475
- deleted L593
- deleted L594
- deleted L595
- deleted L596
- deleted L625
- deleted L626
- deleted L673
- deleted L674
- deleted L836
- deleted L837
- deleted L838
- deleted L839
- deleted L851
- deleted L852
- deleted L886
- deleted L887
- restored ``/// Issue type, applied as a `type:<t>` label.`` at L42
- restored ``/// `{key: full_id}` pairs in the order the entries appeared in the file.`` at L161
- restored `// 1. Duplicate keys (each duplicated key reported once).` at L289
- restored `//     A cyclic batch is rejected, so its drafts keep` at L479
- restored `//     the stated edges.` at L480

kept: 69, deleted: 73, restored: 5

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
