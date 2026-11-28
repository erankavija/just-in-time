# Comment listing: crates/jit/src/validation/engine.rs

| line | text (first 80 chars) | decision | category or delete reason |
|------|-----------------------|----------|---------------------------|
| 1 | //! JSON Schema evaluation core: compile a rule's schema once, validate a | keep | orientation |
| 2 | //! projection against it, and report a [`Finding`] per failure. | keep | orientation |
| 15 | /// Factory closure that constructs a custom-keyword [`Keyword`] validator. | keep | contract |
| 16 | /// | keep | contract |
| 17 | /// This mirrors the signature accepted by | keep | contract |
| 18 | /// [`jsonschema::ValidationOptions::with_keyword`]: given the parent schema | keep | contract |
| 19 | /// object, the keyword's own schema value, and its [`Location`], it returns a | keep | contract |
| 20 | /// boxed [`Keyword`] implementation (or a [`ValidationError`] if the keyword's | keep | contract |
| 21 | /// schema is itself malformed). Stored behind an [`Arc`] so the same factory ca | keep | contract |
| 22 | /// be re-applied every time a schema is (re)compiled for a fresh validator. | keep | contract |
| 23 | /// | keep | contract |
| 32 | /// One [`Finding`] is produced per schema violation. The `rule` name and | keep | contract |
| 33 | /// `severity` are copied from the originating [`Rule`] so downstream consumers | keep | contract |
| 34 | /// (local-eval, graph, `jit validate`) can group, sort, and gate on findings | keep | contract |
| 35 | /// without re-consulting the rule set. | keep | contract |
| 39 |     /// Severity carried over from the rule that produced this finding. | delete | field paraphrase |
| 41 |     /// Human-readable description of the violation (from the validator). | delete | field paraphrase |
| 45 | /// Error raised when a rule's JSON Schema fails to compile. | delete | restates adjacent type name and summary |
| 46 | /// | delete | blank separator for deleted summary |
| 47 | /// Compilation errors are never swallowed: a malformed schema surfaces here as a | keep | contract |
| 48 | /// `Result::Err` rather than silently producing zero findings. | keep | contract |
| 52 |     /// Name of the rule whose schema failed to compile. | delete | field paraphrase |
| 54 |     /// Human-readable description of the compilation failure. | delete | field paraphrase |
| 58 | /// Compiles and caches JSON Schema validators, then evaluates projections. | delete | restates adjacent type name and summary |
| 59 | /// | delete | blank separator for deleted summary |
| 60 | /// The engine owns a cache of compiled [`jsonschema::Validator`]s keyed by | keep | invariant |
| 61 | /// **schema identity** — each schema's canonical serialized form itself (not a | keep | invariant |
| 62 | /// lossy hash) — rather than by rule name. Compilation happens lazily on first | keep | invariant |
| 63 | /// given schema and the resulting validator is reused on every subsequent call | keep | invariant |
| 64 | /// for that same schema, so the documented per-write recompilation pitfall (DR | keep | invariant |
| 65 | /// §5.2) is avoided. Because the key is the schema itself, two distinct schemas | keep | invariant |
| 66 | /// can never share a validator even if their rules have identical names, so no | keep | invariant |
| 67 | /// validator aliasing is possible. Reuse the same engine instance across all | keep | invariant |
| 68 | /// evaluations within a command for the cache to be effective. | keep | invariant |
| 77 |         // Keyword factories are closures and cannot be `Debug`; show their names. | keep | rationale |
| 89 |     /// Create an engine with an empty validator cache. | delete | restates new/default implementation |
| 98 |     /// This is the engine's extension point (DR §5.3). The | keep | contract |
| 99 |     /// `factory` is threaded into the `jsonschema` `options()` builder via | keep | contract |
| 100 |     /// [`jsonschema::ValidationOptions::with_keyword`] every time the engine | keep | contract |
| 101 |     /// compiles a schema, so any schema referencing `name` is validated by the | keep | contract |
| 102 |     /// supplied [`Keyword`] implementation. Keywords are FIXED once the engine is | keep | contract |
| 103 |     /// built (this is a consuming builder), which keeps the schema-identity cache | keep | contract |
| 104 |     /// correct: under a given engine a schema always compiles to the same | keep | contract |
| 105 |     /// validator, so caching by schema alone remains valid. | keep | contract |
| 106 |     /// | keep | contract |
| 107 |     /// The default [`SchemaEngine::new`] registers no keywords and behaves as a | keep | contract |
| 108 |     /// standard validator; unknown `x-jit-*` keywords then degrade to annotations | keep | contract |
| 109 |     /// (see the degradation test). | keep | contract |
| 110 |     /// | keep | contract |
| 111 |     /// By convention `name` should start with `x-jit-`, but no naming check is | keep | contract |
| 112 |     /// imposed here — `jsonschema` accepts any keyword name. | keep | contract |
| 113 |     /// | keep | contract |
| 114 |     /// # Examples | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 115 |     /// | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 116 |     /// ``` | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 117 |     /// use jit::validation::engine::SchemaEngine; | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 118 |     /// use jsonschema::{Keyword, ValidationError}; | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 119 |     /// | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 120 |     /// struct NonEmpty; | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 121 |     /// impl Keyword for NonEmpty { | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 122 |     ///     fn validate<'i>(&self, i: &'i serde_json::Value) -> Result<(), Validatio | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 123 |     ///         if self.is_valid(i) { | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 124 |     ///             Ok(()) | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 125 |     ///         } else { | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 126 |     ///             Err(ValidationError::custom("string must not be empty")) | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 127 |     ///         } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 128 |     ///     } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 129 |     ///     fn is_valid(&self, i: &serde_json::Value) -> bool { | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 130 |     ///         i.as_str().is_none_or(\|s\| !s.is_empty()) | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 131 |     ///     } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 132 |     /// } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 133 |     /// | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 134 |     /// let engine = SchemaEngine::new() | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 135 |     ///     .with_keyword("x-jit-non-empty", \|_p, _s, _l\| Ok(Box::new(NonEmpty))); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 136 |     /// assert_eq!(engine.registered_keywords(), vec!["x-jit-non-empty".to_string()] | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 137 |     /// | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 138 |     /// let toml = r#" | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 139 |     /// [[rules]] | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 140 |     /// name = "title-non-empty" | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 141 |     /// assert = { json-schema = "schemas/t.json" } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 142 |     /// "#; | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 143 |     /// let schema = br#"{ "type": "object", | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 144 |     ///     "properties": { "title": { "type": "string", "x-jit-non-empty": true } } | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 145 |     /// let set = jit::declarations::rules::RuleSet::parse( | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 146 |     ///     toml, | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 147 |     ///     None, | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 148 |     ///     [("schemas/t.json".to_string(), schema.to_vec())], | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 149 |     /// ) | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 150 |     /// .unwrap(); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 151 |     /// | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 152 |     /// let bad = serde_json::json!({ "title": "" }); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 153 |     /// assert_eq!(engine.validate(&set.rules[0], &bad).unwrap().len(), 1); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 154 |     /// let ok = serde_json::json!({ "title": "hello" }); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 155 |     /// assert!(engine.validate(&set.rules[0], &ok).unwrap().is_empty()); | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 156 |     /// ``` | delete | duplicate doctest; behavior covered by test_custom_keyword_enforced_end_to_end |
| 171 |         // Validators compiled without this keyword cannot validate against the | keep | rationale |
| 172 |         // expanded keyword set, so subsequent calls must compile them again. | keep | rationale |
| 177 |     /// Names of the custom keywords registered on this engine, in registration | keep | contract |
| 178 |     /// order. | keep | contract |
| 179 |     /// | keep | contract |
| 180 |     /// A standard engine ([`SchemaEngine::new`]) returns an empty `Vec`. | keep | contract |
| 185 |     /// Validate a serialized [`Projection`](crate::domain::projection::Projection) | keep | contract |
| 186 |     /// rule's JSON Schema, returning one [`Finding`] per violation. | keep | contract |
| 187 |     /// | keep | contract |
| 188 |     /// The rule's compiled validator is fetched from (or inserted into) the cache | keep | contract |
| 189 |     /// via [`SchemaEngine::validator_for`]. Each schema error becomes a | keep | contract |
| 190 |     /// [`Finding`] carrying the rule's name and severity. A schema that fails to | keep | contract |
| 191 |     /// compile surfaces as [`SchemaCompileError`]; a valid projection yields an | keep | contract |
| 192 |     /// empty `Vec`. | keep | contract |
| 193 |     /// | keep | contract |
| 194 |     /// Only the schema embedded in a [`Rule::assert`](crate::declarations::rules::R | keep | contract |
| 195 |     /// of kind [`Assertion::JsonSchema`](crate::declarations::rules::Assertion::Jso | keep | contract |
| 196 |     /// is evaluated. Shorthand and graph assertion kinds carry no schema here and | keep | contract |
| 197 |     /// yield no findings; they are evaluated by their own downstream tasks. | keep | contract |
| 223 |     /// Validators are built deterministically with | keep | contract |
| 224 |     /// `jsonschema::options().with_draft(Draft::Draft202012).build(&schema)` (DR | keep | contract |
| 225 |     /// §5.1). Format validation is left at the 2020-12 default (annotation-only), s | keep | contract |
| 226 |     /// `format` keywords never cause failures here. | keep | contract |
| 227 |     /// | keep | contract |
| 272 | /// Render a single [`ValidationError`] into an actionable [`Finding`] message | delete | restates renderer name/summary; CC-4 is not an evidence pointer |
| 273 | /// (CC-4). | delete | restates renderer name/summary; CC-4 is not an evidence pointer |
| 274 | /// | delete | restates renderer name/summary; CC-4 is not an evidence pointer |
| 275 | /// This is the one renderer shared by [`SchemaEngine::validate`], | keep | contract |
| 276 | /// [`evaluate_local`](crate::validation::local)'s write-path `iter_errors` loop | keep | contract |
| 277 | /// and the `jit validate` command path, so message quality is fixed in exactly | keep | contract |
| 278 | /// one place and cannot drift. It is pure: a deterministic function of the error, | keep | contract |
| 279 | /// the rule's `schema`, and the validated `projection`, with no I/O. | keep | contract |
| 280 | /// | keep | contract |
| 281 | /// Five behaviors, in priority order: | keep | contract |
| 282 | /// | keep | contract |
| 283 | /// 1. **Empty-projection special case.** A `minItems`/`contains` failure on an | keep | contract |
| 284 | ///    empty `sections.<slug>.items` array (the prose-without-bullets case) emits | keep | contract |
| 285 | ///    `section '<Heading>' has no list items; items must be Markdown bullets | keep | contract |
| 286 | ///    (lines starting with '- ')`. The heading is recovered from the section | keep | contract |
| 287 | ///    schema's `x-jit-section-heading` annotation, falling back to the slug. | keep | contract |
| 288 | /// 2. **Non-empty contains failure.** A `contains` failure on a non-empty | keep | contract |
| 289 | ///    `sections.<slug>.items` array emits `section '<Heading>' items must include | keep | contract |
| 290 | ///    at least one entry matching <humanized pattern>` when the `contains` | keep | contract |
| 291 | ///    subschema carries a `pattern`. When no pattern is present, emits a generic | keep | contract |
| 292 | ///    path-prefixed message naming the path without dumping the full array. | keep | contract |
| 293 | /// 3. **did-you-mean for a missing section.** A `required` failure naming an | keep | contract |
| 294 | ///    absent section slug appends `did you mean '<Present Heading>'?` when a | keep | contract |
| 295 | ///    present section heading is a near-miss (Levenshtein on slugified forms, | keep | contract |
| 296 | ///    threshold `max(2, 20% of heading length)`). | keep | contract |
| 297 | /// 4. **Readable character classes.** Any `pattern`-keyword message is passed | keep | contract |
| 298 | ///    through [`humanize_regex`] so control/zero-width characters render as | keep | contract |
| 299 | ///    escapes (`\t`, `\u{200b}`) and `\s` survives intact. | keep | contract |
| 300 | /// 5. **Instance-path prefix.** Every other finding is prefixed with the | keep | contract |
| 301 | ///    readable instance path, e.g. `at sections.success_criteria.items: <msg>`; | keep | contract |
| 302 | ///    an empty path renders as the projection root (no prefix change). | keep | contract |
| 350 | /// If `error` is an array-shape failure (`minItems`/`contains`) on an *empty* | keep | contract |
| 351 | /// `sections.<slug>.items` instance, return the section slug. This is the | keep | contract |
| 352 | /// prose-without-bullets signature: the projection parsed the section but found | keep | contract |
| 353 | /// no list items, so its `items` array is `[]`. | keep | contract |
| 355 |         // Only the array-presence keywords produce the content-free messages we | keep | rationale |
| 356 |         // to replace; a `type` or `pattern` failure on items is a different problem. | keep | rationale |
| 374 | /// The `contains` subschema is located by walking `schema` using the error's | keep | contract |
| 375 | /// `schema_path` (which ends with `/contains`). If the walk fails for any reason | keep | contract |
| 376 | /// (hand-written schema with an unexpected shape), the function falls back | keep | contract |
| 377 | /// gracefully to a generic path-prefixed message — it never panics. | keep | contract |
| 434 | /// Walk `schema` using the segments of `schema_path` to locate the `contains` | delete | restates function signature |
| 435 | /// subschema and return a reference to it, or `None` if the walk fails. | delete | restates function signature |
| 436 | /// | delete | blank separator |
| 437 | /// # Schema-path variants | keep | contract |
| 438 | /// | keep | contract |
| 439 | /// A `ValidationErrorKind::Contains` error can originate from two different | keep | contract |
| 440 | /// internal validators, each of which sets a distinct schema_path: | keep | contract |
| 441 | /// | keep | contract |
| 442 | /// - **`ContainsValidator`** (plain `contains`, no `minContains`/`maxContains`): | keep | contract |
| 443 | ///   schema_path ends with `contains`, e.g. `.../properties/items/contains`. | keep | contract |
| 444 | ///   Walking all segments reaches the `contains` subschema directly. | keep | contract |
| 445 | /// | keep | contract |
| 446 | /// - **`MinContainsValidator`** / **`MinMaxContainsValidator`** (`minContains: 1` | keep | contract |
| 447 | ///   or both bounds): schema_path ends with `minContains` (or `maxContains`), | keep | contract |
| 448 | ///   e.g. `.../properties/items/minContains`. The `contains` subschema lives one | keep | contract |
| 449 | ///   level up as a sibling key `contains`. We strip the trailing `minContains` / | keep | contract |
| 450 | ///   `maxContains`, walk to the parent, then fetch `contains` from it. | keep | contract |
| 451 | /// | keep | contract |
| 452 | /// If any segment is not found, the schema node is not an object, or the | keep | contract |
| 453 | /// trailing segment is neither `contains` nor `minContains`/`maxContains`, we | keep | contract |
| 454 | /// return `None` so the caller falls back gracefully — no panics. | keep | contract |
| 495 | /// Look up the original heading for a section `slug` via the | delete | duplicate annotation-source explanation |
| 496 | /// `x-jit-section-heading` annotation desugar emits on the section subschema. | delete | duplicate annotation-source explanation |
| 497 | /// | delete | blank separator |
| 498 | /// Returns `None` when the schema carries no annotation for the slug (e.g. a | keep | contract |
| 499 | /// hand-written `json-schema` rule), in which case the caller falls back to the | keep | contract |
| 500 | /// slug itself — never a lossy de-slugify. | keep | contract |
| 512 | /// For a missing required section `slug`, find the present section heading whose | keep | contract |
| 513 | /// slug is the nearest near-miss and return its original heading text. | keep | contract |
| 514 | /// | keep | contract |
| 515 | /// Compares the required slug against the slugs of the sections actually present | keep | contract |
| 516 | /// in `projection` (`sections.<slug>`) by Levenshtein distance, accepting the | keep | contract |
| 517 | /// nearest within `max(2, 20% of the required slug length)` edits. Returns the | keep | contract |
| 518 | /// present section's *heading* (recovered from the projection's stored heading, | keep | contract |
| 519 | /// falling back to the present slug) so the hint reads naturally. | keep | contract |
| 535 | /// Recover a present section's display heading from its projected value | delete | restates function and implementation |
| 536 | /// (`{"heading": "...", "items": [...]}`), falling back to the slug. | delete | restates function and implementation |
| 544 | /// Prefix a message with its readable instance path, e.g. | delete | restates function and implementation |
| 545 | /// `at sections.success_criteria.items: <message>`. An empty path (the | delete | restates function and implementation |
| 546 | /// projection root) yields the message unchanged. | delete | restates function and implementation |
| 555 | /// Convert a JSON Pointer [`Location`] (`/sections/success_criteria/items`) into | keep | contract |
| 556 | /// the readable dotted path the projection uses (`sections.success_criteria.items`). | keep | contract |
| 557 | /// The empty (root) location renders as the empty string. | keep | contract |
| 567 | /// Decode the two JSON Pointer escapes (`~1` -> `/`, `~0` -> `~`) in a single | delete | restates function and implementation |
| 568 | /// pointer token so a section slug containing them renders literally. | delete | restates function and implementation |
| 573 | /// Render a regex so control and zero-width characters become readable escapes, | keep | contract |
| 574 | /// while ordinary regex syntax (including `\s`, `\d`, character classes) is left | keep | contract |
| 575 | /// untouched (CC-4 point 3). | keep | contract (removed non-evidence tag) |
| 576 | /// | keep | contract |
| 577 | /// This handles a `pattern` keyword whose source text contains a literal tab or | keep | contract |
| 578 | /// zero-width space, which `error.to_string()` would | keep | contract |
| 579 | /// emit raw into a message — invisible or confusing to an agent. Each `char` is | keep | contract |
| 580 | /// mapped: a literal tab/newline/carriage-return becomes `\t`/`\n`/`\r`, any | keep | contract |
| 581 | /// other control or zero-width character becomes a `\u{XXXX}` escape, and every | keep | contract |
| 582 | /// other character (letters, digits, backslash-escapes already in the source, | keep | contract |
| 583 | /// brackets) is passed through verbatim so `\s` stays `\s`. | keep | contract |
| 591 |             // Other control characters and zero-width / formatting characters | keep | rationale |
| 592 |             // are invisible when emitted raw; render them as a unicode escape. | keep | rationale |
| 599 | /// Whether a character is zero-width or an invisible formatting character that | keep | contract |
| 600 | /// would render as nothing in a message (so it must be escaped to be readable). | keep | contract |
| 604 |         '\u{200b}' // zero-width space | keep | rationale |
| 605 |             \| '\u{200c}' // zero-width non-joiner | keep | rationale |
| 606 |             \| '\u{200d}' // zero-width joiner | keep | rationale |
| 607 |             \| '\u{2060}' // word joiner | keep | rationale |
| 608 |             \| '\u{feff}' // zero-width no-break space / BOM | keep | rationale |
| 612 | /// Levenshtein edit distance over `char`s, used for the section did-you-mean | delete | restates function name and call-site use |
| 613 | /// hint. Kept local to the renderer so the message layer carries no dependency | keep | rationale; removed redundant sentence fragment “hint.” |
| 614 | /// on other modules' internals. | keep | rationale |
| 624 |     // Single-row dynamic-programming table: `row[j]` holds the distance from the | keep | rationale |
| 625 |     // first `i` chars of `a` to the first `j` chars of `b`. | keep | rationale |
| 640 | /// The `x-jit-section-heading` annotation key desugar attaches to section | keep | contract |
| 641 | /// subschemas so the renderer can name the original heading in a finding. | keep | contract |
| 724 |         // jsonschema is compiled with default-features = false (jit:3398bc19): | keep | evidence |
| 725 |         // no resolve-http/resolve-file remote retrievers are linked in. | keep | rationale |
| 726 |         // Same-document fragment refs — the pattern crate::schema's `Issue` | keep | rationale |
| 727 |         // type uses for `state`/`priority` (`$ref: "#/types/State"`) — are | keep | rationale |
| 728 |         // core JSON Pointer resolution, not gated by those features, so | keep | rationale |
| 729 |         // compiling and validating against a schema shaped that way must | keep | rationale |
| 730 |         // keep working unchanged. | keep | rationale |
| 906 |         // Construct TWO Rules with the SAME `name` but DIFFERENT JSON schemas | keep | rationale |
| 907 |         // DIRECTLY through the public Rule/RuleSet/Assertion::JsonSchema API, | keep | rationale |
| 908 |         // bypassing the TOML loader (which would reject the duplicate name). Each | keep | rationale; removed “Each”, start of redundant sentence |
| 909 |         // rule must validate against ITS OWN schema — no validator reuse across | delete | restates test name/assertions |
| 910 |         // the two schemas. | delete | restates test name/assertions |
| 1072 |         // An `x-jit-*` style unknown keyword must NOT cause a compile error or a | keep | rationale |
| 1073 |         // finding: jsonschema 0.46 treats unknown keywords as annotations and the | keep | rationale |
| 1074 |         // core adds no strict-keyword rejection (custom keywords are task 33f23ec7). | keep | evidence |
| 1106 |     /// Factory matching the [`with_keyword`](SchemaEngine::with_keyword) HRTB | keep | rationale |
| 1107 |     /// signature exactly (a free `fn`, so the `for<'a>` bound is satisfied | keep | rationale |
| 1108 |     /// without lifetime pinning). | keep | rationale |
| 1267 |     // === Actionable message rendering (CC-4, task 5a25c590) ================= | keep | evidence |

kept: 180, deleted: 71, not-a-comment: 0