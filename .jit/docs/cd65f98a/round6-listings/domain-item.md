# crates/jit/src/domain/item.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

### Part A

Full audit table, 801 rows (`/tmp/cd65f98a-item-audit-pw5qm14x.md:5`). The module overview is one line, the `AddressScope` rollout notes are gone, and the protected `AddressableItem` rustdoc is byte-identical to `c99fc88ee`.

### Part B

Full deletion table, 611 rows (`/tmp/cd65f98a-item-audit-pw5qm14x.md:811`). The two removed doctests are covered by `test_index_project_sources_pools_registry_and_markdown` and `test_load_toml_scope_items_maps_fields_and_links`.

### Edits

Complete edit list (`/tmp/cd65f98a-item-audit-pw5qm14x.md:1429`). Only `crates/jit/src/domain/item.rs` changed. All non-comment lines are byte-identical, and `git diff --check` passed.

kept: 200 (including 13 sentence-only edits), deleted: 598, restored: 0.

## Full audit tables (the auditor wrote them to a side file)

# cd65f98a audit of `crates/jit/src/domain/item.rs`

Baseline `c99fc88ee`. Source line numbers in the first columns refer to the baseline. Home references use final source line numbers under `crates/jit/src/`. A bare `item.rs` refers to `domain/item.rs`.

## Part A

| line | text (first 80 chars) | decision | category or delete reason | home |
| ---: | --- | --- | --- | --- |
| 1 | <code>//! Addressable structured items: a pure projection over issue descriptions.</code> | keep | orientation | item.rs:1 |
| 2 | <code>//!</code> | delete | deleted block spacing | restates |
| 3 | <code>//! An **addressable item** is a structured list entry in a declared section of </code> | delete | covered at owner | item.rs:889 |
| 4 | <code>//! issue description that carries a *self-id* matched by an id-pattern. Its</code> | delete | covered at owner | item.rs:889 |
| 5 | <code>//! **qualified id** is *derived* from existing data (the resolved scope, the ki</code> | delete | covered at owner | item.rs:719 |
| 6 | <code>//! and the parsed self-id) under the uniform kind-segmented scheme (epic 2821e1</code> | delete | covered at owner | item.rs:719 |
| 7 | <code>//! REQ-01): `@/&lt;kind&gt;/&lt;self-id&gt;` for a project item, `@/issue/&lt;short-id&gt;/&lt;kind&gt;</code> | delete | covered at owner | item.rs:719 |
| 8 | <code>//! &lt;self-id&gt;` for an issue item. Nothing is persisted twice (REQ-02, REQ-03).</code> | delete | covered at owner | item.rs:801 |
| 9 | <code>//! Because the kind is a segment of the id, two items of *different* kinds shar</code> | delete | covered at owner | item.rs:806 |
| 10 | <code>//! a scope and self-id (e.g. a `rule` and a `gate` both named `coverage-preview</code> | delete | covered at owner | item.rs:806 |
| 11 | <code>//! derive DISTINCT qualified ids (`@/rule/coverage-preview` vs</code> | delete | covered at owner | item.rs:806 |
| 12 | <code>//! `@/gate/coverage-preview`), so a minted qualified id is unique per</code> | delete | covered at owner | item.rs:806 |
| 13 | <code>//! `(scope, kind, self-id)`.</code> | delete | covered at owner | item.rs:806 |
| 14 | <code>//!</code> | delete | deleted block spacing | restates |
| 15 | <code>//! A **scope** ([`Scope`]) is the substrate a qualified id addresses. It is eit</code> | delete | covered at owner | item.rs:25 |
| 16 | <code>//! an issue (by its short-id, [`Scope::Issue`]) or the whole project (the senti</code> | delete | covered at owner | item.rs:25 |
| 17 | <code>//! `@`, [`Scope::Project`], for items not tied to any single issue). Self-id</code> | delete | covered at owner | item.rs:25 |
| 18 | <code>//! uniqueness is enforced *per (scope, kind)*: the same self-id may exist under</code> | delete | covered at owner | item.rs:844 |
| 19 | <code>//! different scopes, or under two different kinds within one scope, without</code> | delete | covered at owner | item.rs:844 |
| 20 | <code>//! conflict; a self-id repeated within one scope under the SAME kind is a</code> | delete | covered at owner | item.rs:844 |
| 21 | <code>//! [`ItemError::DuplicateSelfId`].</code> | delete | covered at owner | item.rs:844 |
| 22 | <code>//!</code> | delete | deleted block spacing | restates |
| 23 | <code>//! An **item kind** ([`ItemKind`]) is the config-declared projection</code> | delete | covered at owner | config.rs:357 |
| 24 | <code>//! `(section, id-pattern, marker(s), link-namespace(s), scope, source-of-truth)</code> | delete | covered at owner | config.rs:357 |
| 25 | <code>//! that says which entries are addressable and how. The model is generic: no ki</code> | delete | covered at owner | config.rs:357 |
| 26 | <code>//! NAME is interpreted by this module, only the tuple (REQ-01). Kinds are autho</code> | delete | covered at owner | item.rs:1128 |
| 27 | <code>//! entirely in the `[item_kinds]` config table (which a profile package may</code> | delete | covered at owner | item.rs:1128 |
| 28 | <code>//! contribute); this module bakes in no domain defaults. With no `[item_kinds]`</code> | delete | covered at owner | item.rs:1128 |
| 29 | <code>//! is empty (see [`resolve_item_kinds`]). A kind's tuple is chosen to align wit</code> | delete | covered at owner | item.rs:675 |
| 30 | <code>//! the `label-coverage` rule's own defaults, so the coverage machinery is</code> | delete | covered at owner | item.rs:675 |
| 31 | <code>//! compatible with the model without rewriting any rule (REQ-05).</code> | delete | covered at owner | item.rs:675 |
| 32 | <code>//!</code> | delete | deleted block spacing | restates |
| 33 | <code>//! Indexing is pure and substrate-specific but shares one derivation core</code> | delete | covered at owner | item.rs:889 |
| 34 | <code>//! ([`derive_scope_items`], which enforces per-(scope, kind) uniqueness and min</code> | delete | covered at owner | item.rs:889 |
| 35 | <code>//! qualified ids): [`index_items`] projects an issue's markdown (markdown is th</code> | delete | covered at owner | item.rs:801 |
| 36 | <code>//! single source of truth, recomputed on demand), while [`index_markdown_items`</code> | delete | covered at owner | item.rs:801 |
| 37 | <code>//! projects a standalone markdown source file (used for project-scope (`@`)</code> | delete | covered at owner | config.rs:380 |
| 38 | <code>//! kinds, whose source path comes from config). A list entry without a matching</code> | delete | covered at owner | item.rs:896 |
| 39 | <code>//! self-id is plain prose and incurs no addressing requirement (REQ-06).</code> | delete | covered at owner | item.rs:896 |
| 52 | <code>/// The scope sentinel that addresses project-level items not tied to any single</code> | delete | covered at owner | item.rs:719 |
| 53 | <code>/// issue. As a standalone scope token it denotes [`Scope::Project`] (REQ-01); i</code> | delete | covered at owner | item.rs:719 |
| 54 | <code>/// also opens every minted qualified id — `@/&lt;kind&gt;/&lt;self-id&gt;` for a project it</code> | delete | covered at owner | item.rs:719 |
| 55 | <code>/// `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` for an issue item — so the `issue`</code> | delete | covered at owner | item.rs:719 |
| 56 | <code>/// reserved segment, not the leading `@`, is what distinguishes the two.</code> | delete | covered at owner | item.rs:719 |
| 59 | <code>/// Reserved address segment that introduces issue-scoped item addresses.</code> | delete | covered at owner | item.rs:194 |
| 62 | <code>/// The substrate an addressable item belongs to (REQ-01), one input to its</code> | delete | covered at owner | item.rs:25 |
| 63 | <code>/// derived qualified id.</code> | delete | covered at owner | item.rs:25 |
| 64 | <code>///</code> | delete | covered at owner | item.rs:25 |
| 65 | <code>/// A scope is EITHER one issue (addressed by its short-id) or the whole project</code> | delete | covered at owner | item.rs:25 |
| 66 | <code>/// (the `@` sentinel, for items such as invariants that no single issue owns).</code> | delete | covered at owner | item.rs:25 |
| 67 | <code>/// Self-id uniqueness is enforced *per (scope, kind)* (REQ-04), so the same</code> | delete | covered at owner | item.rs:844 |
| 68 | <code>/// self-id may appear under two distinct scopes, or under two different kinds</code> | delete | covered at owner | item.rs:844 |
| 69 | <code>/// within one scope, without collision.</code> | delete | covered at owner | item.rs:844 |
| 70 | <code>///</code> | delete | deleted block spacing | restates |
| 71 | <code>/// The qualified id is a pure projection ([`qualified_id`]): the scope selects </code> | delete | covered at owner | item.rs:815 |
| 72 | <code>/// uniform address shape (`@/&lt;kind&gt;/&lt;self-id&gt;` for the project, `@/issue/&lt;short</code> | delete | covered at owner | item.rs:815 |
| 73 | <code>/// &lt;kind&gt;/&lt;self-id&gt;` for an issue) and [`Scope::prefix`] renders the item's own</code> | delete | covered at owner | item.rs:815 |
| 74 | <code>/// `scope` field (`@` or the short-id); nothing about the scope is persisted</code> | delete | covered at owner | item.rs:801 |
| 75 | <code>/// separately (REQ-05).</code> | delete | covered at owner | item.rs:801 |
| 78 | <code>    /// An issue scope, carrying the issue's short-id (the qualified-id prefix).</code> | delete | covered at owner | item.rs:25 |
| 80 | <code>    /// The project scope, rendered with the [`PROJECT_SCOPE_SENTINEL`] (`@`).</code> | delete | covered at owner | item.rs:25 |
| 85 | <code>    /// Parse a qualified id's scope segment into a [`Scope`].</code> | delete | covered at owner | item.rs:25 |
| 86 | <code>    ///</code> | delete | covered at owner | item.rs:25 |
| 87 | <code>    /// The [`PROJECT_SCOPE_SENTINEL`] (`@`) yields [`Scope::Project`]; every ot</code> | keep | contract | item.rs:25 |
| 88 | <code>    /// segment is taken as an issue scope verbatim (resolution of a short-id /</code> | keep | contract | item.rs:26 |
| 89 | <code>    /// unique prefix to a full id is a storage concern handled by the caller, n</code> | keep | contract | item.rs:27 |
| 90 | <code>    /// this pure parser).</code> | keep | contract | item.rs:28 |
| 99 | <code>    /// The scope prefix this renders to (`@` for the project, the issue short-i</code> | delete | covered at owner | item.rs:815 |
| 100 | <code>    /// otherwise): the value carried in an item's `scope` field and named in a</code> | delete | covered at owner | item.rs:815 |
| 101 | <code>    /// [`ItemError::DuplicateSelfId`] error. The minted qualified id embeds thi</code> | delete | covered at owner | item.rs:815 |
| 102 | <code>    /// through [`qualified_id`] rather than concatenating it directly.</code> | delete | covered at owner | item.rs:815 |
| 110 | <code>    /// Whether this is the project scope (`@`).</code> | delete | covered at owner | item.rs:25 |
| 116 | <code>/// The scope half of a [`KindSegmentedAddress`], as recognized by</code> | delete | covered at owner | item.rs:189 |
| 117 | <code>/// [`parse_kind_segmented_address`].</code> | delete | covered at owner | item.rs:189 |
| 118 | <code>///</code> | delete | deleted block spacing | restates |
| 119 | <code>/// This is a SEPARATE type from [`Scope`], not a variant added to it: a</code> | delete | history | history |
| 120 | <code>/// kind-segmented address recognizes a third scope token beyond [`Scope`]'s</code> | delete | history | history |
| 121 | <code>/// issue/project split — a named-project reference `@&lt;name&gt;` — and folding it</code> | delete | history | history |
| 122 | <code>/// into [`Scope`] would make every existing exhaustive `match` on [`Scope`]</code> | delete | history | history |
| 123 | <code>/// non-exhaustive. Wiring [`Scope`] itself to the third form is later work; thi</code> | delete | history | history |
| 124 | <code>/// parser is additive only.</code> | delete | history | history |
| 125 | <code>///</code> | delete | deleted block spacing | restates |
| 126 | <code>/// [`AddressScope::NamedProject`] carries `&lt;name&gt;` purely STRUCTURALLY as</code> | delete | covered at owner | item.rs:197 |
| 127 | <code>/// parsed — this parser never matches on `@`-prefixes beyond splitting out the</code> | delete | covered at owner | item.rs:197 |
| 128 | <code>/// token. Binding `&lt;name&gt;` against a declared local project identity is</code> | delete | covered at owner | item.rs:197 |
| 129 | <code>/// [`AddressScope::bind_local`]'s job, not this parser's.</code> | delete | covered at owner | item.rs:62 |
| 132 | <code>    /// The local project, addressed as bare `@`.</code> | delete | covered at owner | item.rs:189 |
| 134 | <code>    /// A named-project reference `@&lt;name&gt;`, carrying the unresolved name.</code> | keep | contract | item.rs:52 |
| 136 | <code>    /// An issue scope, carrying the issue short-id from `@/issue/&lt;short-id&gt;/...</code> | delete | covered at owner | item.rs:189 |
| 141 | <code>    /// Bind this parsed address-grammar scope token to local project identity,</code> | delete | history | history |
| 142 | <code>    /// collapsing it to the two-variant [`Scope`] every non-address caller</code> | delete | history | history |
| 143 | <code>    /// already resolves against (REQ-01, REQ-09, design decision D5).</code> | delete | history | history |
| 144 | <code>    ///</code> | delete | history | history |
| 145 | <code>    /// `local_project_name` is the repo's declared `[project] name`</code> | keep | contract | item.rs:58 |
| 146 | <code>    /// (`None` when undeclared), supplied by the caller from an</code> | keep | contract | item.rs:59 |
| 147 | <code>    /// already-loaded config — this function does no I/O.</code> | keep | contract | item.rs:60 |
| 148 | <code>    ///</code> | keep | contract | item.rs:61 |
| 149 | <code>    /// - [`AddressScope::Project`] (bare `@`) binds to [`Scope::Project`],</code> | delete | covered at owner | item.rs:73 |
| 150 | <code>    ///   unchanged from today.</code> | delete | history | history |
| 151 | <code>    /// - [`AddressScope::NamedProject`] binds to [`Scope::Project`] ONLY when</code> | keep | contract | item.rs:62 |
| 152 | <code>    ///   `name` equals `local_project_name`: a `@&lt;name&gt;` address naming the</code> | keep | contract | item.rs:63 |
| 153 | <code>    ///   local project resolves identically to bare `@`. Every other</code> | keep | contract | item.rs:64 |
| 154 | <code>    ///   named-project reference — a different name, or no local name</code> | keep | contract | item.rs:65 |
| 155 | <code>    ///   declared at all — is [`ItemError::NotResolvable`]: this module</code> | keep | contract | item.rs:66 |
| 156 | <code>    ///   performs no federation or remote lookup, so a project other than the</code> | keep | contract | item.rs:67 |
| 157 | <code>    ///   local one is syntactically valid but never resolves here.</code> | keep | contract | item.rs:68 |
| 158 | <code>    /// - [`AddressScope::Issue`] passes through unchanged: an issue-scoped</code> | keep | contract | item.rs:69 |
| 159 | <code>    ///   address carries no project identity to bind.</code> | keep | contract | item.rs:70 |
| 160 | <code>    ///</code> | delete | deleted block spacing | restates |
| 161 | <code>    /// This consumes the already-PARSED scope token and never re-matches on</code> | delete | covered at owner | item.rs:72 |
| 162 | <code>    /// any `@`-prefix itself (REQ-01).</code> | delete | covered at owner | item.rs:72 |
| 178 | <code>/// A kind-segmented address, parsed into its `(scope, kind, self-id)` component</code> | delete | covered at owner | item.rs:189 |
| 179 | <code>/// by [`parse_kind_segmented_address`].</code> | delete | covered at owner | item.rs:189 |
| 182 | <code>    /// The address's scope: the local project, a named project, or an issue.</code> | delete | covered at owner | item.rs:189 |
| 184 | <code>    /// The kind segment, carried verbatim — not validated against any kind</code> | delete | covered at owner | item.rs:197 |
| 185 | <code>    /// registry, since this parser is a pure structural split.</code> | delete | covered at owner | item.rs:197 |
| 187 | <code>    /// The self-id segment.</code> | delete | restates | restates |
| 191 | <code>/// Canonical item addresses and issue-prefix candidates captured for one valida</code> | keep | contract | item.rs:93 |
| 215 | <code>    /// Resolve a qualified address, accepting configured aliases and issue suga</code> | keep | contract | item.rs:117 |
| 287 | <code>/// Parse a kind-segmented address into its `(scope, kind, self-id)` components.</code> | delete | restates | restates |
| 288 | <code>///</code> | delete | deleted block spacing | restates |
| 289 | <code>/// Recognizes exactly three explicit `@`-prefixed forms:</code> | keep | contract | item.rs:189 |
| 290 | <code>/// - `@/&lt;kind&gt;/&lt;self-id&gt;` — the local-project form ([`AddressScope::Project`]).</code> | keep | contract | item.rs:190 |
| 291 | <code>/// - `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id&gt;` — a named-project form</code> | keep | contract | item.rs:191 |
| 292 | <code>///   ([`AddressScope::NamedProject`]).</code> | keep | contract | item.rs:192 |
| 293 | <code>/// - `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` — the issue-item form</code> | keep | contract | item.rs:193 |
| 294 | <code>///   ([`AddressScope::Issue`]); `issue` is a reserved, built-in segment, never </code> | keep | contract | item.rs:194 |
| 295 | <code>///   kind name in any form.</code> | keep | contract | item.rs:195 |
| 296 | <code>///</code> | keep | contract | item.rs:196 |
| 297 | <code>/// This is a pure structural parse: `kind` and `self_id` are returned verbatim,</code> | keep | contract | item.rs:197 |
| 298 | <code>/// unvalidated against any kind registry (the caller matches them against its o</code> | keep | contract | item.rs:198 |
| 299 | <code>/// configured kinds, keeping this domain function free of kind-name literals).</code> | keep | contract | item.rs:199 |
| 300 | <code>/// The `&lt;short-id&gt;/&lt;self-id&gt;` sugar form is separate: it is expanded to this sa</code> | delete | covered at owner | item.rs:289 |
| 301 | <code>/// triple shape by [`expand_sugar_address`], which infers the kind segment this</code> | delete | covered at owner | item.rs:289 |
| 302 | <code>/// parser requires explicit.</code> | delete | covered at owner | item.rs:289 |
| 303 | <code>///</code> | keep | contract | item.rs:200 |
| 304 | <code>/// Malformed input — a missing kind or self-id segment, an empty scope/kind/</code> | keep | contract | item.rs:201 |
| 305 | <code>/// self-id segment, an unrecognized reserved segment where `issue` was expected</code> | keep | contract | item.rs:202 |
| 306 | <code>/// the wrong number of `/`-separated segments, or a `:` anywhere in the address</code> | keep | contract | item.rs:203 |
| 307 | <code>/// (the colon is reserved for the label `namespace:value` separator and never</code> | keep | contract | item.rs:204 |
| 308 | <code>/// valid inside an address) — is a typed [`ItemError::InvalidAddress`] naming t</code> | keep | contract | item.rs:205 |
| 309 | <code>/// offending address and why it failed.</code> | keep | contract | item.rs:206 |
| 381 | <code>/// Reject an empty address segment, naming it `label` in the error.</code> | delete | restates | restates |
| 393 | <code>/// Expand a `&lt;short-id&gt;/&lt;self-id&gt;` sugar address into the canonical</code> | delete | covered at owner | item.rs:289 |
| 394 | <code>/// kind-segmented triple by inferring the kind from `self_id`'s shape.</code> | delete | covered at owner | item.rs:289 |
| 395 | <code>///</code> | delete | covered at owner | item.rs:289 |
| 396 | <code>/// The sugar form omits the kind segment [`parse_kind_segmented_address`]</code> | keep | contract | item.rs:289 |
| 397 | <code>/// requires explicit; this recovers it by matching `self_id` against every</code> | keep | contract | item.rs:290 |
| 398 | <code>/// ISSUE-scoped kind's `id-pattern` in `kinds` (the same `IdPattern::regex().fi</code> | keep | contract | item.rs:291 |
| 399 | <code>/// mechanism `extract_raw_items` uses to mint items). PROJECT-scoped kinds</code> | keep | contract | item.rs:292 |
| 400 | <code>/// (`scope = "project"`, e.g. `invariant`, `definition`) are excluded from</code> | keep | contract | item.rs:293 |
| 401 | <code>/// candidate matching regardless of whether their pattern would otherwise</code> | keep | contract | item.rs:294 |
| 402 | <code>/// match: their self-ids are free-form slugs with no distinguishing shape, so</code> | keep | contract | item.rs:295 |
| 403 | <code>/// they have no sugar form and always require the explicit</code> | keep | contract | item.rs:296 |
| 404 | <code>/// `@/&lt;kind&gt;/&lt;self-id&gt;` address.</code> | keep | contract | item.rs:297 |
| 405 | <code>///</code> | keep | contract | item.rs:298 |
| 406 | <code>/// This is a pure function over its `kinds` parameter — like</code> | delete | covered at owner | item.rs:1128 |
| 407 | <code>/// [`resolve_item_kinds`], it takes the kind registry as data rather than</code> | delete | covered at owner | item.rs:1128 |
| 408 | <code>/// hardcoding any kind name, so no kind identity is baked into this module.</code> | delete | covered at owner | item.rs:1128 |
| 409 | <code>///</code> | delete | covered at owner | item.rs:1128 |
| 410 | <code>/// - Exactly one issue-scoped kind matches: expands to a</code> | keep | contract | item.rs:299 |
| 411 | <code>///   [`KindSegmentedAddress`] with [`AddressScope::Issue`] carrying the</code> | keep | contract | item.rs:300 |
| 412 | <code>///   address's short-id, that kind's name, and `self_id` verbatim.</code> | keep | contract | item.rs:301 |
| 413 | <code>/// - No issue-scoped kind matches: [`ItemError::SugarKindNotFound`].</code> | keep | contract | item.rs:302 |
| 414 | <code>/// - More than one issue-scoped kind matches: [`ItemError::SugarKindAmbiguous`]</code> | keep | contract | item.rs:303 |
| 415 | <code>///   naming every matching candidate kind — this function never silently picks</code> | keep | contract | item.rs:304 |
| 416 | <code>///   the first.</code> | keep | contract | item.rs:305 |
| 417 | <code>///</code> | keep | contract | item.rs:306 |
| 418 | <code>/// `address` itself must split into two `/`-separated segments</code> | keep | contract | item.rs:307 |
| 419 | <code>/// (`&lt;short-id&gt;/&lt;self-id&gt;`); anything else is [`ItemError::InvalidAddress`]. A </code> | keep | contract | item.rs:308 |
| 420 | <code>/// anywhere in `address` is also rejected as [`ItemError::InvalidAddress`]: the</code> | keep | contract | item.rs:309 |
| 421 | <code>/// colon is reserved for the label `namespace:value` separator and never valid</code> | keep | contract | item.rs:310 |
| 422 | <code>/// inside an address.</code> | keep | contract | item.rs:311 |
| 436 | <code>    // Split on the FIRST `/` (a self-id may itself contain slashes), matching t</code> | keep | rationale | item.rs:325 |
| 437 | <code>    // two-segment shape the sugar form requires; a value with no `/` is not a s</code> | keep | rationale | item.rs:326 |
| 438 | <code>    // address at all.</code> | keep | rationale | item.rs:327 |
| 473 | <code>/// An issue-item address; an open kind is resolved against actual items.</code> | keep | contract | item.rs:362 |
| 480 | <code>/// Infer a sugar address's kind when unique, otherwise defer to actual-item mat</code> | delete | covered at owner | item.rs:362 |
| 501 | <code>    /// The declared addressing scope of an item kind, distinct from a resolved</code> | keep | contract | item.rs:389 |
| 502 | <code>    /// [`Scope`] carrying a concrete issue short-id.</code> | keep | contract | item.rs:390 |
| 503 | <code>    ///</code> | delete | deleted block spacing | restates |
| 504 | <code>    /// Issue-scoped kinds project items from issue descriptions; project-scoped</code> | delete | covered at owner | config.rs:373 |
| 505 | <code>    /// kinds project from a config-declared source file. This is the fifth fiel</code> | delete | covered at owner | config.rs:373 |
| 506 | <code>    /// of the item-kind six-tuple `(section, id-pattern, markers,</code> | delete | covered at owner | config.rs:373 |
| 507 | <code>    /// link-namespaces, scope, source-of-truth)`.</code> | delete | covered at owner | config.rs:373 |
| 510 | <code>        /// Items are projected from issue descriptions</code> | delete | covered at owner | config.rs:373 |
| 511 | <code>        /// (`@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`).</code> | delete | covered at owner | config.rs:373 |
| 513 | <code>        /// Items are projected from a config-declared source file</code> | delete | covered at owner | config.rs:373 |
| 514 | <code>        /// (`@/&lt;kind&gt;/&lt;self-id&gt;`).</code> | delete | covered at owner | config.rs:373 |
| 520 | <code>    /// Whether this kind is project-scoped (`@`).</code> | delete | restates | restates |
| 526 | <code>/// Errors raised while resolving item kinds or indexing items.</code> | delete | restates | restates |
| 538 | <code>    /// A declared item kind omits one or more required configuration fields.</code> | delete | covered at owner | item.rs:541 |
| 541 | <code>        /// The offending kind name.</code> | delete | restates | restates |
| 543 | <code>        /// Comma-separated authored keys of the missing fields.</code> | keep | contract | item.rs:418 |
| 546 | <code>    /// A kind's `id-pattern` is not a valid regular expression.</code> | delete | covered at owner | item.rs:541 |
| 549 | <code>        /// The offending kind name.</code> | delete | restates | restates |
| 551 | <code>        /// The pattern that failed to compile.</code> | delete | restates | restates |
| 554 | <code>    /// Two addressable items of the SAME kind in one scope share a self-id</code> | delete | covered at owner | item.rs:844 |
| 555 | <code>    /// (REQ-03). The same self-id under a *different* scope, or under a</code> | delete | covered at owner | item.rs:844 |
| 556 | <code>    /// *different* kind in the same scope, is fine (REQ-04).</code> | delete | covered at owner | item.rs:844 |
| 562 | <code>        /// The scope whose items collide (issue short-id or `@` for project).</code> | delete | restates | restates |
| 564 | <code>        /// The duplicated self-id.</code> | delete | restates | restates |
| 566 | <code>        /// The kind under which the collision occurred.</code> | delete | restates | restates |
| 569 | <code>    /// The body could not be parsed for the issue's content format.</code> | delete | restates | restates |
| 572 | <code>        /// Issue whose body failed to parse.</code> | delete | restates | restates |
| 574 | <code>        /// The underlying parser error.</code> | delete | restates | restates |
| 577 | <code>    /// A `scope = "project"` kind declares no `source` for the substrate its</code> | keep | invariant | item.rs:440 |
| 578 | <code>    /// `source-of-truth` reads from, so it cannot be indexed at project scope: </code> | keep | invariant | item.rs:441 |
| 579 | <code>    /// markdown-first kind needs a markdown `source` path, a registry-first kin</code> | keep | invariant | item.rs:442 |
| 580 | <code>    /// needs a structured toml `source` descriptor. Either way an absent source</code> | keep | invariant | item.rs:443 |
| 581 | <code>    /// declaration is a typed error rather than a silent empty result.</code> | keep | invariant | item.rs:444 |
| 588 | <code>        /// The offending kind name.</code> | delete | restates | restates |
| 591 | <code>    /// A reference (e.g. a rule's `kind =` key) names a kind not declared in th</code> | delete | covered at owner | item.rs:1173 |
| 592 | <code>    /// `[item_kinds]` registry, so it cannot be expanded to a triple. Surfaced </code> | delete | covered at owner | item.rs:1173 |
| 593 | <code>    /// a typed error rather than a silent pass.</code> | delete | covered at owner | item.rs:1173 |
| 599 | <code>        /// The undeclared kind name that was referenced.</code> | delete | covered at owner | item.rs:1173 |
| 602 | <code>    /// The `.toml` file backing a registry-first kind's source descriptor is no</code> | delete | covered at owner | item.rs:994 |
| 603 | <code>    /// valid TOML, so its entries cannot be projected.</code> | delete | covered at owner | item.rs:994 |
| 606 | <code>        /// The kind whose descriptor names the file.</code> | delete | restates | restates |
| 608 | <code>        /// The repository-local path of the offending `.toml` file.</code> | delete | covered at owner | config.rs:568 |
| 610 | <code>        /// The underlying TOML parse error (boxed to keep [`ItemError`] small).</code> | keep | rationale | item.rs:464 |
| 613 | <code>    /// An entry of a registry-first kind's source table is missing its mapped</code> | delete | covered at owner | item.rs:995 |
| 614 | <code>    /// `id-field`, so no self-id can be projected for that entry. (The</code> | delete | covered at owner | item.rs:995 |
| 615 | <code>    /// `text-field` is optional and falls back to the id-field value when absen</code> | delete | covered at owner | item.rs:995 |
| 616 | <code>    /// so a missing text-field does not raise this error.)</code> | delete | covered at owner | item.rs:995 |
| 622 | <code>        /// The kind whose descriptor names the table.</code> | delete | restates | restates |
| 624 | <code>        /// The array-of-tables key being projected.</code> | delete | restates | restates |
| 626 | <code>        /// The descriptor-mapped field absent from the entry.</code> | delete | restates | restates |
| 629 | <code>    /// A descriptor-mapped field of a registry-first kind's source has an</code> | delete | covered at owner | item.rs:998 |
| 630 | <code>    /// unexpected TOML type (e.g. an `id-field` that is not a string, or a</code> | delete | covered at owner | item.rs:998 |
| 631 | <code>    /// `link-fields` value that is neither a string nor an array of strings).</code> | delete | covered at owner | item.rs:998 |
| 637 | <code>        /// The kind whose descriptor names the table.</code> | delete | restates | restates |
| 639 | <code>        /// The array-of-tables key being projected.</code> | delete | restates | restates |
| 641 | <code>        /// The mapped field with the wrong type.</code> | delete | restates | restates |
| 643 | <code>        /// A short description of the type(s) the loader accepts.</code> | delete | restates | restates |
| 646 | <code>    /// A kind-segmented address (`@/&lt;kind&gt;/&lt;self-id&gt;`, `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id</code> | delete | covered at owner | item.rs:201 |
| 647 | <code>    /// or `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`) failed to parse: a missing kin</code> | delete | covered at owner | item.rs:201 |
| 648 | <code>    /// or self-id segment, an empty scope/kind/self-id segment, an unrecognized</code> | delete | covered at owner | item.rs:201 |
| 649 | <code>    /// reserved segment where `issue` was expected, or the wrong number of</code> | delete | covered at owner | item.rs:201 |
| 650 | <code>    /// `/`-separated segments.</code> | delete | covered at owner | item.rs:201 |
| 653 | <code>        /// The raw address string that failed to parse.</code> | delete | restates | restates |
| 655 | <code>        /// Human-readable description of why parsing failed.</code> | delete | restates | restates |
| 658 | <code>    /// A `&lt;short-id&gt;/&lt;self-id&gt;` sugar address's self-id matched NO issue-scoped</code> | delete | covered at owner | item.rs:302 |
| 659 | <code>    /// item kind's `id-pattern`, so [`expand_sugar_address`] cannot infer which</code> | delete | covered at owner | item.rs:302 |
| 660 | <code>    /// kind the address belongs to.</code> | delete | covered at owner | item.rs:302 |
| 666 | <code>        /// The full sugar address that failed to expand.</code> | delete | restates | restates |
| 668 | <code>        /// The self-id segment that matched no issue-scoped kind.</code> | delete | restates | restates |
| 671 | <code>    /// A `&lt;short-id&gt;/&lt;self-id&gt;` sugar address's self-id matched MORE THAN ONE</code> | delete | covered at owner | item.rs:303 |
| 672 | <code>    /// issue-scoped item kind's `id-pattern`, so [`expand_sugar_address`] canno</code> | delete | covered at owner | item.rs:303 |
| 673 | <code>    /// pick a kind without guessing. Every matching candidate kind is named so</code> | keep | contract (sentence deletion in Part B) | item.rs:499 |
| 674 | <code>    /// the caller can disambiguate — e.g. by using the explicit</code> | keep | contract | item.rs:500 |
| 675 | <code>    /// `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` address instead.</code> | keep | contract | item.rs:501 |
| 682 | <code>        /// The full sugar address that failed to expand.</code> | delete | restates | restates |
| 684 | <code>        /// The self-id segment that matched multiple issue-scoped kinds.</code> | delete | restates | restates |
| 686 | <code>        /// Every issue-scoped kind name whose id-pattern matched, in</code> | keep | contract | item.rs:510 |
| 687 | <code>        /// kind-list order.</code> | keep | contract | item.rs:511 |
| 690 | <code>    /// A named-project address `@&lt;name&gt;/...` named a project OTHER than the</code> | delete | covered at owner | item.rs:62 |
| 691 | <code>    /// locally declared one, or no local project name is declared at all, so</code> | delete | covered at owner | item.rs:62 |
| 692 | <code>    /// [`AddressScope::bind_local`] could not bind it to local project</code> | delete | covered at owner | item.rs:62 |
| 693 | <code>    /// identity. Resolution is local-only: no federation or remote lookup was</code> | delete | covered at owner | item.rs:62 |
| 694 | <code>    /// attempted for `project`.</code> | delete | covered at owner | item.rs:62 |
| 701 | <code>        /// The named-project token that could not be bound to any local</code> | delete | covered at owner | item.rs:62 |
| 702 | <code>        /// identity.</code> | delete | covered at owner | item.rs:62 |
| 707 | <code>/// A resolved item-kind projection: the `(section, id-pattern, markers,</code> | delete | stale description | restates |
| 708 | <code>/// link-namespaces)` four-tuple declared by a configuration.</code> | delete | stale description | restates |
| 709 | <code>///</code> | delete | stale description | restates |
| 710 | <code>/// Resolved from an [`ItemKindConfig`] via [`ItemKind::from_config`]. The</code> | keep | contract (sentence deletion in Part B) | item.rs:524 |
| 711 | <code>/// `id_pattern` is pre-compiled so indexing is regex-error-free.</code> | keep | contract | item.rs:525 |
| 727 | <code>    /// Resolve a configured kind into its declared four-tuple.</code> | delete | stale description | restates |
| 728 | <code>    ///</code> | delete | stale description | restates |
| 729 | <code>    /// `name` labels the kind (for display and `--kind` filtering only). An</code> | keep | contract (sentence deletion in Part B) | item.rs:541 |
| 730 | <code>    /// incomplete declaration is surfaced as [`ItemError::MissingRequiredFields</code> | keep | contract | item.rs:542 |
| 731 | <code>    /// and an invalid `id-pattern` regex is surfaced as</code> | keep | contract | item.rs:543 |
| 732 | <code>    /// [`ItemError::InvalidIdPattern`] rather than silently dropped.</code> | keep | contract | item.rs:544 |
| 794 | <code>        // Split the polymorphic `source` into the markdown PATH and the structu</code> | delete | covered at owner | config.rs:458 |
| 795 | <code>        // toml DESCRIPTOR; at most one is ever set (the two shapes are mutually</code> | delete | covered at owner | config.rs:458 |
| 796 | <code>        // exclusive at parse time).</code> | delete | covered at owner | config.rs:458 |
| 802 | <code>        // A project-scope kind must declare the `source` its `source-of-truth`</code> | delete | covered at owner | item.rs:440 |
| 803 | <code>        // reads from, or it cannot be indexed at project scope: a markdown-firs</code> | delete | covered at owner | item.rs:440 |
| 804 | <code>        // kind needs a markdown `source` PATH, a registry-first kind needs a</code> | delete | covered at owner | item.rs:440 |
| 805 | <code>        // structured toml `source` DESCRIPTOR. Reject a missing declaration at</code> | delete | covered at owner | item.rs:440 |
| 806 | <code>        // resolution so a misconfigured kind surfaces a typed error, not a sile</code> | delete | covered at owner | item.rs:440 |
| 807 | <code>        // empty result. The check is symmetric across both directions and branc</code> | delete | covered at owner | item.rs:440 |
| 808 | <code>        // only on `source-of-truth`, never on any kind NAME, so the engine</code> | delete | covered at owner | item.rs:1128 |
| 809 | <code>        // hardcodes no domain concept (REQ-03).</code> | delete | covered at owner | item.rs:1128 |
| 834 | <code>    /// The kind's display name.</code> | delete | restates | restates |
| 839 | <code>    /// The kind's config-declared aliases: shorthand names it may ALSO be</code> | delete | covered at owner | config.rs:401 |
| 840 | <code>    /// addressed by, beyond its registry [`name`](Self::name). Empty when the</code> | delete | covered at owner | config.rs:401 |
| 841 | <code>    /// kind declares none. Aliases are input sugar only — canonical output alwa</code> | delete | covered at owner | config.rs:401 |
| 842 | <code>    /// uses the registry name.</code> | delete | covered at owner | config.rs:401 |
| 847 | <code>    /// Whether `name` addresses this kind by its registry [`name`](Self::name) </code> | delete | restates | restates |
| 848 | <code>    /// any of its declared [`aliases`](Self::aliases).</code> | delete | restates | restates |
| 853 | <code>    /// The section slug scanned for this kind's items.</code> | delete | covered at owner | config.rs:358 |
| 858 | <code>    /// The markers an item must begin with to qualify (empty = any item).</code> | delete | covered at owner | config.rs:365 |
| 863 | <code>    /// The link-label namespaces that reference this kind by qualified id.</code> | delete | covered at owner | config.rs:369 |
| 868 | <code>    /// The kind's declared addressing scope (issue or project).</code> | delete | restates | restates |
| 873 | <code>    /// The repository-local MARKDOWN source file a project-scope, markdown-firs</code> | delete | covered at owner | config.rs:380 |
| 874 | <code>    /// kind reads its items from, or `None` for an issue-scope kind or a</code> | delete | covered at owner | config.rs:380 |
| 875 | <code>    /// registry-first kind backed by a [`toml_source`](Self::toml_source)</code> | delete | covered at owner | config.rs:380 |
| 876 | <code>    /// descriptor.</code> | delete | covered at owner | config.rs:380 |
| 881 | <code>    /// The structured TOML source descriptor a registry-first project kind read</code> | delete | covered at owner | config.rs:380 |
| 882 | <code>    /// its items from, or `None` for an issue-scope or markdown-first kind. A</code> | delete | covered at owner | config.rs:380 |
| 883 | <code>    /// registry-first project kind returns `Some(descriptor)` naming the `.toml</code> | delete | covered at owner | config.rs:380 |
| 884 | <code>    /// registry its items are projected from (its `source` is a</code> | delete | covered at owner | config.rs:380 |
| 885 | <code>    /// `{ toml = "...", table = "...", ... }` descriptor).</code> | delete | covered at owner | config.rs:380 |
| 886 | <code>    ///</code> | delete | covered at owner | config.rs:380 |
| 887 | <code>    /// When present, [`commands`](crate::commands) reads the descriptor's `toml</code> | delete | covered at owner | item.rs:1002 |
| 888 | <code>    /// file through the storage boundary and projects each table entry into an</code> | delete | covered at owner | item.rs:1002 |
| 889 | <code>    /// addressable item via [`load_toml_scope_items`].</code> | delete | covered at owner | item.rs:1002 |
| 894 | <code>    /// The kind's authoring DIRECTION (which substrate is canonical).</code> | delete | covered at owner | config.rs:591 |
| 895 | <code>    ///</code> | delete | covered at owner | config.rs:591 |
| 896 | <code>    /// `markdown-first` kinds are parsed from a markdown substrate (issue</code> | delete | covered at owner | config.rs:591 |
| 897 | <code>    /// descriptions, or a project-scope `source` file); `registry-first` kinds </code> | delete | covered at owner | config.rs:591 |
| 898 | <code>    /// projected from a structured registry. Callers route the sourcing path on</code> | delete | covered at owner | config.rs:591 |
| 899 | <code>    /// this value.</code> | delete | covered at owner | config.rs:591 |
| 904 | <code>    /// The kind as the `(section, marker, id-pattern)` triple consumed by the</code> | keep | contract | item.rs:675 |
| 905 | <code>    /// validation engine's `criterion_ids` / `label-coverage` machinery.</code> | keep | contract | item.rs:676 |
| 906 | <code>    ///</code> | keep | contract | item.rs:677 |
| 907 | <code>    /// Only the FIRST marker is returned: the engine's coverage rule accepts a</code> | keep | rationale | item.rs:678 |
| 908 | <code>    /// single `marker`, and this triple is what proves model/rule compatibility</code> | keep | rationale | item.rs:679 |
| 909 | <code>    /// (REQ-05). A kind with no markers yields `None`.</code> | keep | contract | item.rs:680 |
| 918 | <code>    /// Whether an item's text qualifies under this kind's markers.</code> | delete | covered at owner | config.rs:365 |
| 919 | <code>    ///</code> | delete | covered at owner | config.rs:365 |
| 920 | <code>    /// True when the kind declares no markers, or the text — after leading</code> | delete | covered at owner | config.rs:365 |
| 921 | <code>    /// whitespace and at most one leading GitHub-style checkbox token (see</code> | delete | covered at owner | config.rs:365 |
| 922 | <code>    /// [`text_after_checkbox`]) — begins with ANY declared marker.</code> | delete | covered at owner | config.rs:365 |
| 931 | <code>/// A leading GitHub-style task-list checkbox token skipped before a marker chec</code> | delete | covered at owner | item.rs:699 |
| 934 | <code>/// `text`, minus one leading GitHub-style task-list checkbox token, if present.</code> | keep | contract | item.rs:699 |
| 935 | <code>///</code> | keep | contract | item.rs:700 |
| 936 | <code>/// The markdown parser used for criteria projection</code> | keep | rationale | item.rs:701 |
| 937 | <code>/// ([`MarkdownContentParser`](crate::document::MarkdownContentParser)) does not</code> | keep | rationale | item.rs:702 |
| 938 | <code>/// enable pulldown-cmark's task-list extension, so a checkbox-style bullet</code> | keep | rationale | item.rs:703 |
| 939 | <code>/// (`- [ ] [hard] REQ-01: ...`) projects the checkbox as literal item text</code> | keep | rationale | item.rs:704 |
| 940 | <code>/// (`"[ ] [hard] REQ-01: ..."`) rather than stripping it. A start-anchored mark</code> | keep | rationale | item.rs:705 |
| 941 | <code>/// check (`starts_with("[hard]")`) run directly against that text never matches</code> | keep | rationale | item.rs:706 |
| 942 | <code>/// silently dropping the criterion from every marker-gated rule (`label-coverag</code> | keep | rationale | item.rs:707 |
| 943 | <code>/// `criteria-to-check`, `criteria-label-match`) and from `jit item list`</code> | keep | rationale | item.rs:708 |
| 944 | <code>/// (jit:16402e14). Skipping at most one checkbox token — `[ ]`, `[x]`, or `[X]`</code> | keep | evidence (sentence deletion in Part B) | item.rs:709 |
| 945 | <code>/// before the marker check tolerates the checkbox without changing behavior for</code> | delete | covered at owner | item.rs:699 |
| 946 | <code>/// text that never had one.</code> | delete | covered at owner | item.rs:699 |
| 956 | <code>/// Mint an addressable item's canonical qualified id under the uniform</code> | keep | evidence | item.rs:719 |
| 957 | <code>/// kind-segmented scheme (epic 2821e177 REQ-01):</code> | keep | evidence | item.rs:720 |
| 958 | <code>///</code> | keep | evidence | item.rs:721 |
| 959 | <code>/// - project scope: `@/&lt;kind&gt;/&lt;self-id&gt;`</code> | keep | contract | item.rs:722 |
| 960 | <code>/// - issue scope: `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` (`issue` is the reserve</code> | keep | contract | item.rs:723 |
| 961 | <code>///   built-in segment, never a kind name)</code> | keep | contract | item.rs:724 |
| 962 | <code>///</code> | keep | contract | item.rs:725 |
| 963 | <code>/// A pure projection over the scope, the kind, and the parsed self-id; nothing </code> | delete | covered at owner | item.rs:801 |
| 964 | <code>/// persisted (REQ-05). Every minted id carries its kind segment, so the string </code> | delete | covered at owner | item.rs:806 |
| 965 | <code>/// unique per `(scope, kind, self-id)` — the address round-trips through</code> | delete | covered at owner | item.rs:806 |
| 966 | <code>/// [`parse_kind_segmented_address`] and resolves via</code> | delete | covered at owner | item.rs:189 |
| 967 | <code>/// [`show_item`](crate::commands::ItemOps::show_item). The</code> | keep | contract (sentence deletion in Part B) | item.rs:726 |
| 968 | <code>/// `&lt;short-id&gt;/&lt;self-id&gt;` sugar remains an accepted INPUT form (expanded by</code> | keep | contract | item.rs:727 |
| 969 | <code>/// [`expand_sugar_address`]) but is never minted.</code> | keep | contract | item.rs:728 |
| 980 | <code>/// Whether `value` is a qualified item reference under the address grammar,</code> | delete | covered at owner | item.rs:739 |
| 981 | <code>/// rather than a bare self-id.</code> | delete | covered at owner | item.rs:739 |
| 982 | <code>///</code> | delete | covered at owner | item.rs:739 |
| 983 | <code>/// Used to classify the value half of a `&lt;namespace&gt;:&lt;value&gt;` link label: a</code> | keep | contract | item.rs:739 |
| 984 | <code>/// qualified value addresses a specific item and is resolved through</code> | keep | contract | item.rs:740 |
| 985 | <code>/// [`expand_sugar_address`] / [`parse_kind_segmented_address`], whereas a bare</code> | keep | contract | item.rs:741 |
| 986 | <code>/// self-id (`REQ-01`) addresses nothing (see [`unqualified_link_message`]).</code> | keep | contract | item.rs:742 |
| 987 | <code>///</code> | delete | deleted block spacing | restates |
| 988 | <code>/// Every address form carries at least one `/`: the explicit `@`-prefixed</code> | delete | covered at owner | item.rs:739 |
| 989 | <code>/// kind-segmented forms (`@/&lt;kind&gt;/&lt;self-id&gt;`,</code> | delete | covered at owner | item.rs:739 |
| 990 | <code>/// `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`) and the `&lt;short-id&gt;/&lt;self-id&gt;` sugar.</code> | delete | covered at owner | item.rs:739 |
| 991 | <code>/// bare self-id has no `/`. That single structural distinction is the</code> | delete | covered at owner | item.rs:739 |
| 992 | <code>/// qualified/unqualified boundary.</code> | delete | covered at owner | item.rs:739 |
| 997 | <code>/// The validation message for a link label whose value is a bare self-id, or</code> | keep | contract | item.rs:747 |
| 998 | <code>/// `None` when the label is qualified or `namespace` neither links a kind nor i</code> | keep | contract | item.rs:748 |
| 999 | <code>/// in `credit_namespaces` (the namespaces coverage rules credit through).</code> | keep | contract | item.rs:749 |
| 1000 | <code>///</code> | keep | contract | item.rs:750 |
| 1001 | <code>/// A bare self-id names no owning scope, so it addresses no item and credits no</code> | delete | covered at owner | validation/graph.rs:79 |
| 1002 | <code>/// coverage. The message names each qualified replacement:</code> | keep | contract (sentence deletion in Part B) | item.rs:751 |
| 1003 | <code>/// `&lt;namespace&gt;:@/&lt;kind&gt;/&lt;value&gt;` for a project-scope kind, and</code> | keep | contract | item.rs:752 |
| 1004 | <code>/// `&lt;namespace&gt;:&lt;short-id&gt;/&lt;value&gt;` for an issue-scope kind or a credit namespa</code> | keep | contract | item.rs:753 |
| 1048 | <code>/// One addressable item projected from a scope's source.</code> | keep | excluded | item.rs:797 |
| 1049 | <code>///</code> | keep | excluded | item.rs:798 |
| 1050 | <code>/// Carries the *derived* qualified id alongside the source self-id, the owning</code> | keep | excluded | item.rs:799 |
| 1051 | <code>/// scope prefix (an issue short-id or `@`), the kind name, and the raw item tex</code> | keep | excluded | item.rs:800 |
| 1052 | <code>/// Nothing here is stored — it is recomputed on demand by the indexers (REQ-05)</code> | keep | excluded | item.rs:801 |
| 1055 | <code>    /// The kind this item belongs to (display name).</code> | keep | excluded | item.rs:804 |
| 1057 | <code>    /// Derived qualified id in the uniform kind-segmented scheme:</code> | keep | excluded | item.rs:806 |
| 1058 | <code>    /// `@/&lt;kind&gt;/&lt;self-id&gt;` for a project item, `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;sel</code> | keep | excluded | item.rs:807 |
| 1059 | <code>    /// for an issue item. Because the kind is a segment, the string is unique p</code> | keep | excluded | item.rs:808 |
| 1060 | <code>    /// `(scope, kind, self-id)`: two items of different kinds sharing a scope a</code> | keep | excluded | item.rs:809 |
| 1061 | <code>    /// self-id derive DISTINCT qualified ids (`@/rule/coverage-preview` vs</code> | keep | excluded | item.rs:810 |
| 1062 | <code>    /// `@/gate/coverage-preview`).</code> | keep | excluded | item.rs:811 |
| 1064 | <code>    /// The human-authored self-id, unique within its scope for a given kind.</code> | keep | excluded | item.rs:813 |
| 1066 | <code>    /// Scope prefix this item was projected from: an issue short-id, or `@` for</code> | keep | excluded | item.rs:815 |
| 1067 | <code>    /// the project scope.</code> | keep | excluded | item.rs:816 |
| 1069 | <code>    /// The entry's parsed text, with inline markup flattened.</code> | keep | excluded | item.rs:818 |
| 1071 | <code>    /// The entry's exact source text: a markdown list entry's content without</code> | keep | excluded | item.rs:820 |
| 1072 | <code>    /// its bullet, or a registry entry's text field.</code> | keep | excluded | item.rs:821 |
| 1076 | <code>    /// `&lt;namespace&gt;:&lt;target&gt;` link labels the item carries, projected from a</code> | keep | excluded | item.rs:825 |
| 1077 | <code>    /// registry-first kind's `link-fields` mapping. Empty for markdown-sourced </code> | keep | excluded | item.rs:826 |
| 1078 | <code>    /// invariant items (links there are carried by the linking NODE, not the it</code> | keep | excluded | item.rs:827 |
| 1079 | <code>    /// in which case the field is omitted from serialized output.</code> | keep | excluded | item.rs:828 |
| 1084 | <code>/// A candidate addressable item extracted from a scope's source, before</code> | keep | contract | item.rs:833 |
| 1085 | <code>/// per-(scope, kind) uniqueness has been enforced and the qualified id derived.</code> | keep | contract | item.rs:834 |
| 1086 | <code>///</code> | delete | deleted block spacing | restates |
| 1087 | <code>/// This is the single shape every substrate (issue-scope markdown, project-scop</code> | delete | covered at owner | item.rs:966 |
| 1088 | <code>/// registry) funnels into [`derive_scope_items`], so the dedup + qualified-id</code> | delete | covered at owner | item.rs:966 |
| 1089 | <code>/// derivation lives in exactly one place (REQ-03, REQ-04, REQ-05).</code> | delete | covered at owner | item.rs:966 |
| 1092 | <code>    /// The kind this candidate belongs to (display name).</code> | delete | restates | restates |
| 1094 | <code>    /// The human-authored self-id.</code> | delete | restates | restates |
| 1096 | <code>    /// The parsed text of the item.</code> | delete | covered at owner | item.rs:818 |
| 1098 | <code>    /// The exact source text of the item (see [`AddressableItem::source`]).</code> | delete | covered at owner | item.rs:820 |
| 1100 | <code>    /// `&lt;namespace&gt;:&lt;target&gt;` link labels carried by the item (empty for markdo</code> | delete | covered at owner | item.rs:825 |
| 1101 | <code>    /// substrates; populated by a registry-first kind's `link-fields` mapping).</code> | delete | covered at owner | item.rs:825 |
| 1105 | <code>/// Enforce per-(scope, kind) self-id uniqueness over raw candidates and derive</code> | delete | covered at owner | item.rs:844 |
| 1106 | <code>/// their uniform kind-segmented qualified ids (`@/&lt;kind&gt;/&lt;self-id&gt;` for project</code> | delete | covered at owner | item.rs:844 |
| 1107 | <code>/// scope, `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` for issue scope) via</code> | delete | covered at owner | item.rs:844 |
| 1108 | <code>/// [`qualified_id`] (REQ-03, REQ-04, REQ-05).</code> | delete | covered at owner | item.rs:844 |
| 1109 | <code>///</code> | delete | deleted block spacing | restates |
| 1110 | <code>/// This is the one code path that turns extracted candidates into addressable</code> | delete | covered at owner | item.rs:844 |
| 1111 | <code>/// items, shared by [`index_items`] (issue scope) and [`index_markdown_items`]</code> | delete | covered at owner | item.rs:844 |
| 1112 | <code>/// (any scope, including project). Uniqueness is keyed on the pair `(self_id,</code> | keep | invariant (sentence deletion in Part B) | item.rs:844 |
| 1113 | <code>/// kind)`: two DIFFERENT kinds minting the same self-id in one scope coexist as</code> | keep | invariant | item.rs:845 |
| 1114 | <code>/// distinct items and derive distinct qualified-id strings (the kind is a segme</code> | keep | invariant | item.rs:846 |
| 1115 | <code>/// of the minted id), while a self-id repeated under the SAME kind in one scope</code> | keep | invariant | item.rs:847 |
| 1116 | <code>/// a [`ItemError::DuplicateSelfId`]. The same self-id under a *different* scope</code> | keep | invariant | item.rs:848 |
| 1117 | <code>/// fine because each call is scoped to one [`Scope`] (REQ-04).</code> | keep | invariant | item.rs:849 |
| 1124 | <code>    // Tracks each claimed (self-id, kind) pair. Scoped to this single scope, so</code> | delete | covered at owner | item.rs:844 |
| 1125 | <code>    // the same self-id under a different scope never collides here (REQ-04); th</code> | delete | covered at owner | item.rs:844 |
| 1126 | <code>    // kind is part of the key, so two different kinds may claim the same self-i</code> | delete | covered at owner | item.rs:844 |
| 1127 | <code>    // in this scope without colliding.</code> | delete | covered at owner | item.rs:844 |
| 1150 | <code>/// Index the addressable items of a single issue across all given kinds.</code> | delete | covered at owner | item.rs:797 |
| 1151 | <code>///</code> | delete | deleted block spacing | restates |
| 1152 | <code>/// A pure projection: parses the issue description with `parser`, and for each</code> | delete | covered at owner | item.rs:889 |
| 1153 | <code>/// kind scans its declared section's list entries, keeping those that match the</code> | delete | covered at owner | item.rs:889 |
| 1154 | <code>/// kind's markers and yield a self-id under its id-pattern. The qualified id is</code> | delete | covered at owner | item.rs:889 |
| 1155 | <code>/// derived as `@/issue/&lt;issue-short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` via the shared</code> | delete | covered at owner | item.rs:844 |
| 1156 | <code>/// [`derive_scope_items`].</code> | delete | covered at owner | item.rs:844 |
| 1157 | <code>///</code> | delete | covered at owner | item.rs:844 |
| 1158 | <code>/// Self-id uniqueness is enforced per (scope, kind) (here, the issue): a self-i</code> | delete | covered at owner | item.rs:844 |
| 1159 | <code>/// repeated under the SAME kind is an [`ItemError::DuplicateSelfId`]; the same</code> | delete | covered at owner | item.rs:844 |
| 1160 | <code>/// self-id under a *different* kind coexists. A list entry with no self-id matc</code> | delete | covered at owner | item.rs:896 |
| 1161 | <code>/// is plain prose and is skipped, never an error (REQ-06). Items are returned</code> | delete | covered at owner | item.rs:896 |
| 1162 | <code>/// in description order across kinds and sections.</code> | delete | covered at owner | item.rs:894 |
| 1174 | <code>/// Extract raw item candidates from already-parsed sections across all kinds,</code> | delete | covered at owner | item.rs:889 |
| 1175 | <code>/// in document order.</code> | delete | covered at owner | item.rs:889 |
| 1176 | <code>///</code> | delete | covered at owner | item.rs:889 |
| 1177 | <code>/// The single section-scanning path shared by every markdown substrate</code> | keep | contract | item.rs:889 |
| 1178 | <code>/// ([`index_items`] for issue descriptions, [`index_markdown_items`] for a</code> | keep | contract | item.rs:890 |
| 1179 | <code>/// project-scope source file): for each kind it scans its declared section's li</code> | keep | contract | item.rs:891 |
| 1180 | <code>/// entries, keeps those that match the kind's markers, and extracts the self-id</code> | keep | contract | item.rs:892 |
| 1181 | <code>/// under its id-pattern, slicing each entry's source text out of `document`, th</code> | keep | contract | item.rs:893 |
| 1182 | <code>/// text the sections were parsed from. Candidates are in document order; an</code> | keep | contract | item.rs:894 |
| 1183 | <code>/// entry several kinds match keeps `kinds` order. A</code> | keep | contract | item.rs:895 |
| 1184 | <code>/// line with no self-id match is plain prose and is skipped, never an error</code> | keep | contract | item.rs:896 |
| 1185 | <code>/// (REQ-06). Per-(scope, kind) uniqueness is NOT enforced here — that is</code> | keep | contract (sentence deletion in Part B) | item.rs:897 |
| 1186 | <code>/// [`derive_scope_items`]' job — so this stays a pure, reusable scanner.</code> | delete | covered at owner | item.rs:844 |
| 1204 | <code>                    // No self-id match means plain prose: skip, never error (RE</code> | delete | covered at owner | item.rs:896 |
| 1217 | <code>                            // Markdown items carry no item-side links: a markdo</code> | delete | covered at owner | item.rs:825 |
| 1218 | <code>                            // lives on the linking NODE's labels, not the addre</code> | delete | covered at owner | item.rs:825 |
| 1229 | <code>/// Index the addressable items of a scope from a standalone markdown source.</code> | delete | restates | restates |
| 1230 | <code>///</code> | delete | deleted block spacing | restates |
| 1231 | <code>/// Project-scoped kinds are markdown-first, sourced from a repository-local fil</code> | delete | covered at owner | config.rs:380 |
| 1232 | <code>/// declared in config (the path comes only from config — no filename is</code> | delete | covered at owner | config.rs:380 |
| 1233 | <code>/// hardcoded). This parses `markdown` with the SAME [`ContentParser`] and</code> | delete | covered at owner | config.rs:380 |
| 1234 | <code>/// section-scanning path (`extract_raw_items`) as issue descriptions, then runs</code> | delete | covered at owner | item.rs:889 |
| 1235 | <code>/// the candidates through the SAME [`derive_scope_items`] derivation, so</code> | delete | covered at owner | item.rs:889 |
| 1236 | <code>/// qualified-id derivation and per-(scope, kind) uniqueness (REQ-03, REQ-04,</code> | delete | covered at owner | item.rs:889 |
| 1237 | <code>/// REQ-05) are identical across substrates. With `scope = Scope::Project` each </code> | delete | covered at owner | item.rs:722 |
| 1238 | <code>/// qualified id is `@/&lt;kind&gt;/&lt;self-id&gt;` and resolution of `@/&lt;kind&gt;/&lt;self-id&gt;` </code> | delete | covered at owner | item.rs:722 |
| 1239 | <code>/// it (REQ-01). Items are returned in document order across kinds and sections.</code> | delete | covered at owner | item.rs:894 |
| 1251 | <code>/// Parse standalone markdown into the section map [`extract_raw_items`] consume</code> | delete | covered at owner | item.rs:889 |
| 1252 | <code>///</code> | delete | covered at owner | item.rs:889 |
| 1253 | <code>/// A thin wrapper over the [`ContentParser`] reusing the exact section model th</code> | delete | covered at owner | item.rs:889 |
| 1254 | <code>/// issue projection uses, so a project-scope source file is scanned identically</code> | delete | covered at owner | item.rs:889 |
| 1255 | <code>/// an issue description.</code> | delete | covered at owner | item.rs:889 |
| 1268 | <code>/// One project-scope source: a kind paired with the markdown text of its</code> | delete | covered at owner | config.rs:380 |
| 1269 | <code>/// config-declared `source` file.</code> | delete | covered at owner | config.rs:380 |
| 1270 | <code>///</code> | delete | deleted block spacing | restates |
| 1271 | <code>/// [`index_project_sources`] consumes these so several project-scope kinds (eac</code> | delete | covered at owner | item.rs:966 |
| 1272 | <code>/// reading its own file) are deduped together under the single `@` scope.</code> | delete | covered at owner | item.rs:966 |
| 1275 | <code>    /// The project-scope kind whose items this source holds.</code> | delete | restates | restates |
| 1277 | <code>    /// The markdown text of the kind's `source` file, as the caller captured it</code> | delete | restates | restates |
| 1281 | <code>/// Index every project-scope (`@`) substrate through ONE per-(scope, kind) dedu</code> | delete | covered at owner | item.rs:966 |
| 1282 | <code>/// pass.</code> | delete | covered at owner | item.rs:966 |
| 1283 | <code>///</code> | delete | covered at owner | item.rs:966 |
| 1284 | <code>/// Two substrates feed the project scope and BOTH funnel through the SAME singl</code> | delete | covered at owner | item.rs:966 |
| 1285 | <code>/// [`derive_scope_items`] call here, so per-(scope, kind) uniqueness and</code> | delete | covered at owner | item.rs:966 |
| 1286 | <code>/// qualified-id derivation are identical across them (REQ-03, REQ-04, REQ-05):</code> | delete | covered at owner | item.rs:966 |
| 1287 | <code>///</code> | delete | deleted block spacing | restates |
| 1288 | <code>/// 1. **Markdown-first** kinds (each a [`ProjectSource`]) are parsed and scanne</code> | delete | covered at owner | item.rs:889 |
| 1289 | <code>///    via the same `extract_raw_items` path as issue descriptions.</code> | delete | covered at owner | item.rs:889 |
| 1290 | <code>/// 2. **Registry-first** kinds supply their candidates directly as</code> | delete | covered at owner | config.rs:591 |
| 1291 | <code>///    `registry_items` — already projected from a structured registry, NOT a</code> | delete | covered at owner | config.rs:591 |
| 1292 | <code>///    markdown section, since the registry is their authoritative source (REQ-0</code> | delete | covered at owner | config.rs:591 |
| 1293 | <code>///</code> | delete | deleted block spacing | restates |
| 1294 | <code>/// Pooling all candidates before deriving means a self-id repeated across a</code> | keep | contract | item.rs:966 |
| 1295 | <code>/// markdown source and a registry candidate of the SAME kind is reported as a</code> | keep | contract | item.rs:967 |
| 1296 | <code>/// duplicate (REQ-03); different kinds sharing a self-id coexist and derive</code> | keep | contract | item.rs:968 |
| 1297 | <code>/// distinct qualified-id strings (the kind is a segment). Qualified-id derivati</code> | keep | contract (sentence deletion in Part B) | item.rs:969 |
| 1298 | <code>/// matches issue scope (REQ-01, REQ-05). Empty inputs yield no items (graceful)</code> | keep | contract (sentence deletion in Part B) | item.rs:970 |
| 1299 | <code>/// never an error.</code> | keep | contract | item.rs:971 |
| 1300 | <code>///</code> | delete | covered doctest | item.rs:1870 |
| 1301 | <code>/// # Examples</code> | delete | covered doctest | item.rs:1870 |
| 1302 | <code>///</code> | delete | covered doctest | item.rs:1870 |
| 1303 | <code>/// ```</code> | delete | covered doctest | item.rs:1870 |
| 1304 | <code>/// use jit::config::ItemKindConfig;</code> | delete | covered doctest | item.rs:1870 |
| 1305 | <code>/// use jit::config::{ItemKindSource, SourceOfTruth};</code> | delete | covered doctest | item.rs:1870 |
| 1306 | <code>/// use jit::document::MarkdownContentParser;</code> | delete | covered doctest | item.rs:1870 |
| 1307 | <code>/// use jit::domain::item::{</code> | delete | covered doctest | item.rs:1870 |
| 1308 | <code>///     index_project_sources, ItemKind, KindScope, ProjectSource, RawScopeItem,</code> | delete | covered doctest | item.rs:1870 |
| 1309 | <code>/// };</code> | delete | covered doctest | item.rs:1870 |
| 1310 | <code>///</code> | delete | covered doctest | item.rs:1870 |
| 1311 | <code>/// // A markdown-first kind (`definition`, sourced from the glossary).</code> | delete | covered doctest | item.rs:1870 |
| 1312 | <code>/// let kind = ItemKind::from_config(</code> | delete | covered doctest | item.rs:1870 |
| 1313 | <code>///     "definition",</code> | delete | covered doctest | item.rs:1870 |
| 1314 | <code>///     &amp;ItemKindConfig {</code> | delete | covered doctest | item.rs:1870 |
| 1315 | <code>///         section: Some("core_concepts".into()),</code> | delete | covered doctest | item.rs:1870 |
| 1316 | <code>///         id_pattern: Some("[A-Z][a-z]+".into()),</code> | delete | covered doctest | item.rs:1870 |
| 1317 | <code>///         markers: Some(vec![]),</code> | delete | covered doctest | item.rs:1870 |
| 1318 | <code>///         link_namespaces: Some(vec!["defines".into()]),</code> | delete | covered doctest | item.rs:1870 |
| 1319 | <code>///         scope: Some(KindScope::Project),</code> | delete | covered doctest | item.rs:1870 |
| 1320 | <code>///         source: Some(ItemKindSource::Path("docs/reference/glossary.md".into(</code> | delete | covered doctest | item.rs:1870 |
| 1321 | <code>///         source_of_truth: Some(SourceOfTruth::MarkdownFirst),</code> | delete | covered doctest | item.rs:1870 |
| 1322 | <code>///         aliases: None,</code> | delete | covered doctest | item.rs:1870 |
| 1323 | <code>///     },</code> | delete | covered doctest | item.rs:1870 |
| 1324 | <code>/// )</code> | delete | covered doctest | item.rs:1870 |
| 1325 | <code>/// .unwrap();</code> | delete | covered doctest | item.rs:1870 |
| 1326 | <code>/// let sources = vec![ProjectSource {</code> | delete | covered doctest | item.rs:1870 |
| 1327 | <code>///     kind,</code> | delete | covered doctest | item.rs:1870 |
| 1328 | <code>///     markdown: "## Core Concepts\n\n- State: current lifecycle stage\n".to_st</code> | delete | covered doctest | item.rs:1870 |
| 1329 | <code>/// }];</code> | delete | covered doctest | item.rs:1870 |
| 1330 | <code>/// // A registry-first candidate (an invariant) is supplied directly.</code> | delete | covered doctest | item.rs:1870 |
| 1331 | <code>/// let registry = vec![RawScopeItem {</code> | delete | covered doctest | item.rs:1870 |
| 1332 | <code>///     kind: "invariant".to_string(),</code> | delete | covered doctest | item.rs:1870 |
| 1333 | <code>///     self_id: "atomic-writes".to_string(),</code> | delete | covered doctest | item.rs:1870 |
| 1334 | <code>///     text: "all writes are atomic".to_string(),</code> | delete | covered doctest | item.rs:1870 |
| 1335 | <code>///     source: "all writes are atomic".to_string(),</code> | delete | covered doctest | item.rs:1870 |
| 1336 | <code>///     links: Vec::new(),</code> | delete | covered doctest | item.rs:1870 |
| 1337 | <code>/// }];</code> | delete | covered doctest | item.rs:1870 |
| 1338 | <code>/// let items = index_project_sources(&amp;sources, registry, &amp;MarkdownContentParser</code> | delete | covered doctest | item.rs:1870 |
| 1339 | <code>/// let qids: Vec&lt;&amp;str&gt; = items.iter().map(&#124;i&#124; i.qualified_id.as_str()).collect(</code> | delete | covered doctest | item.rs:1870 |
| 1340 | <code>/// assert!(qids.contains(&amp;"@/definition/State"));</code> | delete | covered doctest | item.rs:1870 |
| 1341 | <code>/// assert!(qids.contains(&amp;"@/invariant/atomic-writes"));</code> | delete | covered doctest | item.rs:1870 |
| 1342 | <code>/// ```</code> | delete | covered doctest | item.rs:1870 |
| 1363 | <code>/// Project a registry-first kind's `.toml` source into raw scope candidates</code> | delete | covered at owner | config.rs:551 |
| 1364 | <code>/// through its declared field mapping.</code> | delete | covered at owner | config.rs:551 |
| 1365 | <code>///</code> | delete | covered at owner | config.rs:551 |
| 1366 | <code>/// This is the generic analogue of the hard-wired invariant projection: it take</code> | delete | history | history |
| 1367 | <code>/// the already-read `toml_content` (the file I/O happens in the command layer</code> | delete | covered at owner | config.rs:568 |
| 1368 | <code>/// through the storage boundary, so this stays a PURE function) and maps each</code> | delete | covered at owner | config.rs:568 |
| 1369 | <code>/// entry of the descriptor's named array-of-tables into a [`RawScopeItem`]:</code> | delete | covered at owner | config.rs:551 |
| 1370 | <code>/// `id-field` -&gt; self-id (so the derived qualified id is `@/&lt;kind&gt;/&lt;self-id&gt;`),</code> | delete | covered at owner | config.rs:551 |
| 1371 | <code>/// `text-field` -&gt; text, and each `link-fields` entry -&gt; `&lt;namespace&gt;:&lt;target&gt;`</code> | delete | covered at owner | config.rs:551 |
| 1372 | <code>/// link labels (the mapped field may be a single string or an array of strings)</code> | delete | covered at owner | config.rs:551 |
| 1373 | <code>/// `kind_name` tags every candidate so the derived item reports the right kind.</code> | delete | restates | restates |
| 1374 | <code>///</code> | delete | deleted block spacing | restates |
| 1375 | <code>/// Graceful vs. typed-error contract:</code> | delete | restates | restates |
| 1376 | <code>/// - A missing `table` key yields NO items (an empty registry, like an absent</code> | keep | contract | item.rs:992 |
| 1377 | <code>///   file), never an error.</code> | keep | contract | item.rs:993 |
| 1378 | <code>/// - A malformed file is [`ItemError::TomlSourceParse`].</code> | keep | contract | item.rs:994 |
| 1379 | <code>/// - An entry missing the mapped `id-field` is</code> | keep | contract | item.rs:995 |
| 1380 | <code>///   [`ItemError::TomlSourceMissingField`]; the `text-field` is OPTIONAL and,</code> | keep | contract | item.rs:996 |
| 1381 | <code>///   when absent, falls back to the id-field value (so a description-less rule</code> | keep | contract | item.rs:997 |
| 1382 | <code>///   projects its `name` as display text). A mapped field of an unexpected TOML</code> | keep | contract | item.rs:998 |
| 1383 | <code>///   type is [`ItemError::TomlSourceFieldType`].</code> | keep | contract | item.rs:999 |
| 1384 | <code>/// - An entry that simply lacks a mapped LINK field contributes no labels for i</code> | keep | contract | item.rs:1000 |
| 1385 | <code>///   (graceful) — only the addressing fields are mandatory.</code> | keep | contract | item.rs:1001 |
| 1386 | <code>///</code> | delete | covered doctest | item.rs:1918 |
| 1387 | <code>/// # Examples</code> | delete | covered doctest | item.rs:1918 |
| 1388 | <code>///</code> | delete | covered doctest | item.rs:1918 |
| 1389 | <code>/// ```</code> | delete | covered doctest | item.rs:1918 |
| 1390 | <code>/// use jit::config::TomlSourceDescriptor;</code> | delete | covered doctest | item.rs:1918 |
| 1391 | <code>/// use jit::domain::item::load_toml_scope_items;</code> | delete | covered doctest | item.rs:1918 |
| 1392 | <code>///</code> | delete | covered doctest | item.rs:1918 |
| 1393 | <code>/// let descriptor = TomlSourceDescriptor {</code> | delete | covered doctest | item.rs:1918 |
| 1394 | <code>///     toml: "policies.toml".into(),</code> | delete | covered doctest | item.rs:1918 |
| 1395 | <code>///     table: "policies".into(),</code> | delete | covered doctest | item.rs:1918 |
| 1396 | <code>///     id_field: "id".into(),</code> | delete | covered doctest | item.rs:1918 |
| 1397 | <code>///     text_field: "statement".into(),</code> | delete | covered doctest | item.rs:1918 |
| 1398 | <code>///     link_fields: [("enforces".to_string(), "enforced-by".to_string())]</code> | delete | covered doctest | item.rs:1918 |
| 1399 | <code>///         .into_iter()</code> | delete | covered doctest | item.rs:1918 |
| 1400 | <code>///         .collect(),</code> | delete | covered doctest | item.rs:1918 |
| 1401 | <code>/// };</code> | delete | covered doctest | item.rs:1918 |
| 1402 | <code>/// let content = "\</code> | delete | covered doctest | item.rs:1918 |
| 1403 | <code>/// [[policies]]\n\</code> | delete | covered doctest | item.rs:1918 |
| 1404 | <code>/// id = \"POL-01\"\n\</code> | delete | covered doctest | item.rs:1918 |
| 1405 | <code>/// statement = \"all writes are atomic\"\n\</code> | delete | covered doctest | item.rs:1918 |
| 1406 | <code>/// enforced-by = [\"cargo-ci\"]\n";</code> | delete | covered doctest | item.rs:1918 |
| 1407 | <code>/// let rows = load_toml_scope_items("policy", &amp;descriptor, content).unwrap();</code> | delete | covered doctest | item.rs:1918 |
| 1408 | <code>/// assert_eq!(rows.len(), 1);</code> | delete | covered doctest | item.rs:1918 |
| 1409 | <code>/// assert_eq!(rows[0].self_id, "POL-01");</code> | delete | covered doctest | item.rs:1918 |
| 1410 | <code>/// assert_eq!(rows[0].links, vec!["enforces:cargo-ci".to_string()]);</code> | delete | covered doctest | item.rs:1918 |
| 1411 | <code>/// ```</code> | delete | covered doctest | item.rs:1918 |
| 1423 | <code>    // A missing table is an empty registry (graceful), mirroring an absent file</code> | delete | covered at owner | item.rs:992 |
| 1441 | <code>/// Map one TOML table entry into a [`RawScopeItem`] through `descriptor`'s fiel</code> | delete | covered at owner | config.rs:551 |
| 1442 | <code>/// mapping (the per-entry core of [`load_toml_scope_items`]).</code> | delete | covered at owner | config.rs:551 |
| 1449 | <code>    // The text field is OPTIONAL: an entry lacking it falls back to its self-id</code> | delete | covered at owner | item.rs:996 |
| 1450 | <code>    // (the id-field value), so a description-less rule projects its `name` as</code> | delete | covered at owner | item.rs:996 |
| 1451 | <code>    // display text. A present-but-wrong-type field is still a typed error.</code> | delete | covered at owner | item.rs:996 |
| 1454 | <code>    // Link fields iterate in namespace order (BTreeMap) for deterministic label</code> | delete | covered at owner | config.rs:581 |
| 1472 | <code>/// Read a required string `field` from a TOML entry, or a typed error naming th</code> | delete | restates | restates |
| 1473 | <code>/// missing field / wrong type.</code> | delete | restates | restates |
| 1498 | <code>/// Read an OPTIONAL string `field` from a TOML entry: `Ok(None)` when the field</code> | delete | covered at owner | item.rs:995 |
| 1499 | <code>/// is absent (the caller supplies a fallback), `Ok(Some(_))` when present as a</code> | delete | covered at owner | item.rs:995 |
| 1500 | <code>/// string, and a typed [`ItemError::TomlSourceFieldType`] when present as a</code> | delete | covered at owner | item.rs:995 |
| 1501 | <code>/// non-string. Used for the display `text-field`, which falls back to the</code> | delete | covered at owner | item.rs:996 |
| 1502 | <code>/// id-field value when unset (so a description-less rule projects its name).</code> | delete | covered at owner | item.rs:996 |
| 1522 | <code>/// Project one mapped link `field` of a TOML entry into `&lt;namespace&gt;:&lt;target&gt;`</code> | delete | covered at owner | config.rs:551 |
| 1523 | <code>/// labels (a single string or an array of strings); an absent field is graceful</code> | delete | covered at owner | config.rs:551 |
| 1537 | <code>    // An absent link field contributes no labels (graceful).</code> | delete | covered at owner | item.rs:1000 |
| 1555 | <code>/// Resolve the effective set of item kinds from an optional config registry.</code> | delete | restates | restates |
| 1556 | <code>///</code> | delete | deleted block spacing | restates |
| 1557 | <code>/// The engine bakes in no domain defaults: when the registry is `None` (no</code> | keep | contract | item.rs:1128 |
| 1558 | <code>/// `[item_kinds]` table) the kind set is EMPTY. Kinds are authored entirely in </code> | keep | contract | item.rs:1129 |
| 1559 | <code>/// config table, which a profile package may contribute as a complete, editable</code> | keep | contract | item.rs:1130 |
| 1560 | <code>/// set. When the registry is present it is used verbatim (each entry resolved t</code> | keep | contract | item.rs:1131 |
| 1561 | <code>/// [`ItemKind::from_config`]); the caller opts in to every kind it wants.</code> | keep | contract | item.rs:1132 |
| 1562 | <code>///</code> | keep | contract | item.rs:1133 |
| 1563 | <code>/// Kinds are returned in name order for deterministic output.</code> | keep | contract | item.rs:1134 |
| 1580 | <code>/// Resolve a kind name OR one of its config-declared aliases to the kind's</code> | delete | covered at owner | config.rs:401 |
| 1581 | <code>/// canonical registry name.</code> | delete | covered at owner | config.rs:401 |
| 1582 | <code>///</code> | delete | covered at owner | config.rs:401 |
| 1583 | <code>/// An alias is accepted anywhere a kind name is (the kind segment of an address</code> | delete | covered at owner | config.rs:401 |
| 1584 | <code>/// or a `--kind` filter); this maps whatever the caller typed back to the</code> | delete | covered at owner | config.rs:401 |
| 1585 | <code>/// registry name so downstream matching — which always compares against the</code> | delete | covered at owner | config.rs:401 |
| 1586 | <code>/// canonical [`AddressableItem::kind`] — works uniformly. Returns `None` when</code> | delete | covered at owner | config.rs:401 |
| 1587 | <code>/// `name` matches no kind by name or alias, leaving the caller to report a</code> | delete | covered at owner | config.rs:401 |
| 1588 | <code>/// descriptive not-found error. A pure lookup over its `kinds` parameter: no ki</code> | delete | covered at owner | config.rs:401 |
| 1589 | <code>/// identity is baked into this module.</code> | delete | covered at owner | item.rs:1128 |
| 1597 | <code>/// The `(section, marker, id-pattern)` triple a named kind expands to, as owned</code> | delete | restates | restates |
| 1598 | <code>/// strings ready to splice into a free-form rule config.</code> | delete | restates | restates |
| 1599 | <code>///</code> | delete | deleted block spacing | restates |
| 1600 | <code>/// This is the SAME triple [`ItemKind::as_triple`] exposes (the engine's</code> | keep | rationale | item.rs:1158 |
| 1601 | <code>/// `criterion_ids` / `label-coverage` machinery consumes exactly these three</code> | keep | rationale | item.rs:1159 |
| 1602 | <code>/// keys), captured here as owned values so rule-declaration loading can rewrite</code> | keep | rationale | item.rs:1160 |
| 1603 | <code>/// assert table without holding a borrow. `marker` is `None` when the kind</code> | keep | rationale (sentence deletion in Part B) | item.rs:1161 |
| 1604 | <code>/// declares no marker.</code> | delete | covered at owner | item.rs:675 |
| 1607 | <code>    /// Section slug whose list items hold the kind's items.</code> | delete | covered at owner | config.rs:358 |
| 1609 | <code>    /// The kind's first marker, or `None` when it declares none.</code> | delete | covered at owner | item.rs:675 |
| 1611 | <code>    /// Regex extracting a self-id from an item's text.</code> | delete | covered at owner | config.rs:361 |
| 1615 | <code>/// Expand a named kind from the config registry into its `(section, marker,</code> | delete | covered at owner | item.rs:675 |
| 1616 | <code>/// id-pattern)` [`KindTriple`].</code> | delete | covered at owner | item.rs:675 |
| 1617 | <code>///</code> | delete | deleted block spacing | restates |
| 1618 | <code>/// This is the ONE kind→triple resolver shared by every declaration loader that</code> | keep | contract | item.rs:1169 |
| 1619 | <code>/// `kind =` sugar: it resolves the kind through [`ItemKind::from_config`] (so</code> | keep | contract | item.rs:1170 |
| 1620 | <code>/// declared values and id-pattern validation are applied identically to indexin</code> | keep | contract | item.rs:1171 |
| 1621 | <code>/// and returns the same triple [`ItemKind::as_triple`] exposes. The engine then</code> | keep | contract (sentence deletion in Part B) | item.rs:1172 |
| 1622 | <code>/// consumes the triple and never sees the kind NAME, keeping it domain-agnostic</code> | delete | covered at owner | item.rs:1128 |
| 1623 | <code>/// (REQ-05). A name absent from `registry` is an [`ItemError::UnknownKind`]; a</code> | keep | contract (sentence deletion in Part B) | item.rs:1173 |
| 1624 | <code>/// `None` registry has no declared kinds, so any name is unknown.</code> | keep | contract | item.rs:1174 |
| 1753 | <code>    /// The four canonical kinds, in name order (the package-supplied set).</code> | delete | restates | restates |
| 1894 | <code>        // REQ-01: qualified id is the uniform kind-segmented address, a pure</code> | delete | covered at owner | item.rs:719 |
| 1895 | <code>        // projection over (scope, kind, self-id).</code> | delete | covered at owner | item.rs:719 |
| 1914 | <code>        // The kind-segmented parser is the qualified-address parser: an explici</code> | delete | covered at owner | item.rs:189 |
| 1915 | <code>        // into its (scope, kind, self-id) triple, and a bare self-id is rejecte</code> | delete | covered at owner | item.rs:189 |
| 1931 | <code>        // The qualified/unqualified boundary the link classifiers rely on.</code> | delete | covered at owner | item.rs:739 |
| 1959 | <code>        // REQ-06: a list line with no self-id is plain prose, not an error.</code> | delete | covered at owner | item.rs:896 |
| 1972 | <code>        // An unmarked criterion line is ignored by a marker-gated kind.</code> | delete | covered at owner | config.rs:365 |
| 1983 | <code>    // --- checkbox-prefixed criteria (jit:16402e14) --------------------------</code> | keep | evidence | item.rs:1525 |
| 2009 | <code>        // jit:16402e14 REQ-01/REQ-02: a GitHub task-list checkbox ahead of the</code> | keep | evidence | item.rs:1551 |
| 2010 | <code>        // marker (`- [ ] [hard] ...`, `- [x] [hard] ...`) does not hide the</code> | keep | evidence | item.rs:1552 |
| 2011 | <code>        // criterion from the item projection.</code> | keep | evidence | item.rs:1553 |
| 2031 | <code>        // REQ-02: self-id uniqueness within an issue is validated.</code> | delete | covered at owner | item.rs:844 |
| 2042 | <code>        // REQ-01: two DIFFERENT kinds minting the same self-id coexist as two</code> | delete | covered at owner | item.rs:844 |
| 2043 | <code>        // distinct items — uniqueness is keyed on (self_id, kind), not self_id</code> | delete | covered at owner | item.rs:844 |
| 2044 | <code>        // alone, so this is not a collision.</code> | delete | covered at owner | item.rs:844 |
| 2048 | <code>                // Read the SAME section so both kinds see REQ-01.</code> | delete | restates | restates |
| 2064 | <code>        // The marker-gated requirement kind and the unmarked `custom-decision` </code> | delete | restates | restates |
| 2065 | <code>        // claim REQ-01 from the same line; both are returned.</code> | delete | restates | restates |
| 2071 | <code>        // The kind is a segment of the minted id, so the two coexisting items d</code> | delete | covered at owner | item.rs:806 |
| 2072 | <code>        // DISTINCT qualified ids that differ only by that segment.</code> | delete | covered at owner | item.rs:806 |
| 2091 | <code>        // REQ-01: a kind defined entirely by config (a name the engine has neve</code> | delete | covered at owner | item.rs:1128 |
| 2092 | <code>        // heard of) indexes purely from its four-tuple, proving no kind name is</code> | delete | covered at owner | item.rs:1128 |
| 2093 | <code>        // hardcoded in indexing logic.</code> | delete | covered at owner | item.rs:1128 |
| 2138 | <code>        // REQ-05: the requirement kind expands to the SAME (section, marker,</code> | delete | covered at owner | item.rs:675 |
| 2139 | <code>        // id-pattern) triple the label-coverage rule uses by default.</code> | delete | covered at owner | item.rs:675 |
| 2152 | <code>        // An alias declared on a kind resolves to that kind's registry name, as</code> | delete | covered at owner | config.rs:401 |
| 2153 | <code>        // does the registry name itself; an unknown token resolves to nothing.</code> | delete | covered at owner | config.rs:401 |
| 2165 | <code>        // Alias and registry name both resolve to the registry name.</code> | delete | covered at owner | config.rs:401 |
| 2168 | <code>        // A kind with no alias still resolves by its registry name.</code> | delete | covered at owner | config.rs:401 |
| 2173 | <code>        // An unknown token (neither a name nor an alias) resolves to nothing.</code> | delete | covered at owner | config.rs:401 |
| 2180 | <code>        // No `[item_kinds]` table -&gt; no kinds. The engine bakes in no domain</code> | delete | covered at owner | item.rs:1128 |
| 2181 | <code>        // defaults; kinds are authored entirely in config (for example, by an a</code> | delete | covered at owner | item.rs:1128 |
| 2187 | <code>        // The complete fixture table resolves to the four canonical kinds, in</code> | delete | covered at owner | item.rs:1134 |
| 2188 | <code>        // name order — each through the generic `from_config` path.</code> | delete | covered at owner | item.rs:1134 |
| 2235 | <code>        // The shipped decision kind: section `decisions`, no marker,</code> | delete | restates | restates |
| 2236 | <code>        // `per` link namespace, issue-scoped, markdown-first.</code> | delete | restates | restates |
| 2251 | <code>        // The shipped invariant kind: project-scoped, registry-first, `enforces</code> | delete | restates | restates |
| 2252 | <code>        // link namespace, and NO markdown `source` file (items come from the to</code> | delete | restates | restates |
| 2253 | <code>        // registry named by its descriptor).</code> | delete | restates | restates |
| 2264 | <code>        // Symmetric to the markdown-first source requirement (REQ-03): a</code> | delete | covered at owner | item.rs:440 |
| 2265 | <code>        // registry-first project kind must declare a toml `source` descriptor, </code> | delete | covered at owner | item.rs:440 |
| 2266 | <code>        // is rejected at resolution with a typed MissingProjectSource — never a</code> | delete | covered at owner | item.rs:440 |
| 2267 | <code>        // silent empty result.</code> | delete | covered at owner | item.rs:440 |
| 2268 | <code>        // A custom `policy` kind, absent from the default package.</code> | delete | restates | restates |
| 2280 | <code>        // No descriptor → rejected (the registry-first analogue of a missing</code> | delete | covered at owner | item.rs:440 |
| 2281 | <code>        // markdown source).</code> | delete | covered at owner | item.rs:440 |
| 2285 | <code>        // With a toml descriptor → accepted; the descriptor is exposed by</code> | delete | restates | restates |
| 2286 | <code>        // `toml_source`, and no markdown `source` path is set.</code> | delete | restates | restates |
| 2303 | <code>        // REQ-03: the canonical `invariant` kind carries a toml `source` descri</code> | delete | restates | restates |
| 2304 | <code>        // naming `.jit/invariants.toml`, so it routes through the GENERIC</code> | delete | restates | restates |
| 2305 | <code>        // registry-first path. The descriptor maps `id`/`statement` and NO</code> | delete | restates | restates |
| 2306 | <code>        // link-fields, so each item's links stay empty.</code> | delete | restates | restates |
| 2324 | <code>        // REQ-03: the `invariant` NAME carries no special routing. A</code> | delete | covered at owner | item.rs:1128 |
| 2325 | <code>        // config-declared `invariant` kind resolves as ordinary config like any</code> | delete | covered at owner | item.rs:1128 |
| 2326 | <code>        // other name, because the engine hardcodes no domain concept.</code> | delete | covered at owner | item.rs:1128 |
| 2335 | <code>        // Markdown-first project `invariant` with a source is an ordinary</code> | delete | restates | restates |
| 2336 | <code>        // markdown-first project kind.</code> | delete | restates | restates |
| 2349 | <code>        // Registry-first issue-scoped `invariant` is an ordinary issue-scope ki</code> | delete | restates | restates |
| 2350 | <code>        // (the project-source requirement does not apply to issue scope).</code> | delete | restates | restates |
| 2361 | <code>        // The guard still fires for a markdown-first project kind with no sourc</code> | delete | covered at owner | item.rs:440 |
| 2362 | <code>        // `doc-req` is a custom kind.</code> | delete | covered at owner | item.rs:440 |
| 2379 | <code>        // Both substrates dedup through one pass: a markdown source and a</code> | delete | covered at owner | item.rs:966 |
| 2380 | <code>        // registry-derived candidate both surface under `@/&lt;kind&gt;/&lt;self-id&gt;`.</code> | delete | covered at owner | item.rs:966 |
| 2400 | <code>        // A self-id shared by a markdown source and a registry candidate of the</code> | delete | covered at owner | item.rs:844 |
| 2401 | <code>        // SAME kind collides in the single project-scope dedup pass (REQ-03):</code> | delete | covered at owner | item.rs:844 |
| 2402 | <code>        // pooling across substrates does not bypass per-(scope, kind) uniquenes</code> | delete | covered at owner | item.rs:844 |
| 2432 | <code>        // REQ-02: id-field -&gt; self-id, text-field -&gt; text, and a string-array l</code> | delete | covered at owner | config.rs:551 |
| 2433 | <code>        // field -&gt; `&lt;namespace&gt;:&lt;target&gt;` labels; a single-string link field ma</code> | delete | covered at owner | config.rs:551 |
| 2434 | <code>        // one label.</code> | delete | covered at owner | config.rs:551 |
| 2455 | <code>        // A single string link value yields exactly one label.</code> | delete | covered at owner | config.rs:551 |
| 2461 | <code>        // A file with no matching table is an empty registry, never an error.</code> | delete | covered at owner | item.rs:992 |
| 2469 | <code>        // An entry lacking the mapped link field contributes no labels (only th</code> | delete | covered at owner | item.rs:1000 |
| 2470 | <code>        // addressing fields are mandatory).</code> | delete | covered at owner | item.rs:1000 |
| 2479 | <code>        // A missing mapped id-field is a typed, descriptive error naming the fi</code> | delete | covered at owner | item.rs:995 |
| 2490 | <code>        // REQ-03: the text-field is optional. An entry lacking it projects its</code> | delete | covered at owner | item.rs:995 |
| 2491 | <code>        // id-field value as display text (a description-less rule shows its</code> | delete | covered at owner | item.rs:995 |
| 2492 | <code>        // name), rather than erroring. A `rule`-shaped descriptor whose</code> | delete | covered at owner | item.rs:995 |
| 2493 | <code>        // text-field is `description`, with an entry that omits it, exercises t</code> | delete | history | history |
| 2494 | <code>        // fallback the item-kind flip relies on.</code> | delete | history | history |
| 2513 | <code>        // Name fallback: the description-less rule's text is its self-id.</code> | delete | covered at owner | item.rs:1036 |
| 2520 | <code>        // A present-but-non-string text-field is still a typed field-type error</code> | delete | covered at owner | item.rs:998 |
| 2521 | <code>        // (the fallback only covers an ABSENT field, not a malformed one).</code> | delete | covered at owner | item.rs:998 |
| 2532 | <code>        // A link field that is neither a string nor an array of strings is a ty</code> | delete | covered at owner | item.rs:998 |
| 2533 | <code>        // field-type error.</code> | delete | covered at owner | item.rs:998 |
| 2551 | <code>        // The canonical kind set indexes a `## Decisions`</code> | delete | covered at owner | item.rs:889 |
| 2552 | <code>        // section's D-NN lines through the same generic parse path as requireme</code> | delete | covered at owner | item.rs:889 |
| 2572 | <code>        // Returned in name order.</code> | delete | covered at owner | item.rs:894 |
| 2580 | <code>        // REQ-02: expanding a named kind yields the SAME triple as_triple expos</code> | delete | covered at owner | item.rs:675 |
| 2581 | <code>        // so the `kind=` sugar and the inline form resolve identically.</code> | delete | covered at owner | item.rs:675 |
| 2594 | <code>        // A declared kind expands with the values its configuration supplies.</code> | delete | restates | restates |
| 2612 | <code>        // No markers declared -&gt; no marker in the triple.</code> | delete | covered at owner | item.rs:675 |
| 2618 | <code>        // The constraint: an undeclared kind reference is a typed error.</code> | delete | covered at owner | item.rs:1173 |
| 2623 | <code>        // A None registry likewise has no declared kinds.</code> | delete | covered at owner | item.rs:1173 |
| 2660 | <code>        // REQ-01: `@` is the project scope sentinel; anything else is an issue </code> | delete | covered at owner | item.rs:25 |
| 2673 | <code>        // Project scope derivation retains the local scope and extracted ID and</code> | delete | restates | restates |
| 2674 | <code>        // uses the canonical qualified-ID projection.</code> | delete | restates | restates |
| 2688 | <code>        // A project-scoped markdown source follows the parse, extract, and deri</code> | delete | covered at owner | item.rs:889 |
| 2689 | <code>        // path, with its qualified ID produced by the canonical projection.</code> | delete | covered at owner | item.rs:722 |
| 2694 | <code>        // The prose line without a self-id is skipped (REQ-06).</code> | delete | covered at owner | item.rs:896 |
| 2705 | <code>        // REQ-03: a self-id repeated within ONE scope is a duplicate, not silen</code> | delete | covered at owner | item.rs:844 |
| 2706 | <code>        // resolved to one.</code> | delete | covered at owner | item.rs:844 |
| 2726 | <code>        // REQ-03: uniqueness is keyed on (self_id, kind), so two DIFFERENT kind</code> | delete | covered at owner | item.rs:844 |
| 2727 | <code>        // minting the same self-id in one scope coexist rather than colliding.</code> | delete | covered at owner | item.rs:844 |
| 2737 | <code>        // The kind is a segment of the minted id, so the two coexisting items d</code> | delete | covered at owner | item.rs:806 |
| 2738 | <code>        // DISTINCT qualified ids.</code> | delete | covered at owner | item.rs:806 |
| 2746 | <code>        // REQ-01: `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id&gt;` carries `&lt;name&gt;` structurally, wit</code> | delete | covered at owner | item.rs:52 |
| 2747 | <code>        // no resolution against any declared project identity.</code> | delete | covered at owner | item.rs:52 |
| 2756 | <code>        // REQ-01: bare `@` always binds to the local project, whether or not a</code> | delete | covered at owner | item.rs:73 |
| 2757 | <code>        // local name is declared, consuming the already-parsed scope token.</code> | delete | covered at owner | item.rs:73 |
| 2770 | <code>        // REQ-01: `AddressScope::NamedProject("acme")` binds identically to the</code> | delete | covered at owner | item.rs:62 |
| 2771 | <code>        // bare-`@` local scope when "acme" is the declared local project name.</code> | delete | covered at owner | item.rs:62 |
| 2782 | <code>        // REQ-02: a named-project reference to a project OTHER than the local o</code> | delete | covered at owner | item.rs:62 |
| 2783 | <code>        // is syntactically valid but not resolvable, and the error names it and</code> | delete | covered at owner | item.rs:62 |
| 2784 | <code>        // states resolution is local-only with no remote attempt.</code> | delete | covered at owner | item.rs:62 |
| 2803 | <code>        // REQ-02: with no local project name declared at all, ANY named-project</code> | delete | covered at owner | item.rs:62 |
| 2804 | <code>        // reference is not resolvable.</code> | delete | covered at owner | item.rs:62 |
| 2816 | <code>        // Issue-scoped addresses carry no project identity, so the binding leav</code> | delete | covered at owner | item.rs:69 |
| 2817 | <code>        // them untouched regardless of the declared local project name.</code> | delete | covered at owner | item.rs:69 |
| 2834 | <code>        // REQ-01: `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` parses into</code> | delete | covered at owner | item.rs:189 |
| 2835 | <code>        // (Scope::Issue(short_id), kind, self_id); `issue` is a reserved segmen</code> | delete | covered at owner | item.rs:189 |
| 2844 | <code>        // REQ-02: an empty kind segment is a typed error naming the input.</code> | delete | covered at owner | item.rs:201 |
| 2845 | <code>        let err = parse_kind_segmented_address("@//REQ-01").unwrap_err();</code> | not-a-comment | string literal |  |
| 2848 | <code>                assert_eq!(address, "@//REQ-01");</code> | not-a-comment | string literal |  |
| 2857 | <code>        // REQ-02: an empty self-id segment is a typed error naming the input.</code> | delete | covered at owner | item.rs:201 |
| 2870 | <code>        // REQ-02: a 4-segment form whose first segment isn't `issue` is rejecte</code> | delete | covered at owner | item.rs:201 |
| 2871 | <code>        // naming the offending segment.</code> | delete | covered at owner | item.rs:201 |
| 2885 | <code>        // Not `@`-prefixed at all: still a typed error, not a panic.</code> | delete | covered at owner | item.rs:201 |
| 2892 | <code>        // Too few segments (only a kind, no self-id at all) is rejected.</code> | delete | covered at owner | item.rs:201 |
| 2896 | <code>        // Too many segments (neither the 2- nor 4-segment shape) is rejected.</code> | delete | covered at owner | item.rs:201 |
| 2903 | <code>        // The issue-item form is defined only for the bare `@` scope.</code> | delete | covered at owner | item.rs:194 |
| 2911 | <code>        // `issue` is reserved and never a kind name, even in the 2-segment form</code> | delete | covered at owner | item.rs:194 |
| 2923 | <code>        let err = parse_kind_segmented_address("@/issue//requirement/REQ-01").un</code> | not-a-comment | string literal |  |
| 2934 | <code>        // The colon is reserved for the label `namespace:value` separator and i</code> | delete | covered at owner | item.rs:201 |
| 2935 | <code>        // never valid inside an address, in either project or issue form.</code> | delete | covered at owner | item.rs:201 |
| 2965 | <code>        // REQ-04: the SAME self-id under two different scopes does not conflict</code> | delete | covered at owner | item.rs:806 |
| 2966 | <code>        // yields two distinct qualified ids.</code> | delete | covered at owner | item.rs:806 |
| 2977 | <code>        // Distinct qualified ids: the issue-scope address carries the reserved</code> | delete | covered at owner | item.rs:722 |
| 2978 | <code>        // `issue` segment and short-id, the project one carries the bare `@`.</code> | delete | covered at owner | item.rs:722 |
| 2986 | <code>        // Both minted ids carry the `@` sentinel; the issue form's `/issue/`</code> | delete | covered at owner | item.rs:722 |
| 2987 | <code>        // segment is what distinguishes it from the project form.</code> | delete | covered at owner | item.rs:722 |
| 2994 | <code>        // REQ-01: a self-id matching exactly one issue-scoped kind's id-pattern</code> | delete | covered at owner | item.rs:299 |
| 2995 | <code>        // expands to that kind, with the address's short-id carried as</code> | delete | covered at owner | item.rs:299 |
| 2996 | <code>        // AddressScope::Issue and self_id passed through verbatim.</code> | delete | covered at owner | item.rs:299 |
| 3010 | <code>        // REQ-02: a self-id matching no issue-scoped kind's id-pattern is a</code> | delete | covered at owner | item.rs:302 |
| 3011 | <code>        // distinct typed error, not the ambiguous-match error.</code> | delete | covered at owner | item.rs:302 |
| 3025 | <code>        // REQ-03: two ISSUE-scoped kinds with deliberately overlapping</code> | delete | covered at owner | item.rs:303 |
| 3026 | <code>        // id-patterns both match "X-1"; the error names every matching</code> | delete | covered at owner | item.rs:303 |
| 3027 | <code>        // candidate kind, not just the first.</code> | delete | covered at owner | item.rs:303 |
| 3072 | <code>        // REQ-04: `invariant` is project-scoped and shares `requirement`'s exac</code> | delete | covered at owner | item.rs:289 |
| 3073 | <code>        // id-pattern, but is excluded from candidate matching regardless of the</code> | delete | covered at owner | item.rs:289 |
| 3074 | <code>        // pattern match — only the issue-scoped `requirement` kind is selected.</code> | delete | covered at owner | item.rs:289 |
| 3084 | <code>        // Not a two-segment sugar form at all: a typed error, not a panic.</code> | delete | covered at owner | item.rs:307 |
| 3091 | <code>        // The colon is reserved for the label `namespace:value` separator and i</code> | delete | covered at owner | item.rs:308 |
| 3092 | <code>        // never valid inside an address.</code> | delete | covered at owner | item.rs:308 |

## Part B

The incoming diff was empty. These rows come from the post-audit zero-context diff. The two doctest homes are `test_index_project_sources_pools_registry_and_markdown` at `item.rs:1870` and `test_load_toml_scope_items_maps_fields_and_links` at `item.rs:1918`.

| old line | text (first 80 chars) | verdict |
| ---: | --- | --- |
| 2 | <code>//!</code> | restates |
| 3 | <code>//! An **addressable item** is a structured list entry in a declared section of </code> | home item.rs:889 |
| 4 | <code>//! issue description that carries a *self-id* matched by an id-pattern. Its</code> | home item.rs:889 |
| 5 | <code>//! **qualified id** is *derived* from existing data (the resolved scope, the ki</code> | home item.rs:719 |
| 6 | <code>//! and the parsed self-id) under the uniform kind-segmented scheme (epic 2821e1</code> | home item.rs:719 |
| 7 | <code>//! REQ-01): `@/&lt;kind&gt;/&lt;self-id&gt;` for a project item, `@/issue/&lt;short-id&gt;/&lt;kind&gt;</code> | home item.rs:719 |
| 8 | <code>//! &lt;self-id&gt;` for an issue item. Nothing is persisted twice (REQ-02, REQ-03).</code> | home item.rs:801 |
| 9 | <code>//! Because the kind is a segment of the id, two items of *different* kinds shar</code> | home item.rs:806 |
| 10 | <code>//! a scope and self-id (e.g. a `rule` and a `gate` both named `coverage-preview</code> | home item.rs:806 |
| 11 | <code>//! derive DISTINCT qualified ids (`@/rule/coverage-preview` vs</code> | home item.rs:806 |
| 12 | <code>//! `@/gate/coverage-preview`), so a minted qualified id is unique per</code> | home item.rs:806 |
| 13 | <code>//! `(scope, kind, self-id)`.</code> | home item.rs:806 |
| 14 | <code>//!</code> | restates |
| 15 | <code>//! A **scope** ([`Scope`]) is the substrate a qualified id addresses. It is eit</code> | home item.rs:25 |
| 16 | <code>//! an issue (by its short-id, [`Scope::Issue`]) or the whole project (the senti</code> | home item.rs:25 |
| 17 | <code>//! `@`, [`Scope::Project`], for items not tied to any single issue). Self-id</code> | home item.rs:25 |
| 18 | <code>//! uniqueness is enforced *per (scope, kind)*: the same self-id may exist under</code> | home item.rs:844 |
| 19 | <code>//! different scopes, or under two different kinds within one scope, without</code> | home item.rs:844 |
| 20 | <code>//! conflict; a self-id repeated within one scope under the SAME kind is a</code> | home item.rs:844 |
| 21 | <code>//! [`ItemError::DuplicateSelfId`].</code> | home item.rs:844 |
| 22 | <code>//!</code> | restates |
| 23 | <code>//! An **item kind** ([`ItemKind`]) is the config-declared projection</code> | home config.rs:357 |
| 24 | <code>//! `(section, id-pattern, marker(s), link-namespace(s), scope, source-of-truth)</code> | home config.rs:357 |
| 25 | <code>//! that says which entries are addressable and how. The model is generic: no ki</code> | home config.rs:357 |
| 26 | <code>//! NAME is interpreted by this module, only the tuple (REQ-01). Kinds are autho</code> | home item.rs:1128 |
| 27 | <code>//! entirely in the `[item_kinds]` config table (which a profile package may</code> | home item.rs:1128 |
| 28 | <code>//! contribute); this module bakes in no domain defaults. With no `[item_kinds]`</code> | home item.rs:1128 |
| 29 | <code>//! is empty (see [`resolve_item_kinds`]). A kind's tuple is chosen to align wit</code> | home item.rs:675 |
| 30 | <code>//! the `label-coverage` rule's own defaults, so the coverage machinery is</code> | home item.rs:675 |
| 31 | <code>//! compatible with the model without rewriting any rule (REQ-05).</code> | home item.rs:675 |
| 32 | <code>//!</code> | restates |
| 33 | <code>//! Indexing is pure and substrate-specific but shares one derivation core</code> | home item.rs:889 |
| 34 | <code>//! ([`derive_scope_items`], which enforces per-(scope, kind) uniqueness and min</code> | home item.rs:889 |
| 35 | <code>//! qualified ids): [`index_items`] projects an issue's markdown (markdown is th</code> | home item.rs:801 |
| 36 | <code>//! single source of truth, recomputed on demand), while [`index_markdown_items`</code> | home item.rs:801 |
| 37 | <code>//! projects a standalone markdown source file (used for project-scope (`@`)</code> | home config.rs:380 |
| 38 | <code>//! kinds, whose source path comes from config). A list entry without a matching</code> | home item.rs:896 |
| 39 | <code>//! self-id is plain prose and incurs no addressing requirement (REQ-06).</code> | home item.rs:896 |
| 52 | <code>/// The scope sentinel that addresses project-level items not tied to any single</code> | home item.rs:719 |
| 53 | <code>/// issue. As a standalone scope token it denotes [`Scope::Project`] (REQ-01); i</code> | home item.rs:719 |
| 54 | <code>/// also opens every minted qualified id — `@/&lt;kind&gt;/&lt;self-id&gt;` for a project it</code> | home item.rs:719 |
| 55 | <code>/// `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` for an issue item — so the `issue`</code> | home item.rs:719 |
| 56 | <code>/// reserved segment, not the leading `@`, is what distinguishes the two.</code> | home item.rs:719 |
| 59 | <code>/// Reserved address segment that introduces issue-scoped item addresses.</code> | home item.rs:194 |
| 62 | <code>/// The substrate an addressable item belongs to (REQ-01), one input to its</code> | home item.rs:25 |
| 63 | <code>/// derived qualified id.</code> | home item.rs:25 |
| 64 | <code>///</code> | home item.rs:25 |
| 65 | <code>/// A scope is EITHER one issue (addressed by its short-id) or the whole project</code> | home item.rs:25 |
| 66 | <code>/// (the `@` sentinel, for items such as invariants that no single issue owns).</code> | home item.rs:25 |
| 67 | <code>/// Self-id uniqueness is enforced *per (scope, kind)* (REQ-04), so the same</code> | home item.rs:844 |
| 68 | <code>/// self-id may appear under two distinct scopes, or under two different kinds</code> | home item.rs:844 |
| 69 | <code>/// within one scope, without collision.</code> | home item.rs:844 |
| 70 | <code>///</code> | restates |
| 71 | <code>/// The qualified id is a pure projection ([`qualified_id`]): the scope selects </code> | home item.rs:815 |
| 72 | <code>/// uniform address shape (`@/&lt;kind&gt;/&lt;self-id&gt;` for the project, `@/issue/&lt;short</code> | home item.rs:815 |
| 73 | <code>/// &lt;kind&gt;/&lt;self-id&gt;` for an issue) and [`Scope::prefix`] renders the item's own</code> | home item.rs:815 |
| 74 | <code>/// `scope` field (`@` or the short-id); nothing about the scope is persisted</code> | home item.rs:801 |
| 75 | <code>/// separately (REQ-05).</code> | home item.rs:801 |
| 78 | <code>    /// An issue scope, carrying the issue's short-id (the qualified-id prefix).</code> | home item.rs:25 |
| 80 | <code>    /// The project scope, rendered with the [`PROJECT_SCOPE_SENTINEL`] (`@`).</code> | home item.rs:25 |
| 85 | <code>    /// Parse a qualified id's scope segment into a [`Scope`].</code> | home item.rs:25 |
| 86 | <code>    ///</code> | home item.rs:25 |
| 99 | <code>    /// The scope prefix this renders to (`@` for the project, the issue short-i</code> | home item.rs:815 |
| 100 | <code>    /// otherwise): the value carried in an item's `scope` field and named in a</code> | home item.rs:815 |
| 101 | <code>    /// [`ItemError::DuplicateSelfId`] error. The minted qualified id embeds thi</code> | home item.rs:815 |
| 102 | <code>    /// through [`qualified_id`] rather than concatenating it directly.</code> | home item.rs:815 |
| 110 | <code>    /// Whether this is the project scope (`@`).</code> | home item.rs:25 |
| 116 | <code>/// The scope half of a [`KindSegmentedAddress`], as recognized by</code> | home item.rs:189 |
| 117 | <code>/// [`parse_kind_segmented_address`].</code> | home item.rs:189 |
| 118 | <code>///</code> | restates |
| 119 | <code>/// This is a SEPARATE type from [`Scope`], not a variant added to it: a</code> | history |
| 120 | <code>/// kind-segmented address recognizes a third scope token beyond [`Scope`]'s</code> | history |
| 121 | <code>/// issue/project split — a named-project reference `@&lt;name&gt;` — and folding it</code> | history |
| 122 | <code>/// into [`Scope`] would make every existing exhaustive `match` on [`Scope`]</code> | history |
| 123 | <code>/// non-exhaustive. Wiring [`Scope`] itself to the third form is later work; thi</code> | history |
| 124 | <code>/// parser is additive only.</code> | history |
| 125 | <code>///</code> | restates |
| 126 | <code>/// [`AddressScope::NamedProject`] carries `&lt;name&gt;` purely STRUCTURALLY as</code> | home item.rs:197 |
| 127 | <code>/// parsed — this parser never matches on `@`-prefixes beyond splitting out the</code> | home item.rs:197 |
| 128 | <code>/// token. Binding `&lt;name&gt;` against a declared local project identity is</code> | home item.rs:197 |
| 129 | <code>/// [`AddressScope::bind_local`]'s job, not this parser's.</code> | home item.rs:62 |
| 132 | <code>    /// The local project, addressed as bare `@`.</code> | home item.rs:189 |
| 136 | <code>    /// An issue scope, carrying the issue short-id from `@/issue/&lt;short-id&gt;/...</code> | home item.rs:189 |
| 141 | <code>    /// Bind this parsed address-grammar scope token to local project identity,</code> | history |
| 142 | <code>    /// collapsing it to the two-variant [`Scope`] every non-address caller</code> | history |
| 143 | <code>    /// already resolves against (REQ-01, REQ-09, design decision D5).</code> | history |
| 144 | <code>    ///</code> | history |
| 149 | <code>    /// - [`AddressScope::Project`] (bare `@`) binds to [`Scope::Project`],</code> | home item.rs:73 |
| 150 | <code>    ///   unchanged from today.</code> | history |
| 160 | <code>    ///</code> | restates |
| 161 | <code>    /// This consumes the already-PARSED scope token and never re-matches on</code> | home item.rs:72 |
| 162 | <code>    /// any `@`-prefix itself (REQ-01).</code> | home item.rs:72 |
| 178 | <code>/// A kind-segmented address, parsed into its `(scope, kind, self-id)` component</code> | home item.rs:189 |
| 179 | <code>/// by [`parse_kind_segmented_address`].</code> | home item.rs:189 |
| 182 | <code>    /// The address's scope: the local project, a named project, or an issue.</code> | home item.rs:189 |
| 184 | <code>    /// The kind segment, carried verbatim — not validated against any kind</code> | home item.rs:197 |
| 185 | <code>    /// registry, since this parser is a pure structural split.</code> | home item.rs:197 |
| 187 | <code>    /// The self-id segment.</code> | restates |
| 287 | <code>/// Parse a kind-segmented address into its `(scope, kind, self-id)` components.</code> | restates |
| 288 | <code>///</code> | restates |
| 300 | <code>/// The `&lt;short-id&gt;/&lt;self-id&gt;` sugar form is separate: it is expanded to this sa</code> | home item.rs:289 |
| 301 | <code>/// triple shape by [`expand_sugar_address`], which infers the kind segment this</code> | home item.rs:289 |
| 302 | <code>/// parser requires explicit.</code> | home item.rs:289 |
| 381 | <code>/// Reject an empty address segment, naming it `label` in the error.</code> | restates |
| 393 | <code>/// Expand a `&lt;short-id&gt;/&lt;self-id&gt;` sugar address into the canonical</code> | home item.rs:289 |
| 394 | <code>/// kind-segmented triple by inferring the kind from `self_id`'s shape.</code> | home item.rs:289 |
| 395 | <code>///</code> | home item.rs:289 |
| 406 | <code>/// This is a pure function over its `kinds` parameter — like</code> | home item.rs:1128 |
| 407 | <code>/// [`resolve_item_kinds`], it takes the kind registry as data rather than</code> | home item.rs:1128 |
| 408 | <code>/// hardcoding any kind name, so no kind identity is baked into this module.</code> | home item.rs:1128 |
| 409 | <code>///</code> | home item.rs:1128 |
| 480 | <code>/// Infer a sugar address's kind when unique, otherwise defer to actual-item mat</code> | home item.rs:362 |
| 503 | <code>    ///</code> | restates |
| 504 | <code>    /// Issue-scoped kinds project items from issue descriptions; project-scoped</code> | home config.rs:373 |
| 505 | <code>    /// kinds project from a config-declared source file. This is the fifth fiel</code> | home config.rs:373 |
| 506 | <code>    /// of the item-kind six-tuple `(section, id-pattern, markers,</code> | home config.rs:373 |
| 507 | <code>    /// link-namespaces, scope, source-of-truth)`.</code> | home config.rs:373 |
| 510 | <code>        /// Items are projected from issue descriptions</code> | home config.rs:373 |
| 511 | <code>        /// (`@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`).</code> | home config.rs:373 |
| 513 | <code>        /// Items are projected from a config-declared source file</code> | home config.rs:373 |
| 514 | <code>        /// (`@/&lt;kind&gt;/&lt;self-id&gt;`).</code> | home config.rs:373 |
| 520 | <code>    /// Whether this kind is project-scoped (`@`).</code> | restates |
| 526 | <code>/// Errors raised while resolving item kinds or indexing items.</code> | restates |
| 538 | <code>    /// A declared item kind omits one or more required configuration fields.</code> | home item.rs:541 |
| 541 | <code>        /// The offending kind name.</code> | restates |
| 546 | <code>    /// A kind's `id-pattern` is not a valid regular expression.</code> | home item.rs:541 |
| 549 | <code>        /// The offending kind name.</code> | restates |
| 551 | <code>        /// The pattern that failed to compile.</code> | restates |
| 554 | <code>    /// Two addressable items of the SAME kind in one scope share a self-id</code> | home item.rs:844 |
| 555 | <code>    /// (REQ-03). The same self-id under a *different* scope, or under a</code> | home item.rs:844 |
| 556 | <code>    /// *different* kind in the same scope, is fine (REQ-04).</code> | home item.rs:844 |
| 562 | <code>        /// The scope whose items collide (issue short-id or `@` for project).</code> | restates |
| 564 | <code>        /// The duplicated self-id.</code> | restates |
| 566 | <code>        /// The kind under which the collision occurred.</code> | restates |
| 569 | <code>    /// The body could not be parsed for the issue's content format.</code> | restates |
| 572 | <code>        /// Issue whose body failed to parse.</code> | restates |
| 574 | <code>        /// The underlying parser error.</code> | restates |
| 588 | <code>        /// The offending kind name.</code> | restates |
| 591 | <code>    /// A reference (e.g. a rule's `kind =` key) names a kind not declared in th</code> | home item.rs:1173 |
| 592 | <code>    /// `[item_kinds]` registry, so it cannot be expanded to a triple. Surfaced </code> | home item.rs:1173 |
| 593 | <code>    /// a typed error rather than a silent pass.</code> | home item.rs:1173 |
| 599 | <code>        /// The undeclared kind name that was referenced.</code> | home item.rs:1173 |
| 602 | <code>    /// The `.toml` file backing a registry-first kind's source descriptor is no</code> | home item.rs:994 |
| 603 | <code>    /// valid TOML, so its entries cannot be projected.</code> | home item.rs:994 |
| 606 | <code>        /// The kind whose descriptor names the file.</code> | restates |
| 608 | <code>        /// The repository-local path of the offending `.toml` file.</code> | home config.rs:568 |
| 613 | <code>    /// An entry of a registry-first kind's source table is missing its mapped</code> | home item.rs:995 |
| 614 | <code>    /// `id-field`, so no self-id can be projected for that entry. (The</code> | home item.rs:995 |
| 615 | <code>    /// `text-field` is optional and falls back to the id-field value when absen</code> | home item.rs:995 |
| 616 | <code>    /// so a missing text-field does not raise this error.)</code> | home item.rs:995 |
| 622 | <code>        /// The kind whose descriptor names the table.</code> | restates |
| 624 | <code>        /// The array-of-tables key being projected.</code> | restates |
| 626 | <code>        /// The descriptor-mapped field absent from the entry.</code> | restates |
| 629 | <code>    /// A descriptor-mapped field of a registry-first kind's source has an</code> | home item.rs:998 |
| 630 | <code>    /// unexpected TOML type (e.g. an `id-field` that is not a string, or a</code> | home item.rs:998 |
| 631 | <code>    /// `link-fields` value that is neither a string nor an array of strings).</code> | home item.rs:998 |
| 637 | <code>        /// The kind whose descriptor names the table.</code> | restates |
| 639 | <code>        /// The array-of-tables key being projected.</code> | restates |
| 641 | <code>        /// The mapped field with the wrong type.</code> | restates |
| 643 | <code>        /// A short description of the type(s) the loader accepts.</code> | restates |
| 646 | <code>    /// A kind-segmented address (`@/&lt;kind&gt;/&lt;self-id&gt;`, `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id</code> | home item.rs:201 |
| 647 | <code>    /// or `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`) failed to parse: a missing kin</code> | home item.rs:201 |
| 648 | <code>    /// or self-id segment, an empty scope/kind/self-id segment, an unrecognized</code> | home item.rs:201 |
| 649 | <code>    /// reserved segment where `issue` was expected, or the wrong number of</code> | home item.rs:201 |
| 650 | <code>    /// `/`-separated segments.</code> | home item.rs:201 |
| 653 | <code>        /// The raw address string that failed to parse.</code> | restates |
| 655 | <code>        /// Human-readable description of why parsing failed.</code> | restates |
| 658 | <code>    /// A `&lt;short-id&gt;/&lt;self-id&gt;` sugar address's self-id matched NO issue-scoped</code> | home item.rs:302 |
| 659 | <code>    /// item kind's `id-pattern`, so [`expand_sugar_address`] cannot infer which</code> | home item.rs:302 |
| 660 | <code>    /// kind the address belongs to.</code> | home item.rs:302 |
| 666 | <code>        /// The full sugar address that failed to expand.</code> | restates |
| 668 | <code>        /// The self-id segment that matched no issue-scoped kind.</code> | restates |
| 671 | <code>    /// A `&lt;short-id&gt;/&lt;self-id&gt;` sugar address's self-id matched MORE THAN ONE</code> | home item.rs:303 |
| 672 | <code>    /// issue-scoped item kind's `id-pattern`, so [`expand_sugar_address`] canno</code> | home item.rs:303 |
| 673 | <code>    /// pick a kind without guessing. Every matching candidate kind is named so</code> | home item.rs:189 |
| 682 | <code>        /// The full sugar address that failed to expand.</code> | restates |
| 684 | <code>        /// The self-id segment that matched multiple issue-scoped kinds.</code> | restates |
| 690 | <code>    /// A named-project address `@&lt;name&gt;/...` named a project OTHER than the</code> | home item.rs:62 |
| 691 | <code>    /// locally declared one, or no local project name is declared at all, so</code> | home item.rs:62 |
| 692 | <code>    /// [`AddressScope::bind_local`] could not bind it to local project</code> | home item.rs:62 |
| 693 | <code>    /// identity. Resolution is local-only: no federation or remote lookup was</code> | home item.rs:62 |
| 694 | <code>    /// attempted for `project`.</code> | home item.rs:62 |
| 701 | <code>        /// The named-project token that could not be bound to any local</code> | home item.rs:62 |
| 702 | <code>        /// identity.</code> | home item.rs:62 |
| 707 | <code>/// A resolved item-kind projection: the `(section, id-pattern, markers,</code> | restates |
| 708 | <code>/// link-namespaces)` four-tuple declared by a configuration.</code> | restates |
| 709 | <code>///</code> | restates |
| 710 | <code>/// Resolved from an [`ItemKindConfig`] via [`ItemKind::from_config`]. The</code> | home item.rs:525 |
| 727 | <code>    /// Resolve a configured kind into its declared four-tuple.</code> | restates |
| 728 | <code>    ///</code> | restates |
| 729 | <code>    /// `name` labels the kind (for display and `--kind` filtering only). An</code> | home config.rs:401 |
| 794 | <code>        // Split the polymorphic `source` into the markdown PATH and the structu</code> | home config.rs:458 |
| 795 | <code>        // toml DESCRIPTOR; at most one is ever set (the two shapes are mutually</code> | home config.rs:458 |
| 796 | <code>        // exclusive at parse time).</code> | home config.rs:458 |
| 802 | <code>        // A project-scope kind must declare the `source` its `source-of-truth`</code> | home item.rs:440 |
| 803 | <code>        // reads from, or it cannot be indexed at project scope: a markdown-firs</code> | home item.rs:440 |
| 804 | <code>        // kind needs a markdown `source` PATH, a registry-first kind needs a</code> | home item.rs:440 |
| 805 | <code>        // structured toml `source` DESCRIPTOR. Reject a missing declaration at</code> | home item.rs:440 |
| 806 | <code>        // resolution so a misconfigured kind surfaces a typed error, not a sile</code> | home item.rs:440 |
| 807 | <code>        // empty result. The check is symmetric across both directions and branc</code> | home item.rs:440 |
| 808 | <code>        // only on `source-of-truth`, never on any kind NAME, so the engine</code> | home item.rs:1128 |
| 809 | <code>        // hardcodes no domain concept (REQ-03).</code> | home item.rs:1128 |
| 834 | <code>    /// The kind's display name.</code> | restates |
| 839 | <code>    /// The kind's config-declared aliases: shorthand names it may ALSO be</code> | home config.rs:401 |
| 840 | <code>    /// addressed by, beyond its registry [`name`](Self::name). Empty when the</code> | home config.rs:401 |
| 841 | <code>    /// kind declares none. Aliases are input sugar only — canonical output alwa</code> | home config.rs:401 |
| 842 | <code>    /// uses the registry name.</code> | home config.rs:401 |
| 847 | <code>    /// Whether `name` addresses this kind by its registry [`name`](Self::name) </code> | restates |
| 848 | <code>    /// any of its declared [`aliases`](Self::aliases).</code> | restates |
| 853 | <code>    /// The section slug scanned for this kind's items.</code> | home config.rs:358 |
| 858 | <code>    /// The markers an item must begin with to qualify (empty = any item).</code> | home config.rs:365 |
| 863 | <code>    /// The link-label namespaces that reference this kind by qualified id.</code> | home config.rs:369 |
| 868 | <code>    /// The kind's declared addressing scope (issue or project).</code> | restates |
| 873 | <code>    /// The repository-local MARKDOWN source file a project-scope, markdown-firs</code> | home config.rs:380 |
| 874 | <code>    /// kind reads its items from, or `None` for an issue-scope kind or a</code> | home config.rs:380 |
| 875 | <code>    /// registry-first kind backed by a [`toml_source`](Self::toml_source)</code> | home config.rs:380 |
| 876 | <code>    /// descriptor.</code> | home config.rs:380 |
| 881 | <code>    /// The structured TOML source descriptor a registry-first project kind read</code> | home config.rs:380 |
| 882 | <code>    /// its items from, or `None` for an issue-scope or markdown-first kind. A</code> | home config.rs:380 |
| 883 | <code>    /// registry-first project kind returns `Some(descriptor)` naming the `.toml</code> | home config.rs:380 |
| 884 | <code>    /// registry its items are projected from (its `source` is a</code> | home config.rs:380 |
| 885 | <code>    /// `{ toml = "...", table = "...", ... }` descriptor).</code> | home config.rs:380 |
| 886 | <code>    ///</code> | home config.rs:380 |
| 887 | <code>    /// When present, [`commands`](crate::commands) reads the descriptor's `toml</code> | home item.rs:1002 |
| 888 | <code>    /// file through the storage boundary and projects each table entry into an</code> | home item.rs:1002 |
| 889 | <code>    /// addressable item via [`load_toml_scope_items`].</code> | home item.rs:1002 |
| 894 | <code>    /// The kind's authoring DIRECTION (which substrate is canonical).</code> | home config.rs:591 |
| 895 | <code>    ///</code> | home config.rs:591 |
| 896 | <code>    /// `markdown-first` kinds are parsed from a markdown substrate (issue</code> | home config.rs:591 |
| 897 | <code>    /// descriptions, or a project-scope `source` file); `registry-first` kinds </code> | home config.rs:591 |
| 898 | <code>    /// projected from a structured registry. Callers route the sourcing path on</code> | home config.rs:591 |
| 899 | <code>    /// this value.</code> | home config.rs:591 |
| 918 | <code>    /// Whether an item's text qualifies under this kind's markers.</code> | home config.rs:365 |
| 919 | <code>    ///</code> | home config.rs:365 |
| 920 | <code>    /// True when the kind declares no markers, or the text — after leading</code> | home config.rs:365 |
| 921 | <code>    /// whitespace and at most one leading GitHub-style checkbox token (see</code> | home config.rs:365 |
| 922 | <code>    /// [`text_after_checkbox`]) — begins with ANY declared marker.</code> | home config.rs:365 |
| 931 | <code>/// A leading GitHub-style task-list checkbox token skipped before a marker chec</code> | home item.rs:699 |
| 944 | <code>/// (jit:16402e14). Skipping at most one checkbox token — `[ ]`, `[x]`, or `[X]`</code> | home item.rs:699 |
| 945 | <code>/// before the marker check tolerates the checkbox without changing behavior for</code> | home item.rs:699 |
| 946 | <code>/// text that never had one.</code> | home item.rs:699 |
| 963 | <code>/// A pure projection over the scope, the kind, and the parsed self-id; nothing </code> | home item.rs:801 |
| 964 | <code>/// persisted (REQ-05). Every minted id carries its kind segment, so the string </code> | home item.rs:806 |
| 965 | <code>/// unique per `(scope, kind, self-id)` — the address round-trips through</code> | home item.rs:806 |
| 966 | <code>/// [`parse_kind_segmented_address`] and resolves via</code> | home item.rs:189 |
| 967 | <code>/// [`show_item`](crate::commands::ItemOps::show_item). The</code> | home item.rs:806 |
| 980 | <code>/// Whether `value` is a qualified item reference under the address grammar,</code> | home item.rs:739 |
| 981 | <code>/// rather than a bare self-id.</code> | home item.rs:739 |
| 982 | <code>///</code> | home item.rs:739 |
| 987 | <code>///</code> | restates |
| 988 | <code>/// Every address form carries at least one `/`: the explicit `@`-prefixed</code> | home item.rs:739 |
| 989 | <code>/// kind-segmented forms (`@/&lt;kind&gt;/&lt;self-id&gt;`,</code> | home item.rs:739 |
| 990 | <code>/// `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;`) and the `&lt;short-id&gt;/&lt;self-id&gt;` sugar.</code> | home item.rs:739 |
| 991 | <code>/// bare self-id has no `/`. That single structural distinction is the</code> | home item.rs:739 |
| 992 | <code>/// qualified/unqualified boundary.</code> | home item.rs:739 |
| 1001 | <code>/// A bare self-id names no owning scope, so it addresses no item and credits no</code> | home validation/graph.rs:79 |
| 1002 | <code>/// coverage. The message names each qualified replacement:</code> | home validation/graph.rs:79 |
| 1086 | <code>///</code> | restates |
| 1087 | <code>/// This is the single shape every substrate (issue-scope markdown, project-scop</code> | home item.rs:966 |
| 1088 | <code>/// registry) funnels into [`derive_scope_items`], so the dedup + qualified-id</code> | home item.rs:966 |
| 1089 | <code>/// derivation lives in exactly one place (REQ-03, REQ-04, REQ-05).</code> | home item.rs:966 |
| 1092 | <code>    /// The kind this candidate belongs to (display name).</code> | restates |
| 1094 | <code>    /// The human-authored self-id.</code> | restates |
| 1096 | <code>    /// The parsed text of the item.</code> | home item.rs:818 |
| 1098 | <code>    /// The exact source text of the item (see [`AddressableItem::source`]).</code> | home item.rs:820 |
| 1100 | <code>    /// `&lt;namespace&gt;:&lt;target&gt;` link labels carried by the item (empty for markdo</code> | home item.rs:825 |
| 1101 | <code>    /// substrates; populated by a registry-first kind's `link-fields` mapping).</code> | home item.rs:825 |
| 1105 | <code>/// Enforce per-(scope, kind) self-id uniqueness over raw candidates and derive</code> | home item.rs:844 |
| 1106 | <code>/// their uniform kind-segmented qualified ids (`@/&lt;kind&gt;/&lt;self-id&gt;` for project</code> | home item.rs:844 |
| 1107 | <code>/// scope, `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` for issue scope) via</code> | home item.rs:844 |
| 1108 | <code>/// [`qualified_id`] (REQ-03, REQ-04, REQ-05).</code> | home item.rs:844 |
| 1109 | <code>///</code> | restates |
| 1110 | <code>/// This is the one code path that turns extracted candidates into addressable</code> | home item.rs:844 |
| 1111 | <code>/// items, shared by [`index_items`] (issue scope) and [`index_markdown_items`]</code> | home item.rs:844 |
| 1112 | <code>/// (any scope, including project). Uniqueness is keyed on the pair `(self_id,</code> | home item.rs:844 |
| 1124 | <code>    // Tracks each claimed (self-id, kind) pair. Scoped to this single scope, so</code> | home item.rs:844 |
| 1125 | <code>    // the same self-id under a different scope never collides here (REQ-04); th</code> | home item.rs:844 |
| 1126 | <code>    // kind is part of the key, so two different kinds may claim the same self-i</code> | home item.rs:844 |
| 1127 | <code>    // in this scope without colliding.</code> | home item.rs:844 |
| 1150 | <code>/// Index the addressable items of a single issue across all given kinds.</code> | home item.rs:797 |
| 1151 | <code>///</code> | restates |
| 1152 | <code>/// A pure projection: parses the issue description with `parser`, and for each</code> | home item.rs:889 |
| 1153 | <code>/// kind scans its declared section's list entries, keeping those that match the</code> | home item.rs:889 |
| 1154 | <code>/// kind's markers and yield a self-id under its id-pattern. The qualified id is</code> | home item.rs:889 |
| 1155 | <code>/// derived as `@/issue/&lt;issue-short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` via the shared</code> | home item.rs:844 |
| 1156 | <code>/// [`derive_scope_items`].</code> | home item.rs:844 |
| 1157 | <code>///</code> | home item.rs:844 |
| 1158 | <code>/// Self-id uniqueness is enforced per (scope, kind) (here, the issue): a self-i</code> | home item.rs:844 |
| 1159 | <code>/// repeated under the SAME kind is an [`ItemError::DuplicateSelfId`]; the same</code> | home item.rs:844 |
| 1160 | <code>/// self-id under a *different* kind coexists. A list entry with no self-id matc</code> | home item.rs:896 |
| 1161 | <code>/// is plain prose and is skipped, never an error (REQ-06). Items are returned</code> | home item.rs:896 |
| 1162 | <code>/// in description order across kinds and sections.</code> | home item.rs:894 |
| 1174 | <code>/// Extract raw item candidates from already-parsed sections across all kinds,</code> | home item.rs:889 |
| 1175 | <code>/// in document order.</code> | home item.rs:889 |
| 1176 | <code>///</code> | home item.rs:889 |
| 1185 | <code>/// (REQ-06). Per-(scope, kind) uniqueness is NOT enforced here — that is</code> | home item.rs:894 |
| 1186 | <code>/// [`derive_scope_items`]' job — so this stays a pure, reusable scanner.</code> | home item.rs:844 |
| 1204 | <code>                    // No self-id match means plain prose: skip, never error (RE</code> | home item.rs:896 |
| 1217 | <code>                            // Markdown items carry no item-side links: a markdo</code> | home item.rs:825 |
| 1218 | <code>                            // lives on the linking NODE's labels, not the addre</code> | home item.rs:825 |
| 1229 | <code>/// Index the addressable items of a scope from a standalone markdown source.</code> | restates |
| 1230 | <code>///</code> | restates |
| 1231 | <code>/// Project-scoped kinds are markdown-first, sourced from a repository-local fil</code> | home config.rs:380 |
| 1232 | <code>/// declared in config (the path comes only from config — no filename is</code> | home config.rs:380 |
| 1233 | <code>/// hardcoded). This parses `markdown` with the SAME [`ContentParser`] and</code> | home config.rs:380 |
| 1234 | <code>/// section-scanning path (`extract_raw_items`) as issue descriptions, then runs</code> | home item.rs:889 |
| 1235 | <code>/// the candidates through the SAME [`derive_scope_items`] derivation, so</code> | home item.rs:889 |
| 1236 | <code>/// qualified-id derivation and per-(scope, kind) uniqueness (REQ-03, REQ-04,</code> | home item.rs:889 |
| 1237 | <code>/// REQ-05) are identical across substrates. With `scope = Scope::Project` each </code> | home item.rs:722 |
| 1238 | <code>/// qualified id is `@/&lt;kind&gt;/&lt;self-id&gt;` and resolution of `@/&lt;kind&gt;/&lt;self-id&gt;` </code> | home item.rs:722 |
| 1239 | <code>/// it (REQ-01). Items are returned in document order across kinds and sections.</code> | home item.rs:894 |
| 1251 | <code>/// Parse standalone markdown into the section map [`extract_raw_items`] consume</code> | home item.rs:889 |
| 1252 | <code>///</code> | home item.rs:889 |
| 1253 | <code>/// A thin wrapper over the [`ContentParser`] reusing the exact section model th</code> | home item.rs:889 |
| 1254 | <code>/// issue projection uses, so a project-scope source file is scanned identically</code> | home item.rs:889 |
| 1255 | <code>/// an issue description.</code> | home item.rs:889 |
| 1268 | <code>/// One project-scope source: a kind paired with the markdown text of its</code> | home config.rs:380 |
| 1269 | <code>/// config-declared `source` file.</code> | home config.rs:380 |
| 1270 | <code>///</code> | restates |
| 1271 | <code>/// [`index_project_sources`] consumes these so several project-scope kinds (eac</code> | home item.rs:966 |
| 1272 | <code>/// reading its own file) are deduped together under the single `@` scope.</code> | home item.rs:966 |
| 1275 | <code>    /// The project-scope kind whose items this source holds.</code> | restates |
| 1277 | <code>    /// The markdown text of the kind's `source` file, as the caller captured it</code> | restates |
| 1281 | <code>/// Index every project-scope (`@`) substrate through ONE per-(scope, kind) dedu</code> | home item.rs:966 |
| 1282 | <code>/// pass.</code> | home item.rs:966 |
| 1283 | <code>///</code> | home item.rs:966 |
| 1284 | <code>/// Two substrates feed the project scope and BOTH funnel through the SAME singl</code> | home item.rs:966 |
| 1285 | <code>/// [`derive_scope_items`] call here, so per-(scope, kind) uniqueness and</code> | home item.rs:966 |
| 1286 | <code>/// qualified-id derivation are identical across them (REQ-03, REQ-04, REQ-05):</code> | home item.rs:966 |
| 1287 | <code>///</code> | restates |
| 1288 | <code>/// 1. **Markdown-first** kinds (each a [`ProjectSource`]) are parsed and scanne</code> | home item.rs:889 |
| 1289 | <code>///    via the same `extract_raw_items` path as issue descriptions.</code> | home item.rs:889 |
| 1290 | <code>/// 2. **Registry-first** kinds supply their candidates directly as</code> | home config.rs:591 |
| 1291 | <code>///    `registry_items` — already projected from a structured registry, NOT a</code> | home config.rs:591 |
| 1292 | <code>///    markdown section, since the registry is their authoritative source (REQ-0</code> | home config.rs:591 |
| 1293 | <code>///</code> | restates |
| 1297 | <code>/// distinct qualified-id strings (the kind is a segment). Qualified-id derivati</code> | home item.rs:722 |
| 1298 | <code>/// matches issue scope (REQ-01, REQ-05). Empty inputs yield no items (graceful)</code> | home item.rs:722 |
| 1300 | <code>///</code> | home item.rs:1870 |
| 1301 | <code>/// # Examples</code> | home item.rs:1870 |
| 1302 | <code>///</code> | home item.rs:1870 |
| 1303 | <code>/// ```</code> | home item.rs:1870 |
| 1304 | <code>/// use jit::config::ItemKindConfig;</code> | home item.rs:1870 |
| 1305 | <code>/// use jit::config::{ItemKindSource, SourceOfTruth};</code> | home item.rs:1870 |
| 1306 | <code>/// use jit::document::MarkdownContentParser;</code> | home item.rs:1870 |
| 1307 | <code>/// use jit::domain::item::{</code> | home item.rs:1870 |
| 1308 | <code>///     index_project_sources, ItemKind, KindScope, ProjectSource, RawScopeItem,</code> | home item.rs:1870 |
| 1309 | <code>/// };</code> | home item.rs:1870 |
| 1310 | <code>///</code> | home item.rs:1870 |
| 1311 | <code>/// // A markdown-first kind (`definition`, sourced from the glossary).</code> | home item.rs:1870 |
| 1312 | <code>/// let kind = ItemKind::from_config(</code> | home item.rs:1870 |
| 1313 | <code>///     "definition",</code> | home item.rs:1870 |
| 1314 | <code>///     &amp;ItemKindConfig {</code> | home item.rs:1870 |
| 1315 | <code>///         section: Some("core_concepts".into()),</code> | home item.rs:1870 |
| 1316 | <code>///         id_pattern: Some("[A-Z][a-z]+".into()),</code> | home item.rs:1870 |
| 1317 | <code>///         markers: Some(vec![]),</code> | home item.rs:1870 |
| 1318 | <code>///         link_namespaces: Some(vec!["defines".into()]),</code> | home item.rs:1870 |
| 1319 | <code>///         scope: Some(KindScope::Project),</code> | home item.rs:1870 |
| 1320 | <code>///         source: Some(ItemKindSource::Path("docs/reference/glossary.md".into(</code> | home item.rs:1870 |
| 1321 | <code>///         source_of_truth: Some(SourceOfTruth::MarkdownFirst),</code> | home item.rs:1870 |
| 1322 | <code>///         aliases: None,</code> | home item.rs:1870 |
| 1323 | <code>///     },</code> | home item.rs:1870 |
| 1324 | <code>/// )</code> | home item.rs:1870 |
| 1325 | <code>/// .unwrap();</code> | home item.rs:1870 |
| 1326 | <code>/// let sources = vec![ProjectSource {</code> | home item.rs:1870 |
| 1327 | <code>///     kind,</code> | home item.rs:1870 |
| 1328 | <code>///     markdown: "## Core Concepts\n\n- State: current lifecycle stage\n".to_st</code> | home item.rs:1870 |
| 1329 | <code>/// }];</code> | home item.rs:1870 |
| 1330 | <code>/// // A registry-first candidate (an invariant) is supplied directly.</code> | home item.rs:1870 |
| 1331 | <code>/// let registry = vec![RawScopeItem {</code> | home item.rs:1870 |
| 1332 | <code>///     kind: "invariant".to_string(),</code> | home item.rs:1870 |
| 1333 | <code>///     self_id: "atomic-writes".to_string(),</code> | home item.rs:1870 |
| 1334 | <code>///     text: "all writes are atomic".to_string(),</code> | home item.rs:1870 |
| 1335 | <code>///     source: "all writes are atomic".to_string(),</code> | home item.rs:1870 |
| 1336 | <code>///     links: Vec::new(),</code> | home item.rs:1870 |
| 1337 | <code>/// }];</code> | home item.rs:1870 |
| 1338 | <code>/// let items = index_project_sources(&amp;sources, registry, &amp;MarkdownContentParser</code> | home item.rs:1870 |
| 1339 | <code>/// let qids: Vec&lt;&amp;str&gt; = items.iter().map(&#124;i&#124; i.qualified_id.as_str()).collect(</code> | home item.rs:1870 |
| 1340 | <code>/// assert!(qids.contains(&amp;"@/definition/State"));</code> | home item.rs:1870 |
| 1341 | <code>/// assert!(qids.contains(&amp;"@/invariant/atomic-writes"));</code> | home item.rs:1870 |
| 1342 | <code>/// ```</code> | home item.rs:1870 |
| 1363 | <code>/// Project a registry-first kind's `.toml` source into raw scope candidates</code> | home config.rs:551 |
| 1364 | <code>/// through its declared field mapping.</code> | home config.rs:551 |
| 1365 | <code>///</code> | home config.rs:551 |
| 1366 | <code>/// This is the generic analogue of the hard-wired invariant projection: it take</code> | history |
| 1367 | <code>/// the already-read `toml_content` (the file I/O happens in the command layer</code> | home config.rs:568 |
| 1368 | <code>/// through the storage boundary, so this stays a PURE function) and maps each</code> | home config.rs:568 |
| 1369 | <code>/// entry of the descriptor's named array-of-tables into a [`RawScopeItem`]:</code> | home config.rs:551 |
| 1370 | <code>/// `id-field` -&gt; self-id (so the derived qualified id is `@/&lt;kind&gt;/&lt;self-id&gt;`),</code> | home config.rs:551 |
| 1371 | <code>/// `text-field` -&gt; text, and each `link-fields` entry -&gt; `&lt;namespace&gt;:&lt;target&gt;`</code> | home config.rs:551 |
| 1372 | <code>/// link labels (the mapped field may be a single string or an array of strings)</code> | home config.rs:551 |
| 1373 | <code>/// `kind_name` tags every candidate so the derived item reports the right kind.</code> | restates |
| 1374 | <code>///</code> | restates |
| 1375 | <code>/// Graceful vs. typed-error contract:</code> | restates |
| 1386 | <code>///</code> | home item.rs:1918 |
| 1387 | <code>/// # Examples</code> | home item.rs:1918 |
| 1388 | <code>///</code> | home item.rs:1918 |
| 1389 | <code>/// ```</code> | home item.rs:1918 |
| 1390 | <code>/// use jit::config::TomlSourceDescriptor;</code> | home item.rs:1918 |
| 1391 | <code>/// use jit::domain::item::load_toml_scope_items;</code> | home item.rs:1918 |
| 1392 | <code>///</code> | home item.rs:1918 |
| 1393 | <code>/// let descriptor = TomlSourceDescriptor {</code> | home item.rs:1918 |
| 1394 | <code>///     toml: "policies.toml".into(),</code> | home item.rs:1918 |
| 1395 | <code>///     table: "policies".into(),</code> | home item.rs:1918 |
| 1396 | <code>///     id_field: "id".into(),</code> | home item.rs:1918 |
| 1397 | <code>///     text_field: "statement".into(),</code> | home item.rs:1918 |
| 1398 | <code>///     link_fields: [("enforces".to_string(), "enforced-by".to_string())]</code> | home item.rs:1918 |
| 1399 | <code>///         .into_iter()</code> | home item.rs:1918 |
| 1400 | <code>///         .collect(),</code> | home item.rs:1918 |
| 1401 | <code>/// };</code> | home item.rs:1918 |
| 1402 | <code>/// let content = "\</code> | home item.rs:1918 |
| 1403 | <code>/// [[policies]]\n\</code> | home item.rs:1918 |
| 1404 | <code>/// id = \"POL-01\"\n\</code> | home item.rs:1918 |
| 1405 | <code>/// statement = \"all writes are atomic\"\n\</code> | home item.rs:1918 |
| 1406 | <code>/// enforced-by = [\"cargo-ci\"]\n";</code> | home item.rs:1918 |
| 1407 | <code>/// let rows = load_toml_scope_items("policy", &amp;descriptor, content).unwrap();</code> | home item.rs:1918 |
| 1408 | <code>/// assert_eq!(rows.len(), 1);</code> | home item.rs:1918 |
| 1409 | <code>/// assert_eq!(rows[0].self_id, "POL-01");</code> | home item.rs:1918 |
| 1410 | <code>/// assert_eq!(rows[0].links, vec!["enforces:cargo-ci".to_string()]);</code> | home item.rs:1918 |
| 1411 | <code>/// ```</code> | home item.rs:1918 |
| 1423 | <code>    // A missing table is an empty registry (graceful), mirroring an absent file</code> | home item.rs:992 |
| 1441 | <code>/// Map one TOML table entry into a [`RawScopeItem`] through `descriptor`'s fiel</code> | home config.rs:551 |
| 1442 | <code>/// mapping (the per-entry core of [`load_toml_scope_items`]).</code> | home config.rs:551 |
| 1449 | <code>    // The text field is OPTIONAL: an entry lacking it falls back to its self-id</code> | home item.rs:996 |
| 1450 | <code>    // (the id-field value), so a description-less rule projects its `name` as</code> | home item.rs:996 |
| 1451 | <code>    // display text. A present-but-wrong-type field is still a typed error.</code> | home item.rs:996 |
| 1454 | <code>    // Link fields iterate in namespace order (BTreeMap) for deterministic label</code> | home config.rs:581 |
| 1472 | <code>/// Read a required string `field` from a TOML entry, or a typed error naming th</code> | restates |
| 1473 | <code>/// missing field / wrong type.</code> | restates |
| 1498 | <code>/// Read an OPTIONAL string `field` from a TOML entry: `Ok(None)` when the field</code> | home item.rs:995 |
| 1499 | <code>/// is absent (the caller supplies a fallback), `Ok(Some(_))` when present as a</code> | home item.rs:995 |
| 1500 | <code>/// string, and a typed [`ItemError::TomlSourceFieldType`] when present as a</code> | home item.rs:995 |
| 1501 | <code>/// non-string. Used for the display `text-field`, which falls back to the</code> | home item.rs:996 |
| 1502 | <code>/// id-field value when unset (so a description-less rule projects its name).</code> | home item.rs:996 |
| 1522 | <code>/// Project one mapped link `field` of a TOML entry into `&lt;namespace&gt;:&lt;target&gt;`</code> | home config.rs:551 |
| 1523 | <code>/// labels (a single string or an array of strings); an absent field is graceful</code> | home config.rs:551 |
| 1537 | <code>    // An absent link field contributes no labels (graceful).</code> | home item.rs:1000 |
| 1555 | <code>/// Resolve the effective set of item kinds from an optional config registry.</code> | restates |
| 1556 | <code>///</code> | restates |
| 1580 | <code>/// Resolve a kind name OR one of its config-declared aliases to the kind's</code> | home config.rs:401 |
| 1581 | <code>/// canonical registry name.</code> | home config.rs:401 |
| 1582 | <code>///</code> | home config.rs:401 |
| 1583 | <code>/// An alias is accepted anywhere a kind name is (the kind segment of an address</code> | home config.rs:401 |
| 1584 | <code>/// or a `--kind` filter); this maps whatever the caller typed back to the</code> | home config.rs:401 |
| 1585 | <code>/// registry name so downstream matching — which always compares against the</code> | home config.rs:401 |
| 1586 | <code>/// canonical [`AddressableItem::kind`] — works uniformly. Returns `None` when</code> | home config.rs:401 |
| 1587 | <code>/// `name` matches no kind by name or alias, leaving the caller to report a</code> | home config.rs:401 |
| 1588 | <code>/// descriptive not-found error. A pure lookup over its `kinds` parameter: no ki</code> | home config.rs:401 |
| 1589 | <code>/// identity is baked into this module.</code> | home item.rs:1128 |
| 1597 | <code>/// The `(section, marker, id-pattern)` triple a named kind expands to, as owned</code> | restates |
| 1598 | <code>/// strings ready to splice into a free-form rule config.</code> | restates |
| 1599 | <code>///</code> | restates |
| 1603 | <code>/// assert table without holding a borrow. `marker` is `None` when the kind</code> | home item.rs:675 |
| 1604 | <code>/// declares no marker.</code> | home item.rs:675 |
| 1607 | <code>    /// Section slug whose list items hold the kind's items.</code> | home config.rs:358 |
| 1609 | <code>    /// The kind's first marker, or `None` when it declares none.</code> | home item.rs:675 |
| 1611 | <code>    /// Regex extracting a self-id from an item's text.</code> | home config.rs:361 |
| 1615 | <code>/// Expand a named kind from the config registry into its `(section, marker,</code> | home item.rs:675 |
| 1616 | <code>/// id-pattern)` [`KindTriple`].</code> | home item.rs:675 |
| 1617 | <code>///</code> | restates |
| 1621 | <code>/// and returns the same triple [`ItemKind::as_triple`] exposes. The engine then</code> | home item.rs:1128 |
| 1622 | <code>/// consumes the triple and never sees the kind NAME, keeping it domain-agnostic</code> | home item.rs:1128 |
| 1623 | <code>/// (REQ-05). A name absent from `registry` is an [`ItemError::UnknownKind`]; a</code> | home item.rs:1128 |
| 1753 | <code>    /// The four canonical kinds, in name order (the package-supplied set).</code> | restates |
| 1894 | <code>        // REQ-01: qualified id is the uniform kind-segmented address, a pure</code> | home item.rs:719 |
| 1895 | <code>        // projection over (scope, kind, self-id).</code> | home item.rs:719 |
| 1914 | <code>        // The kind-segmented parser is the qualified-address parser: an explici</code> | home item.rs:189 |
| 1915 | <code>        // into its (scope, kind, self-id) triple, and a bare self-id is rejecte</code> | home item.rs:189 |
| 1931 | <code>        // The qualified/unqualified boundary the link classifiers rely on.</code> | home item.rs:739 |
| 1959 | <code>        // REQ-06: a list line with no self-id is plain prose, not an error.</code> | home item.rs:896 |
| 1972 | <code>        // An unmarked criterion line is ignored by a marker-gated kind.</code> | home config.rs:365 |
| 2031 | <code>        // REQ-02: self-id uniqueness within an issue is validated.</code> | home item.rs:844 |
| 2042 | <code>        // REQ-01: two DIFFERENT kinds minting the same self-id coexist as two</code> | home item.rs:844 |
| 2043 | <code>        // distinct items — uniqueness is keyed on (self_id, kind), not self_id</code> | home item.rs:844 |
| 2044 | <code>        // alone, so this is not a collision.</code> | home item.rs:844 |
| 2048 | <code>                // Read the SAME section so both kinds see REQ-01.</code> | restates |
| 2064 | <code>        // The marker-gated requirement kind and the unmarked `custom-decision` </code> | restates |
| 2065 | <code>        // claim REQ-01 from the same line; both are returned.</code> | restates |
| 2071 | <code>        // The kind is a segment of the minted id, so the two coexisting items d</code> | home item.rs:806 |
| 2072 | <code>        // DISTINCT qualified ids that differ only by that segment.</code> | home item.rs:806 |
| 2091 | <code>        // REQ-01: a kind defined entirely by config (a name the engine has neve</code> | home item.rs:1128 |
| 2092 | <code>        // heard of) indexes purely from its four-tuple, proving no kind name is</code> | home item.rs:1128 |
| 2093 | <code>        // hardcoded in indexing logic.</code> | home item.rs:1128 |
| 2138 | <code>        // REQ-05: the requirement kind expands to the SAME (section, marker,</code> | home item.rs:675 |
| 2139 | <code>        // id-pattern) triple the label-coverage rule uses by default.</code> | home item.rs:675 |
| 2152 | <code>        // An alias declared on a kind resolves to that kind's registry name, as</code> | home config.rs:401 |
| 2153 | <code>        // does the registry name itself; an unknown token resolves to nothing.</code> | home config.rs:401 |
| 2165 | <code>        // Alias and registry name both resolve to the registry name.</code> | home config.rs:401 |
| 2168 | <code>        // A kind with no alias still resolves by its registry name.</code> | home config.rs:401 |
| 2173 | <code>        // An unknown token (neither a name nor an alias) resolves to nothing.</code> | home config.rs:401 |
| 2180 | <code>        // No `[item_kinds]` table -&gt; no kinds. The engine bakes in no domain</code> | home item.rs:1128 |
| 2181 | <code>        // defaults; kinds are authored entirely in config (for example, by an a</code> | home item.rs:1128 |
| 2187 | <code>        // The complete fixture table resolves to the four canonical kinds, in</code> | home item.rs:1134 |
| 2188 | <code>        // name order — each through the generic `from_config` path.</code> | home item.rs:1134 |
| 2235 | <code>        // The shipped decision kind: section `decisions`, no marker,</code> | restates |
| 2236 | <code>        // `per` link namespace, issue-scoped, markdown-first.</code> | restates |
| 2251 | <code>        // The shipped invariant kind: project-scoped, registry-first, `enforces</code> | restates |
| 2252 | <code>        // link namespace, and NO markdown `source` file (items come from the to</code> | restates |
| 2253 | <code>        // registry named by its descriptor).</code> | restates |
| 2264 | <code>        // Symmetric to the markdown-first source requirement (REQ-03): a</code> | home item.rs:440 |
| 2265 | <code>        // registry-first project kind must declare a toml `source` descriptor, </code> | home item.rs:440 |
| 2266 | <code>        // is rejected at resolution with a typed MissingProjectSource — never a</code> | home item.rs:440 |
| 2267 | <code>        // silent empty result.</code> | home item.rs:440 |
| 2268 | <code>        // A custom `policy` kind, absent from the default package.</code> | restates |
| 2280 | <code>        // No descriptor → rejected (the registry-first analogue of a missing</code> | home item.rs:440 |
| 2281 | <code>        // markdown source).</code> | home item.rs:440 |
| 2285 | <code>        // With a toml descriptor → accepted; the descriptor is exposed by</code> | restates |
| 2286 | <code>        // `toml_source`, and no markdown `source` path is set.</code> | restates |
| 2303 | <code>        // REQ-03: the canonical `invariant` kind carries a toml `source` descri</code> | restates |
| 2304 | <code>        // naming `.jit/invariants.toml`, so it routes through the GENERIC</code> | restates |
| 2305 | <code>        // registry-first path. The descriptor maps `id`/`statement` and NO</code> | restates |
| 2306 | <code>        // link-fields, so each item's links stay empty.</code> | restates |
| 2324 | <code>        // REQ-03: the `invariant` NAME carries no special routing. A</code> | home item.rs:1128 |
| 2325 | <code>        // config-declared `invariant` kind resolves as ordinary config like any</code> | home item.rs:1128 |
| 2326 | <code>        // other name, because the engine hardcodes no domain concept.</code> | home item.rs:1128 |
| 2335 | <code>        // Markdown-first project `invariant` with a source is an ordinary</code> | restates |
| 2336 | <code>        // markdown-first project kind.</code> | restates |
| 2349 | <code>        // Registry-first issue-scoped `invariant` is an ordinary issue-scope ki</code> | restates |
| 2350 | <code>        // (the project-source requirement does not apply to issue scope).</code> | restates |
| 2361 | <code>        // The guard still fires for a markdown-first project kind with no sourc</code> | home item.rs:440 |
| 2362 | <code>        // `doc-req` is a custom kind.</code> | home item.rs:440 |
| 2379 | <code>        // Both substrates dedup through one pass: a markdown source and a</code> | home item.rs:966 |
| 2380 | <code>        // registry-derived candidate both surface under `@/&lt;kind&gt;/&lt;self-id&gt;`.</code> | home item.rs:966 |
| 2400 | <code>        // A self-id shared by a markdown source and a registry candidate of the</code> | home item.rs:844 |
| 2401 | <code>        // SAME kind collides in the single project-scope dedup pass (REQ-03):</code> | home item.rs:844 |
| 2402 | <code>        // pooling across substrates does not bypass per-(scope, kind) uniquenes</code> | home item.rs:844 |
| 2432 | <code>        // REQ-02: id-field -&gt; self-id, text-field -&gt; text, and a string-array l</code> | home config.rs:551 |
| 2433 | <code>        // field -&gt; `&lt;namespace&gt;:&lt;target&gt;` labels; a single-string link field ma</code> | home config.rs:551 |
| 2434 | <code>        // one label.</code> | home config.rs:551 |
| 2455 | <code>        // A single string link value yields exactly one label.</code> | home config.rs:551 |
| 2461 | <code>        // A file with no matching table is an empty registry, never an error.</code> | home item.rs:992 |
| 2469 | <code>        // An entry lacking the mapped link field contributes no labels (only th</code> | home item.rs:1000 |
| 2470 | <code>        // addressing fields are mandatory).</code> | home item.rs:1000 |
| 2479 | <code>        // A missing mapped id-field is a typed, descriptive error naming the fi</code> | home item.rs:995 |
| 2490 | <code>        // REQ-03: the text-field is optional. An entry lacking it projects its</code> | home item.rs:995 |
| 2491 | <code>        // id-field value as display text (a description-less rule shows its</code> | home item.rs:995 |
| 2492 | <code>        // name), rather than erroring. A `rule`-shaped descriptor whose</code> | home item.rs:995 |
| 2493 | <code>        // text-field is `description`, with an entry that omits it, exercises t</code> | history |
| 2494 | <code>        // fallback the item-kind flip relies on.</code> | history |
| 2513 | <code>        // Name fallback: the description-less rule's text is its self-id.</code> | home item.rs:1036 |
| 2520 | <code>        // A present-but-non-string text-field is still a typed field-type error</code> | home item.rs:998 |
| 2521 | <code>        // (the fallback only covers an ABSENT field, not a malformed one).</code> | home item.rs:998 |
| 2532 | <code>        // A link field that is neither a string nor an array of strings is a ty</code> | home item.rs:998 |
| 2533 | <code>        // field-type error.</code> | home item.rs:998 |
| 2551 | <code>        // The canonical kind set indexes a `## Decisions`</code> | home item.rs:889 |
| 2552 | <code>        // section's D-NN lines through the same generic parse path as requireme</code> | home item.rs:889 |
| 2572 | <code>        // Returned in name order.</code> | home item.rs:894 |
| 2580 | <code>        // REQ-02: expanding a named kind yields the SAME triple as_triple expos</code> | home item.rs:675 |
| 2581 | <code>        // so the `kind=` sugar and the inline form resolve identically.</code> | home item.rs:675 |
| 2594 | <code>        // A declared kind expands with the values its configuration supplies.</code> | restates |
| 2612 | <code>        // No markers declared -&gt; no marker in the triple.</code> | home item.rs:675 |
| 2618 | <code>        // The constraint: an undeclared kind reference is a typed error.</code> | home item.rs:1173 |
| 2623 | <code>        // A None registry likewise has no declared kinds.</code> | home item.rs:1173 |
| 2660 | <code>        // REQ-01: `@` is the project scope sentinel; anything else is an issue </code> | home item.rs:25 |
| 2673 | <code>        // Project scope derivation retains the local scope and extracted ID and</code> | restates |
| 2674 | <code>        // uses the canonical qualified-ID projection.</code> | restates |
| 2688 | <code>        // A project-scoped markdown source follows the parse, extract, and deri</code> | home item.rs:889 |
| 2689 | <code>        // path, with its qualified ID produced by the canonical projection.</code> | home item.rs:722 |
| 2694 | <code>        // The prose line without a self-id is skipped (REQ-06).</code> | home item.rs:896 |
| 2705 | <code>        // REQ-03: a self-id repeated within ONE scope is a duplicate, not silen</code> | home item.rs:844 |
| 2706 | <code>        // resolved to one.</code> | home item.rs:844 |
| 2726 | <code>        // REQ-03: uniqueness is keyed on (self_id, kind), so two DIFFERENT kind</code> | home item.rs:844 |
| 2727 | <code>        // minting the same self-id in one scope coexist rather than colliding.</code> | home item.rs:844 |
| 2737 | <code>        // The kind is a segment of the minted id, so the two coexisting items d</code> | home item.rs:806 |
| 2738 | <code>        // DISTINCT qualified ids.</code> | home item.rs:806 |
| 2746 | <code>        // REQ-01: `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id&gt;` carries `&lt;name&gt;` structurally, wit</code> | home item.rs:52 |
| 2747 | <code>        // no resolution against any declared project identity.</code> | home item.rs:52 |
| 2756 | <code>        // REQ-01: bare `@` always binds to the local project, whether or not a</code> | home item.rs:73 |
| 2757 | <code>        // local name is declared, consuming the already-parsed scope token.</code> | home item.rs:73 |
| 2770 | <code>        // REQ-01: `AddressScope::NamedProject("acme")` binds identically to the</code> | home item.rs:62 |
| 2771 | <code>        // bare-`@` local scope when "acme" is the declared local project name.</code> | home item.rs:62 |
| 2782 | <code>        // REQ-02: a named-project reference to a project OTHER than the local o</code> | home item.rs:62 |
| 2783 | <code>        // is syntactically valid but not resolvable, and the error names it and</code> | home item.rs:62 |
| 2784 | <code>        // states resolution is local-only with no remote attempt.</code> | home item.rs:62 |
| 2803 | <code>        // REQ-02: with no local project name declared at all, ANY named-project</code> | home item.rs:62 |
| 2804 | <code>        // reference is not resolvable.</code> | home item.rs:62 |
| 2816 | <code>        // Issue-scoped addresses carry no project identity, so the binding leav</code> | home item.rs:69 |
| 2817 | <code>        // them untouched regardless of the declared local project name.</code> | home item.rs:69 |
| 2834 | <code>        // REQ-01: `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` parses into</code> | home item.rs:189 |
| 2835 | <code>        // (Scope::Issue(short_id), kind, self_id); `issue` is a reserved segmen</code> | home item.rs:189 |
| 2844 | <code>        // REQ-02: an empty kind segment is a typed error naming the input.</code> | home item.rs:201 |
| 2857 | <code>        // REQ-02: an empty self-id segment is a typed error naming the input.</code> | home item.rs:201 |
| 2870 | <code>        // REQ-02: a 4-segment form whose first segment isn't `issue` is rejecte</code> | home item.rs:201 |
| 2871 | <code>        // naming the offending segment.</code> | home item.rs:201 |
| 2885 | <code>        // Not `@`-prefixed at all: still a typed error, not a panic.</code> | home item.rs:201 |
| 2892 | <code>        // Too few segments (only a kind, no self-id at all) is rejected.</code> | home item.rs:201 |
| 2896 | <code>        // Too many segments (neither the 2- nor 4-segment shape) is rejected.</code> | home item.rs:201 |
| 2903 | <code>        // The issue-item form is defined only for the bare `@` scope.</code> | home item.rs:194 |
| 2911 | <code>        // `issue` is reserved and never a kind name, even in the 2-segment form</code> | home item.rs:194 |
| 2934 | <code>        // The colon is reserved for the label `namespace:value` separator and i</code> | home item.rs:201 |
| 2935 | <code>        // never valid inside an address, in either project or issue form.</code> | home item.rs:201 |
| 2965 | <code>        // REQ-04: the SAME self-id under two different scopes does not conflict</code> | home item.rs:806 |
| 2966 | <code>        // yields two distinct qualified ids.</code> | home item.rs:806 |
| 2977 | <code>        // Distinct qualified ids: the issue-scope address carries the reserved</code> | home item.rs:722 |
| 2978 | <code>        // `issue` segment and short-id, the project one carries the bare `@`.</code> | home item.rs:722 |
| 2986 | <code>        // Both minted ids carry the `@` sentinel; the issue form's `/issue/`</code> | home item.rs:722 |
| 2987 | <code>        // segment is what distinguishes it from the project form.</code> | home item.rs:722 |
| 2994 | <code>        // REQ-01: a self-id matching exactly one issue-scoped kind's id-pattern</code> | home item.rs:299 |
| 2995 | <code>        // expands to that kind, with the address's short-id carried as</code> | home item.rs:299 |
| 2996 | <code>        // AddressScope::Issue and self_id passed through verbatim.</code> | home item.rs:299 |
| 3010 | <code>        // REQ-02: a self-id matching no issue-scoped kind's id-pattern is a</code> | home item.rs:302 |
| 3011 | <code>        // distinct typed error, not the ambiguous-match error.</code> | home item.rs:302 |
| 3025 | <code>        // REQ-03: two ISSUE-scoped kinds with deliberately overlapping</code> | home item.rs:303 |
| 3026 | <code>        // id-patterns both match "X-1"; the error names every matching</code> | home item.rs:303 |
| 3027 | <code>        // candidate kind, not just the first.</code> | home item.rs:303 |
| 3072 | <code>        // REQ-04: `invariant` is project-scoped and shares `requirement`'s exac</code> | home item.rs:289 |
| 3073 | <code>        // id-pattern, but is excluded from candidate matching regardless of the</code> | home item.rs:289 |
| 3074 | <code>        // pattern match — only the issue-scoped `requirement` kind is selected.</code> | home item.rs:289 |
| 3084 | <code>        // Not a two-segment sugar form at all: a typed error, not a panic.</code> | home item.rs:307 |
| 3091 | <code>        // The colon is reserved for the label `namespace:value` separator and i</code> | home item.rs:308 |
| 3092 | <code>        // never valid inside an address.</code> | home item.rs:308 |

## Edits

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
deleted L22
deleted L23
deleted L24
deleted L25
deleted L26
deleted L27
deleted L28
deleted L29
deleted L30
deleted L31
deleted L32
deleted L33
deleted L34
deleted L35
deleted L36
deleted L37
deleted L38
deleted L39
deleted L52
deleted L53
deleted L54
deleted L55
deleted L56
deleted L59
deleted L62
deleted L63
deleted L64
deleted L65
deleted L66
deleted L67
deleted L68
deleted L69
deleted L70
deleted L71
deleted L72
deleted L73
deleted L74
deleted L75
deleted L78
deleted L80
deleted L85
deleted L86
deleted L99
deleted L100
deleted L101
deleted L102
deleted L110
deleted L116
deleted L117
deleted L118
deleted L119
deleted L120
deleted L121
deleted L122
deleted L123
deleted L124
deleted L125
deleted L126
deleted L127
deleted L128
deleted L129
deleted L132
deleted L136
deleted L141
deleted L142
deleted L143
deleted L144
deleted L149
deleted L150
deleted L160
deleted L161
deleted L162
deleted L178
deleted L179
deleted L182
deleted L184
deleted L185
deleted L187
deleted L287
deleted L288
deleted L300
deleted L301
deleted L302
deleted L381
deleted L393
deleted L394
deleted L395
deleted L406
deleted L407
deleted L408
deleted L409
deleted L480
deleted L503
deleted L504
deleted L505
deleted L506
deleted L507
deleted L510
deleted L511
deleted L513
deleted L514
deleted L520
deleted L526
deleted L538
deleted L541
deleted L546
deleted L549
deleted L551
deleted L554
deleted L555
deleted L556
deleted L562
deleted L564
deleted L566
deleted L569
deleted L572
deleted L574
deleted L588
deleted L591
deleted L592
deleted L593
deleted L599
deleted L602
deleted L603
deleted L606
deleted L608
deleted L613
deleted L614
deleted L615
deleted L616
deleted L622
deleted L624
deleted L626
deleted L629
deleted L630
deleted L631
deleted L637
deleted L639
deleted L641
deleted L643
deleted L646
deleted L647
deleted L648
deleted L649
deleted L650
deleted L653
deleted L655
deleted L658
deleted L659
deleted L660
deleted L666
deleted L668
deleted L671
deleted L672
deleted L673 (sentence only)
deleted L682
deleted L684
deleted L690
deleted L691
deleted L692
deleted L693
deleted L694
deleted L701
deleted L702
deleted L707
deleted L708
deleted L709
deleted L710 (sentence only)
deleted L727
deleted L728
deleted L729 (sentence only)
deleted L794
deleted L795
deleted L796
deleted L802
deleted L803
deleted L804
deleted L805
deleted L806
deleted L807
deleted L808
deleted L809
deleted L834
deleted L839
deleted L840
deleted L841
deleted L842
deleted L847
deleted L848
deleted L853
deleted L858
deleted L863
deleted L868
deleted L873
deleted L874
deleted L875
deleted L876
deleted L881
deleted L882
deleted L883
deleted L884
deleted L885
deleted L886
deleted L887
deleted L888
deleted L889
deleted L894
deleted L895
deleted L896
deleted L897
deleted L898
deleted L899
deleted L918
deleted L919
deleted L920
deleted L921
deleted L922
deleted L931
deleted L944 (sentence only)
deleted L945
deleted L946
deleted L963
deleted L964
deleted L965
deleted L966
deleted L967 (sentence only)
deleted L980
deleted L981
deleted L982
deleted L987
deleted L988
deleted L989
deleted L990
deleted L991
deleted L992
deleted L1001
deleted L1002 (sentence only)
deleted L1086
deleted L1087
deleted L1088
deleted L1089
deleted L1092
deleted L1094
deleted L1096
deleted L1098
deleted L1100
deleted L1101
deleted L1105
deleted L1106
deleted L1107
deleted L1108
deleted L1109
deleted L1110
deleted L1111
deleted L1112 (sentence only)
deleted L1124
deleted L1125
deleted L1126
deleted L1127
deleted L1150
deleted L1151
deleted L1152
deleted L1153
deleted L1154
deleted L1155
deleted L1156
deleted L1157
deleted L1158
deleted L1159
deleted L1160
deleted L1161
deleted L1162
deleted L1174
deleted L1175
deleted L1176
deleted L1185 (sentence only)
deleted L1186
deleted L1204
deleted L1217
deleted L1218
deleted L1229
deleted L1230
deleted L1231
deleted L1232
deleted L1233
deleted L1234
deleted L1235
deleted L1236
deleted L1237
deleted L1238
deleted L1239
deleted L1251
deleted L1252
deleted L1253
deleted L1254
deleted L1255
deleted L1268
deleted L1269
deleted L1270
deleted L1271
deleted L1272
deleted L1275
deleted L1277
deleted L1281
deleted L1282
deleted L1283
deleted L1284
deleted L1285
deleted L1286
deleted L1287
deleted L1288
deleted L1289
deleted L1290
deleted L1291
deleted L1292
deleted L1293
deleted L1297 (sentence only)
deleted L1298 (sentence only)
deleted L1300
deleted L1301
deleted L1302
deleted L1303
deleted L1304
deleted L1305
deleted L1306
deleted L1307
deleted L1308
deleted L1309
deleted L1310
deleted L1311
deleted L1312
deleted L1313
deleted L1314
deleted L1315
deleted L1316
deleted L1317
deleted L1318
deleted L1319
deleted L1320
deleted L1321
deleted L1322
deleted L1323
deleted L1324
deleted L1325
deleted L1326
deleted L1327
deleted L1328
deleted L1329
deleted L1330
deleted L1331
deleted L1332
deleted L1333
deleted L1334
deleted L1335
deleted L1336
deleted L1337
deleted L1338
deleted L1339
deleted L1340
deleted L1341
deleted L1342
deleted L1363
deleted L1364
deleted L1365
deleted L1366
deleted L1367
deleted L1368
deleted L1369
deleted L1370
deleted L1371
deleted L1372
deleted L1373
deleted L1374
deleted L1375
deleted L1386
deleted L1387
deleted L1388
deleted L1389
deleted L1390
deleted L1391
deleted L1392
deleted L1393
deleted L1394
deleted L1395
deleted L1396
deleted L1397
deleted L1398
deleted L1399
deleted L1400
deleted L1401
deleted L1402
deleted L1403
deleted L1404
deleted L1405
deleted L1406
deleted L1407
deleted L1408
deleted L1409
deleted L1410
deleted L1411
deleted L1423
deleted L1441
deleted L1442
deleted L1449
deleted L1450
deleted L1451
deleted L1454
deleted L1472
deleted L1473
deleted L1498
deleted L1499
deleted L1500
deleted L1501
deleted L1502
deleted L1522
deleted L1523
deleted L1537
deleted L1555
deleted L1556
deleted L1580
deleted L1581
deleted L1582
deleted L1583
deleted L1584
deleted L1585
deleted L1586
deleted L1587
deleted L1588
deleted L1589
deleted L1597
deleted L1598
deleted L1599
deleted L1603 (sentence only)
deleted L1604
deleted L1607
deleted L1609
deleted L1611
deleted L1615
deleted L1616
deleted L1617
deleted L1621 (sentence only)
deleted L1622
deleted L1623 (sentence only)
deleted L1753
deleted L1894
deleted L1895
deleted L1914
deleted L1915
deleted L1931
deleted L1959
deleted L1972
deleted L2031
deleted L2042
deleted L2043
deleted L2044
deleted L2048
deleted L2064
deleted L2065
deleted L2071
deleted L2072
deleted L2091
deleted L2092
deleted L2093
deleted L2138
deleted L2139
deleted L2152
deleted L2153
deleted L2165
deleted L2168
deleted L2173
deleted L2180
deleted L2181
deleted L2187
deleted L2188
deleted L2235
deleted L2236
deleted L2251
deleted L2252
deleted L2253
deleted L2264
deleted L2265
deleted L2266
deleted L2267
deleted L2268
deleted L2280
deleted L2281
deleted L2285
deleted L2286
deleted L2303
deleted L2304
deleted L2305
deleted L2306
deleted L2324
deleted L2325
deleted L2326
deleted L2335
deleted L2336
deleted L2349
deleted L2350
deleted L2361
deleted L2362
deleted L2379
deleted L2380
deleted L2400
deleted L2401
deleted L2402
deleted L2432
deleted L2433
deleted L2434
deleted L2455
deleted L2461
deleted L2469
deleted L2470
deleted L2479
deleted L2490
deleted L2491
deleted L2492
deleted L2493
deleted L2494
deleted L2513
deleted L2520
deleted L2521
deleted L2532
deleted L2533
deleted L2551
deleted L2552
deleted L2572
deleted L2580
deleted L2581
deleted L2594
deleted L2612
deleted L2618
deleted L2623
deleted L2660
deleted L2673
deleted L2674
deleted L2688
deleted L2689
deleted L2694
deleted L2705
deleted L2706
deleted L2726
deleted L2727
deleted L2737
deleted L2738
deleted L2746
deleted L2747
deleted L2756
deleted L2757
deleted L2770
deleted L2771
deleted L2782
deleted L2783
deleted L2784
deleted L2803
deleted L2804
deleted L2816
deleted L2817
deleted L2834
deleted L2835
deleted L2844
deleted L2857
deleted L2870
deleted L2871
deleted L2885
deleted L2892
deleted L2896
deleted L2903
deleted L2911
deleted L2934
deleted L2935
deleted L2965
deleted L2966
deleted L2977
deleted L2978
deleted L2986
deleted L2987
deleted L2994
deleted L2995
deleted L2996
deleted L3010
deleted L3011
deleted L3025
deleted L3026
deleted L3027
deleted L3072
deleted L3073
deleted L3074
deleted L3084
deleted L3091
deleted L3092
```

kept: 200, deleted: 598, restored: 0


## Contract-loss screen (adversarial check e, read-only)

LOST: 0
