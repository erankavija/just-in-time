# crates/jit/src/schema.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Schema audit (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-src-schema/crates/jit/src/schema.rs`) is the only changed file. `git diff --check` passed. All non-comment bytes match both baselines, and all three evidence citations remain. The only local `JsonSchema` derive is on a test struct with no rustdoc. The lead owns build, lint, test, doctest, and runtime schema validation.

Kept rows give dispatch → final line numbers and show the final text. Deleted rows give dispatch line numbers. `schema.rs` in the home column refers to the audited file.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---|---|---|---|---|
| 1 → 1 | `//! Command schema export for AI agent introspection.` | keep | orientation | |
| 2 | `//! This module provides automatic JSON schema generation from CLI definitions` | delete | Derivation documented on the generator | `schema.rs:159` |
| 3 | `` //! using clap's introspection API. The schema enables AI agents to discover `` | delete | Derivation and audience documented at their owners | `schema.rs:159`, `schema.rs:1` |
| 4 | `//! available commands, arguments, and types.` | delete | Restates the exported fields | restates |
| 14 | `/// Complete command schema for the JIT CLI` | delete | Restates the type | restates |
| 17 → 13 | `/// CLI version` | keep | contract | |
| 19 | `/// Global options available on all commands` | delete | Restates the field name and misstates the scope of top-level flags | restates |
| 21 → 16 | `/// Available commands mapped by name` | keep | contract | |
| 23 | `/// Type definitions (Issue, State, Priority, etc.)` | delete | Restates the field and lists entries the generator defines | restates |
| 26 | `/// Per-command-family exit-code mappings, including exceptions to the global` | delete | Repeats the row and exception contracts | `schema.rs:146`, `schema.rs:153` |
| 27 | `` /// taxonomy in `exit_codes`. `` | delete | Repeats the taxonomy relationship | `schema.rs:149` |
| 29 | `` /// The event-log tag vocabulary: every `type` tag `.jit/events.jsonl` stores, `` | delete | Repeats the event catalog contract | `crates/jit/src/domain/event_catalog.rs:294` |
| 30 | `` /// its association scope, and whether its records carry an `issue_id`. `` | delete | Repeats the catalog row contract | `crates/jit/src/domain/event_catalog.rs:278` |
| 31 | `` /// Projected from the `Event` type by `` | delete | Repeats the catalog derivation | `crates/jit/src/domain/event_catalog.rs:294` |
| 32 | `` /// [`event_catalog`](crate::domain::event_catalog::event_catalog). `` | delete | Continues the repeated derivation | `crates/jit/src/domain/event_catalog.rs:294` |
| 63 → 51 | `/// Flag name (without --)` | keep | contract | |
| 69 → 57 | `/// The closed set of accepted values, when the flag declares one.` | keep | contract | |
| 76 → 64 | `/// Success output JSON Schema (full schema, not just a reference)` | keep | contract | |
| 79 → 67 | `/// Success output type name (for documentation)` | keep | contract | |
| 81 → 69 | `/// Error output type reference` | keep | contract | |
| 86 | `` /// This schema with the optional `warnings` property every success `` | delete | Repeats the envelope contract | `crates/jit/src/output/emit.rs:80` |
| 87 | `/// envelope may carry, declared here once for all commands.` | delete | Repeats the shared declaration | `crates/jit/src/output.rs:328` |
| 102 | `` /// The optional `warnings` property of success and failure envelopes. `` | delete | Repeats optionality at the envelope owner | `crates/jit/src/output/emit.rs:80` |
| 111 → 96 | `` /// The output schema of a command whose success response is `T`. `` | keep | contract | |
| 120 → 105 | `/// The output schema of a command whose success is one of several shapes:` | keep | contract | |
| 121 → 106 | `` /// a `oneOf` over `members`, named for the first. `` | keep | contract | |
| 122 | `` /// [`UnionMember::of`]. `` | delete | Completes the instruction restating the constructor | restates |
| 140 | `/// One response shape of a union success schema.` | delete | Repeats the union member's role | `schema.rs:106` |
| 161 | `/// Exit code a command family emits under a named condition.` | delete | Restates the type and fields | restates |
| 162 | `///` | delete | Separator for deleted prose | restates |
| 163 | `` /// The `*` rows hold for every command; the others derive from the codes each `` | delete | Repeats wildcard and derivation rules | `schema.rs:146`, `crates/jit/src/dispatch/mod.rs:438` |
| 164 | `` /// leaf declares in its `command_group!` registration. `` | delete | Repeats the registration contract | `crates/jit/src/dispatch/mod.rs:434` |
| 167 → 146 | `` /// Command or command family (e.g. `gate evaluate`, `validate`), or `*` for `` | keep | contract | |
| 168 → 147 | `/// every command.` | keep | contract | |
| 170 → 149 | `/// Exit code emitted (always a member of the global taxonomy in` | keep | invariant | |
| 171 → 150 | `` /// [`CommandSchema::exit_codes`]). `` | keep | invariant | |
| 174 → 153 | `/// True for a declared findings code and for the broken-pipe status.` | keep | contract | |
| restored → 159 | `/// Generate schema automatically from clap definitions` | keep | contract | |
| 189 → 169 | `` // clap synthesizes `--help`/`--version` at parse time, so they are `` | keep | rationale | |
| 190 → 170 | `` // absent from `get_arguments()`. Surface them explicitly so the schema `` | keep | rationale | |
| 191 → 171 | `// documents every globally accepted spelling (@/inv/single-source-prose:` | keep | evidence | |
| 192 → 172 | `// these are clap's fixed spellings, not project-owned facts).` | keep | rationale | |
| 219 | `` /// The `--help` and `--version` flags clap generates automatically. `` | delete | Repeats the built-in flag rationale | `schema.rs:169` |
| 220 | `///` | delete | Separator for deleted prose | restates |
| 221 | `` /// clap injects these during parsing rather than storing them as `Arg` `` | delete | Repeats why introspection misses the flags | `schema.rs:169` |
| 222 | `/// entries, so they must be described here to appear in the schema.` | delete | Repeats why generation adds them explicitly | `schema.rs:170` |
| 312 | `// Use the long flag name if available (--doc-type), otherwise use ID (doc_type)` | delete | Restates the lookup and fallback | restates |
| 371 | `// For repeatable flags, use array<string> format for consistency` | delete | Restates the append arm's result | restates |
| 378 | `` /// The registered response schema of the executable command at `cmd_path`. `` | delete | Repeats the registry lookup contract | `crates/jit/src/dispatch/mod.rs:411` |
| 389 → 362 | `` // Derive the enum from the authoritative `State` enumeration so every `` | keep | rationale | |
| 390 → 363 | `` // real variant (including `rejected`) surfaces and future variants `` | keep | rationale | |
| 391 → 364 | `// cannot silently drift out of the contract (@/inv/single-source-prose).` | keep | evidence | |
| 489 → 462 | `` /// Project the per-command exit-code mappings: the universal `*` rows, `` | keep | contract | |
| 490 → 463 | `` /// then the rows [`declared_exit_codes`] derives from every registered leaf. `` | keep | contract | |
| 541 | `// The renderers return this when stdout outlives its reader` | delete | Repeats the output writer's broken-pipe rule | `crates/jit/src/output/emit.rs:165` |
| 542 | `` // (`\| head`), not the typed-error classifier. `` | delete | Repeats where the write status is determined | `crates/jit/src/output/emit.rs:176` |
| 555 → 526 | `` /// The exit-code rows `leaves` declare: per leaf, one row per exit code, its `` | keep | contract | |
| 556 → 527 | `/// condition joining the declared codes' descriptions (or the findings` | keep | contract | |
| 557 → 528 | `` /// condition, flagged `exception`); leaves with equal rows share one. `` | keep | contract | |
| 614 | `/// Repo-relative path of the committed reference this module projects.` | delete | Repeats the registered artifact target | `crates/jit/src/generated_artifacts.rs:134` |
| 617 | `` /// The command that renders [`EXIT_CODE_REFERENCE_PATH`] from the taxonomy, `` | delete | Repeats the artifact registration | `crates/jit/src/generated_artifacts.rs:129` |
| 618 | `/// named in the conformance test's message so a stale reference carries its own` | delete | Restates the assertion message | restates |
| 619 | `/// repair.` | delete | Continues the assertion-message restatement | restates |
| 623 | `/// Render the exit-code reference page.` | delete | Restates the function name | restates |
| 624 | `///` | delete | Separator for deleted prose | restates |
| 625 | `` /// The page projects the global taxonomy ([`CommandSchema::exit_codes`]) and th `` | delete | Repeats the generated page's source declaration | `schema.rs:603` |
| 626 | `` /// per-command mappings ([`CommandSchema::command_exit_codes`]) into markdown, `` | delete | Repeats the generated page's source declaration | `schema.rs:603` |
| 627 → 590 | `/// A test asserts the` | keep | evidence | |
| 628 → 591 | `/// committed file equals this output (@/inv/single-source-prose).` | keep | evidence | |
| 693 | `// Each assembly builds its own maps; an unordered map would give each its own k` | delete | Restates independent assembly and speculates about an alternative | restates |
| 825 | `` /// `graph tree` publishes its response shape through the schema command, so `` | delete | Restates the test's name and assertion | restates |
| 826 | `/// consumers read the resolved-hierarchy contract` | delete | Repeats what the response type publishes | `crates/jit/src/commands/graph.rs:142` |
| 827 | `/// instead of re-deriving it.` | delete | Hypothetical alternative to the published shape | restates |
| 871 | `` /// `issue update` accepts every state but `rejected`, which only `` | delete | Repeats the parser contract | `crates/jit/src/cli.rs:1486` |
| 872 | `` /// `jit issue reject` sets; the schema lists exactly those. `` | delete | Repeats the parser contract and test assertion | `crates/jit/src/cli.rs:1486` |
| 1262 | `/// The committed reference page is a projection: it must equal the rendered` | delete | Repeats the renderer's conformance contract | `schema.rs:590` |
| 1263 | `/// output exactly. The assertion never writes; the generator it names is` | delete | Restates the read-only comparison and assertion message | restates |
| 1264 | `/// what brings the committed page back into agreement.` | delete | Restates the regeneration instruction in the assertion | restates |
| 1280 → 1234 | `/// Fetch the published success schema for a command addressed by its path` | keep | contract | |
| 1281 → 1235 | `` /// segments (`["issue", "show"]`, or `["status"]` for a top-level command). `` | keep | contract | |
| 1305 → 1259 | `` /// Recursively union the keys of every `properties` object anywhere in a JSON `` | keep | contract | |
| 1306 → 1260 | `` /// Schema value, so the check is robust against `oneOf` arms, `$defs`, and `` | keep | rationale | |
| 1307 → 1261 | `/// flattened sub-schemas — and against field names that merely appear in a` | keep | rationale | |
| 1308 → 1262 | `` /// `description` string. `` | keep | rationale | |
| 1331 | `` // `issue create` returns the `issue show` projection, so it joins the `` | delete | Repeats the creation response shape | `crates/jit/src/output.rs:1123` |
| 1332 | `` // projected views that expose `gates` and never the storage split. `` | delete | Repeats the projected gate-field rule | `docs/reference/storage-format.md:288` |
| 1348 | `` /// Deriving the arms from the `Issue` struct keeps the declared names `` | delete | Repeats the full-record schema derivation | `crates/jit/src/output.rs:981` |
| 1349 | `/// in lockstep with the serialized record.` | delete | Repeats the derivation rationale | `crates/jit/src/output.rs:981` |
| 1371 | `/// REQ-03/REQ-04: the storage reference's gate-field rules and this` | delete | Restates the conformance test's name | restates |
| 1372 | `/// schema must not drift apart. The test reads the actual section text` | delete | Restates the test's purpose and setup | restates |
| 1373 | `/// from docs/reference/storage-format.md and cross-checks every member` | delete | Restates the input and assertion loop | restates |
| 1374 | `/// spelling it documents against the live schema declaration for that` | delete | Restates the comparison | restates |
| 1375 | `/// command, so renaming a field or dropping a surface on EITHER side` | delete | Restates what the assertions detect | restates |
| 1376 | `/// fails the build instead of silently de-synchronizing prose and code.` | delete | Restates the effect of failing assertions | restates |
| 1390 → 1334 | `// Collapse whitespace so hard-wrapped member spellings match.` | keep | rationale | |

## Part B

Old line numbers refer to `9aee8fecb`. The verdicts at old L140 and L667 cover the removed portions of the two trimmed lines. Old L203 was restored verbatim and is absent from the final diff.

| old line | text (first 80 chars) | verdict |
|---|---|---|
| 2 | `//!` | restates |
| 3 | `//! This module provides automatic JSON schema generation from CLI definitions` | home `schema.rs:159` |
| 4 | `` //! using clap's introspection API. The schema enables AI agents to discover `` | home `schema.rs:159`, `schema.rs:1` |
| 5 | `//! available commands, arguments, and types.` | restates |
| 15 | `/// Complete command schema for the JIT CLI` | restates |
| 20 | `/// Global options available on all commands` | restates |
| 24 | `/// Type definitions (Issue, State, Priority, etc.)` | restates |
| 26 | `/// Exit code documentation` | restates |
| 28 | `/// Per-command-family exit-code mappings, including exceptions to the global` | home `schema.rs:146`, `schema.rs:153` |
| 29 | `` /// taxonomy in `exit_codes`. `` | home `schema.rs:149` |
| 31 | `` /// The event-log tag vocabulary: every `type` tag `.jit/events.jsonl` stores, `` | home `crates/jit/src/domain/event_catalog.rs:294` |
| 32 | `` /// its association scope, and whether its records carry an `issue_id`. `` | home `crates/jit/src/domain/event_catalog.rs:278` |
| 33 | `` /// Projected from the `Event` type by `` | home `crates/jit/src/domain/event_catalog.rs:294` |
| 34 | `` /// [`event_catalog`](crate::domain::event_catalog::event_catalog). `` | home `crates/jit/src/domain/event_catalog.rs:294` |
| 38 | `/// Command definition` | restates |
| 41 | `/// Command description` | restates |
| 43 | `/// Subcommands (for issue, dep, gate, etc.)` | restates |
| 46 | `/// Command arguments` | restates |
| 49 | `/// Command flags` | restates |
| 52 | `/// Output schema reference` | restates |
| 57 | `/// Argument definition` | restates |
| 60 | `/// Argument name` | restates |
| 62 | `/// Argument type (string, number, boolean, array)` | restates |
| 65 | `/// Whether argument is required` | restates |
| 67 | `/// Default value if any` | restates |
| 70 | `/// Description` | restates |
| 75 | `/// Flag definition` | restates |
| 80 | `/// Flag type` | restates |
| 83 | `/// Whether flag is required` | restates |
| 85 | `/// Description` | restates |
| 92 | `/// Output schema - contains actual JSON Schema for structured responses` | home `schema.rs:64` |
| 105 | `` /// This schema with the optional `warnings` property every success `` | home `crates/jit/src/output/emit.rs:80` |
| 106 | `/// envelope may carry, declared here once for all commands.` | home `crates/jit/src/output.rs:328` |
| 121 | `` /// The optional `warnings` property of success and failure envelopes. `` | home `crates/jit/src/output/emit.rs:80` |
| 140 | `` /// a `oneOf` over `members`, named for the first. Build the members with `` | restates |
| 141 | `` /// [`UnionMember::of`]. `` | restates |
| 159 | `/// One response shape of a union success schema.` | home `schema.rs:106` |
| 174 | `/// Exit code documentation` | restates |
| 177 | `/// Exit code number` | restates |
| 179 | `/// Description` | restates |
| 183 | `/// Exit code a command family emits under a named condition.` | restates |
| 184 | `///` | restates |
| 185 | `` /// The `*` rows hold for every command; the others derive from the codes each `` | home `schema.rs:146`, `crates/jit/src/dispatch/mod.rs:438` |
| 186 | `` /// leaf declares in its `command_group!` registration. `` | home `crates/jit/src/dispatch/mod.rs:434` |
| 195 | `/// Condition that produces the code.` | restates |
| 207 | `// Extract global options: every non-positional flag accepted at the` | restates |
| 208 | `` // top level, including `--schema` and `--quiet`. `` | home `schema.rs:971` |
| 223 | `// Extract top-level commands` | restates |
| 227 | `// Skip help command and clap-hidden commands` | restates |
| 247 | `` /// The `--help` and `--version` flags clap generates automatically. `` | home `schema.rs:169` |
| 248 | `///` | restates |
| 249 | `` /// clap injects these during parsing rather than storing them as `Arg` `` | home `schema.rs:169` |
| 250 | `/// entries, so they must be described here to appear in the schema.` | home `schema.rs:170` |
| 267 | `/// Extract a command and its output schema from clap.` | restates |
| 274 | `// Check if this has subcommands` | restates |
| 282 | `// Build path for subcommand (e.g., "issue_show")` | restates |
| 295 | `// Extract arguments and flags` | restates |
| 300 | `// Skip built-in help/version flags and clap-hidden arguments` | restates |
| 321 | `/// Extract argument from clap Arg` | restates |
| 345 | `/// Extract flag from clap Arg` | restates |
| 347 | `// Use the long flag name if available (--doc-type), otherwise use ID (doc_type)` | restates |
| 378 | `/// Infer argument type from clap Arg` | restates |
| 380 | `// Check if it's a repeating argument` | restates |
| 385 | `// Check value parser hints` | restates |
| 401 | `// Default to string` | restates |
| 406 | `/// Infer flag type from clap Arg` | restates |
| 411 | `// For repeatable flags, use array<string> format for consistency` | restates |
| 418 | `` /// The registered response schema of the executable command at `cmd_path`. `` | home `crates/jit/src/dispatch/mod.rs:411` |
| 581 | `// The renderers return this when stdout outlives its reader` | home `crates/jit/src/output/emit.rs:165` |
| 582 | `` // (`\| head`), not the typed-error classifier. `` | home `crates/jit/src/output/emit.rs:176` |
| 654 | `/// Repo-relative path of the committed reference this module projects.` | home `crates/jit/src/generated_artifacts.rs:134` |
| 657 | `` /// The command that renders [`EXIT_CODE_REFERENCE_PATH`] from the taxonomy, `` | home `crates/jit/src/generated_artifacts.rs:129` |
| 658 | `/// named in the conformance test's message so a stale reference carries its own` | restates |
| 659 | `/// repair.` | restates |
| 663 | `/// Render the exit-code reference page.` | restates |
| 664 | `///` | restates |
| 665 | `` /// The page projects the global taxonomy ([`CommandSchema::exit_codes`]) and th `` | home `schema.rs:603` |
| 666 | `` /// per-command mappings ([`CommandSchema::command_exit_codes`]) into markdown, `` | home `schema.rs:603` |
| 667 | `/// the committed doc is generated rather than hand-copied. A test asserts the` | home `schema.rs:597` |
| 733 | `// Each assembly builds its own maps; an unordered map would give each its own k` | restates |
| 865 | `` /// `graph tree` publishes its response shape through the schema command, so `` | restates |
| 866 | `/// consumers read the resolved-hierarchy contract` | home `crates/jit/src/commands/graph.rs:142` |
| 867 | `/// instead of re-deriving it.` | restates |
| 911 | `` /// `issue update` accepts every state but `rejected`, which only `` | home `crates/jit/src/cli.rs:1486` |
| 912 | `` /// `jit issue reject` sets; the schema lists exactly those. `` | home `crates/jit/src/cli.rs:1486` |
| 933 | `` /// The schema's `State` enum equals `State::ALL`. `` | restates |
| 1021 | `/// A clap-hidden argument is not advertised in the schema.` | restates |
| 1048 | `` /// REQ-02/REQ-03: every global flag accepted at the top level — `quiet`, `` | restates |
| 1049 | `` /// `schema`, `help`, `version` — must be documented in `global_options`. `` | restates |
| 1050 | `/// Dropping any one fails this test.` | restates |
| 1174 | `// The envelope and occurrence schema describe the serialized response.` | restates |
| 1308 | `/// The committed reference page is a projection: it must equal the rendered` | home `schema.rs:590` |
| 1309 | `/// output exactly. The assertion never writes; the generator it names is` | restates |
| 1310 | `/// what brings the committed page back into agreement.` | restates |
| 1375 | `` /// REQ-01/REQ-02/REQ-04: every projected issue view (`issue show`, its `` | home `docs/reference/storage-format.md:288` |
| 1376 | `` /// `--summary`, and `issue status`) declares the gate list under the unified `` | home `docs/reference/storage-format.md:288` |
| 1377 | `` /// `gates` field and never the raw storage names. A rename of the response `` | home `docs/reference/storage-format.md:288` |
| 1378 | `/// struct's field changes the derived schema and fails this test.` | restates |
| 1381 | `` // `issue create` returns the `issue show` projection, so it joins the `` | home `crates/jit/src/output.rs:1123` |
| 1382 | `` // projected views that expose `gates` and never the storage split. `` | home `docs/reference/storage-format.md:288` |
| 1398 | `/// REQ-02/REQ-04: EVERY surface that hands back a stored issue record` | home `docs/reference/storage-format.md:284` |
| 1399 | `` /// declares the storage gate fields. Two families: the `--full` list dumps `` | home `docs/reference/storage-format.md:284` |
| 1400 | `` /// (`issue list`, `query available`, `issue search`) and lifecycle record `` | home `docs/reference/storage-format.md:285` |
| 1401 | `` /// echoes (`reject`, `claim`, `claim-next`, and `apply`'s created-issues `` | home `docs/reference/storage-format.md:286` |
| 1402 | `` /// map). Deriving the arms from the `Issue` struct keeps the declared names `` | home `crates/jit/src/output.rs:1001` |
| 1403 | `/// in lockstep with the serialized record.` | home `crates/jit/src/output.rs:981` |
| 1425 | `/// REQ-03/REQ-04: the storage reference's gate-field rules and this` | restates |
| 1426 | `/// schema must not drift apart. The test reads the actual section text` | restates |
| 1427 | `/// from docs/reference/storage-format.md and cross-checks every member` | restates |
| 1428 | `/// spelling it documents against the live schema declaration for that` | restates |
| 1429 | `/// command, so renaming a field or dropping a surface on EITHER side` | restates |
| 1430 | `/// fails the build instead of silently de-synchronizing prose and code.` | restates |
| 1457 | `// (documented member spelling, schema command path, family)` | restates |

## Edits

Deletion line numbers refer to the dispatched file. The restoration uses its final line number.

```text
deleted L2
deleted L3
deleted L4
deleted L14
deleted L19
deleted L23
deleted L26
deleted L27
deleted L29
deleted L30
deleted L31
deleted L32
deleted L86
deleted L87
deleted L102
deleted L121 (constructor sentence fragment)
deleted L122
deleted L140
deleted L161
deleted L162
deleted L163
deleted L164
restored /// Generate schema automatically from clap definitions at L159
deleted L219
deleted L220
deleted L221
deleted L222
deleted L312
deleted L371
deleted L378
deleted L541
deleted L542
deleted L614
deleted L617
deleted L618
deleted L619
deleted L623
deleted L624
deleted L625
deleted L626
deleted L627 (projection sentence fragment)
deleted L693
deleted L825
deleted L826
deleted L827
deleted L871
deleted L872
deleted L1262
deleted L1263
deleted L1264
deleted L1331
deleted L1332
deleted L1348
deleted L1349
deleted L1371
deleted L1372
deleted L1373
deleted L1374
deleted L1375
deleted L1376
```

Whole-line counts include the two trimmed lines among the kept lines.

kept: 37, deleted: 57, restored: 1

## Contract-loss screen (adversarial check e, read-only)

LOST: 0

## Lead adjudication

- Lead: the comment "For repeatable flags, use array<string> format for consistency" in the `ArgAction::Append` arm of `infer_flag_type` is kept: deleting it let rustfmt rewrite the arm from a block into an expression (the earlier review's REQ-07 finding at schema.rs:359); keeps block.
