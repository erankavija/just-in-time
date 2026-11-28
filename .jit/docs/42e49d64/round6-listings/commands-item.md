# crates/jit/src/commands/item.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited item.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-item/crates/jit/src/commands/item.rs`). Part A uses pre-edit worktree line numbers. Homes use final line numbers. I treated address patterns and fixture IDs as examples and verified that every JIT short-ID citation from `c99fc88ee` remains.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! Addressable-item query operations (`jit item list/show/search/resolve`).` | keep | orientation | — |
| 21 | ``/// Result of a `jit item list` / `search` query: the matched addressable items,`` | delete | restates result type | restates |
| 22 | `/// in (issue, section, item) order.` | delete | ordering is stated at its owners | `item.rs:142`, `domain/item.rs:1161` |
| 25 | ``/// Result of a `jit item show` / `resolve` query for one qualified id.`` | keep | excluded | — |
| 26 | `///` | keep | excluded | — |
| 27 | ``/// `issue_full_id` / `issue_title` are populated only for an issue-scoped item;`` | keep | excluded | — |
| 28 | ``/// for a project-scoped item (`@/<kind>/<self-id>`) both are `None`, since no s`` | keep | excluded | — |
| 29 | `/// issue owns it (REQ-01).` | keep | excluded | — |
| 32 | `/// The resolved addressable item.` | keep | excluded | — |
| 34 | ``/// Full id of the owning issue, or `None` for a project-scoped item.`` | keep | excluded | — |
| 36 | ``/// Title of the owning issue, or `None` for a project-scoped item.`` | keep | excluded | — |
| 63 | `/// Capture the declarations and every project kind's source` | keep | contract | — |
| 64 | ``/// ([`project_source`]) in one snapshot. A declaration that does not parse,`` | keep | contract | — |
| 65 | `/// or a source path outside the repository, is reported as an invalid` | keep | contract | — |
| 66 | `/// argument.` | keep | contract | — |
| 107 | `/// Canonicalize a kind name or config-declared alias to the registry name it` | keep | contract | — |
| 108 | ``/// addresses ([`resolve_kind_alias`]), or return the input verbatim when it`` | keep | contract | — |
| 109 | `/// matches no configured kind.` | keep | contract | — |
| 115 | `/// Project-scope kinds read a config-declared file, not issue descriptions, so` | keep | rationale | — |
| 116 | `/// indexing an issue must apply only issue-scope kinds — otherwise a project` | keep | rationale | — |
| 117 | `/// kind's id-pattern could spuriously match an issue line and collide with an` | keep | rationale | — |
| 118 | `/// issue-scope self-id.` | keep | rationale | — |
| 163 | ``/// Search addressable items whose self-id or text contains `query` `` | keep | contract | — |
| 164 | `/// (case-insensitive), optionally narrowed to one kind.` | keep | contract | — |
| 165 | `///` | keep | contract paragraph break | — |
| 166 | ``/// An empty `query` matches every item, so the `kind_filter` can be used`` | keep | contract | — |
| 167 | `/// alone.` | keep | contract | — |
| 201 | ``/// Index the project-scope (`@`) addressable items, routing each kind by its`` | delete | repeats shared projection routing | `domain/item.rs:1281` |
| 202 | ``/// `source-of-truth` so both authoring substrates surface through one path.`` | delete | repeats shared projection routing | `domain/item.rs:1281` |
| 226 | ``// `project_source` names a registry only through its descriptor.`` | keep | rationale for the empty arm | — |
| 242 | `/// Resolve an item address to its addressable item, filtering by kind AND` | delete | repeats resolution and matching rules | `item.rs:252` |
| 243 | `/// self-id (REQ-01, REQ-02).` | delete | continuation of repeated rule | `item.rs:252` |
| 244 | `///` | delete | separator for deleted paragraph | restates |
| 245 | ``/// Every minted qualified id (`@/<kind>/<self-id>`) for project scope,`` | keep | contract | — |
| 246 | ``/// `@/issue/<short-id>/<kind>/<self-id>` for issue scope) is itself an explicit`` | keep | contract | — |
| 247 | ``/// kind-segmented address, so `jit item show` round-trips every id `jit item`` | keep | contract | — |
| 248 | ``/// list` prints. A kindless `@/<self-id>` input is not a valid address: it is a`` | keep | round-trip contract. Deleted repeated parser sentence | `domain/item.rs:304`, `item.rs:565` |
| 249 | ``/// clear parse error from [`parse_kind_segmented_address`], never a self-id-onl`` | delete | repeats malformed-address rule | `domain/item.rs:304`, `item.rs:565` |
| 250 | `/// match.` | delete | continuation of repeated malformed-address rule | `domain/item.rs:304`, `item.rs:565` |
| 251 | `///` | keep | contract paragraph break | — |
| 356 | `// Canonicalize the parsed kind segment: it may be a config-declared` | delete | repeats alias handling | `item.rs:105` |
| 357 | ``// alias (`@/inv/...`), which resolves to the registry name items`` | delete | repeats alias handling | `item.rs:105` |
| 358 | `// carry, so downstream kind-AND-self-id filtering matches. An` | delete | repeats matching and unknown-kind handling | `item.rs:105`, `item.rs:252` |
| 359 | `// unknown kind stays verbatim, giving a descriptive not-found.` | delete | repeats unknown-kind handling | `item.rs:105`, `item.rs:252` |
| 406 | ``/// `error` with its message extended by the repair hint for `qualified`,`` | keep | contract | — |
| 407 | `/// keeping its type and so its error code. A hint is the qualified ids of` | keep | contract | — |
| 408 | `/// indexed items, so every address it names resolves. An input` | keep | contract | — |
| 409 | ``/// [`repair_target`] does not recognize, or a hint that cannot be`` | keep | contract | — |
| 410 | ``/// computed, leaves `error` as it is.`` | keep | contract | — |
| 431 | ``/// The repair hint for `target`: the issue to show and the qualified ids of`` | delete | repeats hint contents | `item.rs:410`, `item.rs:491` |
| 432 | ``/// the indexed items it names, or [`NO_MATCHING_ITEM`].`` | delete | repeats hint contents and covered fallback | `item.rs:410`, `item.rs:1837` |
| 489 | `/// The hint for an issue named where an item address was expected: the` | keep | contract | — |
| 490 | `/// command that shows it and the qualified id of every item it declares.` | keep | contract | — |
| 515 | `/// A failed item-address input shape that a repair hint answers.` | delete | restates enum purpose and variant docs | restates |
| 517 | ``/// A value without `/`: an issue reference or a project item's self-id.`` | keep | contract | — |
| 519 | ``/// `@/issue/<issue-ref>`: an issue reference alone.`` | keep | contract | — |
| 521 | ``/// `@/issue/<issue-ref>/<self-id>`: an issue address without its kind.`` | keep | contract | — |
| 526 | ``/// `<kind>/<self-id>` whose first segment is a project kind or alias;`` | keep | contract | — |
| 527 | ``/// `kind` is the registry name.`` | keep | invariant | — |
| 564 | ``/// The failure to resolve `qualified`, typed by the caller error `error` is:`` | keep | contract | — |
| 565 | `/// a malformed address is an invalid argument, a refused issue prefix keeps` | keep | contract | — |
| 566 | `/// the code it reports on an issue command, and another project's address is` | keep | contract | — |
| 567 | ``/// not found. The message names `qualified` as written.`` | keep | error contract. Deleted restatement of message interpolation | restates |
| 969 | `// REQ-03 (task a1b6b3da): a named-project address naming a project OTHER` | keep | evidence | — |
| 970 | `// than the locally declared one is syntactically valid but not` | keep | evidence continuation | — |
| 971 | `// resolvable: the error names the unresolvable project and states` | keep | evidence continuation | — |
| 972 | `// resolution is local-only.` | keep | evidence continuation | — |
| 1324 | ``/// A single colon-free rule entry (`name`): a valid `.jit/rules.toml` row, sinc`` | keep | rationale for a complete rule fixture | — |
| 1325 | `/// declarations it reads.` | keep | rationale | — |
| 1337 | `// REQ-03 (cdc33a0f): the generic resolver returns a colon-free` | keep | evidence | — |
| 1338 | ``// rule id (e.g. `coverage-preview`) as a project-scope `rule` item via`` | keep | evidence continuation | — |
| 1339 | ``// the kind-segmented `@/rule/<self-id>` address (story 71ebd1e8 REQ-01),`` | keep | evidence | — |
| 1340 | `// mirroring the invariant kind's resolution path above but sourced from` | keep | evidence continuation | — |
| 1341 | ``// `.jit/rules.toml`'s `rules` table.`` | keep | evidence continuation | — |
| 1362 | ``/// Two valid `.jit/gates.toml` rows; the `gate` kind's toml projection reads`` | delete | restates fixture and descriptor | `.jit/config.toml:167` |
| 1363 | ``/// only `key` and `description`.`` | delete | repeats descriptor mapping | `.jit/config.toml:167` |
| 1417 | ``// REQ-02: `jit item show @/gate/<key>` resolves a configured gate's item,`` | delete | restates test name and outcome | restates |
| 1418 | `// whose text is that gate's description. Uses the kind-segmented address` | keep | evidence sentence. Deleted assertion restatement | restates |
| 1419 | `// (story 71ebd1e8 REQ-01).` | keep | evidence | — |
| 1455 | ``// Load-bearing cross-kind collision (jit:42898915): `coverage-preview` is`` | keep | evidence | — |
| 1456 | `// BOTH a rule and a gate. Per-(scope, kind) uniqueness` | keep | evidence sentence. Deleted duplicate derivation explanation | `domain/item.rs:1112` |
| 1457 | ``// (`domain::item::derive_scope_items`) keeps them distinct, and because the`` | delete | repeats uniqueness rule | `domain/item.rs:1112` |
| 1458 | `// kind is a segment of the minted id they derive DISTINCT qualified-id` | delete | repeats ID derivation rule | `domain/item.rs:1112` |
| 1459 | ``// strings (`@/rule/coverage-preview` vs `@/gate/coverage-preview`). Each`` | delete | repeats ID example and test outcome | `domain/item.rs:1056` |
| 1460 | `// kind-segmented address must resolve to its OWN item, never a silent` | delete | restates test outcome | restates |
| 1461 | ``// first-match or a spurious `DuplicateSelfId`.`` | delete | restates test outcome | restates |

## Part B

Includes the removed comment lines from the incoming baseline diff and the additional original lines cut during this audit. Paths in the home verdicts are relative to `crates/jit/src/` unless shown otherwise.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | `//!` | restates |
| 3 | ``//! These commands surface the pure [`item`](crate::domain::item) model across t`` | home `domain/item.rs:1150` |
| 4 | ``//! whole repository: they read the `[item_kinds]` registry from config, index`` | home `domain/item.rs:1556` |
| 5 | `//! every issue's description through the storage boundary, and return derived` | home `domain/item.rs:1152`; repository-wide enumeration at `item.rs:142` |
| 6 | ``//! qualified ids. All projection logic lives in `domain/item.rs`; this module`` | home `domain/item.rs:1152` |
| 7 | `//! only orchestrates config + storage + the pure index (the layer boundary in` | home `AGENTS.md:31` |
| 8 | `//! AGENTS.md "Separation of Concerns").` | home `AGENTS.md:26` |
| 21 | ``/// Collection key of [`ItemListResult`].`` | restates |
| 29 | ``/// Result of a `jit item list` / `search` query: the matched addressable items,`` | restates |
| 30 | `/// in (issue, section, item) order.` | home `item.rs:142`, `domain/item.rs:1161` |
| 48 | `/// An address classified for project or issue item lookup.` | restates |
| 50 | ``/// A project-scope address `@/<kind>/<self-id>` of an explicit kind.`` | home `domain/item.rs:290` |
| 58 | ``/// Addressable-item operations of a [`CommandExecutor`].`` | restates |
| 64 | `/// The addressable-item family.` | restates |
| 70 | `/// Captured repository declarations.` | restates |
| 73 | `/// One query's captured image: the declarations and the project-scope item` | home `item.rs:61` |
| 74 | `/// sources they name.` | home `item.rs:61` |
| 116 | ``/// Resolve the effective item kinds from the captured `[item_kinds]` registry.`` | restates |
| 117 | `///` | restates |
| 118 | ``/// The engine bakes in no kinds: with no `[item_kinds]` table the result is`` | home `domain/item.rs:1558` |
| 119 | ``/// empty (see [`resolve_item_kinds`]). A profile package or repository-authored`` | home `domain/item.rs:1559` |
| 120 | `/// config can supply the table.` | home `domain/item.rs:1559` |
| 133 | `///` | restates |
| 134 | ``/// Callers compare the result against the canonical [`AddressableItem::kind`],`` | home `domain/item.rs:1585` |
| 135 | ``/// so an alias (`inv`) resolves to the same items as the registry name`` | home `domain/item.rs:1583` |
| 136 | ``/// (`invariant`); an unresolved input stays as typed, so an unknown kind still`` | home `item.rs:105` |
| 137 | `/// yields an empty result / descriptive not-found rather than an error here.` | home `item.rs:124`, `item.rs:252` |
| 143 | `/// The issue-scope subset of the configured kinds.` | restates |
| 144 | `///` | restates |
| 156 | `/// Index every addressable item across the repository, optionally narrowed to` | restates |
| 157 | `/// one kind by NAME.` | restates |
| 158 | `///` | restates |
| 159 | `/// Reads every issue through storage and projects items via the pure` | home `domain/item.rs:1152`; enumeration at `item.rs:142` |
| 160 | ``/// [`index_items`]; the qualified ids are derived, nothing is persisted. A`` | home `domain/item.rs:1050` |
| 161 | ``/// `kind_filter` keeps only kinds whose name matches — a config-declared alias`` | home `domain/item.rs:1583` |
| 162 | ``/// is accepted and resolved to the registry name first ([`resolve_kind_alias`])`` | home `domain/item.rs:1583` |
| 163 | ``/// so `--kind inv` filters the same items as `--kind invariant`. An unknown`` | restore unknown-kind sentence. Alias clause at `domain/item.rs:1583` |
| 164 | `/// kind name yields an empty result (not an error) so callers can probe freely.` | restore |
| 168 | `// Resolve a kind alias in the filter to the canonical registry name so both` | home `item.rs:105` |
| 169 | `// the kind-set filter and the item filter compare against canonical names` | home `domain/item.rs:1583` |
| 170 | `// (items always carry the registry name). An unresolved filter is kept` | home `domain/item.rs:1585`, `item.rs:105` |
| 171 | `// verbatim, so an unknown kind still yields an empty result.` | home `item.rs:105`, `item.rs:124` |
| 177 | `// Only issue-scope kinds index issue descriptions; project-scope kinds are` | home `item.rs:113` |
| 178 | ``// sourced from their config-declared file via `project_items`.`` | home `item.rs:113` |
| 185 | `// Deterministic output: order by short id, then the index's own order.` | home `item.rs:142`, `domain/item.rs:1161` |
| 189 | ``// Project-scope (`@`) items first, then issue-scope items in short-id`` | restore |
| 190 | `// order, so both substrates surface through one list (REQ-01). The same` | restore |
| 191 | ``// `kind_filter` applies to both substrates.`` | restore |
| 216 | ``/// alone. Builds on [`list_items`](Self::list_items) so the same indexing path`` | restates call; preceding sentence ends at `item.rs:170` |
| 217 | `/// serves both.` | restates |
| 234 | ``/// The text of the item source at `rel` in the captured image; `None` when`` | home `repository_state/image.rs:1021`, `item.rs:204` |
| 235 | `/// the file is absent.` | home `repository_state/image.rs:1021` |
| 253 | ``/// Index the project-scope (`@`) addressable items, routing each kind by its`` | home `domain/item.rs:1281` |
| 254 | ``/// `source-of-truth` so both authoring substrates surface through one path.`` | home `domain/item.rs:1281` |
| 255 | `///` | restates |
| 256 | ``/// Every project kind's [`project_source`] comes from the query's captured`` | home `item.rs:61` |
| 257 | `/// image, so one query never mixes sources read at different moments. An` | restore absent-source sentence. Snapshot at `item.rs:61` |
| 258 | `/// absent source contributes no items; an unreadable one is an error.` | restore |
| 259 | `/// - **markdown-first**: the source is scanned the same way an issue` | home `domain/item.rs:1288` |
| 260 | `///   description is.` | home `domain/item.rs:1288` |
| 261 | ``/// - **registry-first**: the `.toml` registry is authoritative; each entry is`` | home `domain/item.rs:1290` |
| 262 | `///   projected through the descriptor's field mapping by` | home `domain/item.rs:1363` |
| 263 | ``///   [`load_toml_scope_items`], and no markdown index is read or produced.`` | home `domain/item.rs:1290`, `domain/item.rs:1363` |
| 264 | `///` | restates |
| 265 | `/// Both substrates' candidates are deduped once through the single` | home `domain/item.rs:1284` |
| 266 | ``/// [`index_project_sources`] derivation, so per-(scope, kind) uniqueness and`` | home `domain/item.rs:1284` |
| 267 | `/// qualified-id derivation are identical across them.` | home `domain/item.rs:1284` |
| 301 | `// Project-scope source files use the repo's content format (Markdown by` | restore |
| 302 | `// default); reuse the same parser selection as issue descriptions.` | restore |
| 309 | `/// Resolve an item address to its addressable item, filtering by kind AND` | home `item.rs:252` |
| 310 | `/// self-id (REQ-01, REQ-02).` | home `item.rs:252` |
| 311 | `///` | restates |
| 312 | `/// Accepts the full address grammar:` | home `domain/item.rs:287`, `domain/item.rs:480` |
| 313 | ``/// - `@/<kind>/<self-id>` — a project-scope item of an explicit kind.`` | home `domain/item.rs:290` |
| 314 | ``/// - `@<name>/<kind>/<self-id>` — a named-project form, routed through`` | home `domain/item.rs:291` |
| 315 | ``///   [`AddressScope::bind_local`](crate::domain::item::AddressScope::bind_local`` | home `domain/item.rs:141` |
| 316 | ``///   it resolves identically to the bare-`@` `` | home `domain/item.rs:152` |
| 317 | ``///   form when `<name>` is the repo's declared `[project] name`, and is an`` | home `domain/item.rs:152` |
| 318 | `///   item-not-found error naming the other project otherwise (no federation` | home `item.rs:565`, `domain/item.rs:155` |
| 319 | `///   or remote lookup is attempted).` | home `domain/item.rs:157` |
| 320 | ``/// - `@/issue/<short-id>/<kind>/<self-id>` — an issue-scope item of an explicit`` | home `domain/item.rs:293` |
| 321 | `///   kind; the issue reference is resolved through the SAME issue-id resolver t` | home `commands/issue.rs:513` |
| 322 | `///   rest of the CLI uses (full id, short id, or unique prefix).` | home `commands/issue.rs:513` |
| 323 | ``/// - `<short-id>/<self-id>` — sugar for an issue-scope item whose kind is`` | home `domain/item.rs:300`, `domain/item.rs:480` |
| 324 | `///   inferred from the self-id's shape and actual items.` | home `domain/item.rs:480` |
| 325 | `///` | restates |
| 329 | ``/// list` prints. A kindless `@/<self-id>` input is not a valid address: it is a`` | home `item.rs:247` for round-trip; `domain/item.rs:304` for parse error |
| 330 | ``/// clear parse error from [`parse_kind_segmented_address`], never a self-id-onl`` | home `domain/item.rs:304`, `item.rs:565` |
| 331 | `/// match.` | home `domain/item.rs:304` |
| 333 | `/// Explicit-kind and sugar addresses filter candidates by BOTH kind and self-id` | home `item.rs:299`, which qualifies open-kind sugar |
| 334 | `/// so two same-scope same-self-id items of different kinds (e.g. a `rule` and a` | home `domain/item.rs:1112` |
| 335 | ``/// `gate` both named `coverage-preview`) each resolve to their own distinct ite`` | home `domain/item.rs:1112`, `item.rs:252` |
| 336 | `/// never a silent first-match. A request for a kind that does not own the match` | restore wrong-kind sentence; collision behavior at `item.rs:299` |
| 337 | `/// self-id in that scope is a descriptive not-found error, never a fallback to` | restore |
| 338 | `/// different kind's item. An unresolvable scope or an unknown self-id is a` | restore wrong-kind sentence; error and repair at `item.rs:565`, `item.rs:410` |
| 339 | `/// descriptive error rather than a silent miss; for the input shapes` | home `item.rs:252`, `item.rs:410` |
| 340 | ``/// [`RepairTarget`] recognizes, its message also names the addresses that`` | home `item.rs:410` |
| 341 | ``/// resolve ([`Self::with_repair_hint`]).`` | home `item.rs:410` |
| 348 | ``/// The item `qualified` addresses in the captured image.`` | restates |
| 352 | `// Project scope: sourced from a config-declared file, no owning issue` | home `item.rs:113`, `item.rs:25` |
| 353 | `// (REQ-01). The address always names its kind, so filter by kind AND` | home `domain/item.rs:290`, `item.rs:252` |
| 354 | `// self-id.` | restates |
| 372 | `// Issue scope: resolve the issue, index its description, then filter by` | restates |
| 373 | `// kind AND self-id (REQ-01, REQ-02).` | home `item.rs:299` |
| 392 | `// An explicit or unambiguously-inferred kind filters by kind AND` | restore |
| 393 | `// self-id; an open kind (pattern-ambiguous sugar) filters by self-id` | restore |
| 394 | `// alone and reports a genuine multi-kind collision rather than` | restore |
| 395 | `// silently picking one.` | restore |
| 438 | ``/// Classify an item address into the scope + kind + self-id `show_item` `` | restates |
| 439 | `/// resolves against, applying the sugar-expansion and kind-segmented grammars.` | home `domain/item.rs:287`, `domain/item.rs:480` |
| 440 | `///` | restates |
| 441 | ``/// A non-`@` input is the `<short-id>/<self-id>` sugar, whose kind is inferred`` | home `domain/item.rs:300`, `domain/item.rs:480` |
| 442 | ``/// from the self-id's shape. An `@`-prefixed input is an explicit kind-segmente`` | home `domain/item.rs:287`, `domain/item.rs:480` |
| 443 | ``/// address; a malformed one (including a kindless `@/<self-id>`) is an`` | home `domain/item.rs:304` |
| 444 | `/// invalid argument, never a self-id-only match. Each failure is reported` | home `item.rs:565` |
| 445 | ``/// through [`address_error`].`` | home `item.rs:565` |
| 450 | ``// Sugar `<short-id>/<self-id>`: infer the kind from the self-id's shape`` | home `domain/item.rs:408` |
| 451 | `// against the issue-scoped kinds (project-scoped kinds have no sugar form).` | home `domain/item.rs:410` |
| 464 | ``// An `@`-prefixed input is an explicit kind-segmented address.`` | home `domain/item.rs:287` |
| 467 | `// Canonicalize the parsed kind segment: it may be a config-declared` | home `item.rs:105` |
| 468 | ``// alias (`@/inv/...`), which resolves to the registry name items`` | home `item.rs:105` |
| 469 | `// carry, so downstream kind-AND-self-id filtering matches. An` | home `item.rs:105`, `item.rs:252` |
| 470 | `// unknown kind stays verbatim, giving a descriptive not-found.` | home `item.rs:105`, `item.rs:252` |
| 472 | `// Bind the parsed scope token to local project identity: a bare` | home `domain/item.rs:141` |
| 473 | ``// `@` or a `@<name>` naming the repo's own declared project both`` | home `domain/item.rs:150` |
| 474 | ``// collapse to `Scope::Project`; a `@<name>` naming any other`` | home `domain/item.rs:152` |
| 475 | ``// project is `ItemError::NotResolvable` (no federation or remote`` | home `domain/item.rs:155` |
| 476 | `// lookup — REQ-09, D5).` | home `domain/item.rs:143`, `domain/item.rs:157` |
| 499 | ``/// The items `issue`'s description declares, in description order.`` | home `domain/item.rs:1161` |
| 514 | ``/// The issue `issue_ref` names, or `None` when it names no single issue.`` | restore |
| 549 | ``/// The repair hint for `target`: the issue to show and the qualified ids of`` | home `item.rs:410`, `item.rs:491` |
| 550 | ``/// the indexed items it names, or [`NO_MATCHING_ITEM`].`` | home `item.rs:410`, `item.rs:1837` |
| 627 | `/// The repair hint for an input no indexed item matches.` | restates |
| 630 | ``/// The hint naming `addresses`, each an indexed item's qualified id.`` | home `item.rs:411` |
| 635 | `/// A failed item-address input shape that a repair hint answers.` | restates |
| 651 | ``/// Classify `address` as a [`RepairTarget`], or `None` for any other shape.`` | restates |
| 675 | `/// The repository-relative source a project kind reads its items from: the` | home `domain/item.rs:873` |
| 676 | ``/// markdown `source` of a markdown-first kind, the `.toml` registry of a`` | home `domain/item.rs:873`, `domain/item.rs:881` |
| 677 | `/// registry-first kind; `None` for an issue-scope kind. Kind resolution rejects` | home `domain/item.rs:881`, `domain/item.rs:577` |
| 678 | ``/// a project kind without the source its `source-of-truth` needs.`` | home `domain/item.rs:577` |
| 692 | ``/// not found. The message names `qualified` as written.`` | restates message interpolation; error contract ends at `item.rs:568` |
| 772 | `// Qualified ids disambiguate the two REQ-01s by their issue scope.` | restates |
| 829 | `// Registry-first shipped kinds contribute project items of their own.` | restates |
| 880 | ``// The `<short-id>/<self-id>` sugar still resolves as INPUT (D3-A), but the`` | home `domain/item.rs:480` |
| 881 | `// minted qualified id it resolves to is the canonical kind-segmented form.` | restates |
| 889 | `// The owning issue id is the FULL id, resolved from the short-id scope.` | restates |
| 895 | ``// REQ-01: `@/<kind>/<self-id>` resolves through the config-driven path with`` | restates |
| 896 | `// the source served by the storage boundary (in-memory repo-file map, no fs).` | restates |
| 921 | `// An unresolvable project-scope id is reported, never silently dropped.` | restates |
| 942 | `// REQ-01 (degradation): with no source seeded, the captured source is` | restates |
| 943 | ``// absent and `@/<kind>/<id>` resolves to a descriptive not-found error (not a`` | restates |
| 944 | `// panic, not the issue resolver).` | restates |
| 960 | `// REQ-04: the same self-id under an issue scope and the project scope are` | restates |
| 961 | `// two distinct items, each resolved by its own qualified id.` | restates |
| 967 | `// A custom issue-scope kind must also see GLOSS-* ids.` | restates |
| 1004 | ``// REQ-01: a `custom-rule` and a `custom-gate` both self-id `coverage-preview` i`` | restates |
| 1005 | `// project scope each resolve to their OWN distinct item via the explicit` | restates |
| 1006 | ``// `@/<kind>/<self-id>` address, never a silent first-match.`` | restates |
| 1042 | `// Distinct items sharing a scope and self-id: the kind is a segment of the` | home `domain/item.rs:1112` |
| 1043 | `// minted id, so they even derive DISTINCT qualified ids.` | home `domain/item.rs:1112` |
| 1052 | `// REQ-02: asking for a kind that does not own the matched self-id in that` | home `item.rs:252` |
| 1053 | `// scope is a clear not-found error, never a silent fallback to the kind that` | home `item.rs:252` |
| 1054 | `// DOES own it.` | home `item.rs:252` |
| 1074 | ``// The self-id `only-rule` belongs to `custom-rule`, not `custom-gate`.`` | restates |
| 1083 | `// Sanity: the correct kind DOES resolve it.` | restates |
| 1096 | ``// REQ-03 (task a1b6b3da): `@<declared-name>/<kind>/<self-id>` routes`` | restore |
| 1097 | ``// through `AddressScope::bind_local` and resolves identically to the`` | restore |
| 1098 | ``// bare-`@/<kind>/<self-id>` form when the repo declares that name.`` | restore |
| 1150 | ``// REQ-02/REQ-03: with no `[project] name` declared at all, ANY`` | home `domain/item.rs:155` |
| 1151 | `// named-project reference is not resolvable, even one that happens to` | home `domain/item.rs:155` |
| 1152 | `// name an item kind and self-id that do exist locally.` | restates |
| 1172 | ``// A named-project two-segment form `@<name>/<self-id>` has no kind`` | home `domain/item.rs:304` |
| 1173 | ``// segment, so the parser's segment-count `InvalidAddress` surfaces`` | home `domain/item.rs:304` |
| 1174 | `// instead of a not-found.` | home `item.rs:565` |
| 1194 | `// REQ-01: project-scoped items surface in the cross-repo list alongside` | home `item.rs:142` |
| 1195 | `// issue-scoped ones.` | home `item.rs:142` |
| 1220 | ``// Path-safety: a `..`-traversal source path is rejected before capture,`` | home `item.rs:61`, `commands/mod.rs:2569` |
| 1221 | ``// so `@/<kind>/<id>` resolution surfaces a typed invalid-argument error`` | home `item.rs:61` |
| 1222 | `// rather than reading a file outside the repository.` | home `item.rs:61` |
| 1249 | `// Path-safety: an absolute source path is rejected before capture.` | restates |
| 1287 | ``// REQ-02: a NON-invariant registry-first kind backed by a custom `.toml` `` | restates |
| 1288 | ``// through the declared field mapping indexes `@/<kind>/<self-id>` items, with`` | home `domain/item.rs:1363` |
| 1289 | `// the toml read going through the storage boundary and link-fields surfacing` | home `domain/item.rs:887`, `domain/item.rs:1522` |
| 1290 | `// as namespace-qualified link labels.` | home `domain/item.rs:1522` |
| 1307 | ``// The `enforced-by` toml field maps to the `enforces` link namespace.`` | restates |
| 1315 | `// No owning issue: a project-scope item.` | home `item.rs:25` |
| 1318 | `// An entry with no link field is graceful: it still indexes, with no labels.` | home `domain/item.rs:1522` |
| 1323 | ``// Both surface in the cross-repo list under the `@` project scope.`` | restates |
| 1415 | `// REQ-02 (degradation): with no descriptor toml seeded, the captured source` | restates |
| 1416 | ``// is absent and `@/<kind>/<id>` resolves to a descriptive not-found error,`` | home `item.rs:204`, `item.rs:252` |
| 1417 | `// never a panic and never the issue resolver.` | restates |
| 1446 | ``// REQ-01: in a repo with the canonical `[item_kinds]` table and a`` | restates |
| 1447 | ``// `.jit/invariants.toml`, `jit item list --kind invariant` returns each`` | restates |
| 1448 | ``// loaded invariant addressed as `@/<kind>/<self-id>`.`` | restates |
| 1468 | `// The self-id is the invariant's id; the statement is its text; the kind is` | restates |
| 1469 | ``// `invariant`; the scope is `@`.`` | restates |
| 1482 | `// REQ-01: the generic resolver returns an invariant by its` | restates |
| 1483 | ``// `@/<kind>/<self-id>` address.`` | restates |
| 1502 | `// No owning issue for a project-scope item.` | home `item.rs:25` |
| 1537 | `// The minted qualified id carries the kind segment, so it equals the` | home `item.rs:247` |
| 1538 | `// kind-segmented address it resolved from (round-trip).` | home `item.rs:247` |
| 1543 | `// No owning issue for a project-scope item.` | home `item.rs:25` |
| 1548 | ``/// Two valid `.jit/gates.toml` rows; the `gate` kind's toml projection reads`` | home `.jit/config.toml:167` |
| 1549 | ``/// only `key` and `description`.`` | home `.jit/config.toml:167` |
| 1568 | ``// REQ-03: `jit item list --kind gate` returns every gate in `.jit/gates.toml` `` | restates |
| 1569 | `// as an addressable item, mirroring the existing invariant/rule behavior for` | restates |
| 1570 | `// other project-scoped registry-first kinds.` | home `domain/item.rs:1290` |
| 1606 | ``// REQ-02: `jit item show @/gate/<key>` resolves a configured gate's item,`` | restates |
| 1607 | `// whose text is that gate's description. Uses the kind-segmented address` | restates assertion; evidence sentence at `item.rs:1419` |
| 1621 | `// The minted qualified id carries the kind segment, so it round-trips with` | home `item.rs:247` |
| 1622 | `// the kind-segmented address it resolved from.` | home `item.rs:247` |
| 1631 | `// No owning issue for a project-scope item.` | home `item.rs:25` |
| 1648 | `// BOTH a rule and a gate. Per-(scope, kind) uniqueness` | home `item.rs:1456` for evidence; `domain/item.rs:1112` for uniqueness |
| 1649 | ``// (`domain::item::derive_scope_items`) keeps them distinct, and because the`` | home `domain/item.rs:1112` |
| 1650 | `// kind is a segment of the minted id they derive DISTINCT qualified-id` | home `domain/item.rs:1112` |
| 1651 | ``// strings (`@/rule/coverage-preview` vs `@/gate/coverage-preview`). Each`` | home `domain/item.rs:1056` |
| 1652 | `// kind-segmented address must resolve to its OWN item, never a silent` | restates |
| 1653 | ``// first-match or a spurious `DuplicateSelfId`.`` | restates |
| 1685 | `// Both coexist in one unfiltered list with no DuplicateSelfId despite the` | home `domain/item.rs:1112` |
| 1686 | `// shared self-id (they differ by kind).` | home `domain/item.rs:1112` |
| 1693 | `// The generic search path reaches registry-first invariants too.` | restates |
| 1714 | `// REQ-02: the registry is the authoritative source for invariants and NO` | home `domain/item.rs:1290` |
| 1715 | `// markdown index is produced for them. An issue description containing an` | home `domain/item.rs:1290`, `item.rs:113` |
| 1716 | `// invariant-looking line is NOT projected as an invariant item — invariants` | restates |
| 1717 | ``// come ONLY from `.jit/invariants.toml`.`` | home `.jit/config.toml:132` |
| 1742 | `// Only the two registry entries are invariants; the issue's missing-invariant l` | restates |
| 1743 | `// NOT among them (no markdown index for invariants).` | restates |
| 1753 | ``// Registry-first: with no `.jit/invariants.toml`, the invariant kind yields`` | home `item.rs:204` |
| 1754 | `// no items (graceful), and nothing is read from any markdown source.` | home `item.rs:204`, `domain/item.rs:1290` |
| 1774 | ``// REQ-03: the `invariant` name carries no special routing — a config-declared`` | home `domain/item.rs:1558` |
| 1775 | ``// `[item_kinds.invariant]` (shipped) with a toml `source` descriptor indexes it`` | home `domain/item.rs:881` |
| 1776 | `// registry items exactly like any other registry-first kind. Here the` | home `domain/item.rs:1290` |
| 1777 | ``// descriptor names `.jit/invariants.toml`, so `item list --kind invariant` `` | restates |
| 1778 | `// returns the registry entries through the GENERIC toml path.` | restates |
| 1805 | `// The issue's missing-invariant line is NOT a project invariant (registry-first` | restates |
| 1806 | `// only the toml, never a markdown section).` | home `domain/item.rs:1290` |
| 1812 | ``// REQ-03: a custom `[item_kinds.tenet]` declared registry-first BUT`` | restates |
| 1813 | `// issue-scoped resolves as an ordinary issue-scope kind, indexing its items` | home `domain/item.rs:504`, `item.rs:1597` |
| 1814 | `// from issue descriptions like any other.` | home `domain/item.rs:504` |
| 1837 | `// The kind resolves and indexes from the issue description.` | restates |
| 1848 | ``// REQ-03: a registry-first project kind that declares no toml `source` `` | home `domain/item.rs:577` |
| 1849 | `// descriptor has nothing to project from. It is rejected at kind resolution` | home `domain/item.rs:577` |
| 1850 | `// with a typed MissingProjectSource (symmetric to a markdown-first project` | home `domain/item.rs:577` |
| 1851 | `// kind missing its source) rather than silently producing no items.` | home `domain/item.rs:577` |
| 1852 | ``// `foo` is a custom kind.`` | restates |
| 1874 | `// The same typed rejection surfaces when the kind is filtered directly.` | restates |
| 1913 | ``/// Two issue-scope kinds whose items share the `SHARED-01` self-id shape.`` | restates |
| 1930 | ``/// An executor over `issues` and the two project kinds' sources, declaring`` | restates |
| 1931 | ``/// `config`.`` | restates |
| 2087 | ``// A colon anywhere in an `@`-address surfaces the parser's own`` | home `domain/item.rs:304`, `item.rs:565` |
| 2088 | `// InvalidAddress rejection (colon is the label separator, never valid` | home `domain/item.rs:307` |
| 2089 | `// inside an address), not a generic not-found.` | home `domain/item.rs:307`, `item.rs:565` |
| 2105 | ``// REQ-02: a kindless `@/<self-id>` is an address missing its kind segment,`` | home `domain/item.rs:304` |
| 2106 | `// so it is a clear InvalidAddress parse error naming the input, never a` | home `domain/item.rs:304`, `item.rs:565` |
| 2107 | ``// self-id-only project match. The `.jit/rules.toml`-backed `coverage-preview` r`` | home `domain/item.rs:304`; fixture outcome restates |
| 2108 | ``// and DOES resolve via the kind-segmented `@/rule/coverage-preview`, proving`` | restates |
| 2109 | `// the kindless form fails on grammar, not on a missing item.` | restates |
| 2131 | `// The kind-segmented address still resolves the same item.` | restates |

## Edits:

Deletion lines are pre-edit. Restoration lines are final. Static checks confirmed byte-identical non-comment lines against the dispatched checkout and byte-identical protected rustdoc against `c99fc88ee`. `git diff --check` passed. Build, test, and runtime schema checks remain with the lead. The only modified file is `crates/jit/src/commands/item.rs`, with the changes left unstaged and uncommitted.

```text
deleted L21
deleted L22
deleted L201
deleted L202
deleted L242
deleted L243
deleted L244
deleted L248 (second sentence)
deleted L249
deleted L250
deleted L356
deleted L357
deleted L358
deleted L359
deleted L431
deleted L432
deleted L515
deleted L567 (second sentence)
deleted L1362
deleted L1363
deleted L1417
deleted L1418 (first sentence continuation)
deleted L1456 (second sentence beginning)
deleted L1457
deleted L1458
deleted L1459
deleted L1460
deleted L1461
restored /// An unknown at L124
restored /// kind name yields an empty result (not an error) so callers can probe freely. at L125
restored // Project-scope (`@`) items first, then issue-scope items in short-id at L142
restored // order, so both substrates surface through one list (REQ-01). The same at L143
restored // `kind_filter` applies to both substrates. at L144
restored /// An at L204
restored /// absent source contributes no items; an unreadable one is an error. at L205
restored // Project-scope source files use the repo's content format (Markdown by at L239
restored // default); reuse the same parser selection as issue descriptions. at L240
restored /// A request for a kind that does not own the matched at L252
restored /// self-id in that scope is a descriptive not-found error, never a fallback to a at L253
restored /// different kind's item. at L254
restored // An explicit or unambiguously-inferred kind filters by kind AND at L299
restored // self-id; an open kind (pattern-ambiguous sugar) filters by self-id at L300
restored // alone and reports a genuine multi-kind collision rather than at L301
restored // silently picking one. at L302
restored /// The issue `issue_ref` names, or `None` when it names no single issue. at L400
restored // REQ-03 (task a1b6b3da): `@<declared-name>/<kind>/<self-id>` routes at L948
restored // through `AddressScope::bind_local` and resolves identically to the at L949
restored // bare-`@/<kind>/<self-id>` form when the repo declares that name. at L950
kept: 62, deleted: 24, restored: 20
```

The kept count includes four lines with sentence-only cuts.

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 1220 | `// Path-safety: a \`..\`-traversal source path is rejected before capture, so \`@/<kind>/<id>\` resolution surfaces a typed invalid-argument error rather than reading a file outside the repository.` | The remaining capture comment states the invalid-argument error, but no comment retains the pre-capture rejection and no-outside-read guarantee. The test asserts only the error type. | `ItemOps::capture`; `test_project_items_rejects_path_traversal_source` |
| 1249 | `// Path-safety: an absolute source path is rejected before capture.` | No remaining comment states that absolute source paths are rejected before capture; the test asserts only the error type. | `ItemOps::capture`; `test_project_items_rejects_absolute_source` |

LOST: 2

## Verbatim restorations applied

restored at L1064
restored: 1

## Screen items rejected by the lead

- old 1249 ("an absolute source path is rejected before capture"): restates `test_project_items_rejects_absolute_source`; stays deleted.
