# crates/jit/src/repository_state/default_rules.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited default_rules.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-repository-state-default-rules/crates/jit/src/repository_state/default_rules.rs`). The diff changes only comments in that file. The code and its whitespace match the dispatched version byte for byte. The address citation remains, and the only derive is `Debug, Clone, Default, PartialEq`. No build or test was run, and no changes were staged or committed.

Part A uses the line numbers at dispatch. Part B uses the line numbers at `c99fc88ee`. Homes use final line numbers, with paths relative to `crates/jit/src` and `default_rules.rs` referring to the audited file. Excerpts omit indentation.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! Built-in DEFAULT rule set: the fixed default validation rules.` | keep | orientation | — |
| 10 | `/// Pattern requiring a lowercase-kebab namespace, a colon, and a non-empty` | delete | grammar duplicate | labels.rs:11 |
| 11 | `/// value in each complete label.` | delete | grammar duplicate | labels.rs:11 |
| 12 | `///` | delete | orphan separator | restates |
| 13 | `/// The value class admits two forms: an unqualified/qualified-link value` | delete | grammar duplicate | labels.rs:11 |
| 14 | `` /// (`[a-zA-Z0-9][a-zA-Z0-9._/-]*`), whose `/` lets a QUALIFIED link reference `` | delete | grammar duplicate | labels.rs:11 |
| 15 | `` /// value `<short-id>/<self-id>` be authored as a label, and an `@`-prefixed `` | delete | grammar duplicate | labels.rs:11 |
| 16 | `` /// address value: `@` optionally `` | delete | grammar duplicate | labels.rs:11 |
| 17 | `` /// followed by a project name, then at least two `/`-delimited path segments `` | delete | grammar duplicate | labels.rs:11 |
| 18 | `` /// (e.g. `@myproject/gate/cargo-ci`). `` | delete | grammar duplicate | labels.rs:11 |
| 19 | `///` | delete | orphan separator | restates |
| 22 | `` /// Build the fixed default [`RuleSet`] from a repository's namespace registry `` | delete | signature and rule list | default_rules.rs:16 |
| 23 | `/// and declared type hierarchy.` | delete | signature and rule list | default_rules.rs:16 |
| 24 | `///` | delete | orphan separator | restates |
| 25 | `` /// [`default_ruleset`] emits EXACTLY, each carrying `origin = "default"` (a rul `` | delete | original stable-name contract restored | default_rules.rs:12 |
| 26 | `` /// `name` is a colon-free slug; `:` stays reserved for the label `` | delete | original stable-name contract restored | default_rules.rs:12 |
| 27 | `` /// `namespace:value` separator): `` | delete | original stable-name contract restored | default_rules.rs:12 |
| 28 | `///` | keep | contract | — |
| 29 | `` /// 1. `label-format` — `severity = error`, `enforce = true`, ALWAYS. The `` | keep | contract | — |
| 30 | `` ///    canonical `namespace:value` whole-label format; blocks the write and fail `` | keep | contract | — |
| 31 | `` ///    `jit validate`. `` | keep | contract | — |
| 32 | `` /// 2. `namespace-registry` — `severity = error`, `enforce = false`, when `` | keep | contract | — |
| 33 | `///    the namespace registry is NON-EMPTY. An unknown namespace fails` | keep | contract | — |
| 34 | `` ///    `jit validate` but never blocks a write. `` | keep | contract | — |
| 35 | `` /// 3. `type-hierarchy-known` — `severity = error`, `enforce = false`, when the `` | keep | contract | — |
| 36 | `` ///    declared type hierarchy is NON-EMPTY. A `type:<value>` outside the `` | keep | contract | — |
| 37 | `` ///    configured hierarchy fails `jit validate` but never blocks a write. `` | keep | contract | — |
| 38 | `` /// 4. `namespace-unique-<ns>` — `severity = error`, `enforce = true`, per `` | keep | contract | — |
| 39 | `///    UNIQUE namespace (sorted). At most one label per unique namespace; blocks` | keep | contract | — |
| 40 | `` ///    the write and fails `jit validate`. `` | keep | contract | — |
| 41 | `///` | delete | orphan separator | restates |
| 42 | `/// Every member is therefore derived from a declaration: a repository whose` | delete | rule-list implication | default_rules.rs:16 |
| 43 | `` /// `config.toml` declares neither `[namespaces]` nor `[type_hierarchy]` receive `` | delete | rule-list implication | default_rules.rs:16 |
| 44 | `/// the label grammar alone.` | delete | rule-list implication | default_rules.rs:16 |
| 45 | `///` | delete | orphan separator | restates |
| 46 | `` /// They are serialized into `rules.toml` under `` | delete | serialization and policy ownership | repository_state/rule_serialize.rs:135 |
| 47 | `/// those names and are user-editable there.` | delete | serialization and policy ownership | repository_state/rule_serialize.rs:135 |
| 48 | `///` | delete | orphan separator | restates |
| 49 | `/// This is a pure function of` | keep | contract | — |
| 50 | `/// its input: no I/O, deterministic, and total.` | keep | contract | — |
| 51 | `///` | delete | orphan separator | restates |
| 52 | `` /// This module produces the FIXED default rule set that `jit init` serializes `` | delete | scaffold duplicate | repository_state/initialize.rs:220 |
| 53 | `/// into that file, that the captured declaration parse builds IN MEMORY when` | delete | absent-file fallback duplicate | repository_state/materialize.rs:531 |
| 54 | `` /// no `rules.toml` exists yet (no disk write on the read path), `` | delete | absent-file fallback duplicate | repository_state/materialize.rs:531 |
| 55 | `` /// and that [`reconcile_default_rules_with_config`] reconciles a scaffolded `` | delete | load reconciliation duplicate | repository_state/rule_serialize.rs:140 |
| 56 | `/// file's default rules against the current registry at load — so a default` | delete | load reconciliation duplicate | repository_state/rule_serialize.rs:140 |
| 57 | `` /// rule's assertion and the family's membership follow `config.toml`. Schema `` | delete | projection ownership duplicate | repository_state/rule_serialize.rs:140 |
| 58 | `/// files expose generated schemas to external consumers.` | delete | projection ownership duplicate | repository_state/rule_serialize.rs:140 |
| 62 | `` // A per-whole-label pattern cannot use the value-only `label-value-pattern` `` | keep | rationale | — |
| 63 | `` // shorthand, so it is a raw schema over the projection's `raw_labels` array. `` | keep | rationale | — |
| 77 | `registered.sort(); // deterministic alternation order (namespaces is a HashMap)` | delete | sort narration | restates |
| 130 | `/// Derive default membership and assertions from the registry, preserving exist` | keep | contract | — |
| 131 | `/// default rows' policy fields and custom rules. Missing defaults apply even in` | keep | contract | — |
| 132 | `` /// empty or custom-only file; `severity = "off"` disables a default. `` | keep | contract | — |
| 133 | `///` | keep | contract | — |
| 134 | `/// Defaults absent from the current registry-derived set are dropped. Missing` | keep | contract | — |
| 135 | `/// defaults are appended in generator order. A custom rule occupying a derived` | keep | contract | — |
| 136 | `/// default's name is a configuration error.` | keep | contract | — |
| 196 | `/// The default-family file-membership delta between the rules currently` | delete | authored-input contract at function | default_rules.rs:181 |
| 197 | `` /// authored on disk (`loaded`, i.e. `.jit/rules.toml` as parsed by `` | delete | authored-input contract at function | default_rules.rs:181 |
| 198 | `/// the production rules loader — NOT the` | delete | authored-input contract at function | default_rules.rs:181 |
| 199 | `` /// in-memory-reconciled set [`reconcile_default_rules_with_config`] produces) `` | delete | authored-input contract at function | default_rules.rs:181 |
| 200 | `` /// and the CURRENT `namespaces` registry. `` | delete | authored-input contract at function | default_rules.rs:181 |
| 201 | `///` | delete | orphan separator | restates |
| 202 | `/// Every default rule except the label grammar comes from a namespace or type` | delete | rule-list duplicate | default_rules.rs:16 |
| 203 | `` /// declaration. The registry rule and uniqueness rows use `[namespaces]`; the `` | delete | rule-list duplicate | default_rules.rs:19 |
| 204 | `` /// type enumeration and hierarchy graph warnings use `[type_hierarchy]`. `` | delete | hierarchy contract at declaration | domain/types.rs:2761 |
| 205 | `///` | delete | orphan separator | restates |
| 206 | `/// The in-memory effective ruleset is built by` | delete | effective-rules duplicate | default_rules.rs:102 |
| 207 | `` /// [`reconcile_default_rules_with_config`]. This diff identifies the serialized `` | keep | contract | default_rules.rs:102 for removed sentence |
| 208 | `` /// rows needed to keep `rules.toml` and its schema projections aligned with the `` | keep | contract | — |
| 209 | `` /// declarations used to resolve `@/rule/<name>` items. `` | keep | evidence | — |
| 212 | `` /// `origin = "default"` rules, in [`default_ruleset`]'s emission order, that `` | delete | incorrect order | default_rules.rs:185 |
| 213 | `` /// the current registry generates and `loaded` lacks. `` | delete | addition contract moved | default_rules.rs:172 |
| 215 | `` /// Names of `loaded`'s `origin = "default"` rows not derived from the `` | delete | removal contract moved | default_rules.rs:174 |
| 216 | `/// current registry.` | delete | removal contract moved | default_rules.rs:174 |
| 220 | `/// The membership decision needs only each rule's identity, so a custom rule` | delete | assertion-independent parsing duplicate | repository_state/rules_document.rs:64 |
| 221 | `` /// with an invalid assertion does not prevent `rules.toml` from reflecting the `` | delete | assertion-independent parsing duplicate | repository_state/rules_document.rs:64 |
| 222 | `/// current declarations.` | delete | assertion-independent parsing duplicate | repository_state/rules_document.rs:64 |
| 223 | `///` | delete | orphan separator | restates |
| 224 | `` /// Mirrors [`reconcile_default_rules_with_config`]'s matching rules: `` | delete | collision duplicate | default_rules.rs:107 |
| 225 | `///` | delete | orphan separator | restates |
| 226 | `/// - A custom rule sharing a derived name is a configuration error.` | delete | collision duplicate | default_rules.rs:107 |
| 227 | `///` | keep | contract | — |
| 228 | `` /// Pure: no I/O, deterministic; `to_add` and `to_drop` are sorted by rule name. `` | keep | contract | — |
| 263 | `` /// The stable schema file name the `type-hierarchy-known` rule (`origin = `` | keep | contract | — |
| 264 | `` /// "default"`) references once serialized to `.jit/rules.toml` (the sanitized `` | keep | contract | — |
| 265 | `` /// `<origin>:<name>` identity + `.json`, matching `serialize`'s `` | keep | contract | — |
| 266 | `/// schema-stem derivation). This file is a write-through projection: the rule` | keep | contract | repository_state/rule_serialize.rs:140 for removed sentence |
| 267 | `` /// derives its enum from `[type_hierarchy]` in memory at load `` | delete | projection duplicate | repository_state/rule_serialize.rs:140 |
| 268 | `` /// (`with_default_assertions_from_config`), so the file tracks config for `` | delete | obsolete helper and projection duplicate | repository_state/rule_serialize.rs:140 |
| 269 | `/// external consumers but never decides validation.` | delete | projection duplicate | repository_state/rule_serialize.rs:140 |
| 272 | `` /// Build the JSON Schema backing the `type-hierarchy-known` rule from a `` | keep | contract | — |
| 273 | `` /// repo's namespace registry: an allowed-VALUES enum over the `type` namespace `` | keep | contract | — |
| 274 | `` /// whose members are the configured hierarchy `types` keys (sorted for `` | keep | contract | — |
| 275 | `/// deterministic output).` | keep | contract | — |
| 276 | `///` | delete | orphan separator | restates |
| 277 | `/// This is the SINGLE source for that schema's shape, shared by` | delete | projection duplicate | repository_state/materialize.rs:521 |
| 278 | `` /// [`default_ruleset`] (used for both in-memory evaluation and the projection `` | delete | projection duplicate | repository_state/materialize.rs:521 |
| 279 | `` /// `serialize` writes), so the baked `` | delete | projection duplicate | repository_state/materialize.rs:521 |
| 280 | `` /// `.jit/schemas/default-type-hierarchy-known.json` projection matches the sche `` | delete | filename and projection duplicate | default_rules.rs:220 |
| 281 | `/// used for validation. Pure: no I/O, deterministic.` | delete | validation authority and purity already stated | repository_state/rule_serialize.rs:140 |
| 339 | `` /// Schema requiring every `raw_labels` entry to match `regex` as a complete `` | delete | schema construction narration | restates |
| 340 | `` /// `namespace:value` label. `` | delete | schema construction narration | restates |
| 353 | `` /// Schema requiring every `raw_labels` entry to use a namespace in `` | delete | pattern construction narration | restates |
| 354 | `` /// `registered`. `` | delete | pattern construction narration | restates |
| 355 | `///` | delete | orphan separator | restates |
| 356 | `` /// Each label is `namespace:value`; the schema requires the whole string to mat `` | delete | pattern construction narration | restates |
| 357 | `` /// `^(ns1\|ns2\|...):` for one of the registered namespaces (anchored, with the `` | delete | pattern construction narration | restates |
| 358 | `/// alternatives regex-escaped). A label with no registered prefix fails.` | delete | pattern construction narration | restates |
| 360 | `// An empty registry means NOTHING is registered: every namespaced label is` | keep | contract | — |
| 361 | `` // unknown. Express that as a pattern that no `namespace:` prefix can match. `` | keep | contract | restates for removed sentence |
| 363 | `` // `(?!)` is not portable; use an impossible alternative instead. `` | keep | rationale | — |
| 384 | `` /// Schema requiring each value in `labels.<namespace>` to belong to `values`. `` | delete | JSON construction narration | restates |
| 402 | `/// Escape regex metacharacters in a literal namespace name so it can be embedde` | delete | helper name restatement | restates |
| 403 | `/// safely in an alternation. Namespace names are validated lowercase identifier` | delete | escaping restatement and stale validation premise | restates |
| 404 | `/// but escaping keeps the schema correct even if that ever loosens.` | delete | stale validation premise | restates |
| 633 | `` /// Build a loaded default-origin `namespace-registry` rule whose baked schema `` | delete | fixture restatement | restates |
| 634 | `` /// is `stale_registry` (simulating an on-disk projection that predates a `` | delete | fixture restatement | restates |
| 635 | `/// registry edit).` | delete | fixture restatement | restates |
| 653 | `/// A custom (non-default) json-schema rule, standing in for a repo-authored or` | delete | fixture and test outcome restatement | restates |
| 654 | `/// bracket rule that must survive reconciliation verbatim.` | delete | fixture and test outcome restatement | restates |
| 822 | `// A stale enum that knows only the default hierarchy.` | delete | inaccurate fixture narration | restates |

## Part B

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | `//!` | restates |
| 3 | `` //! `.jit/rules.toml` declares the operative issue/label ruleset. `` | home repository_state/rule_serialize.rs:135 |
| 4 | `` //! This module produces the FIXED default rule set that `jit init` serializes `` | home repository_state/initialize.rs:220 |
| 5 | `//! into that file, that the captured declaration parse builds IN MEMORY when` | home repository_state/materialize.rs:531 |
| 6 | `` //! no `rules.toml` exists yet (no disk write on the read path), `` | home repository_state/materialize.rs:531 |
| 7 | `` //! and that [`reconcile_default_rules_with_config`] reconciles a scaffolded `` | home repository_state/rule_serialize.rs:140 |
| 8 | `//! file's default rules against the current registry at load — so a default` | home repository_state/rule_serialize.rs:140 |
| 9 | `` //! rule's assertion and the family's membership follow `config.toml`. Schema `` | home repository_state/rule_serialize.rs:140 |
| 10 | `//! files expose generated schemas to external consumers.` | home repository_state/rule_serialize.rs:143 |
| 11 | `//!` | restates |
| 12 | `//! Default rule membership and schema assertions come from the namespace` | home default_rules.rs:16 |
| 13 | `//! registry and declared type hierarchy. The label-format rule is always` | home default_rules.rs:16 |
| 14 | `//! present; the registry and hierarchy rules depend on their declarations.` | home default_rules.rs:19 |
| 15 | `//!` | restates |
| 16 | `//! # Default rule contract` | restates |
| 17 | `//!` | restates |
| 18 | `` //! [`default_ruleset`] emits EXACTLY, each carrying `origin = "default"` (a rul `` | home default_rules.rs:12 |
| 19 | `` //! `name` is a colon-free slug; `:` stays reserved for the label `` | home default_rules.rs:12 |
| 20 | `` //! `namespace:value` separator): `` | home default_rules.rs:12 |
| 21 | `//!` | restates |
| 22 | `` //! 1. `label-format` — `severity = error`, `enforce = true`, ALWAYS. The `` | home default_rules.rs:16 |
| 23 | `` //!    canonical `namespace:value` whole-label format; blocks the write and fail `` | home default_rules.rs:16 |
| 24 | `` //!    `jit validate`. `` | home default_rules.rs:16 |
| 25 | `` //! 2. `namespace-registry` — `severity = error`, `enforce = false`, when `` | home default_rules.rs:19 |
| 26 | `//!    the namespace registry is NON-EMPTY. An unknown namespace fails` | home default_rules.rs:19 |
| 27 | `` //!    `jit validate` but never blocks a write. `` | home default_rules.rs:19 |
| 28 | `` //! 3. `type-hierarchy-known` — `severity = error`, `enforce = false`, when the `` | home default_rules.rs:22 |
| 29 | `` //!    declared type hierarchy is NON-EMPTY. A `type:<value>` outside the `` | home default_rules.rs:22 |
| 30 | `` //!    configured hierarchy fails `jit validate` but never blocks a write. `` | home default_rules.rs:22 |
| 31 | `` //! 4. `namespace-unique-<ns>` — `severity = error`, `enforce = true`, per `` | home default_rules.rs:25 |
| 32 | `//!    UNIQUE namespace (sorted). At most one label per unique namespace; blocks` | home default_rules.rs:25 |
| 33 | `` //!    the write and fails `jit validate`. `` | home default_rules.rs:25 |
| 34 | `//!` | restates |
| 35 | `//! Every member is therefore derived from a declaration: a repository whose` | home default_rules.rs:16 |
| 36 | `` //! `config.toml` declares neither `[namespaces]` nor `[type_hierarchy]` receive `` | home default_rules.rs:16 |
| 37 | `//! the label grammar alone.` | home default_rules.rs:16 |
| 38 | `//!` | restates |
| 46 | `/// Pattern requiring a lowercase-kebab namespace, a colon, and a non-empty` | home labels.rs:11 |
| 47 | `/// value in each complete label.` | home labels.rs:11 |
| 48 | `///` | restates |
| 49 | `/// The value class admits two forms: an unqualified/qualified-link value` | home labels.rs:11 |
| 50 | `` /// (`[a-zA-Z0-9][a-zA-Z0-9._/-]*`), whose `/` lets a QUALIFIED link reference `` | home labels.rs:11 |
| 51 | `` /// value `<short-id>/<self-id>` be authored as a label, and an `@`-prefixed `` | home labels.rs:11 |
| 52 | `` /// address value: `@` optionally `` | home labels.rs:11 |
| 53 | `` /// followed by a project name, then at least two `/`-delimited path segments `` | home labels.rs:11 |
| 54 | `` /// (e.g. `@myproject/gate/cargo-ci`). `` | home labels.rs:11 |
| 55 | `///` | restates |
| 58 | `` /// Build the fixed default [`RuleSet`] from a repository's namespace registry `` | home default_rules.rs:16 |
| 59 | `/// and declared type hierarchy.` | home default_rules.rs:22 |
| 60 | `///` | restates |
| 61 | `/// The label-format rule is always present. The namespace-registry rule is` | home default_rules.rs:16 |
| 62 | `/// derived from declared namespaces, the hierarchy rule from declared types, an` | home default_rules.rs:19 |
| 63 | `/// each unique namespace contributes a uniqueness rule.` | home default_rules.rs:25 |
| 66 | `` /// `namespace:value` separator). They are serialized into `rules.toml` under `` | home repository_state/rule_serialize.rs:135 |
| 67 | `/// those names and are user-editable there.` | home repository_state/rule_serialize.rs:140 |
| 69 | `/// See the module docs for the EXACT emitted contract. This is a pure function ` | home default_rules.rs:29 |
| 74 | `// (1) Label format (canonical): every WHOLE label must match the FIXED` | home default_rules.rs:16 |
| 75 | `` // canonical `namespace:value` format. `severity = error` (fails `` | home default_rules.rs:16 |
| 76 | `` // `jit validate`) AND `enforce = true` ALWAYS (blocks the write). A `` | home default_rules.rs:16 |
| 77 | `` // per-whole-label pattern cannot use the value-only `label-value-pattern` `` | home default_rules.rs:34 |
| 90 | `// (2) Namespace registry: every label's namespace must be declared. Emitted` | home default_rules.rs:19 |
| 91 | `` // only when the registry is NON-EMPTY. `severity = error` (an unknown `` | home default_rules.rs:19 |
| 92 | `` // namespace fails `jit validate`) with `enforce = false` (never blocks a `` | home default_rules.rs:19 |
| 93 | `// write).` | home default_rules.rs:19 |
| 96 | `registered.sort(); // deterministic alternation order (namespaces is a HashMap)` | restates |
| 109 | `` // (3) Unknown type label: a `type:<value>` outside the configured hierarchy. `` | home default_rules.rs:22 |
| 110 | `` // Modeled as an allowed-VALUES rule over the `type` namespace, the allowed set `` | home default_rules.rs:226 |
| 111 | `` // being the hierarchy `types` keys. `severity = error` / `enforce = false`. `` | home default_rules.rs:226 |
| 112 | `// Emitted only for a NON-EMPTY declared hierarchy: with none declared the` | home default_rules.rs:22 |
| 113 | `// enum would be empty, and a repository that declared no type names receives` | home default_rules.rs:22 |
| 114 | `// no rule enumerating them.` | home default_rules.rs:22 |
| 129 | `// (4) Per-namespace UNIQUENESS: at most one label per unique namespace.` | home default_rules.rs:25 |
| 130 | `` // `severity = error` / `enforce = true` (blocks the write and fails `` | home default_rules.rs:25 |
| 131 | `` // `jit validate`). One rule per UNIQUE namespace, in sorted order. `` | home default_rules.rs:25 |
| 133 | `ns_names.sort(); // deterministic rule order` | restates |
| 183 | `// A default-origin rule survives iff the registry still generates it;` | home default_rules.rs:106 |
| 184 | `// its assertion is taken from config, its policy fields preserved.` | home default_rules.rs:102 |
| 191 | `// Omit a default rule when its namespace or hierarchy declaration is absent.` | home default_rules.rs:106 |
| 197 | `` // Append generated rules absent from `loaded`, in default order. `` | home default_rules.rs:106 |
| 228 | `/// The default-family file-membership delta between the rules currently` | home default_rules.rs:181 |
| 229 | `` /// authored on disk (`loaded`, i.e. `.jit/rules.toml` as parsed by `` | home default_rules.rs:181 |
| 230 | `/// the production rules loader — NOT the` | home repository_state/rules_document.rs:64 |
| 231 | `` /// in-memory-reconciled set [`reconcile_default_rules_with_config`] produces) `` | home default_rules.rs:181 |
| 232 | `` /// and the CURRENT `namespaces` registry. `` | home default_rules.rs:181 |
| 233 | `///` | restates |
| 234 | `/// Every default rule except the label grammar comes from a namespace or type` | home default_rules.rs:16 |
| 235 | `` /// declaration. The registry rule and uniqueness rows use `[namespaces]`; the `` | home default_rules.rs:19 |
| 236 | `` /// type enumeration and hierarchy graph warnings use `[type_hierarchy]`. `` | home domain/types.rs:2761 |
| 237 | `///` | restates |
| 238 | `/// The in-memory effective ruleset is built by` | home default_rules.rs:102 |
| 239 | `` /// [`reconcile_default_rules_with_config`]. This diff identifies the serialized `` | home default_rules.rs:168 |
| 244 | `` /// `origin = "default"` rules, in [`default_ruleset`]'s emission order, that `` | home default_rules.rs:185 |
| 245 | `` /// the current registry generates and `loaded` lacks. `` | home default_rules.rs:172 |
| 247 | `` /// Names of `loaded`'s `origin = "default"` rows not derived from the `` | home default_rules.rs:174 |
| 248 | `/// current registry.` | home default_rules.rs:174 |
| 256 | `/// The membership decision needs only each rule's identity, so a custom rule` | home repository_state/rules_document.rs:64 |
| 257 | `` /// with an invalid assertion does not prevent `rules.toml` from reflecting the `` | home repository_state/rules_document.rs:64 |
| 258 | `/// current declarations.` | home repository_state/rules_document.rs:64 |
| 259 | `///` | restates |
| 260 | `` /// Mirrors [`reconcile_default_rules_with_config`]'s matching rules: `` | home default_rules.rs:107 |
| 261 | `///` | restates |
| 262 | `` /// - A rule [`default_ruleset`] emits for `namespaces` with no counterpart is `` | home default_rules.rs:172 |
| 263 | `` ///   in `to_add`. `` | home default_rules.rs:172 |
| 264 | `` /// - An `origin = "default"` row absent from [`default_ruleset`] is in `to_drop `` | home default_rules.rs:174 |
| 265 | `/// - A custom rule sharing a derived name is a configuration error.` | home default_rules.rs:107 |
| 266 | `///` | restates |
| 305 | `/// schema-stem derivation). This file is a write-through projection: the rule` | home repository_state/rule_serialize.rs:140 |
| 306 | `` /// derives its enum from `[type_hierarchy]` in memory at load `` | home repository_state/rule_serialize.rs:140 |
| 307 | `` /// (`with_default_assertions_from_config`), so the file tracks config for `` | home repository_state/rule_serialize.rs:140 |
| 308 | `/// external consumers but never decides validation.` | home repository_state/rule_serialize.rs:143 |
| 315 | `///` | restates |
| 316 | `/// This is the SINGLE source for that schema's shape, shared by` | home repository_state/materialize.rs:521 |
| 317 | `` /// [`default_ruleset`] (used for both in-memory evaluation and the projection `` | home repository_state/materialize.rs:521 |
| 318 | `` /// `serialize` writes), so the baked `` | home repository_state/materialize.rs:521 |
| 319 | `` /// `.jit/schemas/default-type-hierarchy-known.json` projection matches the sche `` | home default_rules.rs:220 |
| 320 | `/// used for validation. Pure: no I/O, deterministic.` | home repository_state/rule_serialize.rs:140 |
| 324 | `hierarchy_types.sort(); // deterministic schema enum order` | restates |
| 328 | `/// Construct a local-scope rule with a shorthand or raw assertion already built` | restates |
| 355 | `/// Construct a local-scope rule carrying a raw JSON Schema (inline, no file).` | restates |
| 380 | `` /// Schema requiring every `raw_labels` entry to match `regex` as a complete `` | restates |
| 381 | `` /// `namespace:value` label. `` | restates |
| 394 | `` /// Schema requiring every `raw_labels` entry to use a namespace in `` | restates |
| 395 | `` /// `registered`. `` | restates |
| 396 | `///` | restates |
| 397 | `` /// Each label is `namespace:value`; the schema requires the whole string to mat `` | restates |
| 398 | `` /// `^(ns1\|ns2\|...):` for one of the registered namespaces (anchored, with the `` | restates |
| 399 | `/// alternatives regex-escaped). A label with no registered prefix fails.` | restates |
| 402 | `` // unknown. Express that as a pattern that no `namespace:` prefix can match. `` | home default_rules.rs:300 |
| 425 | `` /// Schema requiring each value in `labels.<namespace>` to belong to `values`. `` | restates |
| 443 | `/// Escape regex metacharacters in a literal namespace name so it can be embedde` | restates |
| 444 | `/// safely in an alternation. Namespace names are validated lowercase identifier` | restates |
| 445 | `/// but escaping keeps the schema correct even if that ever loosens.` | restates |
| 498 | `// A registry declaring no namespace and no type hierarchy leaves only the` | restates |
| 499 | `// rule that needs no declaration: every other default member is keyed on` | restates |
| 500 | `// one of the two tables.` | restates |
| 504 | `// Every emitted rule carries the FIXED default's origin marker.` | restates |
| 513 | `// The namespace family is keyed on the registry and the hierarchy family` | restates |
| 514 | `` // on `[type_hierarchy]`; declaring one supplies neither the other's `` | restates |
| 515 | `// assertion nor its membership.` | restates |
| 549 | `// namespace-unique only for the UNIQUE namespaces, sorted.` | restates |
| 554 | `// Every emitted rule carries the FIXED default's origin marker.` | restates |
| 559 | `` // No emitted name contains a colon: `:` stays reserved for the label `` | home default_rules.rs:12 |
| 560 | `` // `namespace:value` separator. `` | home default_rules.rs:12 |
| 572 | `// The canonical format rule is ALWAYS enforced (enforce=true), so a` | restates |
| 573 | `// malformed label blocks the write.` | restates |
| 598 | `// With a registry configured, an unknown namespace surfaces as an error` | restates |
| 599 | `` // finding (fails `jit validate`) that does NOT block a write. `` | restates |
| 618 | `// Registered namespace -> clean.` | restates |
| 636 | `// Uniqueness is ALWAYS enforced (enforce=true): a duplicate unique-` | restates |
| 637 | `// namespace label blocks the write.` | restates |
| 671 | `// A type value outside the declared hierarchy errors in validate but does` | restates |
| 672 | `// not block a write.` | restates |
| 694 | `` /// Build a loaded default-origin `namespace-registry` rule whose baked schema `` | restates |
| 695 | `` /// is `stale_registry` (simulating an on-disk projection that predates a `` | restates |
| 696 | `/// registry edit).` | restates |
| 714 | `/// A custom (non-default) json-schema rule, standing in for a repo-authored or` | restates |
| 715 | `/// bracket rule that must survive reconciliation verbatim.` | restates |
| 735 | `` // Adding the unique `team` namespace derives its rule without a file `` | restates |
| 736 | `` // write, and duplicate `team:` labels block. `` | restates |
| 769 | `` // `team` is absent from the current registry, so duplicate `team:` labels `` | restates |
| 770 | `// have no uniqueness rule.` | restates |
| 826 | `// Policy fields are preserved on the surviving default rule.` | restates |
| 830 | `// A label in the declared namespace passes validation without changing` | restates |
| 831 | `// the on-disk projection.` | restates |
| 890 | `// A stale enum that knows only the default hierarchy.` | restates |
| 938 | `// All generated rule names are unique.` | restates |
| 980 | `` // The current registry declares `team` unique; the diff adds its rule. `` | restates |
| 996 | `` // `team` is absent from the current registry; its uniqueness rule is in `` | restates |
| 997 | `` // `to_drop`. `` | restates |
| 1010 | `` // `team` remains declared with `unique = false`; its rule is absent. `` | restates |

## Edits:

Deletions use dispatch line numbers. Restorations use final line numbers.

```text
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
deleted L22
deleted L23
deleted L24
deleted L25
deleted L26
deleted L27
deleted L41
deleted L42
deleted L43
deleted L44
deleted L45
deleted L46
deleted L47
deleted L48
deleted L51
deleted L52
deleted L53
deleted L54
deleted L55
deleted L56
deleted L57
deleted L58
deleted L77 (trailing comment)
deleted L196
deleted L197
deleted L198
deleted L199
deleted L200
deleted L201
deleted L202
deleted L203
deleted L204
deleted L205
deleted L206
deleted L207 (end of first sentence)
deleted L212
deleted L213
deleted L215
deleted L216
deleted L220
deleted L221
deleted L222
deleted L223
deleted L224
deleted L225
deleted L226
deleted L266 (start of second sentence)
deleted L267
deleted L268
deleted L269
deleted L276
deleted L277
deleted L278
deleted L279
deleted L280
deleted L281
deleted L339
deleted L340
deleted L353
deleted L354
deleted L355
deleted L356
deleted L357
deleted L358
deleted L361 (second sentence)
deleted L384
deleted L402
deleted L403
deleted L404
deleted L633
deleted L634
deleted L635
deleted L653
deleted L654
deleted L822
restored /// Rule names are stable, colon-free slugs; every rule carries `origin = at L12
restored /// Some("default")` marking its provenance (`:` stays reserved for the label at L13
restored /// `namespace:value` separator). at L14
restored /// at L171
restored /// - A rule [`default_ruleset`] emits for `namespaces` with no counterpart is at L172
restored ///   in `to_add`. at L173
restored /// - An `origin = "default"` row absent from [`default_ruleset`] is in `to_drop`. at L174
restored /// Compute the [`DefaultRuleMembershipDiff`] between the `(name, origin)` at L181
restored /// identities of the rules authored in `rules.toml` and `namespaces` (the at L182
restored /// current registry). at L183
restored /// at L184
```

kept: 41, deleted: 82, restored: 11

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---|---|---|---|
| 18–20 | `[`default_ruleset`] emits EXACTLY, each carrying `origin = "default"` (a rule `name` is a colon-free slug; \`:\` stays reserved for the label \`namespace:value\` separator):` | Closes the emitted rule family; the current list does not explicitly state that no other default members are emitted. | `default_ruleset` |
| 112–114 | `Emitted only for a NON-EMPTY declared hierarchy: with none declared the enum would be empty, and a repository that declared no type names receives no rule enumerating them.` | The non-empty condition remains, but the reason for omitting the rule when the enum would be empty is no longer stated. | `default_ruleset`’s `type-hierarchy-known` rule |
| 444–445 | `Namespace names are validated lowercase identifiers, but escaping keeps the schema correct even if that ever loosens.` | Records the forward-compatibility rationale for escaping namespace names in the schema. | `regex_escape` |

LOST: 3

## Verbatim restorations applied

restored at L3
restored at L66
restored at L348
restored: 3

## Lead adjudication

- The restored module-overview lead-in (old 18–20, "[`default_ruleset`] emits EXACTLY ...") was withdrawn by the lead: it split the overview into two paragraphs (REQ-03), and its content (colon-free slug names, `origin = "default"`) stands on `default_ruleset`'s rustdoc, whose numbered list states the emitted family.
