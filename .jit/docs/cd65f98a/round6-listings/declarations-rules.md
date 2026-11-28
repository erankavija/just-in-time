# crates/jit/src/declarations/rules.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Full audit table, 590 rows (`/tmp/cd65f98a-rules-comment-audit.md:3`). The uniqueness and label-reference contracts remain in `validation/graph.rs` at lines 425 and 790. `rules.rs` retains the required `scope = "all"` declaration and its TOML example.

## Part B

Empty at intake (`/tmp/cd65f98a-rules-comment-audit.md:600`). The file matched `c99fc88ee` byte for byte before editing.

## Edits

Complete edit log (`/tmp/cd65f98a-rules-comment-audit.md:607`). `git diff --check` passed. The non-comment bytes and protected rustdoc match the start commit. The change is uncommitted and limited to `crates/jit/src/declarations/rules.rs`. No build or tests ran.

`kept: 143, deleted: 447, restored: 0`  
The kept count includes 13 lines with sentence text removed.

## Full audit tables (the auditor wrote them to a side file)

# cd65f98a rules.rs comment audit

## Part A

Line numbers and text come from the initial `grep -n '//'` against `rules.rs`, byte-identical to `c99fc88ee`. Home line numbers refer to the resulting tree. A keep row with a removal note preserves the remaining sentence text.

| line | text (first 80 chars) | decision | category or delete reason | home |
| ---: | --- | --- | --- | --- |
| 1 | ``//! Pure rule declarations and `.jit/rules.toml` parsing.`` | keep | orientation |  |
| 2 | `//!` | delete | Unused documentation separator | restates |
| 3 | `//! This module defines the declarative validation rule model and pure parsing` | delete | Captured-input contract | crates/jit/src/declarations/rules.rs:647 |
| 4 | ``//! of already-captured `rules.toml`, configuration, and schema bytes into a`` | delete | Captured-input contract | crates/jit/src/declarations/rules.rs:647 |
| 5 | ``//! [`RuleSet`]. The captured declaration parse supplies those bytes from one`` | delete | Captured-input contract | crates/jit/src/declarations/rules.rs:647 |
| 6 | `//! repository image; validation only evaluates the parsed declarations. This` | delete | Single-image declaration assembly | crates/jit/src/repository_state/mod.rs:400 |
| 7 | `//! module also implements` | delete | Selector matching and union | crates/jit/src/declarations/rules.rs:662 |
| 8 | `//! selector matching (the union of rules applicable to a given issue) and the` | delete | Selector matching and union | crates/jit/src/declarations/rules.rs:662 |
| 9 | `//! config-level constraints on rule declarations:` | delete | Declaration validation | crates/jit/src/declarations/rules.rs:73 |
| 10 | `//!` | delete | Unused documentation separator | restates |
| 11 | `` //! - A raw JSON Schema assertion MUST reference a `.jit/schemas/<name>.json` `` | delete | File-only schema declaration | crates/jit/src/declarations/rules.rs:359 |
| 12 | `//!   file; inline raw JSON Schema in TOML is rejected. TOML cannot` | delete | File-only schema declaration | crates/jit/src/declarations/rules.rs:359 |
| 13 | ``//!   faithfully express JSON Schema (no `null`, native datetimes, regex`` | delete | Reason raw schemas live in files | crates/jit/src/declarations/gates.rs:283 |
| 14 | `//!   backslashes), so raw schemas live only in files.` | delete | Reason raw schemas live in files | crates/jit/src/declarations/gates.rs:283 |
| 15 | ``//! - A rule's `assert` table holds exactly one kind. Shorthand kinds and a`` | delete | Exactly one assertion kind | crates/jit/src/declarations/rules.rs:73 |
| 16 | ``//!   `json-schema` reference cannot coexist in one rule (shorthand XOR file).`` | delete | Exactly one assertion kind | crates/jit/src/declarations/rules.rs:73 |
| 17 | ``//! - `enforce` absent defaults to `false` (warn only).`` | delete | Default enforcement | crates/jit/src/declarations/rules.rs:630 |
| 18 | `//!` | delete | Unused documentation separator | restates |
| 19 | `//! This module defines and parses rule declarations. Local assertions are` | delete | Module orientation | crates/jit/src/declarations/rules.rs:1 |
| 20 | ``//! evaluated by `validation::engine`, and graph assertions by`` | delete | Local evaluation dispatch | crates/jit/src/validation/local.rs:343 |
| 21 | ``//! `validation::graph`.`` | delete | Graph evaluation dispatch | crates/jit/src/validation/graph.rs:288 |
| 38 | ``/// Default regex extracting a criterion id from an item's text (e.g. `REQ-01`).`` | delete | Criterion ID extraction | crates/jit/src/validation/graph.rs:1053 |
| 41 | ``/// Errors that can occur while loading and parsing `.jit/rules.toml`.`` | delete | Repeats the adjacent declaration or code | restates |
| 44 | `/// A failure derived once and shared by every reader of that derivation.` | delete | Shared derived result and failure | crates/jit/src/declarations/rules.rs:715 |
| 48 | `/// The rules bytes are not valid UTF-8; decoded once and shared.` | delete | Shared decode result | crates/jit/src/declarations/memo.rs:144 |
| 52 | `/// The repository layout could not resolve a rules or schema path.` | delete | Repeats the adjacent declaration or code | restates |
| 56 | `/// The rules file could not be read from disk.` | delete | Repeats the adjacent declaration or code | restates |
| 59 | `/// Path that failed to read.` | delete | Repeats the adjacent declaration or code | restates |
| 61 | `/// Underlying I/O error.` | delete | Repeats the adjacent declaration or code | restates |
| 65 | `/// The rules file is not valid TOML or does not match the rule schema.` | keep | contract |  |
| 69 | ``/// A referenced `.jit/schemas/<name>.json` file could not be read.`` | delete | Repeats the adjacent declaration or code | restates |
| 72 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 74 | `/// Schema file path that failed to read.` | delete | Repeats the adjacent declaration or code | restates |
| 76 | `/// Underlying I/O error.` | delete | Repeats the adjacent declaration or code | restates |
| 80 | `/// A referenced schema file did not contain valid JSON.` | delete | Repeats the adjacent declaration or code | restates |
| 83 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 85 | `/// Schema file path that failed to parse.` | delete | Repeats the adjacent declaration or code | restates |
| 87 | `/// Underlying JSON parse error.` | delete | Repeats the adjacent declaration or code | restates |
| 91 | `/// Pure parsing required schema bytes that were not supplied.` | delete | Repeats the adjacent declaration or code | restates |
| 94 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 96 | `/// Safe schema reference requested by the declaration.` | delete | Repeats the adjacent declaration or code | restates |
| 100 | `/// Kind-based coverage expansion requires an explicit parsed configuration.` | keep | contract |  |
| 103 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 105 | `/// Pure expansion that required configuration.` | delete | Repeats the adjacent declaration or code | restates |
| 109 | `/// The boundary could not supply a valid explicit repository configuration.` | delete | Repeats the adjacent declaration or code | restates |
| 112 | `/// Boundary configuration failure.` | delete | Repeats the adjacent declaration or code | restates |
| 116 | ``/// A rule's `assert` table is invalid (no kind, multiple kinds, or a`` | keep | contract |  |
| 117 | ``/// shorthand kind combined with a `json-schema` file reference).`` | keep | contract |  |
| 120 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 122 | `/// Human-readable explanation of the problem.` | delete | Repeats the adjacent declaration or code | restates |
| 126 | `` /// A `json-schema` reference does not name a safe `.jit/schemas/<name>.json` `` | delete | Schema path contract | crates/jit/src/declarations/rules.rs:1341 |
| 127 | ``/// file. References MUST be relative paths under `schemas/` ending in`` | delete | Schema path contract | crates/jit/src/declarations/rules.rs:1341 |
| 128 | ``/// `.json`, with no `..` traversal and no absolute paths.`` | delete | Schema path contract | crates/jit/src/declarations/rules.rs:1341 |
| 131 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 133 | ``/// The reference string as authored in `rules.toml`.`` | delete | Repeats the adjacent declaration or code | restates |
| 135 | `/// Human-readable explanation of why the reference was rejected.` | delete | Repeats the adjacent declaration or code | restates |
| 139 | ``/// A `when` selector names a lifecycle state that is not one of the`` | delete | Invalid-state diagnostic | crates/jit/src/declarations/rules.rs:90 |
| 140 | `/// canonical state tokens. Caught at config load so a typo'd state` | keep | rationale (Opening sentence restates the invalid-state error) | restates |
| 141 | `/// (which would otherwise silently never match) surfaces immediately.` | keep | rationale |  |
| 147 | `/// Name of the offending rule.` | delete | Repeats the adjacent declaration or code | restates |
| 149 | `/// The unrecognized state token as authored.` | delete | Repeats the adjacent declaration or code | restates |
| 151 | `/// Comma-separated list of the valid snake_case state tokens.` | delete | Repeats the adjacent declaration or code | restates |
| 155 | ``/// A rule's `name` contains a `:`. Colon is reserved exclusively for the`` | delete | Colon-free rule address | crates/jit/src/declarations/rules.rs:1115 |
| 156 | ``/// label `namespace:value` separator (see [`Rule::name`]); a rule's`` | delete | Colon-free rule address | crates/jit/src/declarations/rules.rs:1115 |
| 157 | `/// self-id must be a colon-free slug, with provenance carried in the` | delete | Colon-free rule address | crates/jit/src/declarations/rules.rs:1115 |
| 158 | ``/// separate `origin` field rather than an embedded prefix.`` | delete | Colon-free rule address | crates/jit/src/declarations/rules.rs:1115 |
| 164 | `/// The offending name as authored.` | delete | Repeats the adjacent declaration or code | restates |
| 168 | ``/// Two or more rules share the same `name`. Rule names MUST be unique so`` | keep | invariant (Opening sentence restates the variant) | restates |
| 169 | `/// that every finding attributes unambiguously to exactly one rule: a` | keep | invariant |  |
| 170 | ``/// finding naming rule `"foo"` must refer to a single rule. (The engine`` | keep | invariant (Removed sentence belongs to the schema cache) | crates/jit/src/validation/engine.rs:104 |
| 171 | `/// keys its validator cache by schema identity, not by name, so this guard` | delete | Schema cache identity | crates/jit/src/validation/engine.rs:104 |
| 172 | `/// is about attribution clarity rather than cache correctness.)` | delete | Schema cache identity | crates/jit/src/validation/engine.rs:104 |
| 175 | `/// The name that appeared more than once.` | delete | Repeats the adjacent declaration or code | restates |
| 179 | `/// A custom rule occupies a registry-derived default rule's address.` | delete | Default rule collision | crates/jit/src/repository_state/default_rules.rs:135 |
| 185 | `/// The reserved default rule name.` | delete | Repeats the adjacent declaration or code | restates |
| 191 | `/// Severity of a rule finding.` | keep | excluded |  |
| 192 | `///` | keep | excluded |  |
| 193 | ``/// Each variant's doc states its effect; only [`Severity::Error`] (with`` | keep | excluded |  |
| 194 | ``/// `enforce` set) can block a write.`` | keep | excluded |  |
| 199 | `/// Rule is disabled.` | keep | excluded |  |
| 201 | `/// Rule reports a warning but never blocks.` | keep | excluded |  |
| 204 | ``/// Rule reports an error (blocks writes when `enforce` is true).`` | keep | excluded |  |
| 210 | `/// Evaluation scope of a rule, derived from its assertion kind.` | keep | excluded |  |
| 211 | `///` | keep | excluded |  |
| 212 | ``/// `Local` rules are pure predicates over a single projected issue and run`` | keep | excluded |  |
| 213 | ``/// on write. `Graph` rules need cross-issue context and run in `jit validate`,`` | keep | excluded |  |
| 214 | `/// gate checkers, and at state transitions (where an enforcing failure` | keep | excluded |  |
| 215 | `/// blocks the transition); they never run on plain field writes.` | keep | excluded |  |
| 220 | `/// Per-issue, runs on write.` | keep | excluded |  |
| 222 | `/// Aggregate/graph, runs only on demand.` | keep | excluded |  |
| 227 | `/// Selector matching the issue dimensions a rule applies to.` | delete | Repeats the adjacent declaration or code | restates |
| 228 | `///` | delete | Unused documentation separator | restates |
| 229 | `` /// All present dimensions are AND-combined. Matching reads only cheap `Issue` `` | keep | invariant (Removed sentence belongs to selector matching) | crates/jit/src/declarations/rules.rs:179 |
| 230 | `` /// fields (labels, state) and never parses the description. The `label` `` | delete | Cheap selector evaluation and wildcard support | crates/jit/src/declarations/rules.rs:179 |
| 231 | ``/// dimension supports `ns:*` wildcards via [`label_utils::matches_pattern`].`` | delete | Label wildcard support | crates/jit/src/declarations/rules.rs:169 |
| 235 | ``/// Match issues of this `type:*` label value (e.g. `"epic"`).`` | keep | contract |  |
| 238 | ``/// Match issues carrying this label, supporting `ns:*` wildcards.`` | keep | contract |  |
| 241 | `/// Match issues in any of these lifecycle states (serde snake_case, e.g.` | delete | Authored state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 242 | ``/// `"ready"`). Authored as a single string or a list of strings; matching`` | delete | Authored state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 243 | `/// is true when the issue's state token is in the set. State names are` | delete | Authored state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 244 | ``/// validated at config load (see [`RuleConfigError::InvalidState`]).`` | delete | Config-load state validation | crates/jit/src/declarations/rules.rs:335 |
| 247 | ``/// Match issues that have a document with this `doc_type`.`` | delete | Repeats the adjacent declaration or code | restates |
| 253 | `/// Returns whether this selector matches the given issue.` | delete | Repeats the adjacent declaration or code | restates |
| 254 | `///` | delete | Unused documentation separator | restates |
| 255 | `/// Matching is AND across all present dimensions. An empty selector (no` | keep | contract (Removed sentence repeats the selector's invariant) | crates/jit/src/declarations/rules.rs:162 |
| 256 | `/// dimensions) matches every issue. Only cheap fields are read; the` | keep | contract |  |
| 257 | `/// description is never parsed.` | keep | contract |  |
| 265 | ``/// Explain why this selector does NOT match the issue, or `None` if it does.`` | delete | Selector failure return convention | crates/jit/src/declarations/rules.rs:189 |
| 266 | `///` | delete | Unused documentation separator | restates |
| 267 | `/// Returns a human-readable reason naming the selector dimension(s) that` | delete | Repeats the adjacent declaration or code | restates |
| 268 | ``/// excluded the issue, joined by `"; "` when more than one dimension fails.`` | delete | Repeats the adjacent declaration or code | restates |
| 269 | `/// The state dimension is called out explicitly (the issue's current state` | delete | Repeats the adjacent declaration or code | restates |
| 270 | ``/// token versus the predicate's authored tokens) so `--explain` can show`` | delete | Repeats the adjacent declaration or code | restates |
| 271 | ``/// "state predicate did not match". `None` is returned exactly when`` | keep | contract (Removed sentence repeats the state diagnostic) | restates |
| 272 | ``/// [`Selector::matches`] is `true`.`` | keep | contract |  |
| 348 | `` /// Comma-separated canonical state tokens, for [`RuleConfigError::InvalidState` `` | delete | Repeats the adjacent declaration or code | restates |
| 353 | ``/// A `when` state predicate: one or more lifecycle states a rule applies to.`` | delete | Repeats the adjacent declaration or code | restates |
| 354 | `///` | delete | Unused documentation separator | restates |
| 355 | `/// Authored in TOML as either a single string or a list of strings, both of` | keep | contract |  |
| 356 | `/// which deserialize into the same set-of-states predicate:` | keep | contract |  |
| 357 | `///` | keep | doctest |  |
| 358 | ````/// ```toml```` | keep | doctest |  |
| 359 | `/// when = { state = "in_progress" }     # single` | keep | doctest |  |
| 360 | `/// when = { state = ["in_progress"] }   # list` | keep | doctest |  |
| 361 | ```` /// ``` ```` | keep | doctest |  |
| 362 | `///` | delete | Unused documentation separator | restates |
| 363 | `/// The list form may hold any number of states.` | delete | Overbroad list length claim | crates/jit/src/declarations/rules.rs:331 |
| 364 | `///` | delete | Unused documentation separator | restates |
| 365 | ``/// Matching is membership: [`StatePredicate::matches`] is true when the issue's`` | delete | Membership check | crates/jit/src/declarations/rules.rs:327 |
| 366 | `/// state is one of the predicate's states. The authored tokens are parsed once,` | delete | Membership check | crates/jit/src/declarations/rules.rs:327 |
| 367 | ``/// when the predicate is built, into a typed [`BTreeSet<State>`] (see`` | delete | Typed state set is built at construction | crates/jit/src/declarations/rules.rs:305 |
| 368 | ``/// [`State::from_str`](std::str::FromStr)); `matches` is then a direct set look`` | delete | Typed state set is built at construction | crates/jit/src/declarations/rules.rs:305 |
| 369 | `/// string round-trip. The authored strings are retained for diagnostics and` | delete | Retained tokens and diagnostics | crates/jit/src/declarations/rules.rs:302 |
| 370 | `/// validated against the canonical tokens at config load via` | delete | Retained tokens and diagnostics | crates/jit/src/declarations/rules.rs:302 |
| 371 | ``/// `StatePredicate::validate`.`` | delete | Retained tokens and diagnostics | crates/jit/src/declarations/rules.rs:302 |
| 375 | `/// Authored state tokens, in authored order, retained for diagnostics and` | delete | Authored token order | crates/jit/src/declarations/rules.rs:322 |
| 376 | `/// load-time validation.` | delete | Authored token order | crates/jit/src/declarations/rules.rs:322 |
| 378 | ``/// The recognized lifecycle states, parsed once from `authored` via the`` | delete | Invalid-token handling | crates/jit/src/declarations/rules.rs:302 |
| 379 | `/// canonical state parser. Unrecognized tokens are omitted here and reported by` | delete | Invalid-token handling | crates/jit/src/declarations/rules.rs:302 |
| 380 | ``/// [`StatePredicate::validate`].`` | delete | Invalid-token handling | crates/jit/src/declarations/rules.rs:302 |
| 384 | ``/// Untagged deserialization shape for a `state` predicate: a single token or a`` | delete | TOML state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 385 | ``/// list of tokens. Converted into [`StatePredicate`] (which parses the typed`` | delete | TOML state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 386 | ``/// state set) via `#[serde(from = ...)]`.`` | delete | TOML state predicate forms | crates/jit/src/declarations/rules.rs:270 |
| 405 | `/// Build a predicate from authored tokens, parsing the typed state set once.` | delete | State set construction | crates/jit/src/declarations/rules.rs:305 |
| 406 | `///` | delete | Unused documentation separator | restates |
| 407 | `/// Tokens that name a valid lifecycle state populate the set; any` | keep | rationale |  |
| 408 | ``/// unrecognized tokens are retained in `authored` (for diagnostics) but`` | keep | rationale |  |
| 409 | ``/// omitted from the set, where [`StatePredicate::validate`] reports them.`` | keep | rationale |  |
| 415 | `/// Build a predicate from a single authored token.` | delete | Repeats the adjacent declaration or code | restates |
| 420 | `/// Build a predicate from a list of authored tokens.` | delete | Repeats the adjacent declaration or code | restates |
| 429 | `/// The authored state tokens this predicate carries, in authored order.` | keep | contract |  |
| 434 | `/// Returns whether the given lifecycle state is in this predicate's set.` | delete | Typed membership check | crates/jit/src/declarations/rules.rs:327 |
| 435 | `///` | delete | Typed membership check | crates/jit/src/declarations/rules.rs:327 |
| 436 | ``/// A direct membership check against the pre-parsed [`BTreeSet<State>`]; no`` | delete | Typed membership check | crates/jit/src/declarations/rules.rs:327 |
| 437 | `/// per-call string conversion happens.` | delete | Typed membership check | crates/jit/src/declarations/rules.rs:327 |
| 442 | `/// Validate that this predicate is non-empty and every token names a` | delete | State validation contract | crates/jit/src/declarations/rules.rs:331 |
| 443 | `/// canonical lifecycle state.` | delete | State validation contract | crates/jit/src/declarations/rules.rs:331 |
| 444 | `///` | delete | Unused documentation separator | restates |
| 445 | ``/// An empty list (`state = []`) is rejected because it silently never`` | keep | rationale |  |
| 446 | `/// matches any issue — a rule scoped to zero states is always a config` | keep | rationale |  |
| 447 | `/// error, not a useful no-op.` | keep | rationale |  |
| 448 | `///` | keep | rationale |  |
| 449 | ``/// Returns [`RuleConfigError::InvalidState`] naming the first unrecognized`` | keep | contract |  |
| 450 | ``/// token (or the empty-list sentinel `"<empty list>"`) together with the`` | keep | contract |  |
| 451 | `/// owning rule and the list of valid tokens.` | keep | contract |  |
| 473 | `/// Source of a raw JSON Schema assertion.` | delete | Repeats the adjacent declaration or code | restates |
| 474 | `///` | delete | Unused documentation separator | restates |
| 475 | ``/// Raw JSON Schema lives ONLY in `.jit/schemas/<name>.json` files; the relative`` | keep | contract |  |
| 476 | `` /// reference and the transcoded schema value are both retained. The `schema` `` | keep | contract |  |
| 477 | `/// value is loaded eagerly at parse time so downstream compilation never has to` | keep | contract |  |
| 478 | `/// touch the filesystem.` | keep | contract |  |
| 481 | ``/// The reference string as authored in `rules.toml` (e.g.`` | delete | Repeats the adjacent declaration or code | restates |
| 482 | ``/// `"schemas/epic-body.json"`).`` | delete | Repeats the adjacent declaration or code | restates |
| 484 | `/// A diagnostic-only path identifying the schema, formed by joining the` | keep | contract |  |
| 485 | ``/// reference onto a synthetic `<captured>` base. The schema bytes come from`` | keep | contract |  |
| 486 | `/// the captured (or storage-loaded) schema set, so this path is never re-read` | keep | contract |  |
| 487 | ``/// and is not a live `.jit`-root filesystem path.`` | keep | contract |  |
| 489 | `/// The parsed JSON Schema document.` | delete | Repeats the adjacent declaration or code | restates |
| 493 | `/// One schema file required by captured rule declarations.` | delete | Repeats the adjacent declaration or code | restates |
| 496 | `/// Owning rule name for typed boundary errors.` | delete | Repeats the adjacent declaration or code | restates |
| 498 | `/// Safe repository-data-relative schema reference.` | keep | contract |  |
| 500 | `/// Whether a missing/malformed source is fatal at the boundary.` | keep | contract |  |
| 504 | `/// A single assertion kind. Exactly one kind is present per rule.` | delete | Exactly one assertion kind | crates/jit/src/declarations/rules.rs:73 |
| 505 | `///` | delete | Unused documentation separator | restates |
| 506 | `/// Shorthand kinds carry simple scalars and desugar to JSON Schema downstream.` | delete | Shorthand desugaring | crates/jit/src/validation/desugar.rs:38 |
| 507 | ``/// [`Assertion::JsonSchema`] carries a raw schema loaded from a file. Graph`` | delete | File-backed JSON Schema | crates/jit/src/repository_state/rule_serialize.rs:21 |
| 508 | `/// kinds run only on demand. Payloads are parsed/stored but not yet evaluated.` | delete | Stale rollout narration with duplicated rule scope | crates/jit/src/declarations/rules.rs:147 |
| 511 | ``/// Require a label (by exact value or `ns:*` wildcard) with optional`` | delete | Label syntax and cardinality | crates/jit/src/validation/desugar.rs:71 |
| 512 | `/// cardinality bounds. Shorthand; local scope.` | delete | Label syntax and cardinality | crates/jit/src/validation/desugar.rs:71 |
| 514 | ``/// Label or `ns:*` wildcard that must be present.`` | delete | Label syntax and cardinality | crates/jit/src/validation/desugar.rs:71 |
| 516 | `/// Minimum number of matching labels (inclusive).` | delete | Label syntax and cardinality | crates/jit/src/validation/desugar.rs:71 |
| 518 | `/// Maximum number of matching labels (inclusive).` | delete | Label syntax and cardinality | crates/jit/src/validation/desugar.rs:71 |
| 521 | `/// Require a section with the given heading in the description. Shorthand;` | delete | Section desugaring | crates/jit/src/validation/desugar.rs:195 |
| 522 | `/// local scope.` | delete | Section desugaring | crates/jit/src/validation/desugar.rs:195 |
| 524 | `/// Heading text that must be present.` | delete | Repeats the adjacent declaration or code | restates |
| 527 | ``/// Require an attached document of the given `doc_type`. Shorthand; local`` | delete | Document-type desugaring | crates/jit/src/validation/desugar.rs:232 |
| 528 | `/// scope.` | delete | Document-type desugaring | crates/jit/src/validation/desugar.rs:232 |
| 530 | `/// Document type that must be present.` | delete | Repeats the adjacent declaration or code | restates |
| 533 | `/// Require label values in a namespace to match a regex. Shorthand; local` | delete | Namespace regex evaluator | crates/jit/src/validation/desugar.rs:171 |
| 534 | `/// scope. The regex is authored as a TOML literal string and stored as-is.` | keep | contract (Removed sentence repeats protected rule scope) | crates/jit/src/declarations/rules.rs:145 |
| 536 | ``/// Namespace whose values are constrained (e.g. `"req"`).`` | delete | Repeats the adjacent declaration or code | restates |
| 538 | `/// Regex the values must match (raw, not yet compiled).` | delete | Raw regex storage | crates/jit/src/declarations/rules.rs:396 |
| 541 | `/// Validate the projection against a raw JSON Schema from a file. Raw;` | delete | Schema projection validation | crates/jit/src/validation/local.rs:343 |
| 542 | `/// local scope.` | delete | Schema projection validation | crates/jit/src/validation/local.rs:343 |
| 544 | `/// Run an external checker command (escape hatch). Local scope.` | delete | Checker-command execution policy | crates/jit/src/validation/local.rs:256 |
| 546 | `/// Every source criterion is satisfied by at least one child. Graph scope.` | delete | Coverage evaluation | crates/jit/src/validation/graph.rs:519 |
| 548 | `/// The coverage rule's configuration, decoded at load.` | delete | Repeats the adjacent declaration or code | restates |
| 551 | `/// A from-reference resolves to a declared source. Graph scope.` | delete | Reference evaluation | crates/jit/src/validation/graph.rs:790 |
| 553 | `/// The reference rule's configuration, decoded at load.` | delete | Repeats the adjacent declaration or code | restates |
| 556 | `/// A selector must/should depend on a target selector. Graph scope.` | delete | Dependency-shape evaluation | crates/jit/src/validation/graph.rs:887 |
| 558 | `/// The shape rule's configuration, decoded at load.` | delete | Repeats the adjacent declaration or code | restates |
| 561 | `/// An issue's recorded gate results must be no older than a configured age.` | delete | Gate recency evaluator contract | crates/jit/src/validation/graph.rs:948 |
| 562 | ``/// Graph scope. Age is computed against `GateState.updated_at` at evaluation`` | delete | Gate recency evaluator contract | crates/jit/src/validation/graph.rs:948 |
| 563 | `/// time, with the clock injected into` | delete | Gate recency evaluator contract | crates/jit/src/validation/graph.rs:948 |
| 564 | ``/// [`evaluate_graph`](crate::validation::graph::evaluate_graph) (never read`` | delete | Gate recency evaluator contract | crates/jit/src/validation/graph.rs:948 |
| 565 | `/// from wall-clock inside the engine).` | delete | Gate recency evaluator contract | crates/jit/src/validation/graph.rs:948 |
| 567 | `/// Maximum permitted age of a gate result, in whole hours. Authored as` | keep | contract |  |
| 568 | ``/// `max-age-days` (multiplied by 24) or `max-age-hours`.`` | keep | contract |  |
| 570 | `/// Which gate keys to check. Empty means "all of the issue's` | delete | Default gate selection | crates/jit/src/validation/graph.rs:950 |
| 571 | ``/// `gates_required`".`` | delete | Default gate selection | crates/jit/src/validation/graph.rs:950 |
| 574 | ``/// A type-hierarchy warning, one [`TypeHierarchyKind`] check.`` | delete | Type-hierarchy evaluation | crates/jit/src/validation/graph.rs:1112 |
| 575 | ``/// Graph scope. Authorable in `rules.toml` via the `type-hierarchy` assert`` | delete | Type-hierarchy evaluation | crates/jit/src/validation/graph.rs:1112 |
| 576 | `/// kind; the workflow profile contributes the standard instances.` | delete | Type-hierarchy evaluation | crates/jit/src/validation/graph.rs:1112 |
| 577 | ``/// Evaluation reuses the existing [`crate::domain::type_taxonomy`] domain funct`` | delete | Hierarchy delegation | crates/jit/src/validation/graph.rs:1117 |
| 578 | `/// rather than reimplementing the hierarchy logic; the repo's` | delete | Hierarchy delegation | crates/jit/src/validation/graph.rs:1117 |
| 579 | ``/// [`crate::domain::type_taxonomy::HierarchyConfig`] is NOT stored in the parse`` | delete | Injected hierarchy configuration | crates/jit/src/validation/graph.rs:256 |
| 580 | `/// the graph evaluator at evaluation time (see` | delete | Injected hierarchy configuration | crates/jit/src/validation/graph.rs:256 |
| 581 | ``/// [`evaluate_graph`](crate::validation::graph::evaluate_graph)).`` | delete | Injected hierarchy configuration | crates/jit/src/validation/graph.rs:256 |
| 583 | `/// Which type-hierarchy condition this rule checks.` | delete | Repeats the adjacent declaration or code | restates |
| 586 | `/// Compare a label namespace's values against criterion ids extracted from a` | delete | Criteria label evaluation | crates/jit/src/validation/graph.rs:1151 |
| 587 | `/// configured section of the issue body. Graph scope (per-issue; the body` | keep | contract (Removed sentence repeats criteria label evaluation) | crates/jit/src/validation/graph.rs:1151 |
| 588 | `/// projection is needed but no other issues are). CC-3.` | keep | contract |  |
| 589 | `///` | delete | Unused documentation separator | restates |
| 590 | ``/// A `namespace:<value>` label whose `<value>` is NOT in the extracted`` | delete | Stray-label findings | crates/jit/src/validation/graph.rs:1154 |
| 591 | `/// criterion-id set yields a stray-label finding, distinct from the` | delete | Stray-label findings | crates/jit/src/validation/graph.rs:1154 |
| 592 | `` /// declared-but-unsatisfied finding that `label-coverage` / `label-reference` `` | delete | Stray-label findings | crates/jit/src/validation/graph.rs:1154 |
| 593 | `/// emit for uncovered criteria or dangling references.` | delete | Stray-label findings | crates/jit/src/validation/graph.rs:1154 |
| 595 | ``/// Label namespace whose values are checked (e.g. `"req"`). Required.`` | delete | Required namespace | crates/jit/src/declarations/rules.rs:1301 |
| 597 | `/// Projection slug of the section holding the criteria (optional;` | delete | Resolved section default | crates/jit/src/declarations/rules.rs:1310 |
| 598 | ``/// defaults to `"success_criteria"`).`` | delete | Resolved section default | crates/jit/src/declarations/rules.rs:1310 |
| 600 | `/// When set, only items whose text begins with this marker count.` | delete | Criterion marker filtering | crates/jit/src/validation/graph.rs:699 |
| 601 | `/// Items without the marker are not present in the extracted id set,` | delete | Criterion marker filtering | crates/jit/src/validation/graph.rs:699 |
| 602 | `/// so a label matching an unmarked id is a stray. Optional.` | delete | Criterion marker filtering | crates/jit/src/validation/graph.rs:699 |
| 604 | `/// Extracts a criterion id from an item's text. Optional; defaults to` | delete | Criterion ID pattern default | crates/jit/src/declarations/rules.rs:909 |
| 605 | ``/// [`DEFAULT_CRITERION_ID_PATTERN`].`` | delete | Criterion ID pattern default | crates/jit/src/declarations/rules.rs:909 |
| 608 | `/// Every criterion in a configured section maps to a check label.` | delete | Criteria check labels | crates/jit/src/validation/graph.rs:1044 |
| 609 | `/// Graph scope. A criterion is checked when the issue carries a label` | delete | Criteria check labels | crates/jit/src/validation/graph.rs:1044 |
| 610 | ``/// `<check-namespace>:<own-short-id>/<id>` naming its own criterion.`` | delete | Criteria check labels | crates/jit/src/validation/graph.rs:1044 |
| 611 | ``/// Criteria and marker filtering reuse the same `criterion_ids` extractor`` | delete | Shared criterion extraction | crates/jit/src/validation/graph.rs:1074 |
| 612 | ``/// as `label-coverage`.`` | delete | Shared criterion extraction | crates/jit/src/validation/graph.rs:1074 |
| 613 | `///` | delete | Unused documentation separator | restates |
| 614 | `` /// # Config shape in `rules.toml` `` | delete | Repeats the adjacent declaration or code | restates |
| 615 | `///` | delete | Unused documentation separator | restates |
| 616 | ````/// ```toml```` | keep | doctest |  |
| 617 | `/// assert = { criteria-to-check = {` | keep | doctest |  |
| 618 | `///   criteria-section = "success_criteria",  # optional, default success_criter` | keep | doctest |  |
| 619 | `///   marker = "[hard]",                       # optional: only marked items` | keep | doctest |  |
| 620 | `///   id-pattern = "REQ-[0-9]+",               # optional, default DEFAULT_CRITE` | keep | doctest |  |
| 621 | `///   check-namespace = "checks",              # required` | keep | doctest |  |
| 622 | `/// } }` | keep | doctest |  |
| 623 | ```` /// ``` ```` | keep | doctest |  |
| 625 | `/// Projection slug of the section holding criteria (default` | delete | Section default in criteria check | crates/jit/src/validation/graph.rs:1049 |
| 626 | ``/// `"success_criteria"`).`` | delete | Section default in criteria check | crates/jit/src/validation/graph.rs:1049 |
| 628 | `/// Optional marker filter; when set, only items starting with this` | delete | Criteria check marker filtering | crates/jit/src/validation/graph.rs:1051 |
| 629 | `/// marker contribute criterion ids.` | delete | Criteria check marker filtering | crates/jit/src/validation/graph.rs:1051 |
| 631 | `/// Extracts the criterion id from an item's text (default` | delete | Criteria check pattern default | crates/jit/src/validation/graph.rs:1053 |
| 632 | ``/// [`DEFAULT_CRITERION_ID_PATTERN`]).`` | delete | Criteria check pattern default | crates/jit/src/validation/graph.rs:1053 |
| 634 | ``/// Required label namespace. A criterion `<id>` is checked when the`` | delete | Check label format | crates/jit/src/validation/graph.rs:1055 |
| 635 | ``/// issue carries `"<check_namespace>:<own-short-id>/<id>"`.`` | delete | Check label format | crates/jit/src/validation/graph.rs:1055 |
| 638 | `/// Assert that each value in a label namespace is owned by at most one issue` | delete | Label uniqueness evaluator contract | crates/jit/src/validation/graph.rs:424 |
| 639 | `/// across the entire repository. Graph scope, repo-wide.` | delete | Label uniqueness evaluator contract | crates/jit/src/validation/graph.rs:424 |
| 640 | `///` | delete | Unused documentation separator | restates |
| 641 | `/// Config shape:` | delete | Repeats the adjacent declaration or code | restates |
| 642 | ````/// ```toml```` | keep | doctest |  |
| 643 | `/// assert = { label-uniqueness = { namespace = "req", scope = "all" } }` | keep | doctest |  |
| 644 | ```` /// ``` ```` | keep | doctest |  |
| 645 | `///` | keep | contract |  |
| 646 | ``/// Semantics: group all issues matching the rule's `when` selector by each`` | delete | Canonical grouping semantics | crates/jit/src/validation/graph.rs:429 |
| 647 | ``/// `namespace:<value>` label they carry; any value declared by two or more`` | delete | Canonical collision finding contract | crates/jit/src/validation/graph.rs:425 |
| 648 | `/// issues yields one finding naming the value and the colliding short-ids.` | delete | Canonical collision finding contract | crates/jit/src/validation/graph.rs:425 |
| 649 | `///` | delete | Unused documentation separator | restates |
| 650 | ``/// `scope = "all"` is required for this kind. Repo-wide rules run only in`` | keep | contract (Removed sentence repeats transition exclusion) | crates/jit/src/validation/graph.rs:435 |
| 651 | ``/// `jit validate` (not at transition time), because transition enforcement`` | delete | Uniqueness transition exclusion | crates/jit/src/validation/graph.rs:436 |
| 652 | `/// evaluates only the issue's dependency neighborhood.` | delete | Transition evaluation boundary | crates/jit/src/declarations/rules.rs:588 |
| 654 | `/// The label namespace whose values must be unique across all matching` | delete | Uniqueness namespace and selector | crates/jit/src/validation/graph.rs:424 |
| 655 | ``/// issues (e.g. `"req"`).`` | delete | Uniqueness namespace and selector | crates/jit/src/validation/graph.rs:424 |
| 661 | ``/// A type-hierarchy condition checked by an [`Assertion::TypeHierarchy`].`` | delete | Repeats the adjacent declaration or code | restates |
| 662 | `///` | delete | Unused documentation separator | restates |
| 663 | `/// Each variant reuses one existing domain function over the whole issue set:` | delete | Type-hierarchy dispatch | crates/jit/src/validation/graph.rs:1117 |
| 664 | ``/// `OrphanLeaf` -> [`crate::domain::type_taxonomy::validate_orphans`],`` | delete | Type-hierarchy dispatch | crates/jit/src/validation/graph.rs:1117 |
| 665 | ``/// `StrategicConsistency` -> [`crate::domain::type_taxonomy::validate_strategic`` | delete | Type-hierarchy dispatch | crates/jit/src/validation/graph.rs:1117 |
| 668 | `/// A leaf-level issue (e.g. a task) carries no parent association label.` | delete | Orphan rule owner | crates/jit/src/domain/type_taxonomy.rs:262 |
| 670 | `/// A strategic-type issue (e.g. an epic) is missing its identifying label.` | delete | Strategic consistency owner | crates/jit/src/domain/type_taxonomy.rs:219 |
| 675 | ``/// The `label-coverage` payload after kind sugar expansion.`` | delete | Coverage kind expansion | crates/jit/src/declarations/rules.rs:966 |
| 678 | ``/// Authored criteria section; defaults through [`Self::criteria_section`].`` | delete | Repeats the adjacent declaration or code | restates |
| 680 | `/// Only criteria beginning with this marker require coverage.` | delete | Coverage marker filtering | crates/jit/src/validation/graph.rs:537 |
| 682 | `/// Authored pattern, retained so serialization preserves its presence.` | keep | rationale |  |
| 685 | ``/// Authored credit namespace; defaults through [`Self::satisfies_namespace`].`` | delete | Repeats the adjacent declaration or code | restates |
| 687 | `/// A satisfying child must be in this state, when specified.` | delete | Child state filter | crates/jit/src/validation/graph.rs:544 |
| 689 | ``/// Authored relationship; defaults through [`Self::child_link`].`` | delete | Repeats the adjacent declaration or code | restates |
| 691 | `/// Excluded types are also traversal boundaries. Authored order is preserved.` | keep | contract (Removed sentence repeats the traversal rule) | crates/jit/src/validation/graph.rs:550 |
| 693 | `/// Label namespace naming the criteria-bearing container.` | delete | Container selection | crates/jit/src/validation/graph.rs:553 |
| 698 | ``/// The authored criteria section, or `success_criteria`.`` | delete | Coverage section default | crates/jit/src/validation/graph.rs:535 |
| 705 | `/// The compiled authored pattern, or the default criterion pattern.` | delete | Coverage pattern default | crates/jit/src/validation/graph.rs:539 |
| 712 | ``/// The authored credit namespace, or `satisfies`.`` | delete | Credit namespace default | crates/jit/src/validation/graph.rs:541 |
| 719 | `/// The authored relationship, or dependents.` | delete | Coverage relationship default | crates/jit/src/validation/graph.rs:547 |
| 726 | `/// How a coverage child relates to its container.` | delete | Repeats the adjacent declaration or code | restates |
| 729 | `/// Issues depending on the container, transitively.` | delete | Coverage relationships | crates/jit/src/validation/graph.rs:547 |
| 732 | `/// Issues the container depends on, transitively.` | delete | Coverage relationships | crates/jit/src/validation/graph.rs:547 |
| 734 | `/// Any other issue, regardless of dependency edges.` | delete | Coverage relationships | crates/jit/src/validation/graph.rs:762 |
| 739 | ``/// The `label-reference` assert payload.`` | delete | Repeats the adjacent declaration or code | restates |
| 740 | `///` | delete | Unused documentation separator | restates |
| 741 | ``/// Every `from`-namespace label value on a matching issue must be declared as a`` | delete | Label reference evaluator contract | crates/jit/src/validation/graph.rs:790 |
| 742 | ``/// `to`-namespace label value within `scope`.`` | delete | Label reference evaluator contract | crates/jit/src/validation/graph.rs:790 |
| 745 | ``/// Namespace of the reference labels (e.g. `"satisfies"`).`` | delete | Label reference evaluator contract | crates/jit/src/validation/graph.rs:790 |
| 747 | ``/// Namespace that declares the valid sources (e.g. `"req"`).`` | delete | Label reference evaluator contract | crates/jit/src/validation/graph.rs:790 |
| 749 | ``/// The authored `scope`, kept as written so serialization emits the`` | keep | contract |  |
| 750 | ``/// authored keys; read the effective scope through [`Self::scope`].`` | keep | contract |  |
| 755 | `/// Where a declaration may live: the authored scope, or` | delete | Global reference default | crates/jit/src/declarations/rules.rs:557 |
| 756 | ``/// [`LabelReferenceScope::Global`] when none was authored.`` | delete | Global reference default | crates/jit/src/declarations/rules.rs:557 |
| 762 | ``/// The `dependency-shape` assert payload.`` | delete | Repeats the adjacent declaration or code | restates |
| 763 | `///` | delete | Unused documentation separator | restates |
| 764 | `/// Every issue matching the rule's selector must (or should) depend on an issue` | delete | Dependency-shape evaluation | crates/jit/src/validation/graph.rs:887 |
| 765 | ``/// matching `target`.`` | delete | Dependency-shape evaluation | crates/jit/src/validation/graph.rs:887 |
| 768 | `/// The issues the source must depend on; its state tokens are validated at load` | delete | Target state validation | crates/jit/src/declarations/rules.rs:1071 |
| 770 | ``/// The authored `mode`, kept as written so serialization emits the authored`` | keep | contract |  |
| 771 | ``/// keys; read the effective mode through [`Self::mode`].`` | keep | contract |  |
| 773 | ``/// The authored `transitive`, kept as written; read the effective value`` | delete | Authored transitive setting round-trips | crates/jit/src/repository_state/rule_serialize.rs:285 |
| 774 | ``/// through [`Self::is_transitive`].`` | delete | Authored transitive setting round-trips | crates/jit/src/repository_state/rule_serialize.rs:285 |
| 779 | ``/// The authored mode, or [`DependencyShapeMode::Must`] when none was authored.`` | delete | Dependency-shape mode default | crates/jit/src/declarations/rules.rs:547 |
| 784 | `/// Whether a transitive dependency satisfies the rule; a direct dependency` | delete | Direct dependency default | crates/jit/src/declarations/rules.rs:539 |
| 785 | `/// is required when none was authored.` | delete | Direct dependency default | crates/jit/src/declarations/rules.rs:539 |
| 792 | ``/// The `mode` of a `dependency-shape` assert. It shapes the finding message`` | delete | Meaning of dependency-shape mode | crates/jit/src/validation/graph.rs:891 |
| 793 | `/// only; the blocking weight comes from the rule's severity.` | delete | Meaning of dependency-shape mode | crates/jit/src/validation/graph.rs:891 |
| 796 | `/// The dependency is required.` | delete | Meaning of dependency-shape mode | crates/jit/src/validation/graph.rs:891 |
| 799 | `/// The dependency is expected.` | delete | Meaning of dependency-shape mode | crates/jit/src/validation/graph.rs:891 |
| 805 | ``/// The `scope` of a `label-reference` assert.`` | delete | Repeats the adjacent declaration or code | restates |
| 808 | `/// Any issue in the evaluated set.` | keep | contract |  |
| 811 | `/// Only issues linked to the referencing issue by a dependency edge in` | delete | Linked reference edge scope | crates/jit/src/validation/graph.rs:868 |
| 812 | `/// either direction.` | delete | Linked reference edge scope | crates/jit/src/validation/graph.rs:868 |
| 818 | ``/// The `scope` of a `label-uniqueness` assert. Uniqueness is inherently`` | delete | Uniqueness scope and selector | crates/jit/src/validation/graph.rs:435 |
| 819 | ``/// repo-wide, so `all` is the only scope.`` | delete | Uniqueness scope and selector | crates/jit/src/validation/graph.rs:435 |
| 822 | `/// Every issue matching the rule's selector.` | delete | Uniqueness scope and selector | crates/jit/src/validation/graph.rs:424 |
| 828 | `/// The evaluation scope implied by this assertion kind.` | delete | Scope derived from assertion | crates/jit/src/declarations/rules.rs:145 |
| 829 | `///` | delete | Scope derived from assertion | crates/jit/src/declarations/rules.rs:145 |
| 830 | ``/// Shorthand and file-schema kinds are [`RuleScope::Local`]; the aggregate grap`` | delete | Scope derived from assertion | crates/jit/src/declarations/rules.rs:145 |
| 831 | ``/// kinds are [`RuleScope::Graph`].`` | delete | Scope derived from assertion | crates/jit/src/declarations/rules.rs:145 |
| 846 | `/// Whether this graph assertion has REPO-WIDE semantics that make it unsafe` | keep | evidence |  |
| 847 | `/// to evaluate over only a neighborhood slice at transition time (CC-2a).` | keep | evidence |  |
| 848 | `///` | keep | rationale |  |
| 849 | `/// Transition-time enforcement evaluates rules over the issue's dependency` | keep | rationale |  |
| 850 | `/// neighborhood, not the whole repository. A rule that resolves references` | keep | rationale |  |
| 851 | ``/// against ANY issue in the repo (`label-reference` with the default`` | keep | rationale |  |
| 852 | ``/// `scope = "global"`) would produce false "dangling reference" findings on a`` | keep | rationale |  |
| 853 | `/// slice that omits the declaring issue, so it is skipped at transition time` | keep | rationale |  |
| 854 | ``/// and remains a `jit validate` concern. A `scope = "linked"` reference rule`` | keep | rationale |  |
| 855 | `/// resolves only against linked issues, all of which the neighborhood slice` | keep | rationale |  |
| 856 | `/// includes, so it runs.` | keep | rationale |  |
| 857 | `///` | keep | rationale |  |
| 858 | ``/// `type-hierarchy` checks ([`TypeHierarchyKind`]) reason about`` | keep | rationale |  |
| 859 | `/// each issue against the WHOLE set's parent/child relations, so they are` | keep | rationale |  |
| 860 | `/// likewise treated as repo-wide and validate-only. The per-issue graph kinds` | keep | rationale |  |
| 861 | ``/// (`label-coverage`, `dependency-shape`, `gate-recency`) only need the`` | keep | rationale |  |
| 862 | `/// issue's neighborhood and so run at transition time.` | keep | rationale |  |
| 866 | `// A label-reference rule is repo-wide unless explicitly scoped to` | delete | Transition neighborhood and references | crates/jit/src/declarations/rules.rs:588 |
| 867 | `// linked issues (which the neighborhood slice fully contains).` | delete | Transition neighborhood and references | crates/jit/src/declarations/rules.rs:588 |
| 869 | `// Type-hierarchy checks reason over the whole set's relations.` | delete | Hierarchy transition scope | crates/jit/src/declarations/rules.rs:597 |
| 871 | `// The remaining graph kinds are per-issue / neighborhood-local.` | delete | Per-issue graph scope | crates/jit/src/declarations/rules.rs:421 |
| 872 | ``// `CriteriaLabelMatch` only needs the issue's own body projection`` | delete | Per-issue graph scope | crates/jit/src/declarations/rules.rs:421 |
| 873 | `// and labels, so it is safe at transition time.` | delete | Per-issue graph scope | crates/jit/src/declarations/rules.rs:421 |
| 879 | `/// The provenance marker the FIXED built-in default rule set carries in` | delete | Default origin provenance | crates/jit/src/declarations/rules.rs:617 |
| 880 | ``/// [`Rule::origin`]. Default-origin rules are a config projection: their`` | delete | Default origin provenance | crates/jit/src/declarations/rules.rs:617 |
| 881 | `/// assertion (and the family's membership) is reconciled from the` | delete | Default reconciliation | crates/jit/src/repository_state/default_rules.rs:130 |
| 882 | `/// declared registry at load, so their on-disk schema files are never the` | delete | Default reconciliation | crates/jit/src/repository_state/default_rules.rs:130 |
| 883 | `/// validation authority.` | delete | Default schema projection authority | crates/jit/src/declarations/rules.rs:1124 |
| 886 | `/// A fully parsed validation rule.` | delete | Repeats the adjacent declaration or code | restates |
| 889 | ``/// Unique, human-readable rule name. Colon-free: `:` is reserved solely for`` | delete | Rule identity and colon restriction | crates/jit/src/declarations/rules.rs:1115 |
| 890 | ``/// the label `namespace:value` separator, so a rule's provenance lives in`` | delete | Rule identity and colon restriction | crates/jit/src/declarations/rules.rs:1115 |
| 891 | ``/// [`origin`](Rule::origin) rather than an embedded prefix.`` | delete | Rule identity and colon restriction | crates/jit/src/declarations/rules.rs:1115 |
| 893 | ``/// Provenance marker, e.g. `"default"` for the FIXED built-in rule set`` | keep | contract |  |
| 894 | ``/// ([`default_ruleset`](crate::repository_state::default_ruleset)) or`` | keep | contract |  |
| 895 | ``/// `"bracket"` for the planning-bracket coverage-preview rule. `None` for a`` | keep | contract |  |
| 896 | `/// plain repo-authored rule.` | keep | contract |  |
| 898 | `/// Optional free-text explanation of what the rule enforces and why. A` | keep | contract |  |
| 899 | ``/// rule's [`name`](Rule::name) is its only mandatory human-readable content;`` | keep | contract |  |
| 900 | `/// this carries the richer prose that consumers (the rules/gates reference` | keep | contract |  |
| 901 | ``/// projection, `jit item show`) render, falling back to the name when`` | keep | contract |  |
| 902 | `/// absent. Existing description-less rules load unchanged.` | keep | contract (Removed sentence describes earlier behavior) | history |
| 904 | `/// Selector deciding which issues the rule applies to.` | delete | Repeats the adjacent declaration or code | restates |
| 906 | `/// Reporting severity.` | delete | Repeats the adjacent declaration or code | restates |
| 908 | ``/// Whether an `error` finding blocks writes (default false).`` | keep | contract |  |
| 910 | `/// The assertion to evaluate.` | delete | Repeats the adjacent declaration or code | restates |
| 912 | `/// Evaluation scope, derived from the assertion kind.` | delete | Scope derived from assertion | crates/jit/src/declarations/rules.rs:145 |
| 916 | `/// A parsed set of rules, ready for selector matching.` | delete | Repeats the adjacent declaration or code | restates |
| 919 | `/// The rules in authored order.` | keep | contract |  |
| 924 | ``/// An empty rule set (used when no `rules.toml` exists).`` | delete | Stale: an absent file derives default rules | crates/jit/src/repository_state/mod.rs:451 |
| 929 | `/// Parse captured rules using explicit configuration and schema bytes.` | keep | contract |  |
| 938 | `/// Discover safe schema-byte requests without reading them.` | delete | Schema request derivation | crates/jit/src/declarations/rules.rs:715 |
| 945 | `/// Returns the union of rules whose selector matches the issue.` | delete | Matching rule union | crates/jit/src/declarations/rules.rs:662 |
| 946 | `///` | delete | Unused documentation separator | restates |
| 947 | ``/// Only cheap `Issue` fields are read (no description parse). Rules are`` | delete | Cheap selector evaluation | crates/jit/src/declarations/rules.rs:179 |
| 948 | `/// returned in authored order.` | delete | Authored rule order | crates/jit/src/declarations/rules.rs:638 |
| 957 | ``/// One syntax parse of `rules.toml`, from which its schema requests and its`` | keep | contract |  |
| 958 | `/// rule set are both derived.` | keep | contract |  |
| 961 | ``/// The schema requests of `raw`, derived on first use.`` | delete | Schema request derivation | crates/jit/src/declarations/rules.rs:715 |
| 979 | `/// The rule set over explicit configuration and schema bytes.` | delete | Repeats the adjacent declaration or code | restates |
| 994 | ``// Enforce the documented "Unique" invariant on `Rule::name` so every`` | delete | Finding attribution invariant | crates/jit/src/declarations/rules.rs:108 |
| 995 | `// finding attributes to exactly one rule. (The engine keys its validator` | delete | Finding attribution invariant | crates/jit/src/declarations/rules.rs:108 |
| 996 | `// cache by schema identity, not name, so this is about attribution` | delete | Validator cache identity | crates/jit/src/validation/engine.rs:104 |
| 997 | `// clarity, not cache correctness.) Detect the first collision via a` | delete | Validator cache identity | crates/jit/src/validation/engine.rs:104 |
| 998 | ``// `HashSet` insert.`` | delete | Repeats the adjacent declaration or code | restates |
| 1009 | `/// Safe schema-byte requests, without reading them, derived once per` | keep | contract |  |
| 1010 | `/// parse with their failure.` | keep | contract |  |
| 1040 | `// ---------------------------------------------------------------------------` | delete | Section banner | restates |
| 1041 | `// Raw deserialization layer` | delete | Section banner | restates |
| 1042 | `// ---------------------------------------------------------------------------` | delete | Section banner | restates |
| 1044 | ``/// Top-level `rules.toml` document.`` | delete | Repeats the adjacent declaration or code | restates |
| 1052 | ``/// A rule as authored, before validation of the `assert` table.`` | delete | Repeats the adjacent declaration or code | restates |
| 1057 | ``/// Provenance marker (see [`Rule::origin`]); absent for a plain`` | delete | Rule origin semantics | crates/jit/src/declarations/rules.rs:617 |
| 1058 | `/// repo-authored rule.` | delete | Rule origin semantics | crates/jit/src/declarations/rules.rs:617 |
| 1061 | ``/// Optional free-text explanation (see [`Rule::description`]); consumers`` | delete | Rule description fallback | crates/jit/src/declarations/rules.rs:622 |
| 1062 | `/// display the rule name when this field is absent.` | delete | Rule description fallback | crates/jit/src/declarations/rules.rs:622 |
| 1074 | ``/// The `assert` table with every possible kind optional, so we can enforce the`` | delete | Exactly one assertion kind | crates/jit/src/declarations/rules.rs:73 |
| 1075 | `/// exactly-one and shorthand-XOR-file guards ourselves.` | delete | Exactly one assertion kind | crates/jit/src/declarations/rules.rs:73 |
| 1109 | ``/// The `gate-recency` assert payload: a max age plus an optional gate filter.`` | delete | Gate recency age requirements | crates/jit/src/declarations/rules.rs:816 |
| 1110 | `///` | delete | Gate recency age requirements | crates/jit/src/declarations/rules.rs:816 |
| 1111 | ``/// Exactly one of `max-age-days` / `max-age-hours` MUST be set; both-or-neither`` | delete | Gate recency age requirements | crates/jit/src/declarations/rules.rs:816 |
| 1112 | ``/// is a config error (caught in [`RawGateRecency::into_assertion`]).`` | delete | Gate recency age requirements | crates/jit/src/declarations/rules.rs:816 |
| 1113 | ``/// `deny_unknown_fields` rejects a stray key so a typo surfaces at load.`` | delete | Repeats the adjacent declaration or code | restates |
| 1126 | ``/// Lower into an [`Assertion::GateRecency`], normalizing the age to whole`` | keep | contract |  |
| 1127 | `/// hours and rejecting a missing/ambiguous/zero age at load.` | keep | contract |  |
| 1159 | ``// The evaluator compares against `chrono` hour counts, which are i64.`` | keep | rationale |  |
| 1160 | `// Reject ages beyond that range at load so the comparison can never` | keep | rationale |  |
| 1161 | `// wrap a huge-but-parseable age into a negative threshold.` | keep | rationale |  |
| 1175 | ``/// The `type-hierarchy` assert payload: a single `kind` discriminator selecting`` | delete | Repeats the adjacent declaration or code | restates |
| 1176 | ``/// one of the two built-in hierarchy warnings. `deny_unknown_fields` rejects an`` | delete | Repeats the adjacent declaration or code | restates |
| 1177 | `/// stray key so a typo surfaces as a parse error.` | delete | Repeats the adjacent declaration or code | restates |
| 1184 | ``/// The `criteria-label-match` assert payload: compares a label namespace's`` | delete | Criteria label declaration scope | crates/jit/src/declarations/rules.rs:421 |
| 1185 | `/// values against criterion ids extracted from a configured section (CC-3).` | delete | Criteria label declaration scope | crates/jit/src/declarations/rules.rs:421 |
| 1186 | ``/// `deny_unknown_fields` rejects stray keys so a typo surfaces at load.`` | delete | Repeats the adjacent declaration or code | restates |
| 1190 | `/// Label namespace whose values are checked against criterion ids. Required.` | delete | Namespace is required and nonempty | crates/jit/src/declarations/rules.rs:1301 |
| 1192 | ``/// Projection slug of the criteria section. Optional; default `success_criteria`` | delete | Resolved criteria section | crates/jit/src/declarations/rules.rs:1310 |
| 1195 | `/// Marker prefix; only items starting with it contribute ids. Optional.` | delete | Criterion marker filtering | crates/jit/src/validation/graph.rs:699 |
| 1198 | `/// Regex extracting the criterion id from an item. Optional; default pattern.` | delete | Criterion ID pattern default | crates/jit/src/declarations/rules.rs:909 |
| 1203 | ``/// The `criteria-to-check` assert payload. `check-namespace` is required, and`` | delete | Repeats the adjacent declaration or code | restates |
| 1204 | ``/// `deny_unknown_fields` rejects unsupported configuration with rule context.`` | delete | Repeats the adjacent declaration or code | restates |
| 1219 | ``/// Lower into an [`Assertion::CriteriaToCheck`], applying defaults.`` | delete | Repeats the adjacent declaration or code | restates |
| 1232 | ``/// Compile an authored `id-pattern`, or the default when absent.`` | delete | Repeats the adjacent declaration or code | restates |
| 1242 | ``/// The `label-uniqueness` assert payload.`` | delete | Repeats the adjacent declaration or code | restates |
| 1243 | `///` | delete | Unused documentation separator | restates |
| 1244 | ``/// `namespace` names the label namespace whose values must be unique across all`` | delete | Uniqueness selector and scope | crates/jit/src/validation/graph.rs:424 |
| 1245 | ``/// matching issues. `scope` must name a [`LabelUniquenessScope`].`` | delete | Uniqueness selector and scope | crates/jit/src/validation/graph.rs:424 |
| 1283 | ``/// The `label-coverage` payload, lowered at load after kind expansion.`` | delete | Coverage kind expansion | crates/jit/src/declarations/rules.rs:966 |
| 1295 | ``/// An `[item_kinds]` name standing in for the inline criteria triple.`` | keep | contract |  |
| 1359 | ``/// The `label-reference` assert payload, lowered by`` | delete | Repeats the adjacent declaration or code | restates |
| 1360 | ``/// [`RawLabelReference::into_assertion`].`` | delete | Repeats the adjacent declaration or code | restates |
| 1370 | ``/// Lower into an [`Assertion::LabelReference`], rejecting an unknown scope.`` | delete | Repeats the adjacent declaration or code | restates |
| 1393 | ``/// The `dependency-shape` assert payload, lowered by`` | delete | Repeats the adjacent declaration or code | restates |
| 1394 | ``/// [`RawDependencyShape::into_assertion`].`` | delete | Repeats the adjacent declaration or code | restates |
| 1404 | ``/// Lower into an [`Assertion::DependencyShape`], rejecting an unknown mode`` | delete | Repeats the adjacent declaration or code | restates |
| 1405 | `/// or an invalid state token in the target.` | delete | Repeats the adjacent declaration or code | restates |
| 1430 | ``/// Check a graph-assertion payload against its raw struct `T`, so an unknown or`` | keep | contract |  |
| 1431 | `/// missing key, or a mistyped value, fails the load naming the key.` | keep | contract |  |
| 1451 | ``// A rule's name is its addressable self-id (`@/rule/<name>`); colon is`` | keep | evidence |  |
| 1452 | `// reserved for the label namespace:value separator, so a colon-bearing` | keep | rationale |  |
| 1453 | `// name would mint an unaddressable label value. Reject at load time` | keep | rationale (Removed sentence narrates the following guard) | restates |
| 1454 | `// rather than let it silently produce a broken address.` | delete | Repeats the adjacent declaration or code | restates |
| 1458 | ``// Validate the `when` state predicate at load so a typo'd state (which`` | delete | Config-load validation rationale | crates/jit/src/declarations/rules.rs:88 |
| 1459 | `// would otherwise silently never match any issue) is rejected with an` | delete | Config-load validation rationale | crates/jit/src/declarations/rules.rs:88 |
| 1460 | `// error naming the rule and the valid tokens.` | delete | Config-load validation rationale | crates/jit/src/declarations/rules.rs:88 |
| 1464 | ``// A default-origin rule's `schemas/default-*.json` file is a rebuildable`` | keep | rationale |  |
| 1465 | `` // PROJECTION, not the authority: `reconcile_default_rules_with_config` `` | keep | rationale |  |
| 1466 | `// re-derives its assertion from config at load. So a MISSING or MALFORMED` | keep | rationale |  |
| 1467 | `// projection must not fail the load — fall back to a placeholder the` | keep | rationale |  |
| 1468 | `// reconciliation replaces, keeping the projection out of the validation` | keep | rationale |  |
| 1469 | `// path for default rules. Custom rules use strict file-read semantics;` | keep | rationale |  |
| 1470 | ``// only a `default`-origin rule's schema read/parse failure is tolerated,`` | keep | rationale |  |
| 1471 | `// and only that failure class (a bad reference still errors).` | keep | rationale |  |
| 1490 | ``// A `checker-command` runs during validation and gate checks, never on`` | delete | Stale execution claim and repeated enforce guard | crates/jit/src/validation/local.rs:256 |
| 1491 | ``// the write path, so `enforce` cannot make it block writes. Reject`` | delete | Stale execution claim and repeated enforce guard | crates/jit/src/validation/local.rs:256 |
| 1492 | ``// `enforce = true` at load time so the declaration is explicit.`` | delete | Stale execution claim and repeated enforce guard | crates/jit/src/validation/local.rs:256 |
| 1520 | `// Collect which kinds were provided, partitioned into shorthand vs raw.` | delete | Repeats the adjacent declaration or code | restates |
| 1536 | `// Shorthand XOR file-schema: combining them in one rule is a config` | delete | Shorthand and file assertions are exclusive | crates/jit/src/declarations/rules.rs:73 |
| 1537 | `// error.` | delete | Shorthand and file assertions are exclusive | crates/jit/src/declarations/rules.rs:73 |
| 1548 | `// Count the total number of kinds so we can require exactly one.` | delete | Repeats the adjacent declaration or code | restates |
| 1585 | `// Exactly one kind is present; build it.` | delete | Repeats the adjacent declaration or code | restates |
| 1649 | ``// `namespace` is required. An empty namespace would match all labels,`` | delete | Stale all-label rationale and a repeated guard | crates/jit/src/declarations/rules.rs:1301 |
| 1650 | `// which is nonsensical, so reject it explicitly.` | delete | Stale all-label rationale and a repeated guard | crates/jit/src/declarations/rules.rs:1301 |
| 1672 | ``// Scope is required, not defaulted; `all` is the only value.`` | delete | Required uniqueness scope | crates/jit/src/declarations/rules.rs:447 |
| 1684 | `// Unreachable: total == 1 guarantees one branch above matched.` | keep | invariant |  |
| 1692 | ``/// Validate that a `json-schema` reference names a safe file under `schemas/`.`` | delete | Repeats the adjacent declaration or code | restates |
| 1693 | `///` | delete | Unused documentation separator | restates |
| 1694 | ``/// The shared path constructor enforces the `schemas/<name>.json` shape and`` | keep | contract |  |
| 1695 | `/// confines the reference to one file-name component.` | keep | contract |  |
| 1707 | ``/// The stand-in assertion for a default-origin rule whose `schemas/default-*.js`` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1708 | `/// projection is missing or malformed.` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1709 | `///` | delete | Unused documentation separator | restates |
| 1710 | ``/// A permissive JSON Schema (`{}` matches anything) carrying the declared file`` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1711 | ``/// identity for diagnostics. [`reconcile_default_rules_with_config`](crate::rep`` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1712 | `/// replaces it with the config-derived assertion at load, so the rebuildable` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1713 | `/// projection is never load-bearing for a default rule's validation and this` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1714 | `/// placeholder is not evaluated once reconciliation has run.` | delete | Default schema placeholder rationale | crates/jit/src/declarations/rules.rs:1124 |
| 1724 | `/// Parse injected JSON Schema bytes without consulting ambient state.` | delete | Schema parsing uses supplied bytes | crates/jit/src/declarations/rules.rs:360 |
| 1766 | `// --- Selector matching -------------------------------------------------` | delete | Section banner | restates |
| 1819 | ``// A single-string `state` deserializes into a one-element predicate that`` | delete | Repeats the test, fixture, or assertion | restates |
| 1820 | `// matches only the named state.` | delete | Repeats the test, fixture, or assertion | restates |
| 1835 | ``// A list `state` matches an issue in any listed state and nothing else.`` | delete | Repeats the test, fixture, or assertion | restates |
| 1850 | `// Not a member of the list.` | delete | Repeats the test, fixture, or assertion | restates |
| 1857 | `// The state predicate AND-combines with the type selector.` | delete | Repeats the test, fixture, or assertion | restates |
| 1869 | `// type + state both match.` | delete | Repeats the test, fixture, or assertion | restates |
| 1871 | `// state matches but type does not.` | delete | Repeats the test, fixture, or assertion | restates |
| 1873 | `// type matches but state does not.` | delete | Repeats the test, fixture, or assertion | restates |
| 1879 | `// An unknown state token in either accepted input form is rejected at` | delete | Repeats the test, fixture, or assertion | restates |
| 1880 | `// config load with an error naming the rule, bad value, and valid set.` | delete | Repeats the test, fixture, or assertion | restates |
| 1909 | `// The valid list names every legal token.` | delete | Repeats the test, fixture, or assertion | restates |
| 1924 | ``// `when = { state = [] }` deserializes to a predicate with no tokens.`` | delete | Empty state predicate rationale | crates/jit/src/declarations/rules.rs:331 |
| 1925 | `// It must be rejected at load because it silently never matches any issue.` | delete | Empty state predicate rationale | crates/jit/src/declarations/rules.rs:331 |
| 1936 | `// The sentinel value must make the problem explicit.` | delete | Repeats the test, fixture, or assertion | restates |
| 1941 | `// The valid list must name every legal token.` | delete | Repeats the test, fixture, or assertion | restates |
| 1955 | `// The pre-parsed set membership must agree with the authored tokens for` | delete | Repeats the test, fixture, or assertion | restates |
| 1956 | `// every lifecycle state.` | delete | Repeats the test, fixture, or assertion | restates |
| 1988 | `// Both dimensions satisfied.` | delete | Repeats the test, fixture, or assertion | restates |
| 1990 | `// Type matches but state does not.` | delete | Repeats the test, fixture, or assertion | restates |
| 1992 | `// State matches but type does not.` | delete | Repeats the test, fixture, or assertion | restates |
| 2021 | `// epic-rule (type) and ready-rule (state) both match; task-rule does not.` | delete | Repeats the test, fixture, or assertion | restates |
| 2025 | `// --- Loader: severity / enforce defaults -------------------------------` | delete | Section banner | restates |
| 2085 | `// --- Guards ------------------------------------------------------------` | delete | Section banner | restates |
| 2107 | ``// A checker-command cannot block a write, so `enforce = true` is invalid.`` | delete | Checker-command enforcement guard | crates/jit/src/validation/local.rs:258 |
| 2130 | `// The same rule with enforce = false (the only valid form) must load.` | delete | Repeats the test, fixture, or assertion | restates |
| 2179 | `// An inline schema TABLE under json-schema must NOT deserialize as a` | delete | File-only raw schema | crates/jit/src/repository_state/rule_serialize.rs:20 |
| 2180 | `// schema; json-schema only accepts a string file reference, so an inline` | delete | File-only raw schema | crates/jit/src/repository_state/rule_serialize.rs:20 |
| 2181 | `// object is a parse error (raw JSON Schema may live only in files).` | delete | File-only raw schema | crates/jit/src/repository_state/rule_serialize.rs:20 |
| 2193 | `// Two rules sharing a name violate the documented uniqueness invariant` | delete | Finding attribution invariant | crates/jit/src/declarations/rules.rs:108 |
| 2194 | `// that keeps finding attribution unambiguous. The loader rejects them` | delete | Finding attribution invariant | crates/jit/src/declarations/rules.rs:108 |
| 2195 | `// even when their schemas differ.` | delete | Repeats the test, fixture, or assertion | restates |
| 2214 | ``// A rule authoring an `origin` string carries it through parsing; a rule`` | delete | Origin preservation and absent value | crates/jit/src/declarations/rules.rs:617 |
| 2215 | ``// that omits `origin` gets `None` (a plain repo-authored rule), not an`` | delete | Origin preservation and absent value | crates/jit/src/declarations/rules.rs:617 |
| 2216 | `// empty string.` | delete | Origin preservation and absent value | crates/jit/src/declarations/rules.rs:617 |
| 2234 | `// Colons separate label namespaces from values and are reserved in rule` | delete | Rule addresses and colons | crates/jit/src/declarations/rules.rs:1115 |
| 2235 | ``// names, which are addressable as `@/rule/<name>`.`` | delete | Rule addresses and colons | crates/jit/src/declarations/rules.rs:1115 |
| 2248 | `// --- type-hierarchy assert kind ----------------------------------------` | delete | Section banner | restates |
| 2303 | ``// `deny_unknown_fields` on RawTypeHierarchy catches a stray key.`` | delete | Repeats the test, fixture, or assertion | restates |
| 2313 | `// --- gate-recency assert kind ------------------------------------------` | delete | Section banner | restates |
| 2353 | ``// `gates` defaults to empty (= all of the issue's gates_required).`` | delete | Default gate selection | crates/jit/src/validation/graph.rs:950 |
| 2418 | `` // A huge-but-parseable age must be rejected at load: a `max-age-days` `` | delete | Overflow rationale | crates/jit/src/declarations/rules.rs:849 |
| 2419 | `// whose hour normalization exceeds i64::MAX would otherwise wrap into a` | delete | Overflow rationale | crates/jit/src/declarations/rules.rs:849 |
| 2420 | `// negative threshold in the evaluator (which compares chrono's i64 hour` | delete | Overflow rationale | crates/jit/src/declarations/rules.rs:849 |
| 2421 | `// counts) and report every fresh result as stale. TOML integers are` | keep | rationale (Removed sentence repeats the overflow rationale) | crates/jit/src/declarations/rules.rs:849 |
| 2422 | `// i64, so the days form is the only way such an age can parse.` | keep | rationale |  |
| 2448 | `// --- criteria-label-match assert kind ------------------------------------` | delete | Section banner | restates |
| 2452 | ``// The only required field is `namespace`; all others are optional.`` | delete | Repeats the test, fixture, or assertion | restates |
| 2470 | `assert_eq!(criteria_section, "success_criteria"); // default` | delete | Repeats the adjacent assertion | restates |
| 2523 | ``// `deny_unknown_fields` on RawCriteriaLabelMatch rejects stray keys.`` | delete | Repeats the test, fixture, or assertion | restates |
| 2597 | `// --- File-schema loading -----------------------------------------------` | delete | Section banner | restates |
| 2655 | ``// A default-origin rule whose `schemas/default-*.json` projection is ABSENT`` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2656 | `// must still load (the projection is not the authority): the assertion` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2657 | `// becomes a placeholder that reconciliation replaces from config.` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2676 | `// A default-origin rule whose projection is present but MALFORMED likewise` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2677 | `// falls back rather than failing the load.` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2713 | `// Tolerance is scoped to a read/parse failure: a default rule with an` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2714 | ``// UNSAFE reference (outside `schemas/`) is still rejected, not placeheld.`` | delete | Default schema fallback boundary | crates/jit/src/declarations/rules.rs:1124 |
| 2728 | `// --- Schema reference safety -------------------------------------------` | delete | Section banner | restates |
| 2808 | `// --- Regex round-trip (TOML literal string -> serde_json) --------------` | delete | Section banner | restates |
| 2812 | `// Descriptions are optional; consumers can use the rule name when one is` | delete | Rule description fallback | crates/jit/src/declarations/rules.rs:622 |
| 2813 | `// absent.` | delete | Rule description fallback | crates/jit/src/declarations/rules.rs:622 |
| 2830 | `// Name fallback: a consumer reads description-or-name for each rule.` | delete | Rule description fallback | crates/jit/src/declarations/rules.rs:622 |
| 2841 | `// A regex-bearing shorthand authored as a TOML literal string ('...')` | delete | Regex serialization | crates/jit/src/declarations/rules.rs:396 |
| 2842 | `// must round-trip through serde_json intact, including backslashes.` | delete | Regex serialization | crates/jit/src/declarations/rules.rs:396 |
| 2859 | `// Round-trip through serde_json: the regex survives JSON encode/decode.` | delete | Repeats the test, fixture, or assertion | restates |
| 2868 | `// Backslash-heavy regex authored as a TOML literal string survives the` | delete | Regex serialization | crates/jit/src/declarations/rules.rs:396 |
| 2869 | `// transcode to serde_json without mangling.` | delete | Regex serialization | crates/jit/src/declarations/rules.rs:396 |
| 2906 | `// scope is required for label-uniqueness.` | delete | Required uniqueness scope | crates/jit/src/declarations/rules.rs:447 |
| 2913 | `// Missing required field "scope" is a TOML parse error (deny_unknown_fields` | delete | Repeats the test, fixture, or assertion | restates |
| 2914 | `// does not apply here, but the missing field surfaces via serde).` | delete | Repeats deserialization behavior and misstates the attribute | restates |
| 2923 | `// scope = "linked" is explicitly not supported for this kind.` | delete | Required uniqueness scope | crates/jit/src/declarations/rules.rs:447 |
| 2976 | `// --- label-coverage kind expansion ------------------------------------` | delete | Section banner | restates |
| 2978 | `/// Build explicit captured configuration declaring a custom kind for` | delete | Repeats the test, fixture, or assertion | restates |
| 2979 | ``/// `kind =` expansion.`` | delete | Repeats the test, fixture, or assertion | restates |
| 3001 | `/// Extract the resolved coverage configuration.` | delete | Repeats the test, fixture, or assertion | restates |
| 3011 | ``// A `kind = "custom-requirement"` rule lowers to the configuration an`` | delete | Repeats the test, fixture, or assertion | restates |
| 3012 | ``// equivalent inline `(section, marker, id-pattern)` rule carries.`` | delete | Repeats the test, fixture, or assertion | restates |
| 3029 | `// Kind sugar and inline criteria have identical effective configuration.` | delete | Repeats the test, fixture, or assertion | restates |
| 3033 | ``/// Assert that loading `rule_toml` fails with an error whose message names`` | delete | Repeats the test, fixture, or assertion | restates |
| 3034 | ``/// `key`.`` | delete | Repeats the test, fixture, or assertion | restates |
| 3058 | ``// `kind` and the inline triple are alternative criteria sources.`` | delete | Alternative criteria source | crates/jit/src/declarations/rules.rs:966 |
| 3072 | ``// The constraint: an undeclared `kind` used as the sole triple source is a`` | delete | Repeats the test, fixture, or assertion | restates |
| 3073 | ``// typed config error. The registry declares `custom-requirement` completely (so`` | delete | Repeats the test, fixture, or assertion | restates |
| 3074 | ``// loads), but `decision` is absent.`` | delete | Repeats the test, fixture, or assertion | restates |
| 3123 | ``// A non-string `kind` used as the SOLE triple source cannot be resolved.`` | delete | Repeats the test, fixture, or assertion | restates |
| 3194 | `// --- unknown keys and aliases ------------------------------------------` | delete | Section banner | restates |

## Part B

The intake `git diff -U0 c99fc88ee -- crates/jit/src/declarations/rules.rs` was empty.

| old line | text (first 80 chars) | verdict |
| ---: | --- | --- |

## Edits

Line numbers refer to `c99fc88ee`.

```text
deleted L2
deleted L3
deleted L4
deleted L5
deleted L6
deleted L7
deleted L8
deleted L9
deleted L10
deleted L11
deleted L12
deleted L13
deleted L14
deleted L15
deleted L16
deleted L17
deleted L18
deleted L19
deleted L20
deleted L21
deleted L38
deleted L41
deleted L44
deleted L48
deleted L52
deleted L56
deleted L59
deleted L61
deleted L69
deleted L72
deleted L74
deleted L76
deleted L80
deleted L83
deleted L85
deleted L87
deleted L91
deleted L94
deleted L96
deleted L103
deleted L105
deleted L109
deleted L112
deleted L120
deleted L122
deleted L126
deleted L127
deleted L128
deleted L131
deleted L133
deleted L135
deleted L139
deleted L140 (sentence text only)
deleted L147
deleted L149
deleted L151
deleted L155
deleted L156
deleted L157
deleted L158
deleted L164
deleted L168 (sentence text only)
deleted L170 (sentence text only)
deleted L171
deleted L172
deleted L175
deleted L179
deleted L185
deleted L227
deleted L228
deleted L229 (sentence text only)
deleted L230
deleted L231
deleted L241
deleted L242
deleted L243
deleted L244
deleted L247
deleted L253
deleted L254
deleted L255 (sentence text only)
deleted L265
deleted L266
deleted L267
deleted L268
deleted L269
deleted L270
deleted L271 (sentence text only)
deleted L348
deleted L353
deleted L354
deleted L362
deleted L363
deleted L364
deleted L365
deleted L366
deleted L367
deleted L368
deleted L369
deleted L370
deleted L371
deleted L375
deleted L376
deleted L378
deleted L379
deleted L380
deleted L384
deleted L385
deleted L386
deleted L405
deleted L406
deleted L415
deleted L420
deleted L434
deleted L435
deleted L436
deleted L437
deleted L442
deleted L443
deleted L444
deleted L473
deleted L474
deleted L481
deleted L482
deleted L489
deleted L493
deleted L496
deleted L504
deleted L505
deleted L506
deleted L507
deleted L508
deleted L511
deleted L512
deleted L514
deleted L516
deleted L518
deleted L521
deleted L522
deleted L524
deleted L527
deleted L528
deleted L530
deleted L533
deleted L534 (sentence text only)
deleted L536
deleted L538
deleted L541
deleted L542
deleted L544
deleted L546
deleted L548
deleted L551
deleted L553
deleted L556
deleted L558
deleted L561
deleted L562
deleted L563
deleted L564
deleted L565
deleted L570
deleted L571
deleted L574
deleted L575
deleted L576
deleted L577
deleted L578
deleted L579
deleted L580
deleted L581
deleted L583
deleted L586
deleted L587 (sentence text only)
deleted L589
deleted L590
deleted L591
deleted L592
deleted L593
deleted L595
deleted L597
deleted L598
deleted L600
deleted L601
deleted L602
deleted L604
deleted L605
deleted L608
deleted L609
deleted L610
deleted L611
deleted L612
deleted L613
deleted L614
deleted L615
deleted L625
deleted L626
deleted L628
deleted L629
deleted L631
deleted L632
deleted L634
deleted L635
deleted L638
deleted L639
deleted L640
deleted L641
deleted L646
deleted L647
deleted L648
deleted L649
deleted L650 (sentence text only)
deleted L651
deleted L652
deleted L654
deleted L655
deleted L661
deleted L662
deleted L663
deleted L664
deleted L665
deleted L668
deleted L670
deleted L675
deleted L678
deleted L680
deleted L685
deleted L687
deleted L689
deleted L691 (sentence text only)
deleted L693
deleted L698
deleted L705
deleted L712
deleted L719
deleted L726
deleted L729
deleted L732
deleted L734
deleted L739
deleted L740
deleted L741
deleted L742
deleted L745
deleted L747
deleted L755
deleted L756
deleted L762
deleted L763
deleted L764
deleted L765
deleted L768
deleted L773
deleted L774
deleted L779
deleted L784
deleted L785
deleted L792
deleted L793
deleted L796
deleted L799
deleted L805
deleted L811
deleted L812
deleted L818
deleted L819
deleted L822
deleted L828
deleted L829
deleted L830
deleted L831
deleted L866
deleted L867
deleted L869
deleted L871
deleted L872
deleted L873
deleted L879
deleted L880
deleted L881
deleted L882
deleted L883
deleted L886
deleted L889
deleted L890
deleted L891
deleted L902 (sentence text only)
deleted L904
deleted L906
deleted L910
deleted L912
deleted L916
deleted L924
deleted L938
deleted L945
deleted L946
deleted L947
deleted L948
deleted L961
deleted L979
deleted L994
deleted L995
deleted L996
deleted L997
deleted L998
deleted L1040
deleted L1041
deleted L1042
deleted L1044
deleted L1052
deleted L1057
deleted L1058
deleted L1061
deleted L1062
deleted L1074
deleted L1075
deleted L1109
deleted L1110
deleted L1111
deleted L1112
deleted L1113
deleted L1175
deleted L1176
deleted L1177
deleted L1184
deleted L1185
deleted L1186
deleted L1190
deleted L1192
deleted L1195
deleted L1198
deleted L1203
deleted L1204
deleted L1219
deleted L1232
deleted L1242
deleted L1243
deleted L1244
deleted L1245
deleted L1283
deleted L1359
deleted L1360
deleted L1370
deleted L1393
deleted L1394
deleted L1404
deleted L1405
deleted L1453 (sentence text only)
deleted L1454
deleted L1458
deleted L1459
deleted L1460
deleted L1490
deleted L1491
deleted L1492
deleted L1520
deleted L1536
deleted L1537
deleted L1548
deleted L1585
deleted L1649
deleted L1650
deleted L1672
deleted L1692
deleted L1693
deleted L1707
deleted L1708
deleted L1709
deleted L1710
deleted L1711
deleted L1712
deleted L1713
deleted L1714
deleted L1724
deleted L1766
deleted L1819
deleted L1820
deleted L1835
deleted L1850
deleted L1857
deleted L1869
deleted L1871
deleted L1873
deleted L1879
deleted L1880
deleted L1909
deleted L1924
deleted L1925
deleted L1936
deleted L1941
deleted L1955
deleted L1956
deleted L1988
deleted L1990
deleted L1992
deleted L2021
deleted L2025
deleted L2085
deleted L2107
deleted L2130
deleted L2179
deleted L2180
deleted L2181
deleted L2193
deleted L2194
deleted L2195
deleted L2214
deleted L2215
deleted L2216
deleted L2234
deleted L2235
deleted L2248
deleted L2303
deleted L2313
deleted L2353
deleted L2418
deleted L2419
deleted L2420
deleted L2421 (sentence text only)
deleted L2448
deleted L2452
deleted L2470 (trailing comment)
deleted L2523
deleted L2597
deleted L2655
deleted L2656
deleted L2657
deleted L2676
deleted L2677
deleted L2713
deleted L2714
deleted L2728
deleted L2808
deleted L2812
deleted L2813
deleted L2830
deleted L2841
deleted L2842
deleted L2859
deleted L2868
deleted L2869
deleted L2906
deleted L2913
deleted L2914
deleted L2923
deleted L2976
deleted L2978
deleted L2979
deleted L3001
deleted L3011
deleted L3012
deleted L3029
deleted L3033
deleted L3034
deleted L3058
deleted L3072
deleted L3073
deleted L3074
deleted L3123
deleted L3194
kept: 143, deleted: 447, restored: 0
```

The retained count includes 13 comment lines with sentence text removed. The final diff passed `git diff --check`. The non-comment bytes, protected `Severity` and `RuleScope` blocks, and distinct address and criterion references match the start commit.


## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 516 | Minimum number of matching labels (inclusive). | Specifies that reaching the minimum count satisfies the bound; the remaining docs mention min/max counts but not the equality boundary. | `Assertion::RequireLabel::min` |
| 518 | Maximum number of matching labels (inclusive). | Specifies that reaching the maximum count satisfies the bound; the remaining docs mention min/max counts but not the equality boundary. | `Assertion::RequireLabel::max` |
| 597 | Projection slug of the section holding criteria (optional; defaults to `"success_criteria"`). | Defines the section used when this assertion omits `criteria-section`; that default is not stated for this assertion elsewhere. | `Assertion::CriteriaLabelMatch::criteria_section` |
| 604 | Extracts the criterion id from an item's text. Optional; defaults to [`DEFAULT_CRITERION_ID_PATTERN`]. | Defines the pattern used when this assertion omits `id-pattern`; the remaining default descriptions apply to other assertion kinds. | `Assertion::CriteriaLabelMatch::id_pattern` |
| 779 | The authored mode, or [`DependencyShapeMode::Must`] when none was authored. | Defines the behavior when `mode` is omitted; the remaining docs describe `must` and `should` but not the default. | `DependencyShapeConfig::mode` |
| 784 | Whether a transitive dependency satisfies the rule; a direct dependency is required when none was authored. | Defines that omitting `transitive` requires a direct edge; the remaining docs describe direct and transitive matching but not the default. | `DependencyShapeConfig::is_transitive` |
| 1650 | An empty namespace would match all labels, which is nonsensical, so reject it explicitly. | Gives the reason for rejecting an empty namespace; the remaining error text states only that it must be non-empty. | `RawAssert::into_assertion` (`criteria-label-match` namespace validation) |

LOST: 7

## Verbatim restorations applied

restored at L387  
restored at L389  
restored at L427  
restored at L431  
restored at L541  
restored at L546  
restored at L1310  
restored: 7
