# Comment listing: crates/jit/src/validation/local.rs

| line | text (first 80 chars) | decision | category or delete reason |
|------|-----------------------|----------|---------------------------|
| 1 | //! Local rule evaluation for the write path (create / update / batch). | keep | orientation |
| 18 |     /// The issue projection could not be serialized to JSON for validation. | keep | contract |
| 19 |     /// Surfaced as an error rather than silently validating against a null valu | keep | contract |
| 23 |     /// The issue's (or repo default's) content format selected a parser whose | keep | contract |
| 24 |     /// cargo feature is not compiled into this build. Surfaced as an error rath | keep | contract |
| 25 |     /// than silently falling back to Markdown (which would parse HTML/XML wrong | keep | contract |
| 30 | /// The outcome of evaluating an issue against the local rules. | keep | contract |
| 31 | /// | keep | contract |
| 32 | /// Carries every [`Finding`] produced (across all matching local rules) plus th | keep | contract |
| 33 | /// `enforce` flag of each rule, so the command layer can decide which findings | keep | contract |
| 34 | /// block a write. The block/allow decision is modulated by the evaluation's | keep | contract |
| 35 | /// [`Strictness`] level (defaulting to [`Strictness::DEFAULT`]); set the reposi | keep | contract |
| 36 | /// Construct via [`evaluate_local`]. | keep | contract |
| 61 |     /// Every finding produced, in rule order. | keep | contract |
| 70 |     /// The distinct names of rules whose findings block a write under this | keep | contract |
| 71 |     /// evaluation's [`Strictness`] level, in first-seen order. Empty when nothi | keep | contract |
| 72 |     /// blocks. | keep | contract |
| 73 |     /// | keep | contract |
| 74 |     /// This drives both the rejection message (which rules failed) and, on a | keep | contract |
| 75 |     /// `--force` write, the per-rule bypass events to log. | keep | contract |
| 88 |     /// The findings that do NOT block the write under this evaluation's | keep | contract |
| 89 |     /// [`Strictness`] level, so callers can surface them without rejecting. | keep | contract |
| 99 |     /// Returns `None` when nothing blocks. Used by the write path to build the | keep | contract |
| 100 |     /// error surfaced when an `enforce` rule fails and `--force` was not passed | keep | contract |
| 121 | /// Builds the projection, selects [`RuleScope::Local`] rules whose selector mat | keep | contract |
| 122 | /// the issue (graph rules are skipped), lazily parses the description into | keep | contract |
| 123 | /// `sections` only if a matching rule needs body content, then validates the | keep | contract |
| 124 | /// projection against each rule's JSON Schema via a locally-constructed | keep | contract |
| 125 | /// [`SchemaEngine`]. Shorthand kinds are desugared; the | keep | contract |
| 126 | /// [`Assertion::CheckerCommand`] escape hatch is NEVER executed by jit (here or | keep | contract |
| 127 | /// during `jit validate`; Decision D5), so a matching rule produces only a | keep | contract |
| 128 | /// non-blocking warning that the command does not run. | keep | contract |
| 129 | /// | keep | contract |
| 130 | /// # Errors | keep | contract |
| 131 | /// | keep | contract |
| 132 | /// Returns [`LocalEvalError::Compile`] if any matching rule's schema fails to | keep | contract |
| 133 | /// compile, so a misconfigured rule cannot silently disable enforcement. | keep | contract |
| 134 | /// | keep | contract |
| 135 | /// # Examples | keep | doctest |
| 136 | /// | keep | doctest |
| 137 | /// ``` | keep | doctest |
| 138 | /// use jit::domain::{ContentFormat, Issue}; | keep | doctest |
| 139 | /// use jit::validation::local::evaluate_local; | keep | doctest |
| 140 | /// use jit::declarations::rules::RuleSet; | keep | doctest |
| 141 | /// use std::path::Path; | keep | doctest |
| 142 | /// | keep | doctest |
| 143 | /// let toml = r#" | keep | doctest |
| 144 | /// [[rules]] | keep | doctest |
| 145 | /// name = "task-warns-without-design" | keep | doctest |
| 146 | /// when = { type = "task" } | keep | doctest |
| 147 | /// severity = "warn" | keep | doctest |
| 148 | /// assert = { require-doc-type = { doc-type = "design" } } | keep | doctest |
| 149 | /// "#; | keep | doctest |
| 150 | /// let rules = RuleSet::parse(toml, None, []).unwrap(); | keep | doctest |
| 151 | /// | keep | doctest |
| 152 | /// let mut task = Issue::draft(jit::test_utils::issue_id(1), "A task".to_string | keep | doctest |
| 153 | /// task.labels = vec!["type:task".to_string()]; | keep | doctest |
| 154 | /// let evaluation = evaluate_local(&task, &rules, ContentFormat::Markdown).unwr | keep | doctest |
| 155 | /// assert!(!evaluation.is_blocking()); | keep | doctest |
| 156 | /// assert_eq!(evaluation.warnings().len(), 1); | keep | doctest |
| 157 | /// ``` | keep | doctest |
| 166 | /// Evaluate local rules using the caller's compiled-schema cache. | keep | contract |
| 203 |     // Resolve each rule's schema up front (desugar shorthand). This also lets u | keep | rationale |
| 204 |     // detect whether ANY matching rule needs the parsed body before we decide t | keep | rationale |
| 205 |     // parse the description (laziness, DR §6.1). Rules with no evaluable schema | keep | rationale |
| 206 |     // (checker-command) are handled above. | keep | rationale |
| 240 | /// When the body is parsed, the [`ContentParser`](crate::document::ContentParse | keep | contract |
| 241 | /// is chosen by [`content_parser_for`]: the issue's own `content_format` → else | keep | contract |
| 242 | /// `repo_default_format` → else [`ContentFormat::DEFAULT`]. A selected format | keep | contract |
| 243 | /// whose parser feature is not compiled surfaces as a [`LocalEvalError::Content | keep | contract |
| 244 | /// silent Markdown fallback. | keep | contract |
| 266 | /// Whether a resolved schema references the projection's `sections` view and so | keep | contract |
| 267 | /// requires the description to be parsed before validation. | keep | contract |
| 268 | /// | keep | rationale |
| 269 | /// Checks for the literal `sections` property name anywhere in the schema. This | keep | rationale |
| 270 | /// is conservative: a schema that merely mentions the word would parse the body | keep | rationale |
| 271 | /// needlessly, but it never SKIPS a needed parse (correctness over a marginal | keep | rationale |
| 272 | /// perf win). The desugared `require-section` schema always carries `sections`, | keep | rationale |
| 273 | /// so section rules always trigger the parse. | keep | rationale |
| 279 |                     // Regex-based property matching can target `sections` | keep | rationale |
| 280 |                     // without the literal ever appearing. Conservatively treat | keep | rationale |
| 281 |                     // its presence as a body need (over-parsing is a tiny cost; | keep | rationale |
| 282 |                     // missing it would silently validate a body-less projection | keep | rationale |
| 288 |             // A raw schema can reference the body without `sections` ever being | keep | rationale |
| 289 |             // an object key — e.g. `"required": ["sections"]` or | keep | rationale |
| 290 |             // `"const": "sections"`. Treat any string occurrence as a body need | keep | rationale |
| 291 |             // too: over-parsing the body is merely a tiny cost, whereas missing | keep | rationale |
| 292 |             // it would silently validate against a body-less projection and | keep | rationale |
| 293 |             // falsely reject valid descriptions. | keep | rationale |

kept: 89, deleted: 0, not-a-comment: 0