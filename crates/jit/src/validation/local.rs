//! Evaluates matching local rules for issue writes, parsing the body only when
//! needed. The command layer applies strictness and handles forced-write logging.

use crate::declarations::rules::{Assertion, Rule, RuleScope, RuleSet, Severity};
use crate::document::{content_parser_for, ContentParserError};
use crate::domain::projection::{project, Projection};
use crate::domain::{ContentFormat, Issue};
use crate::validation::desugar::desugar;
use crate::validation::engine::{
    render_finding_message, Finding, SchemaCompileError, SchemaEngine,
};
use crate::validation::strictness::Strictness;

#[derive(Debug, thiserror::Error)]
pub enum LocalEvalError {
    /// A rule's JSON Schema failed to compile.
    #[error(transparent)]
    Compile(#[from] SchemaCompileError),

    /// The issue projection could not be serialized to JSON for validation.
    /// Surfaced as an error rather than silently validating against a null value.
    #[error("failed to serialize issue projection for validation: {0}")]
    Projection(#[from] serde_json::Error),

    /// The issue's (or repo default's) content format selected a parser whose
    /// cargo feature is not compiled into this build. Surfaced as an error rather
    /// than silently falling back to Markdown (which would parse HTML/XML wrong).
    #[error(transparent)]
    ContentParser(#[from] ContentParserError),
}

/// The command layer applies the configured [`Strictness`] to decide which
/// findings block writes. Construct with [`evaluate_local`].
#[derive(Debug, Clone, Default)]
pub struct LocalEvaluation {
    findings: Vec<EnforcedFinding>,
    strictness: Strictness,
}

#[derive(Debug, Clone)]
struct EnforcedFinding {
    finding: Finding,
    enforce: bool,
}

impl LocalEvaluation {
    /// Apply the repository's [`Strictness`] level to this evaluation, returning
    /// it for chaining.
    ///
    /// It changes only the block/allow decision, never the findings:
    /// [`Strictness::Loose`] blocks enforced errors, [`Strictness::Strict`] blocks
    /// every violation, and [`Strictness::Permissive`] blocks none.
    ///
    /// [`blocking_rules`]: LocalEvaluation::blocking_rules
    /// [`is_blocking`]: LocalEvaluation::is_blocking
    /// [`warnings`]: LocalEvaluation::warnings
    /// [`rejection_message`]: LocalEvaluation::rejection_message
    #[must_use]
    pub fn with_strictness(mut self, strictness: Strictness) -> Self {
        self.strictness = strictness;
        self
    }

    fn finding_blocks(&self, finding: &EnforcedFinding) -> bool {
        self.strictness
            .blocks(finding.enforce, finding.finding.severity)
    }

    /// Findings in rule order.
    pub fn findings(&self) -> Vec<&Finding> {
        self.findings.iter().map(|f| &f.finding).collect()
    }

    /// Whether any finding blocks under this evaluation's strictness.
    pub fn is_blocking(&self) -> bool {
        !self.blocking_rules().is_empty()
    }

    /// Distinct blocking rule names, in first-seen order.
    pub fn blocking_rules(&self) -> Vec<String> {
        self.findings
            .iter()
            .filter(|f| self.finding_blocks(f))
            .fold(Vec::new(), |mut acc, f| {
                if !acc.contains(&f.finding.rule) {
                    acc.push(f.finding.rule.clone());
                }
                acc
            })
    }

    /// Findings that do not block; [`Severity::Off`] findings are omitted.
    pub fn warnings(&self) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|f| !self.finding_blocks(f))
            .filter(|f| f.finding.severity != Severity::Off)
            .map(|f| &f.finding)
            .collect()
    }

    /// A rejection message listing blocking rules and findings, or `None` if
    /// nothing blocks.
    pub fn rejection_message(&self) -> Option<String> {
        let blocking: Vec<&EnforcedFinding> = self
            .findings
            .iter()
            .filter(|f| self.finding_blocks(f))
            .collect();
        if blocking.is_empty() {
            return None;
        }
        let details = blocking
            .iter()
            .map(|f| format!("  - [{}] {}", f.finding.rule, f.finding.message))
            .collect::<Vec<_>>()
            .join("\n");
        Some(format!(
            "Blocked by validation rule(s); pass --force to override:\n{details}"
        ))
    }
}

/// Builds the projection, selects [`RuleScope::Local`] rules whose selector matches
/// the issue (graph rules are skipped), lazily parses the description into
/// `sections` only if a matching rule needs body content, then validates the
/// projection against each rule's JSON Schema via a locally-constructed
/// [`SchemaEngine`]. Shorthand kinds are desugared; the
/// [`Assertion::CheckerCommand`] escape hatch is NEVER executed by jit (here or
/// during `jit validate`; Decision D5), so a matching rule produces only a
/// non-blocking warning that the command does not run.
///
/// # Errors
///
/// Returns [`LocalEvalError::Compile`] if any matching rule's schema fails to
/// compile, so a misconfigured rule cannot silently disable enforcement.
///
/// # Examples
///
/// ```
/// use jit::domain::{ContentFormat, Issue};
/// use jit::validation::local::evaluate_local;
/// use jit::declarations::rules::RuleSet;
/// use std::path::Path;
///
/// let toml = r#"
/// [[rules]]
/// name = "task-warns-without-design"
/// when = { type = "task" }
/// severity = "warn"
/// assert = { require-doc-type = { doc-type = "design" } }
/// "#;
/// let rules = RuleSet::parse(toml, None, []).unwrap();
///
/// let mut task = Issue::draft(jit::test_utils::issue_id(1), "A task".to_string(), String::new());
/// task.labels = vec!["type:task".to_string()];
/// let evaluation = evaluate_local(&task, &rules, ContentFormat::Markdown).unwrap();
/// assert!(!evaluation.is_blocking());
/// assert_eq!(evaluation.warnings().len(), 1);
/// ```
pub fn evaluate_local(
    issue: &Issue,
    rules: &RuleSet,
    repo_default_format: ContentFormat,
) -> Result<LocalEvaluation, LocalEvalError> {
    evaluate_local_with_engine(issue, rules, repo_default_format, &SchemaEngine::new())
}

/// Evaluate local rules using the caller's schema cache; semantics match
/// [`evaluate_local`].
pub fn evaluate_local_with_engine(
    issue: &Issue,
    rules: &RuleSet,
    repo_default_format: ContentFormat,
    engine: &SchemaEngine,
) -> Result<LocalEvaluation, LocalEvalError> {
    let local_rules: Vec<&Rule> = rules
        .matching_rules(issue)
        .into_iter()
        .filter(|rule| rule.scope == RuleScope::Local && rule.severity != Severity::Off)
        .collect();

    if local_rules.is_empty() {
        return Ok(LocalEvaluation::default());
    }

    let mut findings = Vec::new();

    for rule in &local_rules {
        if matches!(rule.assert, Assertion::CheckerCommand(_)) {
            findings.push(EnforcedFinding {
                finding: Finding {
                    rule: rule.name.clone(),
                    severity: Severity::Warn,
                    message: format!(
                        "rule '{}' uses checker-command, which jit does not execute (neither on \
                         the write path nor during `jit validate`); its `enforced-by` binding is \
                         a declaration only — `jit validate` reports enforcement drift",
                        rule.name
                    ),
                },
                enforce: false,
            });
        }
    }

    // Resolve schemas first to decide whether a matching rule needs parsed body content.
    let resolved: Vec<(&Rule, serde_json::Value)> = local_rules
        .iter()
        .filter_map(|&rule| rule_schema(rule).map(|schema| (rule, schema)))
        .collect();

    let needs_body = resolved
        .iter()
        .any(|(_, schema)| schema_needs_sections(schema));

    let projection = build_projection(issue, needs_body, repo_default_format)?;
    let value = serde_json::to_value(&projection)?;

    for (rule, schema) in &resolved {
        let key = crate::validation::engine::schema_key(schema);
        let validator = engine.validator_for(&key, &rule.name, schema)?;
        for error in validator.iter_errors(&value) {
            findings.push(EnforcedFinding {
                finding: Finding {
                    rule: rule.name.clone(),
                    severity: rule.severity,
                    message: render_finding_message(&error, schema, &value),
                },
                enforce: rule.enforce,
            });
        }
    }

    Ok(LocalEvaluation {
        findings,
        strictness: Strictness::default(),
    })
}

/// When the body is parsed, the [`ContentParser`](crate::document::ContentParser)
/// is chosen by [`content_parser_for`]: the issue's own `content_format` → else
/// `repo_default_format` → else [`ContentFormat::DEFAULT`]. A selected format
/// whose parser feature is not compiled surfaces as a [`LocalEvalError::ContentParser`] rather than a
/// silent Markdown fallback.
fn build_projection(
    issue: &Issue,
    with_body: bool,
    repo_default_format: ContentFormat,
) -> Result<Projection, LocalEvalError> {
    let projection = project(issue);
    if with_body {
        let parser = content_parser_for(issue.content_format, repo_default_format)?;
        Ok(projection.with_sections(&issue.description, parser.as_ref()))
    } else {
        Ok(projection)
    }
}

fn rule_schema(rule: &Rule) -> Option<serde_json::Value> {
    match &rule.assert {
        Assertion::JsonSchema(source) => Some(source.schema.clone()),
        other => desugar(other),
    }
}

/// Whether a resolved schema references the projection's `sections` view and so
/// requires the description to be parsed before validation.
///
/// Matching is conservative: it may parse unnecessarily, but will not skip a
/// needed parse. Desugared `require-section` schemas always trigger parsing.
fn schema_needs_sections(schema: &serde_json::Value) -> bool {
    fn walk(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) => map.iter().any(|(key, child)| {
                key == "sections"
                    // Regex-based matching can target `sections` without naming it.
                    || key == "patternProperties"
                    || key == "propertyNames"
                    || walk(child)
            }),
            serde_json::Value::Array(items) => items.iter().any(walk),
            // String constraints such as `required` and `const` can reference
            // `sections` without using it as an object key.
            serde_json::Value::String(s) => s == "sections",
            _ => false,
        }
    }
    walk(schema)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Issue;
    use crate::test_utils::{document_reference_typed, fixture_issue};

    fn rules_from(toml: &str) -> RuleSet {
        RuleSet::parse(toml, None, []).unwrap()
    }

    fn epic_without_req() -> Issue {
        let mut issue = fixture_issue("An epic".to_string(), String::new());
        issue.labels = vec!["type:epic".to_string()];
        issue
    }

    const EPIC_REQ_WARN: &str = r#"
[[rules]]
name = "epic-req-warn"
when = { type = "epic" }
severity = "warn"
assert = { require-label = { label = "req:*", min = 1 } }
"#;

    const EPIC_REQ_ENFORCE: &str = r#"
[[rules]]
name = "epic-req-enforce"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#;

    #[test]
    fn test_evaluate_local_with_engine_reuses_validator_across_issues() {
        let rules = rules_from(EPIC_REQ_WARN);
        let engine = SchemaEngine::new();
        let first_issue = epic_without_req();
        let mut second_issue = epic_without_req();
        second_issue.labels.push("req:example".to_string());
        let schema = rule_schema(&rules.rules[0]).unwrap();
        let key = crate::validation::engine::schema_key(&schema);

        let first =
            evaluate_local_with_engine(&first_issue, &rules, ContentFormat::Markdown, &engine)
                .unwrap();
        assert!(!first.findings().is_empty());
        assert!(!engine.is_empty());
        let validator = engine
            .validator_for(&key, &rules.rules[0].name, &schema)
            .unwrap();

        let second =
            evaluate_local_with_engine(&second_issue, &rules, ContentFormat::Markdown, &engine)
                .unwrap();
        assert!(second.findings().is_empty());
        let reused = engine
            .validator_for(&key, &rules.rules[0].name, &schema)
            .unwrap();
        assert!(std::sync::Arc::ptr_eq(&validator, &reused));
    }

    #[test]
    fn test_strictness_warn_only_violation_is_distinct_per_level() {
        let rules = rules_from(EPIC_REQ_WARN);
        let issue = epic_without_req();

        let loose = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Loose);
        assert!(!loose.is_blocking(), "loose must not block a warning");
        assert_eq!(loose.warnings().len(), 1);

        let strict = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Strict);
        assert!(strict.is_blocking(), "strict must block a warning");
        assert_eq!(strict.blocking_rules(), vec!["epic-req-warn"]);
        assert!(strict.warnings().is_empty());
        assert!(strict.rejection_message().is_some());

        let permissive = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Permissive);
        assert!(!permissive.is_blocking(), "permissive must not block");
        assert_eq!(permissive.warnings().len(), 1);
    }

    #[test]
    fn test_strictness_enforced_error_is_distinct_per_level() {
        let rules = rules_from(EPIC_REQ_ENFORCE);
        let issue = epic_without_req();

        let loose = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Loose);
        assert!(loose.is_blocking(), "loose must block an enforced error");
        assert_eq!(loose.blocking_rules(), vec!["epic-req-enforce"]);

        let permissive = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Permissive);
        assert!(
            !permissive.is_blocking(),
            "permissive must NOT block even an enforced error"
        );
        assert_eq!(
            permissive.warnings().len(),
            1,
            "the bypassed error is surfaced as an advisory warning"
        );

        let strict = evaluate_local(&issue, &rules, ContentFormat::Markdown)
            .unwrap()
            .with_strictness(Strictness::Strict);
        assert!(strict.is_blocking(), "strict blocks an enforced error too");
    }

    #[test]
    fn test_default_strictness_is_loose() {
        let enforce = evaluate_local(
            &epic_without_req(),
            &rules_from(EPIC_REQ_ENFORCE),
            ContentFormat::Markdown,
        )
        .unwrap();
        assert!(enforce.is_blocking());

        let warn = evaluate_local(
            &epic_without_req(),
            &rules_from(EPIC_REQ_WARN),
            ContentFormat::Markdown,
        )
        .unwrap();
        assert!(!warn.is_blocking());
    }

    #[test]
    fn test_enforce_error_blocks() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-req"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(evaluation.is_blocking());
        assert_eq!(evaluation.blocking_rules(), vec!["epic-needs-req"]);
        assert!(evaluation.rejection_message().is_some());
    }

    #[test]
    fn test_enforce_error_passes_when_satisfied() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-req"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let mut issue = epic_without_req();
        issue.labels.push("req:REQ-01".to_string());
        let evaluation = evaluate_local(&issue, &rules, ContentFormat::Markdown).unwrap();
        assert!(!evaluation.is_blocking());
        assert!(evaluation.findings().is_empty());
    }

    #[test]
    fn test_warn_does_not_block() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-warns-req"
when = { type = "epic" }
severity = "warn"
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(!evaluation.is_blocking());
        assert_eq!(evaluation.warnings().len(), 1);
        assert!(evaluation.blocking_rules().is_empty());
    }

    #[test]
    fn test_error_without_enforce_does_not_block() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-error-soft"
when = { type = "epic" }
severity = "error"
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(!evaluation.is_blocking());
        assert_eq!(evaluation.warnings().len(), 1);
    }

    #[test]
    fn test_graph_rule_not_evaluated_on_write() {
        let rules = rules_from(
            r#"
[[rules]]
name = "coverage"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { label-coverage = { child-state = "done" } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(!evaluation.is_blocking());
        assert!(evaluation.findings().is_empty());
    }

    #[test]
    fn test_off_rule_is_skipped() {
        let rules = rules_from(
            r#"
[[rules]]
name = "disabled"
when = { type = "epic" }
severity = "off"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(evaluation.findings().is_empty());
    }

    #[test]
    fn test_non_matching_rule_is_skipped() {
        let rules = rules_from(
            r#"
[[rules]]
name = "task-rule"
when = { type = "task" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        assert!(evaluation.findings().is_empty());
    }

    #[test]
    fn test_require_section_blocks_when_section_missing() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-criteria"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-section = { heading = "Success Criteria" } }
"#,
        );

        let mut missing = epic_without_req();
        missing.description = "## Goals\n\n- ship it\n".to_string();
        assert!(evaluate_local(&missing, &rules, ContentFormat::Markdown)
            .unwrap()
            .is_blocking());

        let mut present = epic_without_req();
        present.description = "## Success Criteria\n\n- [hard] REQ-01\n".to_string();
        assert!(!evaluate_local(&present, &rules, ContentFormat::Markdown)
            .unwrap()
            .is_blocking());
    }

    #[test]
    fn test_schema_needs_sections_detection() {
        let section_schema = desugar(&Assertion::RequireSection {
            heading: "Success Criteria".to_string(),
        })
        .unwrap();
        assert!(schema_needs_sections(&section_schema));

        let label_schema = desugar(&Assertion::RequireLabel {
            label: "req:*".to_string(),
            min: Some(1),
            max: None,
        })
        .unwrap();
        assert!(!schema_needs_sections(&label_schema));
    }

    #[test]
    fn test_no_body_rule_does_not_parse_description() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-req"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }
"#,
        );
        let mut issue = epic_without_req();
        issue.description = "## Success Criteria\n\n- [hard] REQ-01\n".to_string();

        let resolved: Vec<_> = rules
            .matching_rules(&issue)
            .into_iter()
            .filter(|r| r.scope == RuleScope::Local && r.severity != Severity::Off)
            .filter_map(rule_schema)
            .collect();
        assert!(
            !resolved.iter().any(schema_needs_sections),
            "a label-only rule must not require body parsing"
        );

        let projection = build_projection(&issue, false, ContentFormat::Markdown).unwrap();
        assert!(projection.sections.is_none());
    }

    #[test]
    fn test_doc_type_rule_uses_doc_types_not_body() {
        let rules = rules_from(
            r#"
[[rules]]
name = "task-needs-design"
when = { type = "task" }
severity = "error"
enforce = true
assert = { require-doc-type = { doc-type = "design" } }
"#,
        );
        let mut task = fixture_issue("A task".to_string(), String::new());
        task.labels = vec!["type:task".to_string()];
        assert!(evaluate_local(&task, &rules, ContentFormat::Markdown)
            .unwrap()
            .is_blocking());

        task.documents
            .push(document_reference_typed("d.md", "design"));
        assert!(!evaluate_local(&task, &rules, ContentFormat::Markdown)
            .unwrap()
            .is_blocking());
    }

    #[test]
    fn test_multiple_blocking_rules_listed_once_each() {
        let rules = rules_from(
            r#"
[[rules]]
name = "needs-req"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "req:*", min = 1 } }

[[rules]]
name = "needs-owner"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-label = { label = "owner:*", min = 1 } }
"#,
        );
        let evaluation =
            evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap();
        let mut blocking = evaluation.blocking_rules();
        blocking.sort();
        assert_eq!(blocking, vec!["needs-owner", "needs-req"]);
    }

    #[test]
    fn test_write_path_renders_actionable_section_message() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-criteria"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-section = { heading = "Success Criteria" } }
"#,
        );
        let mut empty = epic_without_req();
        empty.description = "## Success Criteria\n\nWe will ship a great product.\n".to_string();
        let evaluation = evaluate_local(&empty, &rules, ContentFormat::Markdown).unwrap();
        let message = evaluation
            .findings()
            .into_iter()
            .map(|f| f.message.clone())
            .find(|m| m.contains("no list items"))
            .unwrap_or_else(|| panic!("expected an actionable empty-section message"));
        assert!(message.contains("section 'Success Criteria'"), "{message}");
        assert!(
            message.contains("must be Markdown bullets (lines starting with '- ')"),
            "{message}"
        );
    }

    #[test]
    fn test_write_path_did_you_mean_on_typo_heading() {
        let rules = rules_from(
            r#"
[[rules]]
name = "epic-needs-criteria"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { require-section = { heading = "Success Criteria" } }
"#,
        );
        let mut typo = epic_without_req();
        typo.description = "## Sucess Criteria\n\n- [hard] REQ-01: x\n".to_string();
        let evaluation = evaluate_local(&typo, &rules, ContentFormat::Markdown).unwrap();
        assert!(
            evaluation
                .findings()
                .into_iter()
                .any(|f| f.message.contains("did you mean 'Sucess Criteria'?")),
            "expected a did-you-mean hint, got {:?}",
            evaluation.findings()
        );
    }

    #[test]
    fn test_invalid_schema_surfaces_error() {
        let toml = r#"
[[rules]]
name = "bad"
when = { type = "epic" }
severity = "error"
enforce = true
assert = { json-schema = "schemas/bad.json" }
"#;
        let rules = crate::declarations::rules::RuleSet::parse(
            toml,
            None,
            [(
                "schemas/bad.json".to_string(),
                br#"{ "type": "not-a-type" }"#.to_vec(),
            )],
        )
        .unwrap();
        let err = evaluate_local(&epic_without_req(), &rules, ContentFormat::Markdown).unwrap_err();
        assert!(matches!(err, LocalEvalError::Compile(_)));
    }
}
