//! JSON Schema evaluation for issue projections with Draft 2020-12 and
//! annotation-only formats. Caching is documented on [`SchemaEngine`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use jsonschema::error::ValidationErrorKind;
use jsonschema::paths::Location;
use jsonschema::{Draft, Keyword, ValidationError, Validator};
use thiserror::Error;

use crate::declarations::rules::{Rule, Severity};

/// Factory for custom [`Keyword`] validators registered with
/// [`SchemaEngine::with_keyword`].
pub type KeywordFactory = dyn for<'a> Fn(
        &'a serde_json::Map<String, serde_json::Value>,
        &'a serde_json::Value,
        Location,
    ) -> Result<Box<dyn Keyword>, ValidationError<'a>>
    + Send
    + Sync;

/// One [`Finding`] is produced per schema violation. The `rule` name and
/// `severity` are copied from the originating [`Rule`] so downstream consumers
/// (local-eval, graph, `jit validate`) can group, sort, and gate on findings
/// without re-consulting the rule set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: String,
    /// Severity carried over from the rule that produced this finding.
    pub severity: Severity,
    /// Human-readable description of the violation (from the validator).
    pub message: String,
}

/// A malformed schema is returned as an error rather than producing no findings.
#[derive(Debug, Error)]
#[error("rule '{rule}': failed to compile JSON Schema: {message}")]
pub struct SchemaCompileError {
    /// Name of the rule whose schema failed to compile.
    pub rule: String,
    /// Human-readable description of the compilation failure.
    pub message: String,
}

/// Compiles and caches JSON Schema validators, then evaluates projections.
///
/// Validators are compiled lazily and cached by the schema's canonical serialized
/// form, so distinct schemas cannot alias even when their rule names match. Reuse
/// one engine across a command's evaluations to share the cache.
#[derive(Default)]
pub struct SchemaEngine {
    cache: RefCell<HashMap<String, Arc<Validator>>>,
    keywords: Vec<(String, Arc<KeywordFactory>)>,
}

impl std::fmt::Debug for SchemaEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Keyword factories are closures and cannot be `Debug`; show their names.
        f.debug_struct("SchemaEngine")
            .field("cached_validators", &self.cache.borrow().len())
            .field(
                "keywords",
                &self.keywords.iter().map(|(n, _)| n).collect::<Vec<_>>(),
            )
            .finish()
    }
}

impl SchemaEngine {
    /// Create an engine with an empty validator cache.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.cache.borrow().is_empty()
    }

    /// Register an `x-jit-*` custom keyword, returning the engine for chaining.
    ///
    /// The factory is applied whenever a schema is compiled. The set of factories
    /// is fixed per engine instance.
    ///
    /// The default [`SchemaEngine::new`] registers no keywords and behaves as a
    /// standard validator.
    ///
    /// By convention `name` should start with `x-jit-`, but no naming check is
    /// imposed here — `jsonschema` accepts any keyword name.
    ///
    /// # Examples
    ///
    /// ```
    /// use jit::validation::engine::SchemaEngine;
    /// use jsonschema::{Keyword, ValidationError};
    ///
    /// struct NonEmpty;
    /// impl Keyword for NonEmpty {
    ///     fn validate<'i>(&self, i: &'i serde_json::Value) -> Result<(), ValidationError<'i>> {
    ///         if self.is_valid(i) {
    ///             Ok(())
    ///         } else {
    ///             Err(ValidationError::custom("string must not be empty"))
    ///         }
    ///     }
    ///     fn is_valid(&self, i: &serde_json::Value) -> bool {
    ///         i.as_str().is_none_or(|s| !s.is_empty())
    ///     }
    /// }
    ///
    /// let engine = SchemaEngine::new()
    ///     .with_keyword("x-jit-non-empty", |_p, _s, _l| Ok(Box::new(NonEmpty)));
    /// assert_eq!(engine.registered_keywords(), vec!["x-jit-non-empty".to_string()]);
    ///
    /// let toml = r#"
    /// [[rules]]
    /// name = "title-non-empty"
    /// assert = { json-schema = "schemas/t.json" }
    /// "#;
    /// let schema = br#"{ "type": "object",
    ///     "properties": { "title": { "type": "string", "x-jit-non-empty": true } } }"#;
    /// let set = jit::declarations::rules::RuleSet::parse(
    ///     toml,
    ///     None,
    ///     [("schemas/t.json".to_string(), schema.to_vec())],
    /// )
    /// .unwrap();
    ///
    /// let bad = serde_json::json!({ "title": "" });
    /// assert_eq!(engine.validate(&set.rules[0], &bad).unwrap().len(), 1);
    /// let ok = serde_json::json!({ "title": "hello" });
    /// assert!(engine.validate(&set.rules[0], &ok).unwrap().is_empty());
    /// ```
    #[must_use]
    pub fn with_keyword<N, F>(mut self, name: N, factory: F) -> Self
    where
        N: Into<String>,
        F: for<'a> Fn(
                &'a serde_json::Map<String, serde_json::Value>,
                &'a serde_json::Value,
                Location,
            ) -> Result<Box<dyn Keyword>, ValidationError<'a>>
            + Send
            + Sync
            + 'static,
    {
        self.keywords.push((name.into(), Arc::new(factory)));
        // The keyword set changed, so invalidate validators compiled under it.
        self.cache.borrow_mut().clear();
        self
    }

    /// Names of the custom keywords registered on this engine, in registration
    /// order.
    ///
    /// A standard engine ([`SchemaEngine::new`]) returns an empty `Vec`.
    pub fn registered_keywords(&self) -> Vec<String> {
        self.keywords.iter().map(|(name, _)| name.clone()).collect()
    }

    /// Validate a serialized [`Projection`](crate::domain::projection::Projection) against a
    /// rule's JSON Schema, returning one [`Finding`] per violation.
    ///
    /// Schema errors become [`Finding`]s with the rule's name and severity;
    /// compilation failures return [`SchemaCompileError`].
    ///
    /// Only the schema embedded in a [`Rule::assert`](crate::declarations::rules::Rule)
    /// of kind [`Assertion::JsonSchema`](crate::declarations::rules::Assertion::JsonSchema)
    /// is evaluated. Shorthand and graph assertion kinds carry no schema here and
    /// yield no findings; they are evaluated by their own downstream tasks.
    pub fn validate(
        &self,
        rule: &Rule,
        projection: &serde_json::Value,
    ) -> Result<Vec<Finding>, SchemaCompileError> {
        let schema = match rule_schema(rule) {
            Some(schema) => schema,
            None => return Ok(Vec::new()),
        };

        let key = schema_key(schema);
        let validator = self.validator_for(&key, &rule.name, schema)?;

        let findings = validator
            .iter_errors(projection)
            .map(|error| Finding {
                rule: rule.name.clone(),
                severity: rule.severity,
                message: render_finding_message(&error, schema, projection),
            })
            .collect();

        Ok(findings)
    }

    /// Compilation failures are attributed to `rule_name`.
    pub fn validator_for(
        &self,
        schema_key: &str,
        rule_name: &str,
        schema: &serde_json::Value,
    ) -> Result<Arc<Validator>, SchemaCompileError> {
        if let Some(cached) = self.cache.borrow().get(schema_key) {
            return Ok(Arc::clone(cached));
        }

        let options = self.keywords.iter().fold(
            jsonschema::options().with_draft(Draft::Draft202012),
            |options, (name, factory)| {
                let factory = Arc::clone(factory);
                options.with_keyword(name.clone(), move |parent, schema, location| {
                    factory(parent, schema, location)
                })
            },
        );
        let validator = options.build(schema).map_err(|error| SchemaCompileError {
            rule: rule_name.to_string(),
            message: error.to_string(),
        })?;
        let validator = Arc::new(validator);

        self.cache
            .borrow_mut()
            .insert(schema_key.to_string(), Arc::clone(&validator));
        Ok(validator)
    }
}

pub fn schema_key(schema: &serde_json::Value) -> String {
    serde_json::to_string(schema).unwrap_or_default()
}

fn rule_schema(rule: &Rule) -> Option<&serde_json::Value> {
    use crate::declarations::rules::Assertion;
    match &rule.assert {
        Assertion::JsonSchema(source) => Some(&source.schema),
        _ => None,
    }
}

/// Render a schema failure for local evaluation and `jit validate`.
///
/// Empty section-item arrays require Markdown bullets; non-empty contains
/// failures name the expected pattern when available without dumping the array.
/// Missing sections may include a nearest-heading hint, pattern failures
/// humanize regexes, and all other findings include the readable instance path.
pub fn render_finding_message(
    error: &ValidationError,
    schema: &serde_json::Value,
    projection: &serde_json::Value,
) -> String {
    let path = error.instance_path();

    if let Some(slug) = empty_items_section_slug(error, path) {
        let heading = section_heading(schema, &slug).unwrap_or(slug);
        let readable = readable_instance_path(path);
        return with_path_prefix(
            &readable,
            &format!(
                "section '{heading}' has no list items; items must be Markdown bullets \
                 (lines starting with '- ')"
            ),
        );
    }

    if matches!(error.kind(), ValidationErrorKind::Contains) {
        return render_contains_message(error, schema, path);
    }

    let readable = readable_instance_path(path);

    if let ValidationErrorKind::Required { property } = error.kind() {
        if let Some(required) = property.as_str() {
            let base = with_path_prefix(&readable, &error.to_string());
            if let Some(suggestion) = did_you_mean_section(required, projection) {
                return format!("{base}; did you mean '{suggestion}'?");
            }
            return base;
        }
    }

    if let ValidationErrorKind::Pattern { pattern } = error.kind() {
        let humanized = humanize_regex(pattern);
        let message = format!(
            "{} is not valid under the given pattern (expected to match {humanized})",
            error.instance()
        );
        return with_path_prefix(&readable, &message);
    }

    with_path_prefix(&readable, &error.to_string())
}

/// If `error` is an array-shape failure (`minItems`/`contains`) on an *empty*
/// `sections.<slug>.items` instance, return the section slug. This is the
/// prose-without-bullets signature: the projection parsed the section but found
/// no list items, so its `items` array is `[]`.
fn empty_items_section_slug(error: &ValidationError, path: &Location) -> Option<String> {
    // Preserve validator messages for failures other than missing array entries.
    if !matches!(
        error.kind(),
        ValidationErrorKind::MinItems { .. } | ValidationErrorKind::Contains
    ) {
        return None;
    }
    match error.instance().as_ref() {
        serde_json::Value::Array(items) if items.is_empty() => {}
        _ => return None,
    }
    let segments: Vec<&str> = path.as_str().split('/').skip(1).collect();
    match segments.as_slice() {
        ["sections", slug, "items"] => Some(unescape_pointer_token(slug)),
        _ => None,
    }
}

/// Render an actionable message for a `contains`/`minContains` failure on a
/// *non-empty* array (the empty-array case is already handled upstream by
/// `empty_items_section_slug`).
///
/// When the failing `contains` subschema carries a `pattern`, the message reads:
/// `section '<Heading>' items must include at least one entry matching <pattern>`
/// (heading via the `x-jit-section-heading` annotation, falling back to the
/// slug or to the readable instance path). When no pattern is present, emits a
/// generic path-prefixed message that does not dump the full array.
///
/// If the error path cannot locate a `contains` subschema, emits a generic
/// path-prefixed message.
fn render_contains_message(
    error: &ValidationError,
    schema: &serde_json::Value,
    path: &jsonschema::paths::Location,
) -> String {
    let readable = readable_instance_path(path);

    let contains_sub = contains_subschema_via_schema_path(error.schema_path(), schema);

    let maybe_pattern = contains_sub
        .as_ref()
        .and_then(|sub| sub.get("pattern"))
        .and_then(serde_json::Value::as_str);

    let maybe_slug = {
        let segments: Vec<&str> = path.as_str().split('/').skip(1).collect();
        match segments.as_slice() {
            ["sections", slug, "items"] => Some(unescape_pointer_token(slug)),
            _ => None,
        }
    };

    match (maybe_slug, maybe_pattern) {
        (Some(slug), Some(pattern)) => {
            let heading = section_heading(schema, &slug).unwrap_or(slug);
            let humanized = humanize_regex(pattern);
            with_path_prefix(
                &readable,
                &format!(
                    "section '{heading}' items must include at least one entry matching {humanized}"
                ),
            )
        }
        (Some(slug), None) => {
            let heading = section_heading(schema, &slug).unwrap_or(slug);
            with_path_prefix(
                &readable,
                &format!(
                    "section '{heading}' items must include at least one entry \
                     satisfying the required shape"
                ),
            )
        }
        (None, Some(pattern)) => {
            let humanized = humanize_regex(pattern);
            with_path_prefix(
                &readable,
                &format!("items must include at least one entry matching {humanized}"),
            )
        }
        (None, None) => {
            with_path_prefix(&readable, "items must include at least one matching entry")
        }
    }
}

/// Resolve the `contains` subschema from a validation error's `schema_path`.
/// Plain `contains` paths end at that subschema; `minContains`/`maxContains`
/// paths end at its parent. Unexpected paths or schema shapes return `None`.
fn contains_subschema_via_schema_path<'s>(
    schema_path: &jsonschema::paths::Location,
    schema: &'s serde_json::Value,
) -> Option<&'s serde_json::Value> {
    let path_str = schema_path.as_str();
    let segments: Vec<&str> = path_str
        .split('/')
        .skip(1)
        .filter(|s| !s.is_empty())
        .collect();

    let last = segments.last().copied()?;

    if last == "contains" {
        walk_schema_path(schema, &segments)
    } else if last == "minContains" || last == "maxContains" {
        let parent_segments = &segments[..segments.len() - 1];
        let parent = walk_schema_path(schema, parent_segments)?;
        parent.get("contains")
    } else {
        None
    }
}

fn walk_schema_path<'s>(
    schema: &'s serde_json::Value,
    segments: &[&str],
) -> Option<&'s serde_json::Value> {
    let mut node = schema;
    for segment in segments {
        match node {
            serde_json::Value::Object(map) => {
                node = map.get(*segment)?;
            }
            _ => return None,
        }
    }
    Some(node)
}

/// Look up the original heading for a section `slug` via the
/// `x-jit-section-heading` annotation desugar emits on the section subschema.
///
/// Returns `None` when the schema carries no annotation for the slug (e.g. a
/// hand-written `json-schema` rule), in which case the caller falls back to the
/// slug itself — never a lossy de-slugify.
fn section_heading(schema: &serde_json::Value, slug: &str) -> Option<String> {
    schema
        .get("properties")?
        .get("sections")?
        .get("properties")?
        .get(slug)?
        .get("x-jit-section-heading")?
        .as_str()
        .map(str::to_string)
}

/// Suggest the nearest present section heading within `max(2, 20%)` edits of a
/// missing required slug.
fn did_you_mean_section(required_slug: &str, projection: &serde_json::Value) -> Option<String> {
    let sections = projection.get("sections")?.as_object()?;
    let threshold = (required_slug.chars().count() / 5).max(2);
    sections
        .iter()
        .filter(|(present, _)| present.as_str() != required_slug)
        .map(|(present, value)| {
            let distance = levenshtein(required_slug, present);
            (distance, present, value)
        })
        .filter(|(distance, _, _)| *distance <= threshold)
        .min_by_key(|(distance, _, _)| *distance)
        .map(|(_, present, value)| section_present_heading(value, present))
}

/// Recover a present section's display heading from its projected value
/// (`{"heading": "...", "items": [...]}`), falling back to the slug.
fn section_present_heading(value: &serde_json::Value, slug: &str) -> String {
    value
        .get("heading")
        .and_then(serde_json::Value::as_str)
        .map_or_else(|| slug.to_string(), str::to_string)
}

/// Prefix with the readable instance path; leave root-level messages unchanged.
fn with_path_prefix(readable_path: &str, message: &str) -> String {
    if readable_path.is_empty() {
        message.to_string()
    } else {
        format!("at {readable_path}: {message}")
    }
}

/// Convert a JSON Pointer location to the projection's dotted path; root is empty.
fn readable_instance_path(path: &Location) -> String {
    path.as_str()
        .split('/')
        .skip(1)
        .map(unescape_pointer_token)
        .collect::<Vec<_>>()
        .join(".")
}

/// Decode JSON Pointer escapes (`~1` and `~0`) in one token.
fn unescape_pointer_token(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

/// Escape control and zero-width characters while preserving ordinary regex syntax.
///
/// Tabs, newlines, and carriage returns use short escapes; other invisible
/// characters use Unicode escapes. All other characters are preserved.
pub fn humanize_regex(pattern: &str) -> String {
    pattern
        .chars()
        .map(|ch| match ch {
            '\t' => "\\t".to_string(),
            '\n' => "\\n".to_string(),
            '\r' => "\\r".to_string(),
            // Raw invisible characters are unreadable in validation messages.
            c if c.is_control() || is_zero_width(c) => format!("\\u{{{:04x}}}", c as u32),
            c => c.to_string(),
        })
        .collect()
}

/// Whether a character is zero-width or an invisible formatting character that
/// would render as nothing in a message (so it must be escaped to be readable).
fn is_zero_width(ch: char) -> bool {
    matches!(
        ch,
        '\u{200b}' // zero-width space
            | '\u{200c}' // zero-width non-joiner
            | '\u{200d}' // zero-width joiner
            | '\u{2060}' // word joiner
            | '\u{feff}' // zero-width no-break space / BOM
    )
}

/// Edit distance for section suggestions, kept local to avoid a renderer dependency.
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    // Single-row dynamic-programming table: `row[j]` holds the distance from the
    // first `i` chars of `a` to the first `j` chars of `b`.
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut prev_diagonal = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let candidate = (row[j] + 1).min(row[j + 1] + 1).min(prev_diagonal + cost);
            prev_diagonal = row[j + 1];
            row[j + 1] = candidate;
        }
    }
    row[b.len()]
}

/// The `x-jit-section-heading` annotation key desugar attaches to section
/// subschemas so the renderer can name the original heading in a finding.
pub(crate) const SECTION_HEADING_ANNOTATION: &str = "x-jit-section-heading";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::rules::RuleSet;
    use crate::domain::{Priority, State};

    fn rule_set_with_schema(name: &str, severity: &str, schema_json: &str) -> RuleSet {
        let toml = format!(
            "[[rules]]\nname = \"{name}\"\nseverity = \"{severity}\"\nassert = {{ json-schema = \"schemas/s.json\" }}\n"
        );
        RuleSet::parse(
            &toml,
            None,
            [(
                "schemas/s.json".to_string(),
                schema_json.as_bytes().to_vec(),
            )],
        )
        .unwrap()
    }

    #[test]
    fn test_validate_passing_projection_yields_no_findings() {
        let set = rule_set_with_schema(
            "needs-state",
            "error",
            r#"{ "type": "object", "required": ["state"] }"#,
        );
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({ "state": "ready" });
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert!(findings.is_empty());
    }

    #[test]
    fn test_validate_failing_projection_carries_rule_and_severity() {
        let set = rule_set_with_schema(
            "needs-state",
            "error",
            r#"{ "type": "object", "required": ["state"] }"#,
        );
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({ "priority": "high" });
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "needs-state");
        assert_eq!(findings[0].severity, Severity::Error);
        assert!(!findings[0].message.is_empty());
    }

    #[test]
    fn test_severity_warn_is_carried_into_finding() {
        let set = rule_set_with_schema(
            "needs-state",
            "warn",
            r#"{ "type": "object", "required": ["state"] }"#,
        );
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({});
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Warn);
    }

    #[test]
    fn test_multiple_violations_yield_multiple_findings() {
        let set = rule_set_with_schema(
            "needs-both",
            "error",
            r#"{ "type": "object", "required": ["state", "priority"] }"#,
        );
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({});
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert_eq!(findings.len(), 2);
        assert!(findings.iter().all(|f| f.rule == "needs-both"));
    }

    #[test]
    fn test_validate_resolves_local_fragment_refs_without_remote_resolution() {
        // Remote resolvers are disabled (jit:3398bc19); same-document JSON Pointer
        // references must still resolve.
        let states: Vec<serde_json::Value> = State::ALL
            .iter()
            .map(|s| serde_json::Value::String(s.as_str().to_string()))
            .collect();
        let priorities: Vec<serde_json::Value> = Priority::ALL
            .iter()
            .map(|p| serde_json::Value::String(p.as_str().to_string()))
            .collect();
        let schema_json = serde_json::json!({
            "type": "object",
            "properties": {
                "state": { "$ref": "#/$defs/State" },
                "priority": { "$ref": "#/$defs/Priority" }
            },
            "required": ["state", "priority"],
            "$defs": {
                "State": { "enum": states },
                "Priority": { "enum": priorities }
            }
        })
        .to_string();
        let set = rule_set_with_schema("state-priority-shape", "error", &schema_json);
        let engine = SchemaEngine::new();

        let valid = serde_json::json!({ "state": "ready", "priority": "high" });
        assert!(
            engine.validate(&set.rules[0], &valid).unwrap().is_empty(),
            "a value matching both local-ref definitions must validate cleanly"
        );

        let invalid = serde_json::json!({ "state": "not-a-real-state", "priority": "high" });
        assert_eq!(
            engine.validate(&set.rules[0], &invalid).unwrap().len(),
            1,
            "a value violating the ref'd State enum must be caught through the local ref"
        );
    }

    #[test]
    fn test_non_schema_assertion_yields_no_findings() {
        let toml = r#"
[[rules]]
name = "shorthand"
assert = { require-label = { label = "type:*" } }
"#;
        let set = RuleSet::parse(toml, None, []).unwrap();
        let engine = SchemaEngine::new();
        let findings = engine
            .validate(&set.rules[0], &serde_json::json!({}))
            .unwrap();
        assert!(findings.is_empty());
    }

    #[test]
    fn test_invalid_schema_surfaces_compile_error() {
        let set = rule_set_with_schema("bad", "error", r#"{ "type": "not-a-real-type" }"#);
        let engine = SchemaEngine::new();
        let result = engine.validate(&set.rules[0], &serde_json::json!({}));
        match result {
            Err(SchemaCompileError { rule, .. }) => assert_eq!(rule, "bad"),
            Ok(_) => panic!("expected a compile error for an invalid schema"),
        }
    }

    #[test]
    fn test_validator_is_cached_not_recompiled() {
        let set = rule_set_with_schema(
            "cached",
            "error",
            r#"{ "type": "object", "required": ["state"] }"#,
        );
        let engine = SchemaEngine::new();
        let schema = match &set.rules[0].assert {
            crate::declarations::rules::Assertion::JsonSchema(s) => &s.schema,
            other => panic!("expected JsonSchema, got {other:?}"),
        };

        assert!(engine.is_empty(), "engine starts with an empty cache");

        let key = schema_key(schema);
        let first = engine.validator_for(&key, "cached", schema).unwrap();
        let second = engine.validator_for(&key, "cached", schema).unwrap();
        assert!(
            Arc::ptr_eq(&first, &second),
            "validator must be cached, not recompiled"
        );

        let projection = serde_json::json!({ "state": "ready" });
        for _ in 0..5 {
            engine.validate(&set.rules[0], &projection).unwrap();
        }
        assert_eq!(
            engine.cache.borrow().len(),
            1,
            "exactly one validator should ever be compiled for one rule"
        );
        let after = engine.validator_for(&key, "cached", schema).unwrap();
        assert!(
            Arc::ptr_eq(&first, &after),
            "validator must remain the same instance after many validations"
        );
    }

    #[test]
    fn test_distinct_rules_get_distinct_validators() {
        let toml = r#"
[[rules]]
name = "rule-a"
assert = { json-schema = "schemas/a.json" }

[[rules]]
name = "rule-b"
assert = { json-schema = "schemas/b.json" }
"#;
        let set = RuleSet::parse(
            toml,
            None,
            [
                (
                    "schemas/a.json".to_string(),
                    r#"{ "type": "object" }"#.as_bytes().to_vec(),
                ),
                (
                    "schemas/b.json".to_string(),
                    r#"{ "type": "array" }"#.as_bytes().to_vec(),
                ),
            ],
        )
        .unwrap();
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({});
        engine.validate(&set.rules[0], &projection).unwrap();
        engine.validate(&set.rules[1], &projection).unwrap();
        assert_eq!(engine.cache.borrow().len(), 2);
    }

    #[test]
    fn test_distinct_rules_with_same_schema_share_one_validator() {
        let toml = r#"
[[rules]]
name = "rule-a"
assert = { json-schema = "schemas/a.json" }

[[rules]]
name = "rule-b"
assert = { json-schema = "schemas/b.json" }
"#;
        let set = RuleSet::parse(
            toml,
            None,
            [
                (
                    "schemas/a.json".to_string(),
                    r#"{ "type": "object" }"#.as_bytes().to_vec(),
                ),
                (
                    "schemas/b.json".to_string(),
                    r#"{ "type": "object" }"#.as_bytes().to_vec(),
                ),
            ],
        )
        .unwrap();
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({});
        engine.validate(&set.rules[0], &projection).unwrap();
        engine.validate(&set.rules[1], &projection).unwrap();
        assert_eq!(
            engine.cache.borrow().len(),
            1,
            "identical schemas must compile exactly one validator"
        );
    }

    #[test]
    fn test_same_name_different_schema_does_not_alias() {
        // Construct rules directly because the TOML loader rejects duplicate names.
        use crate::declarations::rules::{Assertion, Rule, SchemaSource, Selector};
        use std::path::PathBuf;

        let rule_alpha = Rule {
            name: "dup".to_string(),
            origin: None,
            description: None,
            when: Selector::default(),
            severity: Severity::Error,
            enforce: false,
            assert: Assertion::JsonSchema(SchemaSource {
                reference: "inline".to_string(),
                path: PathBuf::from("inline"),
                schema: serde_json::json!({ "type": "object", "required": ["alpha"] }),
            }),
            scope: crate::declarations::rules::RuleScope::Local,
        };
        let rule_beta = Rule {
            name: "dup".to_string(),
            origin: None,
            description: None,
            when: Selector::default(),
            severity: Severity::Error,
            enforce: false,
            assert: Assertion::JsonSchema(SchemaSource {
                reference: "inline".to_string(),
                path: PathBuf::from("inline"),
                schema: serde_json::json!({ "type": "object", "required": ["beta"] }),
            }),
            scope: crate::declarations::rules::RuleScope::Local,
        };
        let set = RuleSet {
            rules: vec![rule_alpha, rule_beta],
        };

        let engine = SchemaEngine::new();

        let has_alpha = serde_json::json!({ "alpha": 1 });
        let alpha_findings = engine.validate(&set.rules[0], &has_alpha).unwrap();
        assert!(
            alpha_findings.is_empty(),
            "rule with schema requiring 'alpha' must pass when 'alpha' is present, got {alpha_findings:?}"
        );
        let beta_findings = engine.validate(&set.rules[1], &has_alpha).unwrap();
        assert_eq!(
            beta_findings.len(),
            1,
            "rule with schema requiring 'beta' must FAIL when only 'alpha' is present (no aliasing), got {beta_findings:?}"
        );

        let has_beta = serde_json::json!({ "beta": 1 });
        let alpha_findings2 = engine.validate(&set.rules[0], &has_beta).unwrap();
        assert_eq!(
            alpha_findings2.len(),
            1,
            "rule requiring 'alpha' must FAIL when only 'beta' is present (no aliasing), got {alpha_findings2:?}"
        );
        let beta_findings2 = engine.validate(&set.rules[1], &has_beta).unwrap();
        assert!(
            beta_findings2.is_empty(),
            "rule requiring 'beta' must pass when 'beta' is present, got {beta_findings2:?}"
        );

        assert_eq!(
            engine.cache.borrow().len(),
            2,
            "two different schemas must compile two validators even with identical rule names"
        );
    }

    fn hard_criterion_schema() -> &'static str {
        r#"{
  "type": "object",
  "properties": {
    "sections": {
      "type": "object",
      "properties": {
        "success_criteria": {
          "type": "object",
          "properties": {
            "items": {
              "type": "array",
              "contains": { "type": "string", "pattern": "^\\[hard\\]" },
              "minContains": 1
            }
          },
          "required": ["items"]
        }
      },
      "required": ["success_criteria"]
    }
  },
  "required": ["sections"]
}"#
    }

    #[test]
    fn test_contains_min_contains_passes_with_hard_item() {
        let set = rule_set_with_schema("hard-criteria", "error", hard_criterion_schema());
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "items": ["[aspirational] nice to have", "[hard] REQ-01 must hold"]
                }
            }
        });
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert!(
            findings.is_empty(),
            "a [hard] item satisfies minContains: 1, got {findings:?}"
        );
    }

    #[test]
    fn test_contains_min_contains_fails_without_hard_item() {
        let set = rule_set_with_schema("hard-criteria", "error", hard_criterion_schema());
        let engine = SchemaEngine::new();
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "items": ["[aspirational] nice to have", "[soft] maybe"]
                }
            }
        });
        let findings = engine.validate(&set.rules[0], &projection).unwrap();
        assert_eq!(
            findings.len(),
            1,
            "no [hard] item must violate contains/minContains, got {findings:?}"
        );
        assert_eq!(findings[0].rule, "hard-criteria");
    }

    #[test]
    fn test_max_contains_enforces_upper_bound() {
        let schema = r#"{
  "type": "object",
  "properties": {
    "items": {
      "type": "array",
      "contains": { "type": "string", "pattern": "^\\[hard\\]" },
      "minContains": 1,
      "maxContains": 1
    }
  },
  "required": ["items"]
}"#;
        let set = rule_set_with_schema("at-most-one-hard", "error", schema);
        let engine = SchemaEngine::new();

        let ok = serde_json::json!({ "items": ["[hard] one", "[soft] two"] });
        assert!(engine.validate(&set.rules[0], &ok).unwrap().is_empty());

        let too_many = serde_json::json!({ "items": ["[hard] one", "[hard] two"] });
        let findings = engine.validate(&set.rules[0], &too_many).unwrap();
        assert_eq!(findings.len(), 1, "two [hard] items exceed maxContains: 1");
    }

    #[test]
    fn test_unknown_keyword_is_treated_as_annotation() {
        // jsonschema 0.46 treats unknown keywords as annotations (jit:33f23ec7).
        let schema = r#"{ "type": "object", "x-jit-custom": { "anything": true } }"#;
        let set = rule_set_with_schema("annotation", "warn", schema);
        let engine = SchemaEngine::new();
        let findings = engine
            .validate(&set.rules[0], &serde_json::json!({ "state": "ready" }))
            .unwrap();
        assert!(
            findings.is_empty(),
            "unknown keyword must not fail, got {findings:?}"
        );
    }

    struct NonEmpty;
    impl jsonschema::Keyword for NonEmpty {
        fn validate<'i>(
            &self,
            instance: &'i serde_json::Value,
        ) -> Result<(), jsonschema::ValidationError<'i>> {
            if self.is_valid(instance) {
                Ok(())
            } else {
                Err(jsonschema::ValidationError::custom(
                    "x-jit-non-empty: string must not be empty",
                ))
            }
        }
        fn is_valid(&self, instance: &serde_json::Value) -> bool {
            instance.as_str().is_none_or(|s| !s.is_empty())
        }
    }

    /// Free function satisfying the higher-ranked factory lifetime bound.
    fn non_empty_string_factory<'a>(
        _parent: &'a serde_json::Map<String, serde_json::Value>,
        _schema: &'a serde_json::Value,
        _location: jsonschema::paths::Location,
    ) -> Result<Box<dyn jsonschema::Keyword>, jsonschema::ValidationError<'a>> {
        Ok(Box::new(NonEmpty))
    }

    #[test]
    fn test_degradation_x_jit_keyword_validates_under_standard_validator() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "x-jit-non-empty": true }
            }
        });

        let standard = SchemaEngine::new();
        assert!(
            standard.registered_keywords().is_empty(),
            "the default engine must register no custom keywords"
        );

        let key = schema_key(&schema);
        let validator = standard
            .validator_for(&key, "degradation", &schema)
            .expect("schema using x-jit-* must compile under a standard validator");

        let structurally_bad = serde_json::json!({ "title": 7 });
        assert!(
            validator.iter_errors(&structurally_bad).next().is_some(),
            "standard keywords must still be enforced even with an x-jit-* annotation present"
        );

        let empty_title = serde_json::json!({ "title": "" });
        assert!(
            validator.iter_errors(&empty_title).next().is_none(),
            "unregistered x-jit-* keyword must degrade to a no-op, not reject"
        );
    }

    #[test]
    fn test_with_keyword_registers_named_keyword() {
        let engine = SchemaEngine::new().with_keyword("x-jit-non-empty", non_empty_string_factory);
        assert_eq!(
            engine.registered_keywords(),
            vec!["x-jit-non-empty".to_string()]
        );
    }

    #[test]
    fn test_custom_keyword_enforced_end_to_end() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "x-jit-non-empty": true }
            },
            "required": ["title"]
        });
        let rule = Rule {
            name: "title-non-empty".to_string(),
            origin: None,
            description: None,
            when: crate::declarations::rules::Selector::default(),
            severity: Severity::Error,
            enforce: false,
            assert: crate::declarations::rules::Assertion::JsonSchema(
                crate::declarations::rules::SchemaSource {
                    reference: "inline".to_string(),
                    path: std::path::PathBuf::from("inline"),
                    schema,
                },
            ),
            scope: crate::declarations::rules::RuleScope::Local,
        };
        let set = RuleSet { rules: vec![rule] };

        let engine = SchemaEngine::new().with_keyword("x-jit-non-empty", non_empty_string_factory);

        let ok = serde_json::json!({ "title": "Ship it" });
        assert!(
            engine.validate(&set.rules[0], &ok).unwrap().is_empty(),
            "a non-empty title must satisfy the custom keyword"
        );

        let bad = serde_json::json!({ "title": "" });
        let findings = engine.validate(&set.rules[0], &bad).unwrap();
        assert_eq!(
            findings.len(),
            1,
            "an empty title must violate the registered custom keyword, got {findings:?}"
        );
        assert_eq!(findings[0].rule, "title-non-empty");
        assert!(findings[0].message.contains("must not be empty"));
    }

    #[test]
    fn test_custom_keyword_engine_still_caches_by_schema() {
        let engine = SchemaEngine::new().with_keyword("x-jit-non-empty", non_empty_string_factory);
        let schema = serde_json::json!({
            "type": "object",
            "properties": { "title": { "type": "string", "x-jit-non-empty": true } }
        });
        let key = schema_key(&schema);
        let first = engine.validator_for(&key, "r", &schema).unwrap();
        let second = engine.validator_for(&key, "r", &schema).unwrap();
        assert!(
            Arc::ptr_eq(&first, &second),
            "a custom-keyword engine must still cache validators by schema identity"
        );
        assert_eq!(engine.cache.borrow().len(), 1);
    }

    #[test]
    fn test_with_keyword_invalidates_warm_cache() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": { "title": { "type": "string", "x-jit-non-empty": true } },
            "required": ["title"]
        });
        let rule = Rule {
            name: "title-non-empty".to_string(),
            origin: None,
            description: None,
            when: crate::declarations::rules::Selector::default(),
            severity: Severity::Error,
            enforce: false,
            assert: crate::declarations::rules::Assertion::JsonSchema(
                crate::declarations::rules::SchemaSource {
                    reference: "inline".to_string(),
                    path: std::path::PathBuf::from("inline"),
                    schema,
                },
            ),
            scope: crate::declarations::rules::RuleScope::Local,
        };

        let engine = SchemaEngine::new();
        let bad = serde_json::json!({ "title": "" });
        assert!(
            engine.validate(&rule, &bad).unwrap().is_empty(),
            "without the keyword the empty title is accepted (annotation only)"
        );
        assert_eq!(engine.cache.borrow().len(), 1, "cache is warm");

        let engine = engine.with_keyword("x-jit-non-empty", non_empty_string_factory);
        assert!(
            engine.cache.borrow().is_empty(),
            "with_keyword must clear the warm cache"
        );
        let findings = engine.validate(&rule, &bad).unwrap();
        assert_eq!(
            findings.len(),
            1,
            "after registration the warmed engine enforces the keyword, got {findings:?}"
        );
    }

    fn spec_body_schema() -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "required": ["sections"],
            "properties": {
                "sections": {
                    "type": "object",
                    "required": ["success_criteria"],
                    "properties": {
                        "success_criteria": {
                            "type": "object",
                            "x-jit-section-heading": "Success Criteria",
                            "required": ["items"],
                            "properties": {
                                "items": {
                                    "type": "array",
                                    "minItems": 1,
                                    "items": {
                                        "type": "string",
                                        "pattern": "^\\[(hard|aspirational)\\]\\s+REQ-[0-9]+:\\s+\\S"
                                    },
                                    "contains": { "type": "string", "pattern": "^\\[hard\\]" },
                                    "minContains": 1
                                }
                            }
                        }
                    }
                }
            }
        })
    }

    fn rule_for(schema: serde_json::Value) -> Rule {
        use crate::declarations::rules::{Assertion, SchemaSource, Selector};
        Rule {
            name: "spec".to_string(),
            origin: None,
            description: None,
            when: Selector::default(),
            severity: Severity::Error,
            enforce: true,
            assert: Assertion::JsonSchema(SchemaSource {
                reference: "inline".to_string(),
                path: std::path::PathBuf::from("inline"),
                schema,
            }),
            scope: crate::declarations::rules::RuleScope::Local,
        }
    }

    fn messages(rule: &Rule, projection: &serde_json::Value) -> Vec<String> {
        SchemaEngine::new()
            .validate(rule, projection)
            .unwrap()
            .into_iter()
            .map(|f| f.message)
            .collect()
    }

    #[test]
    fn test_empty_section_names_heading_and_demands_bullets() {
        let rule = rule_for(spec_body_schema());
        let projection = serde_json::json!({
            "sections": { "success_criteria": { "heading": "Success Criteria", "items": [] } }
        });
        let msgs = messages(&rule, &projection);
        let empty_msg = msgs
            .iter()
            .find(|m| m.contains("no list items"))
            .unwrap_or_else(|| panic!("expected an empty-section message, got {msgs:?}"));
        assert!(
            empty_msg.starts_with("at sections.success_criteria.items:"),
            "must be prefixed with instance path: {empty_msg}"
        );
        assert!(
            empty_msg.contains("section 'Success Criteria'"),
            "{empty_msg}"
        );
        assert!(
            empty_msg.contains("must be Markdown bullets (lines starting with '- ')"),
            "{empty_msg}"
        );
        assert!(
            !empty_msg.contains("less than") && !empty_msg.contains("None of"),
            "raw schema wording leaked: {empty_msg}"
        );
    }

    #[test]
    fn test_empty_section_falls_back_to_slug_without_annotation() {
        let schema = serde_json::json!({
            "type": "object",
            "required": ["sections"],
            "properties": {
                "sections": {
                    "type": "object",
                    "required": ["success_criteria"],
                    "properties": {
                        "success_criteria": {
                            "type": "object",
                            "required": ["items"],
                            "properties": { "items": { "type": "array", "minItems": 1 } }
                        }
                    }
                }
            }
        });
        let rule = rule_for(schema);
        let projection = serde_json::json!({
            "sections": { "success_criteria": { "heading": "Success Criteria", "items": [] } }
        });
        let msgs = messages(&rule, &projection);
        assert!(
            msgs.iter().any(|m| {
                m.starts_with("at sections.success_criteria.items:")
                    && m.contains("section 'success_criteria' has no list items")
            }),
            "expected path-prefixed slug fallback, got {msgs:?}"
        );
    }

    #[test]
    fn test_instance_path_is_prefixed_on_findings() {
        let rule = rule_for(spec_body_schema());
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "heading": "Success Criteria",
                    "items": ["just some prose, no marker"]
                }
            }
        });
        let msgs = messages(&rule, &projection);
        assert!(
            msgs.iter()
                .any(|m| m.starts_with("at sections.success_criteria.items")),
            "expected a path-prefixed finding, got {msgs:?}"
        );
    }

    #[test]
    fn test_missing_section_emits_did_you_mean() {
        let rule = rule_for(spec_body_schema());
        let projection = serde_json::json!({
            "sections": {
                "sucess_criteria": { "heading": "Sucess Criteria", "items": ["[hard] REQ-01: x"] }
            }
        });
        let msgs = messages(&rule, &projection);
        assert!(
            msgs.iter()
                .any(|m| m.contains("did you mean 'Sucess Criteria'?")),
            "expected a did-you-mean hint, got {msgs:?}"
        );
    }

    #[test]
    fn test_missing_section_no_hint_when_no_near_miss() {
        let rule = rule_for(spec_body_schema());
        let projection = serde_json::json!({
            "sections": { "goals": { "heading": "Goals", "items": ["ship"] } }
        });
        let msgs = messages(&rule, &projection);
        assert!(
            msgs.iter().any(|m| m.contains("success_criteria")),
            "the missing section is still named, got {msgs:?}"
        );
        assert!(
            !msgs.iter().any(|m| m.contains("did you mean")),
            "a far-off heading must not produce a hint, got {msgs:?}"
        );
    }

    #[test]
    fn test_humanize_regex_preserves_classes_and_escapes_control() {
        assert_eq!(humanize_regex(r"^\s+REQ"), r"^\s+REQ");
        assert_eq!(humanize_regex("col1\tcol2"), r"col1\tcol2");
        assert_eq!(humanize_regex("a\u{200b}b"), r"a\u{200b}b");
        let rendered = humanize_regex("x\ty\nz\u{feff}");
        assert!(
            !rendered.chars().any(|c| c.is_control()),
            "humanized regex still contains a control char: {rendered:?}"
        );
    }

    #[test]
    fn test_pattern_finding_renders_regex_readably() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": { "code": { "type": "string", "pattern": "^REQ-[0-9]+$" } }
        });
        let rule = rule_for(schema);
        let projection = serde_json::json!({ "code": "nope" });
        let msgs = messages(&rule, &projection);
        let pattern_msg = &msgs[0];
        assert!(pattern_msg.starts_with("at code:"), "{pattern_msg}");
        assert!(pattern_msg.contains("^REQ-[0-9]+$"), "{pattern_msg}");
        assert!(
            !pattern_msg.chars().any(|c| c.is_control()),
            "pattern message has a raw control char: {pattern_msg:?}"
        );
    }

    fn sdd_shaped_schema_no_heading() -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "required": ["sections"],
            "properties": {
                "sections": {
                    "type": "object",
                    "required": ["success_criteria"],
                    "properties": {
                        "success_criteria": {
                            "type": "object",
                            "required": ["items"],
                            "properties": {
                                "items": {
                                    "type": "array",
                                    "contains": { "type": "string", "pattern": "^\\[hard\\]" },
                                    "minContains": 1
                                }
                            }
                        }
                    }
                }
            }
        })
    }

    #[test]
    fn test_nonempty_contains_failure_names_heading_and_pattern() {
        let rule = rule_for(spec_body_schema());
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "heading": "Success Criteria",
                    "items": [
                        "[aspirational] REQ-01: nice to have",
                        "[aspirational] REQ-02: also nice"
                    ]
                }
            }
        });
        let msgs = messages(&rule, &projection);
        let contains_msg = msgs
            .iter()
            .find(|m| m.contains("must include at least one entry"))
            .unwrap_or_else(|| panic!("expected a contains message, got {msgs:?}"));

        assert!(
            contains_msg.starts_with("at sections.success_criteria.items:"),
            "must be prefixed with instance path: {contains_msg}"
        );
        assert!(
            contains_msg.contains("section 'Success Criteria'"),
            "must name the heading: {contains_msg}"
        );
        assert!(
            contains_msg.contains("^\\[hard\\]"),
            "must state the required pattern: {contains_msg}"
        );
        assert!(
            !contains_msg.contains("None of"),
            "must not dump the array: {contains_msg}"
        );
        assert!(
            !contains_msg.contains("[aspirational]"),
            "must not dump array contents: {contains_msg}"
        );
    }

    #[test]
    fn test_nonempty_contains_failure_falls_back_to_slug_without_heading_annotation() {
        let rule = rule_for(sdd_shaped_schema_no_heading());
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "items": ["[aspirational] nice to have", "[soft] maybe"]
                }
            }
        });
        let msgs = messages(&rule, &projection);
        let contains_msg = msgs
            .iter()
            .find(|m| m.contains("must include at least one entry"))
            .unwrap_or_else(|| panic!("expected a contains message, got {msgs:?}"));

        assert!(
            contains_msg.starts_with("at sections.success_criteria.items:"),
            "must be prefixed with instance path: {contains_msg}"
        );
        assert!(
            contains_msg.contains("success_criteria"),
            "must name the slug: {contains_msg}"
        );
        assert!(
            contains_msg.contains("^\\[hard\\]"),
            "must state the required pattern: {contains_msg}"
        );
        assert!(
            !contains_msg.contains("None of"),
            "must not dump the array: {contains_msg}"
        );
    }

    #[test]
    fn test_nonempty_contains_failure_no_pattern_generic_message() {
        let schema = serde_json::json!({
            "type": "object",
            "required": ["sections"],
            "properties": {
                "sections": {
                    "type": "object",
                    "required": ["success_criteria"],
                    "properties": {
                        "success_criteria": {
                            "type": "object",
                            "x-jit-section-heading": "Success Criteria",
                            "required": ["items"],
                            "properties": {
                                "items": {
                                    "type": "array",
                                    "contains": { "type": "object" },
                                    "minContains": 1
                                }
                            }
                        }
                    }
                }
            }
        });
        let rule = rule_for(schema);
        let projection = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "items": ["a string", "another string"]
                }
            }
        });
        let msgs = messages(&rule, &projection);
        let contains_msg = msgs
            .iter()
            .find(|m| m.contains("must include at least one entry"))
            .unwrap_or_else(|| panic!("expected a contains message, got {msgs:?}"));

        assert!(
            contains_msg.starts_with("at sections.success_criteria.items:"),
            "must be prefixed with instance path: {contains_msg}"
        );
        assert!(
            contains_msg.contains("section 'Success Criteria'"),
            "must name the heading: {contains_msg}"
        );
        assert!(
            contains_msg.contains("satisfying the required shape"),
            "must say 'required shape': {contains_msg}"
        );
        assert!(
            !contains_msg.contains("None of"),
            "must not dump the array: {contains_msg}"
        );
    }

    #[test]
    fn test_nonempty_contains_failure_non_section_path_names_path() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "tags": {
                    "type": "array",
                    "contains": { "type": "string", "pattern": "^important:" },
                    "minContains": 1
                }
            }
        });
        let rule = rule_for(schema);
        let projection = serde_json::json!({ "tags": ["other:a", "other:b"] });
        let msgs = messages(&rule, &projection);
        let contains_msg = msgs
            .iter()
            .find(|m| m.contains("must include at least one entry"))
            .unwrap_or_else(|| panic!("expected a contains message, got {msgs:?}"));

        assert!(
            contains_msg.contains("at tags:"),
            "must prefix with the path: {contains_msg}"
        );
        assert!(
            contains_msg.contains("^important:"),
            "must state the required pattern: {contains_msg}"
        );
        assert!(
            !contains_msg.contains("None of"),
            "must not dump the array: {contains_msg}"
        );
    }

    #[test]
    fn test_sloppy_epic_steering_reaches_valid_write_in_two_iterations() {
        let rule = rule_for(spec_body_schema());

        let step0 = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "heading": "Success Criteria",
                    "items": []
                }
            }
        });
        let msgs0 = messages(&rule, &step0);
        assert!(
            msgs0.iter().any(|m| m.contains("must be Markdown bullets")),
            "step 0 must guide toward bullets, got {msgs0:?}"
        );

        let step1 = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "heading": "Success Criteria",
                    "items": ["the thing works"]
                }
            }
        });
        let msgs1 = messages(&rule, &step1);
        assert!(
            msgs1
                .iter()
                .any(|m| m.starts_with("at sections.success_criteria.items")),
            "step 1 must name the failing items field, got {msgs1:?}"
        );
        assert!(
            !msgs1.iter().any(|m| m.contains("no list items")),
            "the empty-section error must be gone once bullets exist, got {msgs1:?}"
        );

        let step2 = serde_json::json!({
            "sections": {
                "success_criteria": {
                    "heading": "Success Criteria",
                    "items": ["[hard] REQ-01: the thing works"]
                }
            }
        });
        let msgs2 = messages(&rule, &step2);
        assert!(
            msgs2.is_empty(),
            "a valid write must be reached by iteration 2, got {msgs2:?}"
        );
    }
}
