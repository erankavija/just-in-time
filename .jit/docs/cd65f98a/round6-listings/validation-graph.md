# crates/jit/src/validation/graph.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Full audit table for all 629 comment lines (`/tmp/jit-cd65f98a-audit-4573_uc8/validation-graph-audit.md#part-a`).

| Original line | Decision | Home |
|---:|---|---|
| 227 | Delete the duplicate dependency-shape doctest | `test_dependency_shape_violated` (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-cd65f98a-validation-graph/crates/jit/src/validation/graph.rs:1832`) |
| 425 | Keep the binding label-uniqueness contract verbatim | Collision semantics (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-cd65f98a-validation-graph/crates/jit/src/validation/graph.rs:284`) |

## Part B

Empty. The intake diff against `c99fc88ee` had no deletions.

## Edits

Line-by-line edit log (`/tmp/jit-cd65f98a-audit-4573_uc8/validation-graph-audit.md#edits`).

`kept: 126, deleted: 503, restored: 0`. Of the kept lines, 12 had sentence text removed.

`git diff --check` passed. The comment-stripped source matched the start commit. The read-only rustfmt check reported 20 adjustment sites, including a closure rewrite in gate recency. Those adjustments are outside the requested comment-only edits.

## Full audit tables (the auditor wrote them to a side file)

# Part A

The line column uses the intake `grep -n '//'` numbering. Homes use current line numbers. A keep row with an entry in the edit log retained part of its original comment.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | <code>//! Graph / aggregate rule evaluation.</code> | keep | orientation | crates/jit/src/validation/graph.rs:1 |
| 2 | <code>//!</code> | delete | Separator for removed prose | restates |
| 3 | <code>//! These rule kinds need cross-issue context and therefore run in</code> | keep | orientation | crates/jit/src/validation/graph.rs:2 |
| 4 | <code>//! `jit validate`, gate checkers, and at state transitions, where enforcing</code> | keep | orientation | crates/jit/src/validation/graph.rs:3 |
| 5 | <code>//! failures block the transition. They never run on plain field writes:</code> | keep | orientation | crates/jit/src/validation/graph.rs:4 (removed text: crates/jit/src/validation/local.rs:191) |
| 6 | <code>//!</code> | delete | Separator for removed prose | restates |
| 7 | <code>//! - **`label-coverage`** — every canonical criterion id declared in a source</code> | delete | Coverage requirement | crates/jit/src/declarations/rules.rs:546 |
| 8 | <code>//!   issue's `## Success Criteria` section is satisfied by at least one related</code> | delete | Coverage requirement | crates/jit/src/declarations/rules.rs:546 |
| 9 | <code>//!   child issue (via a `satisfies:&lt;container-short-id&gt;/&lt;id&gt;` label) in a</code> | delete | Accepted credit syntax | crates/jit/src/validation/graph.rs:32 |
| 10 | <code>//!   configurable state.</code> | delete | Optional child state | crates/jit/src/validation/graph.rs:358 |
| 11 | <code>//! - **`label-reference`** — a `from`-namespace reference (e.g. `implements:REQ</code> | delete | Reference rule | crates/jit/src/declarations/rules.rs:741 |
| 12 | <code>//!   resolves to a `to`-namespace source (e.g. `req:REQ-01`) that is actually</code> | delete | Reference rule | crates/jit/src/declarations/rules.rs:741 |
| 13 | <code>//!   declared somewhere in a configurable scope.</code> | delete | Reference rule | crates/jit/src/declarations/rules.rs:741 |
| 14 | <code>//! - **`dependency-shape`** — issues matching a rule's selector must (or should</code> | delete | Target-selector requirement | crates/jit/src/declarations/rules.rs:764 |
| 15 | <code>//!   depend on at least one issue matching a target selector, evaluated over th</code> | delete | Target-selector requirement | crates/jit/src/declarations/rules.rs:764 |
| 16 | <code>//!   dependency DAG through the [`IssueView`] neighbour index.</code> | delete | Indexed traversal | crates/jit/src/domain/queries.rs:519 |
| 17 | <code>//! - **`gate-recency`** — an issue's recorded gate results must be no older tha</code> | delete | Recency and injected clock | crates/jit/src/declarations/rules.rs:561 |
| 18 | <code>//!   a configured age, computed against `GateState.updated_at` and an injected</code> | delete | Recency and injected clock | crates/jit/src/declarations/rules.rs:561 |
| 19 | <code>//!   `now` (the engine never reads wall-clock).</code> | delete | Recency and injected clock | crates/jit/src/declarations/rules.rs:561 |
| 20 | <code>//!</code> | delete | Separator for removed prose | restates |
| 21 | <code>//! # Entry point</code> | delete | Repeats adjacent code or item purpose | restates |
| 22 | <code>//!</code> | delete | Separator for removed prose | restates |
| 23 | <code>//! [`evaluate_graph`] takes the graph rules to run and the full issue set</code> | delete | Evaluation inputs and result count | crates/jit/src/validation/graph.rs:141 |
| 24 | <code>//! (typically `store.list_issues()`), and returns a [`Finding`] per violation.</code> | delete | Evaluation inputs and result count | crates/jit/src/validation/graph.rs:141 |
| 25 | <code>//! Reading the store happens at the call boundary (the validate / gate-checker</code> | delete | Repository passes in issues | crates/jit/src/validation/repository.rs:824 |
| 26 | <code>//! context); the evaluation itself is a pure function of the issue set, so it i</code> | delete | Evaluator purity | crates/jit/src/validation/graph.rs:147 |
| 27 | <code>//! trivially testable with constructed [`Issue`] lists.</code> | delete | Evaluator purity | crates/jit/src/validation/graph.rs:147 |
| 28 | <code>//!</code> | delete | Separator for removed prose | restates |
| 29 | <code>//! # Configuration</code> | delete | Repeats adjacent code or item purpose | restates |
| 30 | <code>//!</code> | delete | Separator for removed prose | restates |
| 31 | <code>//! Assertion options are typed and validated at rule load. Unusable runtime</code> | delete | Typed payload validation | crates/jit/src/declarations/rules.rs:1430 |
| 32 | <code>//! context, such as an unresolved container pointer or an unavailable content</code> | delete | Invalid container pointer | crates/jit/src/validation/graph.rs:362 |
| 33 | <code>//! parser, surfaces as a `config-error` finding attributed to the rule.</code> | delete | Invalid runtime context attribution | crates/jit/src/validation/graph.rs:98 |
| 34 | <code>//!</code> | delete | Separator for removed prose | restates |
| 35 | <code>//! # Purity &amp; layering</code> | delete | Repeats adjacent code or item purpose | restates |
| 36 | <code>//!</code> | delete | Separator for removed prose | restates |
| 37 | <code>//! Evaluation is a deterministic function of the issue slice. The caller reads</code> | delete | Evaluator purity | crates/jit/src/validation/graph.rs:147 |
| 38 | <code>//! the store; nothing here touches the filesystem.</code> | delete | Evaluator purity | crates/jit/src/validation/graph.rs:147 |
| 66 | <code>/// Whether a link `label` credits criterion `id` owned by `scope_id`.</code> | delete | Repeats adjacent code or item purpose | restates |
| 67 | <code>///</code> | delete | Separator for removed prose | restates |
| 68 | <code>/// The single matcher behind `label-coverage` and `criteria-to-check`. Only a</code> | delete | Repeats adjacent code or item purpose | restates |
| 69 | <code>/// label that names the criterion's owner credits it:</code> | delete | Owner-qualified forms | crates/jit/src/validation/graph.rs:32 |
| 70 | <code>///</code> | delete | Separator for removed prose | restates |
| 71 | <code>/// - **Qualified** `&lt;namespace&gt;:&lt;scope&gt;/&lt;self-id&gt;` — credited iff `scope` names</code> | keep | contract | crates/jit/src/validation/graph.rs:32 |
| 72 | <code>///   `scope_id` by id prefix and `self-id` equals `id`.</code> | keep | contract | crates/jit/src/validation/graph.rs:33 |
| 73 | <code>/// - **`@`-address** `&lt;namespace&gt;:@…` — parsed by</code> | keep | contract | crates/jit/src/validation/graph.rs:34 |
| 74 | <code>///   [`parse_kind_segmented_address`]; only the issue form</code> | keep | contract | crates/jit/src/validation/graph.rs:35 |
| 75 | <code>///   `@/issue/&lt;short-id&gt;/&lt;kind&gt;/&lt;self-id&gt;` credits using its issue scope and</code> | keep | contract | crates/jit/src/validation/graph.rs:36 |
| 76 | <code>///   self-id; the kind is ignored. Project-scoped forms and parse errors never</code> | keep | contract | crates/jit/src/validation/graph.rs:37 |
| 77 | <code>///   credit.</code> | keep | contract | crates/jit/src/validation/graph.rs:38 |
| 78 | <code>///</code> | delete | Separator for removed prose | restates |
| 79 | <code>/// An unqualified `&lt;namespace&gt;:&lt;id&gt;` names no owner, so it credits nothing</code> | delete | Unqualified-link diagnostics and credit semantics | crates/jit/src/domain/item.rs:997 |
| 80 | <code>/// and validation reports it as unqualified.</code> | delete | Unqualified-link diagnostics and credit semantics | crates/jit/src/domain/item.rs:997 |
| 102 | <code>/// The label namespaces through which `rules` credit criteria: each active</code> | keep | contract | crates/jit/src/validation/graph.rs:60 |
| 103 | <code>/// `label-coverage` rule's `satisfies-namespace` (default included) and each</code> | keep | contract | crates/jit/src/validation/graph.rs:61 |
| 104 | <code>/// `criteria-to-check` rule's `check-namespace`.</code> | keep | contract | crates/jit/src/validation/graph.rs:62 |
| 121 | <code>/// The namespaces whose labels credit an issue-scoped item: the</code> | keep | contract | crates/jit/src/validation/graph.rs:79 |
| 122 | <code>/// [`coverage_credit_namespaces`] of `rules` plus the link namespaces of every</code> | keep | contract | crates/jit/src/validation/graph.rs:80 |
| 123 | <code>/// issue-scope item kind.</code> | keep | contract | crates/jit/src/validation/graph.rs:81 |
| 138 | <code>/// Prefix every `config-error` finding message carries, so a [`GraphFinding`]</code> | delete | Typed marker and independence from the prefix | crates/jit/src/validation/graph.rs:110 |
| 139 | <code>/// can be recognized as a config error structurally.</code> | delete | Typed marker and independence from the prefix | crates/jit/src/validation/graph.rs:110 |
| 142 | <code>/// A graph-rule [`Finding`] paired with the issue it pertains to.</code> | delete | Finding attribution | crates/jit/src/validation/graph.rs:98 |
| 143 | <code>///</code> | delete | Separator for removed prose | restates |
| 144 | <code>/// Graph rules are inherently cross-issue, so per-issue reporting needs to know</code> | delete | Structural attribution | crates/jit/src/validation/graph.rs:98 |
| 145 | <code>/// *which* issue each finding concerns. Rather than re-deriving that from the</code> | delete | Structural attribution | crates/jit/src/validation/graph.rs:98 |
| 146 | <code>/// finding's message text (a lossy substring match), [`evaluate_graph`] returns</code> | delete | Structural attribution | crates/jit/src/validation/graph.rs:98 |
| 147 | <code>/// this struct so attribution is exact and structural:</code> | delete | Structural attribution | crates/jit/src/validation/graph.rs:98 |
| 148 | <code>///</code> | delete | Separator for removed prose | restates |
| 149 | <code>/// - `issue_id` is `Some(full_id)` for a violation attributable to one specific</code> | delete | Attribution distinguished from firing issue | crates/jit/src/validation/graph.rs:101 |
| 150 | <code>///   issue (e.g. the source issue whose criterion is uncovered, or whose</code> | delete | Attribution distinguished from firing issue | crates/jit/src/validation/graph.rs:101 |
| 151 | <code>///   dependency shape is wrong).</code> | delete | Attribution distinguished from firing issue | crates/jit/src/validation/graph.rs:101 |
| 152 | <code>/// - `issue_id` is `None` for a `config-error` finding: unusable runtime contex</code> | keep | contract | crates/jit/src/validation/graph.rs:98 |
| 153 | <code>///   pertains to the rule itself, not a single issue, and must never be silentl</code> | keep | contract | crates/jit/src/validation/graph.rs:99 |
| 154 | <code>///   dropped from a per-issue view.</code> | keep | contract | crates/jit/src/validation/graph.rs:100 |
| 155 | <code>/// - `subject` is the issue whose rule application fired the finding. It</code> | keep | contract | crates/jit/src/validation/graph.rs:101 |
| 156 | <code>///   differs from `issue_id` when `container-from-label` attributes a finding t</code> | keep | contract | crates/jit/src/validation/graph.rs:102 |
| 157 | <code>///   the resolved container, and when a config error is raised for one firing</code> | keep | contract | crates/jit/src/validation/graph.rs:103 |
| 158 | <code>///   issue; it is `None` for repo-wide findings such as `label-uniqueness`.</code> | keep | contract | crates/jit/src/validation/graph.rs:104 |
| 161 | <code>/// Full id of the issue this finding concerns, or `None` for a config-error</code> | delete | Unattributed configuration errors | crates/jit/src/validation/graph.rs:98 |
| 162 | <code>/// (which pertains to the rule, not a single issue).</code> | delete | Unattributed configuration errors | crates/jit/src/validation/graph.rs:98 |
| 164 | <code>/// Full id of the issue whose rule application fired this finding.</code> | delete | Firing issue | crates/jit/src/validation/graph.rs:101 |
| 166 | <code>/// The underlying engine finding (rule name, severity, message).</code> | delete | Finding shape | crates/jit/src/validation/engine.rs:79 |
| 168 | <code>/// Whether this finding represents unusable runtime context. Set only</code> | keep | invariant | crates/jit/src/validation/graph.rs:110 |
| 169 | <code>/// by the module-internal `config_error()` constructor; never set by</code> | keep | invariant | crates/jit/src/validation/graph.rs:111 |
| 170 | <code>/// `for_issue()` or `unattributed()`. Guards read this field directly rather</code> | keep | invariant | crates/jit/src/validation/graph.rs:112 |
| 171 | <code>/// than scanning `finding.message` for a prefix.</code> | keep | invariant | crates/jit/src/validation/graph.rs:113 |
| 176 | <code>/// A finding attributed to, and fired by, a specific issue id.</code> | delete | Repeats adjacent code or item purpose | restates |
| 186 | <code>/// A finding not attributable to a single issue (e.g. a repo-wide</code> | delete | Repo-wide findings | crates/jit/src/validation/graph.rs:104 |
| 187 | <code>/// `label-uniqueness` collision). This is NOT a config-error finding;</code> | delete | Repo-wide findings | crates/jit/src/validation/graph.rs:104 |
| 188 | <code>/// config errors are produced by the module-internal `config_error()`</code> | delete | Config-error constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 189 | <code>/// constructor, which sets the typed `is_config_error` field.</code> | delete | Config-error constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 199 | <code>/// Whether this finding is a `config-error` (unusable runtime context).</code> | delete | Typed marker | crates/jit/src/validation/graph.rs:110 |
| 200 | <code>///</code> | delete | Separator for removed prose | restates |
| 201 | <code>/// Config errors are produced by the module-internal `config_error()`</code> | delete | Config-error constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 202 | <code>/// constructor, which sets the typed `is_config_error` field. Guards read</code> | delete | Config-error constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 203 | <code>/// this field directly; the finding's message is never scanned for a prefix.</code> | delete | Config-error constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 204 | <code>/// Config errors carry no issue id and must never be silently dropped from</code> | delete | Config-error attribution and scoped visibility | crates/jit/src/validation/graph.rs:98 |
| 205 | <code>/// any per-issue view of the rule that applies.</code> | delete | Config-error attribution and scoped visibility | crates/jit/src/validation/graph.rs:98 |
| 211 | <code>/// Evaluate all graph rules over the given issue set, returning one [`Finding`]</code> | keep | contract | crates/jit/src/validation/graph.rs:141 |
| 212 | <code>/// per violation (and a `config-error` finding for unusable runtime context).</code> | keep | contract | crates/jit/src/validation/graph.rs:142 |
| 213 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:143 |
| 214 | <code>/// Only rules whose [`Rule::scope`] is [`RuleScope::Graph`] are evaluated; any</code> | keep | contract | crates/jit/src/validation/graph.rs:144 |
| 215 | <code>/// non-graph rule passed in is ignored (so callers may hand the full rule set).</code> | keep | contract | crates/jit/src/validation/graph.rs:145 |
| 216 | <code>/// Rules whose severity is [`Severity::Off`] are skipped entirely. This functio</code> | keep | contract | crates/jit/src/validation/graph.rs:146 |
| 217 | <code>/// is pure: it reads nothing but the supplied slices.</code> | keep | contract | crates/jit/src/validation/graph.rs:147 |
| 218 | <code>///</code> | delete | Separator for removed prose | restates |
| 219 | <code>/// The issue set is normally `store.list_issues()`, read by the caller at the</code> | delete | Repository caller supplies issues | crates/jit/src/validation/repository.rs:824 |
| 220 | <code>/// validate / gate-checker boundary.</code> | delete | Repository caller supplies issues | crates/jit/src/validation/repository.rs:824 |
| 221 | <code>///</code> | delete | Separator for removed prose | restates |
| 222 | <code>/// # Examples</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 223 | <code>///</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 224 | <code>/// ```</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 225 | <code>/// use jit::domain::Issue;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 226 | <code>/// use jit::domain::type_taxonomy::HierarchyConfig;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 227 | <code>/// use jit::validation::graph::evaluate_graph;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 228 | <code>/// use jit::declarations::rules::RuleSet;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 229 | <code>/// use std::path::Path;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 230 | <code>///</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 231 | <code>/// // A dependency-shape rule: every `type:task` must depend on a `type:design`</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 232 | <code>/// let toml = r#"</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 233 | <code>/// [[rules]]</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 234 | <code>/// name = "task-needs-design-dep"</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 235 | <code>/// when = { type = "task" }</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 236 | <code>/// severity = "error"</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 237 | <code>/// assert = { dependency-shape = { target = { type = "design" }, mode = "must" </code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 238 | <code>/// "#;</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 239 | <code>/// let set = RuleSet::parse(toml, None, []).unwrap();</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 240 | <code>/// let rules: Vec&lt;&amp;_&gt; = set.rules.iter().collect();</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 241 | <code>///</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 242 | <code>/// let mut task = Issue::draft(jit::test_utils::issue_id(1), "a task".into(), S</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 243 | <code>/// task.labels = vec!["type:task".into()];</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 244 | <code>/// // No design dependency -&gt; one finding, attributed to the task.</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 245 | <code>/// let findings = evaluate_graph(</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 246 | <code>///     &amp;rules,</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 247 | <code>///     &amp;[task],</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 248 | <code>///     &amp;HierarchyConfig::empty(),</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 249 | <code>///     jit::domain::ContentFormat::Markdown,</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 250 | <code>///     chrono::Utc::now(),</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 251 | <code>/// );</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 252 | <code>/// assert_eq!(findings.len(), 1);</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 253 | <code>/// assert_eq!(findings[0].finding.rule, "task-needs-design-dep");</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 254 | <code>/// ```</code> | delete | Behavior covered by test_dependency_shape_violated | crates/jit/src/validation/graph.rs:1835 |
| 255 | <code>///</code> | delete | Separator for removed prose | restates |
| 256 | <code>/// The repo's [`HierarchyConfig`] is injected here (not stored in the parsed</code> | delete | Hierarchy configuration injection | crates/jit/src/declarations/rules.rs:577 |
| 257 | <code>/// rule) and passed to any `type-hierarchy` rule during evaluation.</code> | delete | Hierarchy configuration injection | crates/jit/src/declarations/rules.rs:577 |
| 258 | <code>///</code> | delete | Separator for removed prose | restates |
| 259 | <code>/// `repo_default_format` is the repo-level default content format used to parse</code> | delete | Shared parser selection | crates/jit/src/document/parser/mod.rs:178 |
| 260 | <code>/// a source issue's criteria section (a `label-coverage` rule) when the issue</code> | delete | Shared parser selection | crates/jit/src/document/parser/mod.rs:178 |
| 261 | <code>/// carries no per-issue `content_format`. The same</code> | delete | Shared parser selection | crates/jit/src/document/parser/mod.rs:178 |
| 262 | <code>/// [`content_parser_for`] selector the write</code> | delete | Shared parser selection | crates/jit/src/document/parser/mod.rs:178 |
| 263 | <code>/// path uses is applied here, so HTML/XML sources are parsed consistently. A</code> | delete | Shared parser selection | crates/jit/src/document/parser/mod.rs:178 |
| 264 | <code>/// selected format whose parser feature is not compiled surfaces as a</code> | delete | Unavailable parser emits a configuration finding | crates/jit/src/validation/graph.rs:440 |
| 265 | <code>/// config-error finding on the source issue (no silent Markdown fallback).</code> | delete | Unavailable parser emits a configuration finding | crates/jit/src/validation/graph.rs:440 |
| 266 | <code>///</code> | delete | Separator for removed prose | restates |
| 267 | <code>/// `now` is the injected clock instant against which `gate-recency` rules compu</code> | delete | Injected clock and age reference | crates/jit/src/declarations/rules.rs:561 |
| 268 | <code>/// each gate result's age. The engine stays pure and deterministic because the</code> | delete | Injected clock and age reference | crates/jit/src/declarations/rules.rs:561 |
| 269 | <code>/// clock is supplied by the caller. Callers pass `Utc::now()` at the</code> | delete | Injected clock and age reference | crates/jit/src/declarations/rules.rs:561 |
| 270 | <code>/// boundary; tests pass a fixed instant.</code> | delete | Injected clock and age reference | crates/jit/src/declarations/rules.rs:561 |
| 288 | <code>/// Evaluate firing subjects against complete repository context.</code> | keep | contract | crates/jit/src/validation/graph.rs:165 |
| 301 | <code>/// Explain why a selected rule cannot be applied to one issue.</code> | delete | Repeats adjacent code or item purpose | restates |
| 302 | <code>///</code> | delete | Separator for removed prose | restates |
| 303 | <code>/// This pure selection boundary is shared by the live CLI and captured gate</code> | keep | rationale | crates/jit/src/validation/graph.rs:178 |
| 304 | <code>/// checker. Callers turn the returned message into an error-severity finding;</code> | keep | rationale | crates/jit/src/validation/graph.rs:179 |
| 305 | <code>/// the evaluator itself intentionally treats selection as already validated.</code> | keep | rationale | crates/jit/src/validation/graph.rs:180 |
| 323 | <code>/// Select one configured graph rule for a selected issue.</code> | delete | Repeats adjacent code or item purpose | restates |
| 324 | <code>///</code> | delete | Separator for removed prose | restates |
| 325 | <code>/// This keeps rule lookup and the non-vacuous selection contract identical for</code> | delete | Shared selection and caller-owned reporting | crates/jit/src/validation/graph.rs:178 |
| 326 | <code>/// live and captured validation. The caller owns how the returned error becomes</code> | delete | Shared selection and caller-owned reporting | crates/jit/src/validation/graph.rs:178 |
| 327 | <code>/// a command- or gate-level finding.</code> | delete | Shared selection and caller-owned reporting | crates/jit/src/validation/graph.rs:178 |
| 344 | <code>/// Repository context supplied to pure graph evaluation.</code> | delete | Repeats adjacent code or item purpose | restates |
| 347 | <code>/// Issues available to relationship and declaration-aware assertions,</code> | delete | Complete evaluation context | crates/jit/src/validation/graph.rs:165 |
| 348 | <code>/// whose neighbours resolve through the index.</code> | delete | Complete evaluation context | crates/jit/src/validation/graph.rs:165 |
| 350 | <code>/// Repository hierarchy used by type-hierarchy assertions.</code> | delete | Injected hierarchy configuration | crates/jit/src/declarations/rules.rs:577 |
| 352 | <code>/// Default content format used for criteria parsing.</code> | delete | Default parser format | crates/jit/src/document/parser/mod.rs:178 |
| 354 | <code>/// Clock supplied to recency assertions.</code> | delete | Injected recency clock | crates/jit/src/declarations/rules.rs:561 |
| 358 | <code>/// Evaluate a single graph rule, dispatching on its assertion kind.</code> | delete | Repeats adjacent code or item purpose | restates |
| 416 | <code>// Non-graph kinds are never dispatched here (filtered by scope), but be</code> | delete | Graph scope filtering | crates/jit/src/validation/graph.rs:144 |
| 417 | <code>// exhaustive and total rather than panic.</code> | delete | Graph scope filtering | crates/jit/src/validation/graph.rs:144 |
| 422 | <code>/// Evaluate a `label-uniqueness` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 423 | <code>///</code> | delete | Separator for removed prose | restates |
| 424 | <code>/// Every value in the configured namespace must appear on at most one matching</code> | keep | contract | crates/jit/src/validation/graph.rs:283 |
| 425 | <code>/// issue. If two or more matching issues carry `namespace:&lt;value&gt;`, one finding</code> | keep | contract | crates/jit/src/validation/graph.rs:284 |
| 426 | <code>/// is produced per colliding value, naming the value and the short-ids of all</code> | keep | contract | crates/jit/src/validation/graph.rs:285 |
| 427 | <code>/// colliding issues.</code> | keep | contract | crates/jit/src/validation/graph.rs:286 |
| 428 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:287 |
| 429 | <code>/// The evaluation is a single pass: one `HashMap&lt;value, Vec&lt;issue id&gt;&gt;` is</code> | delete | Repeats adjacent code or item purpose | restates |
| 430 | <code>/// built over the matching issue slice, and groups with length &gt;= 2 are</code> | delete | Repeats adjacent code or item purpose | restates |
| 431 | <code>/// reported. This is O(n * k) in issues and labels per issue — no N² scan.</code> | delete | Complexity claim omits the output sort | restates |
| 432 | <code>///</code> | delete | Separator for removed prose | restates |
| 433 | <code>/// # Rule-wide semantics</code> | delete | Repeats adjacent code or item purpose | restates |
| 434 | <code>///</code> | delete | Separator for removed prose | restates |
| 435 | <code>/// This kind is always `scope = "all"` (validated at load). It is therefore</code> | delete | Sole supported scope | crates/jit/src/declarations/rules.rs:818 |
| 436 | <code>/// repo-wide and must NOT run at transition time (only in `jit validate`).</code> | delete | Transition exclusion | crates/jit/src/validation/graph.rs:288 |
| 437 | <code>/// `Assertion::is_repo_wide_at_transition` returns `true` for this variant so</code> | keep | contract | crates/jit/src/validation/graph.rs:288 |
| 438 | <code>/// the transition enforcer skips it automatically.</code> | keep | contract | crates/jit/src/validation/graph.rs:289 |
| 439 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:290 |
| 440 | <code>/// # Finding format</code> | delete | Repeats adjacent code or item purpose | restates |
| 441 | <code>///</code> | delete | Separator for removed prose | restates |
| 442 | <code>/// `"label 'req:REQ-01' is declared by multiple issues: abc1 def2"` — names</code> | keep | contract | crates/jit/src/validation/graph.rs:291 |
| 443 | <code>/// the value and the short-ids of all declaring issues (space-separated, in</code> | keep | contract | crates/jit/src/validation/graph.rs:292 |
| 444 | <code>/// the order they appear in the issue slice). One finding per colliding value.</code> | keep | contract | crates/jit/src/validation/graph.rs:293 (removed text: crates/jit/src/validation/graph.rs:283) |
| 446 | <code>// Single pass: collect the ids of every matching issue that carries each</code> | delete | Collision grouping semantics | crates/jit/src/validation/graph.rs:283 |
| 447 | <code>// value in the namespace.</code> | delete | Collision grouping semantics | crates/jit/src/validation/graph.rs:283 |
| 459 | <code>// Report one finding per value owned by 2 or more issues. Sort by value</code> | keep | rationale | crates/jit/src/validation/graph.rs:306 (removed text: crates/jit/src/validation/graph.rs:283) |
| 460 | <code>// for deterministic output regardless of HashMap iteration order.</code> | keep | rationale | crates/jit/src/validation/graph.rs:307 |
| 484 | <code>/// Build a [`Finding`] carrying this rule's name and severity.</code> | delete | Repeats adjacent code or item purpose | restates |
| 493 | <code>/// Build a [`GraphFinding`] attributed to `issue_id` for this rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 498 | <code>/// Attribute unusable runtime context, raised while applying the rule to</code> | delete | Configuration failure attribution and subject | crates/jit/src/validation/graph.rs:98 |
| 499 | <code>/// `subject`, to the rule rather than a single issue.</code> | delete | Configuration failure attribution and subject | crates/jit/src/validation/graph.rs:98 |
| 500 | <code>///</code> | delete | Separator for removed prose | restates |
| 501 | <code>/// This is the only constructor that sets `is_config_error: true` on the result</code> | delete | Typed marker constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 502 | <code>/// guards read that typed field rather than scanning `finding.message` for a</code> | delete | Typed marker constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 503 | <code>/// prefix.</code> | delete | Typed marker constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 513 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 514 | <code>// label-coverage</code> | delete | Banner without evidence | restates |
| 515 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 517 | <code>/// Evaluate a `label-coverage` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 518 | <code>///</code> | delete | Separator for removed prose | restates |
| 519 | <code>/// Every canonical criterion id declared in the **container** issue's</code> | delete | Criterion coverage requirement | crates/jit/src/declarations/rules.rs:546 |
| 520 | <code>/// success-criteria section must be satisfied by at least one related child</code> | delete | Criterion coverage requirement | crates/jit/src/declarations/rules.rs:546 |
| 521 | <code>/// carrying `satisfies:&lt;container-short-id&gt;/&lt;id&gt;` (or the equivalent</code> | delete | Accepted credit syntax | crates/jit/src/validation/graph.rs:32 |
| 522 | <code>/// `@/issue/…` address), optionally in a required state.</code> | delete | Accepted credit syntax | crates/jit/src/validation/graph.rs:32 |
| 523 | <code>/// The issues whose criteria are checked are those matching the rule's</code> | keep | contract | crates/jit/src/validation/graph.rs:353 |
| 524 | <code>/// [`Rule::when`] selector (the *firing* issues); by default the firing issue i</code> | keep | contract | crates/jit/src/validation/graph.rs:354 |
| 525 | <code>/// its own container, but `container-from-label` can redirect the criteria sour</code> | keep | contract | crates/jit/src/validation/graph.rs:355 |
| 526 | <code>/// to another issue.</code> | keep | contract | crates/jit/src/validation/graph.rs:356 |
| 527 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:357 |
| 528 | <code>/// Unlike the per-issue `criteria-to-check` / `criteria-label-match` rules, thi</code> | delete | Transitive traversal rationale | crates/jit/src/validation/graph.rs:534 |
| 529 | <code>/// rule's child search is **transitive**: it walks the dependency subtree (via</code> | delete | Transitive traversal rationale | crates/jit/src/validation/graph.rs:534 |
| 530 | <code>/// [`children_of`]) so a criterion satisfied by a non-sink issue deep in a</code> | delete | Transitive traversal rationale | crates/jit/src/validation/graph.rs:534 |
| 531 | <code>/// transitively-reduced DAG is still credited.</code> | delete | Transitive traversal rationale | crates/jit/src/validation/graph.rs:534 |
| 532 | <code>///</code> | delete | Separator for removed prose | restates |
| 533 | <code>/// # Config keys</code> | delete | Repeats adjacent code or item purpose | restates |
| 534 | <code>///</code> | delete | Separator for removed prose | restates |
| 535 | <code>/// - `criteria-section` (string, optional, default `"success_criteria"`):</code> | delete | Default criteria section | crates/jit/src/declarations/rules.rs:698 |
| 536 | <code>///   projection slug of the section whose list items hold the criteria.</code> | delete | Default criteria section | crates/jit/src/declarations/rules.rs:698 |
| 537 | <code>/// - `marker` (string, optional): when set, only items whose text begins with</code> | delete | Marker filtering | crates/jit/src/validation/graph.rs:494 |
| 538 | <code>///   this marker (e.g. `"[hard]"`) are required; others are ignored.</code> | delete | Marker filtering | crates/jit/src/validation/graph.rs:494 |
| 539 | <code>/// - `id-pattern` (string, optional, default [`crate::declarations::rules::DEFA</code> | delete | Default coverage ID pattern | crates/jit/src/declarations/rules.rs:704 |
| 540 | <code>///   regex that extracts the criterion id from an item's text.</code> | delete | Default coverage ID pattern | crates/jit/src/declarations/rules.rs:704 |
| 541 | <code>/// - `satisfies-namespace` (string, optional, default `"satisfies"`): label</code> | delete | Default coverage namespace | crates/jit/src/declarations/rules.rs:712 |
| 542 | <code>///   namespace on children whose value names the satisfied criterion (see</code> | delete | Default coverage namespace | crates/jit/src/declarations/rules.rs:712 |
| 543 | <code>///   [`label_credits_id`]).</code> | delete | Credit matching contract | crates/jit/src/validation/graph.rs:32 |
| 544 | <code>/// - `child-state` (string, optional): when set, a satisfying child must be in</code> | keep | contract | crates/jit/src/validation/graph.rs:358 |
| 545 | <code>///   this lifecycle state (a [`State`](crate::domain::State) token).</code> | keep | contract | crates/jit/src/validation/graph.rs:359 |
| 546 | <code>///   **Absent means any state**; there is no wildcard token.</code> | keep | contract | crates/jit/src/validation/graph.rs:360 |
| 547 | <code>/// - `child-link` (string, optional, default [`ChildLink::Dependents`]): how a</code> | delete | Default child relationship | crates/jit/src/declarations/rules.rs:719 |
| 548 | <code>///   child relates to the container, as a [`ChildLink`] token. For a</code> | delete | Default child relationship | crates/jit/src/declarations/rules.rs:719 |
| 549 | <code>///   directional link the walk is a transitive closure in that direction.</code> | delete | Directional transitive child relations | crates/jit/src/declarations/rules.rs:728 |
| 550 | <code>/// - `child-type-exclude` (array of strings, optional): bare `type:` names that</code> | delete | Excluded types bound traversal | crates/jit/src/declarations/rules.rs:691 |
| 551 | <code>///   are dropped from coverage candidates AND act as a traversal boundary (the</code> | delete | Excluded types bound traversal | crates/jit/src/declarations/rules.rs:691 |
| 552 | <code>///   walk does not descend through them).</code> | delete | Excluded types bound traversal | crates/jit/src/declarations/rules.rs:691 |
| 553 | <code>/// - `container-from-label` (string, optional): label namespace whose value on </code> | delete | Container indirection | crates/jit/src/validation/graph.rs:353 |
| 554 | <code>///   firing issue names the criteria-bearing container, so a rule keyed on one</code> | delete | Container indirection | crates/jit/src/validation/graph.rs:353 |
| 555 | <code>///   issue type can evaluate another issue's criteria (container indirection).</code> | delete | Container indirection | crates/jit/src/validation/graph.rs:353 |
| 556 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:361 |
| 557 | <code>/// One finding is produced per uncovered criterion id per container. An unresol</code> | keep | contract | crates/jit/src/validation/graph.rs:362 |
| 558 | <code>/// `container-from-label` pointer yields a single `config-error` finding.</code> | keep | contract | crates/jit/src/validation/graph.rs:363 |
| 559 | <code>/// Malformed assertion configuration is rejected at rule load.</code> | delete | Typed payload load failures | crates/jit/src/declarations/rules.rs:1430 |
| 594 | <code>// The criteria-bearing container is the firing issue itself, unless</code> | delete | Firing issue and redirected container | crates/jit/src/validation/graph.rs:353 |
| 595 | <code>// container indirection redirects to the issue named by the firing</code> | delete | Firing issue and redirected container | crates/jit/src/validation/graph.rs:353 |
| 596 | <code>// issue's `&lt;container_ns&gt;:&lt;id&gt;` label. An unresolvable or</code> | delete | Firing issue and redirected container | crates/jit/src/validation/graph.rs:353 |
| 597 | <code>// ambiguous pointer is a config error (never a silent pass).</code> | delete | Unresolved pointer finding | crates/jit/src/validation/graph.rs:362 |
| 640 | <code>// Select the parser per container issue (content_format -&gt; repo</code> | delete | Parser precedence | crates/jit/src/document/parser/mod.rs:178 |
| 641 | <code>// default -&gt; ContentFormat::DEFAULT). A feature-not-compiled selection surfaces</code> | keep | contract | crates/jit/src/validation/graph.rs:440 (removed text: crates/jit/src/document/parser/mod.rs:178) |
| 642 | <code>// single config-error finding rather than parsing wrongly.</code> | keep | contract | crates/jit/src/validation/graph.rs:441 |
| 687 | <code>/// Human-readable description of a child link for a finding message.</code> | delete | Repeats adjacent code or item purpose | restates |
| 696 | <code>/// Extract the canonical criterion ids from a source issue's criteria section.</code> | delete | Repeats adjacent code or item purpose | restates |
| 697 | <code>///</code> | delete | Separator for removed prose | restates |
| 698 | <code>/// The section is located by `section_slug` in the (lazily parsed) projection.</code> | delete | Repeats adjacent code or item purpose | restates |
| 699 | <code>/// For each list item, if `marker` is set the item must start with it — tolerat</code> | keep | contract | crates/jit/src/validation/graph.rs:494 |
| 700 | <code>/// one leading GitHub-style checkbox token ahead of the marker (see</code> | keep | contract | crates/jit/src/validation/graph.rs:495 |
| 701 | <code>/// [`text_after_checkbox`]) — and the first match of `id_pattern` in the item t</code> | keep | contract | crates/jit/src/validation/graph.rs:496 |
| 702 | <code>/// is the criterion id. Ids are returned de-duplicated in first-seen order.</code> | keep | contract | crates/jit/src/validation/graph.rs:497 |
| 703 | <code>///</code> | delete | Separator for removed prose | restates |
| 704 | <code>/// The issue's own [`description`](crate::domain::Issue) is parsed with the</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 705 | <code>/// [`ContentParser`](crate::document::ContentParser) selected by [`content_pars</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 706 | <code>/// `repo_default_format` → else [`ContentFormat::DEFAULT`]. A selected format</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 707 | <code>/// whose parser feature is not compiled returns</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 708 | <code>/// [`ContentParserError`](crate::document::ContentParserError) rather than a</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 709 | <code>/// silent Markdown fallback, so the caller can surface it as a finding.</code> | delete | Parser precedence and feature errors | crates/jit/src/document/parser/mod.rs:178 |
| 736 | <code>/// Whether `issue`'s `type:` label is one of the excluded type names.</code> | delete | Repeats adjacent code or item purpose | restates |
| 737 | <code>///</code> | delete | Separator for removed prose | restates |
| 738 | <code>/// `excluded` holds bare type names (e.g. `"breakdown"`); an issue is excluded</code> | keep | contract | crates/jit/src/validation/graph.rs:524 |
| 739 | <code>/// when it carries `type:&lt;name&gt;` for any of them.</code> | keep | contract | crates/jit/src/validation/graph.rs:525 |
| 745 | <code>/// The candidate child issues for a source under the given link semantics,</code> | keep | contract | crates/jit/src/validation/graph.rs:531 |
| 746 | <code>/// walked **transitively** through the dependency DAG.</code> | keep | contract | crates/jit/src/validation/graph.rs:532 |
| 747 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:533 |
| 748 | <code>/// For the directional links the walk is a transitive closure: from `source`</code> | delete | Directional transitive child relations | crates/jit/src/declarations/rules.rs:728 |
| 749 | <code>/// it follows dependency edges in the link's direction (`Dependents` = issues</code> | delete | Directional transitive child relations | crates/jit/src/declarations/rules.rs:728 |
| 750 | <code>/// that depend on the frontier; `Dependencies` = issues the frontier depends on</code> | delete | Directional transitive child relations | crates/jit/src/declarations/rules.rs:728 |
| 751 | <code>/// and keeps descending. This lets a `label-coverage` rule credit a satisfying</code> | keep | rationale | crates/jit/src/validation/graph.rs:534 (removed text: crates/jit/src/declarations/rules.rs:728) |
| 752 | <code>/// issue anywhere in the transitive subtree — necessary because the DAG is kept</code> | keep | rationale | crates/jit/src/validation/graph.rs:535 |
| 753 | <code>/// transitively reduced, so a container links only to its immediate (sink)</code> | keep | rationale | crates/jit/src/validation/graph.rs:536 |
| 754 | <code>/// children and a criterion satisfied deeper would otherwise read as uncovered.</code> | keep | rationale | crates/jit/src/validation/graph.rs:537 |
| 755 | <code>///</code> | keep | rationale | crates/jit/src/validation/graph.rs:538 |
| 756 | <code>/// `exclude_types` bounds the walk: a reached issue whose `type:` label is in t</code> | delete | Rejected nodes are omitted and bound traversal | crates/jit/src/domain/queries.rs:519 |
| 757 | <code>/// set is **dropped from the candidates** *and* the walk **does not descend</code> | delete | Rejected nodes are omitted and bound traversal | crates/jit/src/domain/queries.rs:519 |
| 758 | <code>/// through it** (it is a traversal boundary). In a bracket the boundary is the</code> | keep | rationale | crates/jit/src/validation/graph.rs:539 (removed text: crates/jit/src/domain/queries.rs:519) |
| 759 | <code>/// `type:breakdown` node, so coverage collects exactly the impl interior betwee</code> | keep | rationale | crates/jit/src/validation/graph.rs:540 |
| 760 | <code>/// the container and the breakdown node.</code> | keep | rationale | crates/jit/src/validation/graph.rs:541 |
| 761 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:542 |
| 762 | <code>/// `ChildLink::Any` has no traversal notion: it returns every other issue</code> | keep | contract | crates/jit/src/validation/graph.rs:543 |
| 763 | <code>/// carrying a label in `credit_namespace`, the only issues that can credit a</code> | keep | contract | crates/jit/src/validation/graph.rs:544 |
| 764 | <code>/// criterion, and still drops excluded types.</code> | keep | contract | crates/jit/src/validation/graph.rs:545 |
| 784 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 785 | <code>// label-reference</code> | delete | Banner without evidence | restates |
| 786 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 788 | <code>/// Evaluate a `label-reference` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 789 | <code>///</code> | delete | Separator for removed prose | restates |
| 790 | <code>/// Every issue matching the rule's selector and carrying a `from`-namespace</code> | delete | Reference rule | crates/jit/src/declarations/rules.rs:741 |
| 791 | <code>/// reference label must have each referenced value declared as a `to`-namespace</code> | delete | Reference rule | crates/jit/src/declarations/rules.rs:741 |
| 792 | <code>/// source within the configured scope. One finding is produced per dangling</code> | keep | contract | crates/jit/src/validation/graph.rs:566 (removed text: crates/jit/src/declarations/rules.rs:741) |
| 793 | <code>/// reference.</code> | keep | contract | crates/jit/src/validation/graph.rs:567 |
| 837 | <code>/// Outcome of resolving a `container-from-label` value to a container issue.</code> | delete | Repeats adjacent code or item purpose | restates |
| 839 | <code>/// Exactly one issue resolved.</code> | delete | Repeats adjacent code or item purpose | restates |
| 841 | <code>/// More than one issue has the pointer as its short id.</code> | delete | Exact short-ID collision | crates/jit/src/validation/graph.rs:617 |
| 843 | <code>/// No issue in the slice matched the pointer.</code> | delete | Repeats adjacent code or item purpose | restates |
| 847 | <code>/// Resolve an exact short id, reporting collisions as ambiguous.</code> | keep | contract | crates/jit/src/validation/graph.rs:617 |
| 859 | <code>/// Values of an issue's labels in the given namespace.</code> | delete | Repeats adjacent code or item purpose | restates |
| 868 | <code>/// Issues linked to `issue` by a dependency edge in either direction.</code> | delete | Meaning of linked issues | crates/jit/src/declarations/rules.rs:811 |
| 881 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 882 | <code>// dependency-shape</code> | delete | Banner without evidence | restates |
| 883 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 885 | <code>/// Evaluate a `dependency-shape` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 886 | <code>///</code> | delete | Separator for removed prose | restates |
| 887 | <code>/// Every issue matching the rule's selector must (or, for `mode = "should"`,</code> | delete | Target requirement and transitive option | crates/jit/src/declarations/rules.rs:764 |
| 888 | <code>/// ought to) depend — directly or transitively, over the dependency DAG — on at</code> | delete | Target requirement and transitive option | crates/jit/src/declarations/rules.rs:764 |
| 889 | <code>/// least one issue matching the `target` selector.</code> | delete | Target requirement and transitive option | crates/jit/src/declarations/rules.rs:764 |
| 890 | <code>///</code> | delete | Separator for removed prose | restates |
| 891 | <code>/// `mode` only shapes the finding message; the finding's blocking weight comes</code> | delete | Mode affects wording | crates/jit/src/declarations/rules.rs:792 |
| 892 | <code>/// from the rule's own [`Severity`]. One finding is produced per source issue</code> | keep | contract | crates/jit/src/validation/graph.rs:650 (removed text: crates/jit/src/declarations/rules.rs:792) |
| 893 | <code>/// lacking a qualifying dependency.</code> | keep | contract | crates/jit/src/validation/graph.rs:651 |
| 921 | <code>/// Whether `source` depends on an issue `target` matches, directly or (when</code> | delete | Meaning of transitive setting | crates/jit/src/declarations/rules.rs:784 |
| 922 | <code>/// `transitive`) through the dependency DAG.</code> | delete | Meaning of transitive setting | crates/jit/src/declarations/rules.rs:784 |
| 942 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 943 | <code>// gate-recency</code> | delete | Banner without evidence | restates |
| 944 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 946 | <code>/// Evaluate a `gate-recency` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 947 | <code>///</code> | delete | Separator for removed prose | restates |
| 948 | <code>/// Every issue matching the rule's selector must have a recorded result for eac</code> | delete | Gate age inputs and gate filter | crates/jit/src/declarations/rules.rs:561 |
| 949 | <code>/// checked gate, no older than `max_age_hours`. Age is `now - GateState.updated</code> | delete | Gate age inputs and gate filter | crates/jit/src/declarations/rules.rs:561 |
| 950 | <code>/// (the injected clock; never wall-clock). When `gates` is empty, the issue's o</code> | delete | Gate age inputs and gate filter | crates/jit/src/declarations/rules.rs:561 |
| 951 | <code>/// `gates_required` set is checked; otherwise only the named gates are.</code> | delete | Gate age inputs and gate filter | crates/jit/src/declarations/rules.rs:561 |
| 952 | <code>///</code> | delete | Separator for removed prose | restates |
| 953 | <code>/// One finding is produced per stale or missing gate result, attributed to the</code> | keep | contract | crates/jit/src/validation/graph.rs:699 |
| 954 | <code>/// issue:</code> | keep | contract | crates/jit/src/validation/graph.rs:700 |
| 955 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:701 |
| 956 | <code>/// - missing: `gate '&lt;key&gt;' has no recorded result`</code> | keep | contract | crates/jit/src/validation/graph.rs:702 |
| 957 | <code>/// - stale: `gate '&lt;key&gt;' result is &lt;N&gt; days old (max &lt;M&gt;)` (rendered in days</code> | keep | contract | crates/jit/src/validation/graph.rs:703 |
| 958 | <code>///   when the configured max is a whole number of days, else in hours; the day</code> | keep | contract | crates/jit/src/validation/graph.rs:704 |
| 959 | <code>///   age is rounded UP so a stale finding's displayed age always exceeds the</code> | keep | contract | crates/jit/src/validation/graph.rs:705 |
| 960 | <code>///   displayed max)</code> | keep | contract | crates/jit/src/validation/graph.rs:706 |
| 961 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:707 |
| 962 | <code>/// This kind takes no raw config table (its payload is parsed and validated at</code> | keep | contract | crates/jit/src/validation/graph.rs:708 |
| 963 | <code>/// load), so it never produces a `config-error` finding.</code> | keep | contract | crates/jit/src/validation/graph.rs:709 |
| 971 | <code>// Render ages/limits in days when the configured max is a whole number of</code> | delete | Display units | crates/jit/src/validation/graph.rs:703 |
| 972 | <code>// days, matching the natural `max-age-days` authoring; otherwise in hours.</code> | delete | Display units | crates/jit/src/validation/graph.rs:703 |
| 980 | <code>// Render the displayed age in the chosen unit. For days, round UP (ceiling):</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 981 | <code>// a finding is only produced when `age_hours &gt; max_age_hours`, and truncating</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 982 | <code>// (`hours / 24`) could render an age EQUAL to the displayed max (e.g. 180h</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 983 | <code>// vs a 7-day/168h max both show "7 days"), making a BLOCKING finding read as</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 984 | <code>// if it were within limit. Ceiling keeps the displayed age strictly above the</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 985 | <code>// displayed max on every stale finding.</code> | delete | Ceiling display invariant | crates/jit/src/validation/graph.rs:703 |
| 988 | <code>// Ceiling division. Only called on the stale branch, where</code> | keep | invariant | crates/jit/src/validation/graph.rs:726 (removed text: restates) |
| 989 | <code>// `hours &gt; max_age_hours &gt;= 0`, so `hours` is non-negative.</code> | keep | invariant | crates/jit/src/validation/graph.rs:727 |
| 1000 | <code>// Empty `gates` means "all of the issue's gates_required".</code> | delete | Empty gate filter | crates/jit/src/declarations/rules.rs:570 |
| 1016 | <code>// Whole hours elapsed since the gate was recorded.</code> | delete | Repeats the adjacent num_hours assignment | restates |
| 1038 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1039 | <code>// criteria-to-check</code> | delete | Banner without evidence | restates |
| 1040 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1042 | <code>/// Evaluate a `criteria-to-check` rule.</code> | delete | Repeats adjacent code or item purpose | restates |
| 1043 | <code>///</code> | delete | Separator for removed prose | restates |
| 1044 | <code>/// Every criterion id extracted from the configured section of a matching issue</code> | delete | Criteria-to-check assertion | crates/jit/src/declarations/rules.rs:608 |
| 1045 | <code>/// must map to a check label naming that issue and criterion.</code> | delete | Criteria-to-check assertion | crates/jit/src/declarations/rules.rs:608 |
| 1046 | <code>///</code> | delete | Separator for removed prose | restates |
| 1047 | <code>/// # Config</code> | delete | Repeats adjacent code or item purpose | restates |
| 1048 | <code>///</code> | delete | Separator for removed prose | restates |
| 1049 | <code>/// - `criteria_section` (default `"success_criteria"`): projection slug of the</code> | delete | Default criteria section | crates/jit/src/declarations/rules.rs:625 |
| 1050 | <code>///   section whose list items hold the criteria.</code> | delete | Default criteria section | crates/jit/src/declarations/rules.rs:625 |
| 1051 | <code>/// - `marker` (optional): when set, only items starting with this marker</code> | delete | Marker filtering | crates/jit/src/validation/graph.rs:494 |
| 1052 | <code>///   contribute criterion ids.</code> | delete | Marker filtering | crates/jit/src/validation/graph.rs:494 |
| 1053 | <code>/// - `id_pattern` (default [`crate::declarations::rules::DEFAULT_CRITERION_ID_P</code> | delete | Default criteria ID pattern | crates/jit/src/declarations/rules.rs:631 |
| 1054 | <code>///   criterion id from an item's text.</code> | delete | Default criteria ID pattern | crates/jit/src/declarations/rules.rs:631 |
| 1055 | <code>/// - `check_namespace`: required label namespace. A criterion `id` is checked</code> | delete | Check label namespace and scope | crates/jit/src/declarations/rules.rs:634 |
| 1056 | <code>///   when the issue carries `"&lt;check_namespace&gt;:&lt;own-short-id&gt;/&lt;id&gt;"`.</code> | delete | Check label namespace and scope | crates/jit/src/declarations/rules.rs:634 |
| 1057 | <code>///</code> | delete | Separator for removed prose | restates |
| 1058 | <code>/// One finding per unmapped criterion per matching issue. A malformed config</code> | keep | contract | crates/jit/src/validation/graph.rs:775 (removed text: crates/jit/src/declarations/rules.rs:1203) |
| 1059 | <code>/// yields a single `config-error` finding.</code> | delete | Malformed payload rejected at load | crates/jit/src/declarations/rules.rs:1203 |
| 1100 | <code>/// Whether criterion `id` has a check label naming its owning issue.</code> | delete | Qualified matcher contract | crates/jit/src/validation/graph.rs:32 |
| 1108 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1109 | <code>// type-hierarchy (`TypeHierarchyKind` checks)</code> | delete | Banner without evidence | restates |
| 1110 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1112 | <code>/// Evaluate a declarative `type-hierarchy` rule (a [`TypeHierarchyKind`]</code> | delete | Warning-to-finding conversion | crates/jit/src/validation/graph.rs:824 |
| 1113 | <code>/// check) by REUSING the existing</code> | delete | Warning-to-finding conversion | crates/jit/src/validation/graph.rs:824 |
| 1114 | <code>/// [`crate::domain::type_taxonomy`] domain functions over each issue, convertin</code> | delete | Warning-to-finding conversion | crates/jit/src/validation/graph.rs:824 |
| 1115 | <code>/// [`ValidationWarning`]s into [`GraphFinding`]s attributed to the issue.</code> | delete | Warning-to-finding conversion | crates/jit/src/validation/graph.rs:824 |
| 1116 | <code>///</code> | delete | Separator for removed prose | restates |
| 1117 | <code>/// This carries no hierarchy logic of its own: `OrphanLeaf` delegates to</code> | delete | Domain checks selected by kind | crates/jit/src/declarations/rules.rs:666 |
| 1118 | <code>/// [`validate_orphans`] and `StrategicConsistency` to [`validate_strategic_labe</code> | delete | Domain checks selected by kind | crates/jit/src/declarations/rules.rs:666 |
| 1119 | <code>/// preserving the exact warnings (which are warn-only in the workflow profile).</code> | delete | Rule controls finding severity | crates/jit/src/validation/graph.rs:824 |
| 1120 | <code>/// Each warning maps to one finding with the rule's severity.</code> | keep | contract | crates/jit/src/validation/graph.rs:824 |
| 1145 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1146 | <code>// criteria-label-match</code> | delete | Banner without evidence | restates |
| 1147 | <code>// ---------------------------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1149 | <code>/// Evaluate a `criteria-label-match` rule (CC-3).</code> | keep | evidence | crates/jit/src/validation/graph.rs:850 |
| 1150 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:851 |
| 1151 | <code>/// For each issue matching the rule's selector, extract criterion ids from its</code> | delete | Per-issue comparison semantics | crates/jit/src/declarations/rules.rs:586 |
| 1152 | <code>/// configured section (reusing [`criterion_ids`], the same extractor as</code> | delete | Per-issue comparison semantics | crates/jit/src/declarations/rules.rs:586 |
| 1153 | <code>/// `label-coverage`) and compare the issue's `namespace:&lt;value&gt;` labels against</code> | delete | Per-issue comparison semantics | crates/jit/src/declarations/rules.rs:586 |
| 1154 | <code>/// that set. A `&lt;value&gt;` absent from the extracted id set is a stray or invente</code> | keep | contract | crates/jit/src/validation/graph.rs:852 (removed text: crates/jit/src/declarations/rules.rs:586) |
| 1155 | <code>/// label — one that was not derived from the canonical criteria — and yields on</code> | keep | contract | crates/jit/src/validation/graph.rs:853 |
| 1156 | <code>/// finding per unmatched value.</code> | keep | contract | crates/jit/src/validation/graph.rs:854 |
| 1157 | <code>///</code> | keep | contract | crates/jit/src/validation/graph.rs:855 |
| 1158 | <code>/// This is distinct from the declared-but-unsatisfied finding that</code> | delete | Stray labels distinct from coverage findings | crates/jit/src/declarations/rules.rs:590 |
| 1159 | <code>/// `label-coverage` emits: coverage asks "is criterion X covered by a child?";</code> | delete | Stray labels distinct from coverage findings | crates/jit/src/declarations/rules.rs:590 |
| 1160 | <code>/// this rule asks "does label `req:X` name a real criterion at all?". The two</code> | delete | Stray labels distinct from coverage findings | crates/jit/src/declarations/rules.rs:590 |
| 1161 | <code>/// findings use clearly different wording so an agent can tell them apart.</code> | delete | Stray labels distinct from coverage findings | crates/jit/src/declarations/rules.rs:590 |
| 1162 | <code>///</code> | delete | Separator for removed prose | restates |
| 1163 | <code>/// # Config</code> | delete | Repeats adjacent code or item purpose | restates |
| 1164 | <code>///</code> | delete | Separator for removed prose | restates |
| 1165 | <code>/// Parsed and validated at load into [`Assertion::CriteriaLabelMatch`] fields,</code> | keep | contract | crates/jit/src/validation/graph.rs:856 |
| 1166 | <code>/// with `id-pattern` compiled; this evaluator receives the resolved values, so</code> | keep | contract | crates/jit/src/validation/graph.rs:857 |
| 1167 | <code>/// its only `config-error` finding is an unparsable criteria source.</code> | keep | contract | crates/jit/src/validation/graph.rs:858 |
| 1168 | <code>///</code> | delete | Separator for removed prose | restates |
| 1169 | <code>/// # Finding text</code> | delete | Repeats adjacent code or item purpose | restates |
| 1170 | <code>///</code> | delete | Separator for removed prose | restates |
| 1171 | <code>/// For a stray label `req:REQ-77` on issue `abc123` with section `Success Crite</code> | delete | Adjacent message formatting | crates/jit/src/validation/graph.rs:897 |
| 1172 | <code>/// `"label 'req:REQ-77' on issue abc123 names no criterion in section 'Success </code> | delete | Adjacent message formatting | crates/jit/src/validation/graph.rs:897 |
| 1183 | <code>// The section heading displayed in the finding is the human-readable form of</code> | delete | Repeats adjacent code or item purpose | restates |
| 1184 | <code>// the slug: convert underscores back to spaces and title-case each word so</code> | delete | Repeats adjacent code or item purpose | restates |
| 1185 | <code>// `success_criteria` renders as `Success Criteria` in the message. This is</code> | keep | rationale | crates/jit/src/validation/graph.rs:869 (removed text: restates) |
| 1186 | <code>// an APPROXIMATION (a custom-cased heading like `QA Sign-Off` renders as</code> | keep | rationale | crates/jit/src/validation/graph.rs:870 |
| 1187 | <code>// `Qa Sign Off`): unlike the schema engine, graph rules have no</code> | keep | rationale | crates/jit/src/validation/graph.rs:871 |
| 1188 | <code>// x-jit-section-heading annotation to consult, and the text is cosmetic —</code> | keep | rationale | crates/jit/src/validation/graph.rs:872 |
| 1189 | <code>// the slug uniquely identifies the section either way.</code> | keep | rationale | crates/jit/src/validation/graph.rs:873 |
| 1225 | <code>/// Convert a section slug back to a human-readable heading for use in finding</code> | delete | Repeats adjacent code or item purpose | restates |
| 1226 | <code>/// messages. Replaces underscores with spaces and title-cases each word.</code> | delete | Repeats adjacent code or item purpose | restates |
| 1227 | <code>/// `success_criteria` -&gt; `Success Criteria`.</code> | delete | Repeats adjacent code or item purpose | restates |
| 1298 | <code>/// A fixed clock instant for deterministic graph evaluation. Rules other than</code> | delete | Repeats the test, setup, or assertion | restates |
| 1299 | <code>/// `gate-recency` ignore it; recency tests subtract from it explicitly.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1305 | <code>// --- label_credits_id (shared crediting matcher) ------------------------</code> | delete | Banner without evidence | restates |
| 1307 | <code>/// Test helper: the qualified label crediting `owner`'s criterion `id`.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1320 | <code>// Scope mismatch, self-id mismatch, wrong namespace, no namespace.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1340 | <code>/// An unqualified label names no owner, so it credits no criterion of</code> | delete | Unqualified labels do not credit criteria | crates/jit/src/domain/item.rs:997 |
| 1341 | <code>/// any scope — including the id it spells.</code> | delete | Unqualified labels do not credit criteria | crates/jit/src/domain/item.rs:997 |
| 1354 | <code>// An `@`-prefixed value uses the parsed (scope, self-id) components for</code> | delete | Parsed scope and ID control credit | crates/jit/src/validation/graph.rs:34 |
| 1355 | <code>// credit; the kind segment does not affect the decision.</code> | delete | Parsed scope and ID control credit | crates/jit/src/validation/graph.rs:34 |
| 1357 | <code>// Canonical issue form with a MATCHING short-id credits. Two different</code> | delete | Parsed scope and ID control credit | crates/jit/src/validation/graph.rs:34 |
| 1358 | <code>// kind segments (`requirement`, `rule`) credit the SAME id, proving the</code> | delete | Parsed scope and ID control credit | crates/jit/src/validation/graph.rs:34 |
| 1359 | <code>// kind is ignored.</code> | delete | Parsed scope and ID control credit | crates/jit/src/validation/graph.rs:34 |
| 1373 | <code>// A non-matching short-id in the issue form does not credit.</code> | delete | Parsed scope controls credit | crates/jit/src/validation/graph.rs:34 |
| 1381 | <code>// The project form `@/&lt;kind&gt;/&lt;self-id&gt;` addresses a project-scoped item,</code> | delete | Project-scoped forms do not credit | crates/jit/src/validation/graph.rs:34 |
| 1382 | <code>// never an issue criterion, so it never credits.</code> | delete | Project-scoped forms do not credit | crates/jit/src/validation/graph.rs:34 |
| 1390 | <code>// The named-project form `@&lt;name&gt;/&lt;kind&gt;/&lt;self-id&gt;` likewise never credits.</code> | delete | Project-scoped forms do not credit | crates/jit/src/validation/graph.rs:34 |
| 1398 | <code>// A malformed `@`-address never credits (and, importantly, never panics).</code> | delete | Parse errors do not credit | crates/jit/src/validation/graph.rs:34 |
| 1453 | <code>// --- label-coverage ----------------------------------------------------</code> | delete | Banner without evidence | restates |
| 1476 | <code>/// Load a single rule from `rule_toml` against a config that declares the</code> | keep | rationale | crates/jit/src/validation/graph.rs:1139 |
| 1477 | <code>/// shipped `requirement` item kind, so a `kind = "requirement"` rule can</code> | keep | rationale | crates/jit/src/validation/graph.rs:1140 |
| 1478 | <code>/// expand. The rule carries no schema reference, so parse purely over an</code> | keep | rationale | crates/jit/src/validation/graph.rs:1141 |
| 1479 | <code>/// empty captured schema set with the explicit config.</code> | keep | rationale | crates/jit/src/validation/graph.rs:1142 |
| 1489 | <code>// A container `&lt;C&gt;/REQ-01` and an action-scope `&lt;T&gt;/REQ-01` share the</code> | delete | Repeats the test, setup, or assertion | restates |
| 1490 | <code>// self-id REQ-01 but resolve to DISTINCT qualified ids (different scope</code> | delete | Repeats the test, setup, or assertion | restates |
| 1491 | <code>// prefixes); the bracket coverage gate credits the container's criterion</code> | delete | Repeats the test, setup, or assertion | restates |
| 1492 | <code>// from `satisfies:&lt;C&gt;/REQ-01`, so the same-named action-scope id neither</code> | delete | Repeats the test, setup, or assertion | restates |
| 1493 | <code>// shadows it nor alters coverage.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1496 | <code>// The impl action ALSO has a REQ-01 in its OWN description (action scope) and</code> | delete | Repeats the test, setup, or assertion | restates |
| 1497 | <code>// credits the container's criterion.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1508 | <code>// The two qualified ids are distinct by scope even though the self-id is</code> | delete | Repeats the test, setup, or assertion | restates |
| 1509 | <code>// shared, so neither shadows the other in any index.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1526 | <code>// Coverage credits the container's criterion.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1562 | <code>// An epic depends on a nested story; both declare REQ-01 and a task under</code> | delete | Repeats the test, setup, or assertion | restates |
| 1563 | <code>// the story carries the only satisfies label. The walk from the epic</code> | delete | Repeats the test, setup, or assertion | restates |
| 1564 | <code>// reaches the task, but the label credits only the container it names.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1606 | <code>// A label naming no container credits neither.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1630 | <code>// REQ-02 is uncovered.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1643 | <code>// not done</code> | delete | Repeats the test, setup, or assertion | restates |
| 1658 | <code>// Only [hard] criteria are required; an [aspirational] one is ignored.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1682 | <code>// A task-list checkbox before the marker does not prevent a criterion</code> | delete | Repeats the test, setup, or assertion | restates |
| 1683 | <code>// from being extracted, so an uncovered item produces a finding.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1690 | <code>// No satisfying children: both criteria must be reported as uncovered.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1717 | <code>// Child has NO dependency edge to the initiative, but child-link=any.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1731 | <code>// --- label-coverage: transitive closure (T3) ---------------------------</code> | keep | evidence | crates/jit/src/validation/graph.rs:1374 |
| 1733 | <code>/// Build a strategic-container issue with `[hard]` criteria but no other labels</code> | delete | Repeats the test, setup, or assertion | restates |
| 1734 | <code>/// callers can chain a `dependencies` spine of arbitrary depth beneath it.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1741 | <code>// Spine: initiative ──dep→ sink ──dep→ deep. Under transitive reduction the</code> | delete | Repeats the test, setup, or assertion | restates |
| 1742 | <code>// initiative links only to `sink`; the criterion is satisfied by `deep` (a</code> | delete | Repeats the test, setup, or assertion | restates |
| 1743 | <code>// non-sink, deeper in the subtree). Direct-adjacency coverage would miss</code> | delete | Repeats the test, setup, or assertion | restates |
| 1744 | <code>// it; the transitive walk must credit it.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1749 | <code>// initiative depends on sink; sink depends on deep.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1769 | <code>// Same chain shape, but nobody satisfies REQ-01 — must still report.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1773 | <code>// no satisfies label</code> | delete | Repeats the test, setup, or assertion | restates |
| 1795 | <code>// The default `dependents` link also becomes transitive: initiative &lt;-dep- a</code> | delete | Directional traversal is transitive | crates/jit/src/declarations/rules.rs:728 |
| 1796 | <code>// &lt;-dep- b, with b (a transitive dependent) satisfying the criterion.</code> | delete | Directional traversal is transitive | crates/jit/src/declarations/rules.rs:728 |
| 1797 | <code>// default child-link = dependents</code> | delete | Repeats the test, setup, or assertion | restates |
| 1801 | <code>// a depends on initiative</code> | delete | Repeats the test, setup, or assertion | restates |
| 1802 | <code>// b depends on a (so transitively on initiative)</code> | delete | Repeats the test, setup, or assertion | restates |
| 1818 | <code>// --- label-coverage: child-type-exclude (T3) ---------------------------</code> | keep | evidence | crates/jit/src/validation/graph.rs:1451 |
| 1822 | <code>// Bracket spine: initiative ──dep→ impl ──dep→ B(type:breakdown) ──dep→ P.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1823 | <code>// P (beyond the boundary) satisfies REQ-01, but B is excluded, so the</code> | delete | Repeats the test, setup, or assertion | restates |
| 1824 | <code>// walk must halt at B and never reach P -&gt; uncovered.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1853 | <code>// Same spine, but the impl interior node (before B) satisfies REQ-01.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1854 | <code>// Excluding `breakdown` must NOT drop the impl node -&gt; covered.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1877 | <code>// --- label-coverage: container indirection via brackets ----------------</code> | delete | Banner without evidence | restates |
| 1881 | <code>// Preview instance: rule keyed on type:breakdown resolves its container</code> | delete | Repeats the test, setup, or assertion | restates |
| 1882 | <code>// from `brackets:&lt;C-short-id&gt;` and evaluates C's criteria coverage. C carries</code> | delete | Repeats the test, setup, or assertion | restates |
| 1883 | <code>// the criteria; B carries no criteria of its own.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1892 | <code>// Container depends on impl (its subtree); B brackets the container.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1897 | <code>// B sits on the spine after impl, but the walk runs from the container.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1916 | <code>// Same indirection, but C's criterion is unsatisfied -&gt; finding fires on</code> | delete | Repeats the test, setup, or assertion | restates |
| 1917 | <code>// the breakdown node's evaluation.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1924 | <code>// does NOT satisfy</code> | delete | Repeats the test, setup, or assertion | restates |
| 1952 | <code>// The preview instance omits child-state, so a Backlog (drafted) child</code> | delete | Repeats the test, setup, or assertion | restates |
| 1953 | <code>// counts. Proves the absent-state = any-state semantics under indirection.</code> | delete | Repeats the test, setup, or assertion | restates |
| 1961 | <code>// drafted, not done</code> | delete | Repeats the test, setup, or assertion | restates |
| 2088 | <code>// Identical first 8 chars (the short id) but distinct full ids.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2115 | <code>// --- label-reference ---------------------------------------------------</code> | delete | Banner without evidence | restates |
| 2144 | <code>// no req:REQ-99 anywhere</code> | delete | Repeats the test, setup, or assertion | restates |
| 2161 | <code>// Declaring issue exists globally but is NOT linked to the child.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2163 | <code>// no dependency edge</code> | delete | Repeats the test, setup, or assertion | restates |
| 2174 | <code>// Now add the edge: the reference resolves.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2188 | <code>// --- dependency-shape --------------------------------------------------</code> | delete | Banner without evidence | restates |
| 2222 | <code>// no dependency</code> | delete | Repeats the test, setup, or assertion | restates |
| 2238 | <code>// action -&gt; mid -&gt; design; only satisfied when transitive = true.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2271 | <code>// --- gate-recency ------------------------------------------------------</code> | delete | Banner without evidence | restates |
| 2282 | <code>/// A done issue requiring `gate`, last recorded `hours_ago` before [`fixed_now`</code> | delete | Repeats the test, setup, or assertion | restates |
| 2302 | <code>// Recorded 1 day ago — well within 7 days.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2318 | <code>// Recorded 10 days ago — exceeds 7.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2341 | <code>// Issue requires the gate but has no recorded status.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2362 | <code>// No `gates` filter -&gt; every gate in gates_required is checked.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2364 | <code>// stale</code> | delete | Repeats the test, setup, or assertion | restates |
| 2365 | <code>// A second required gate with no recorded result.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2387 | <code>// A named gate the issue does not even require is reported as missing.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2391 | <code>// No gates_required, no gates_status.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2409 | <code>// A sub-day max renders age and limit in hours.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2411 | <code>// 30h old &gt; 12h</code> | delete | Repeats the test, setup, or assertion | restates |
| 2429 | <code>// Same inputs + same `now` -&gt; identical findings (no wall-clock read).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2452 | <code>// Exact boundary: age == max-age (7 days == 168h) is NOT stale (the check</code> | delete | Repeats the test, setup, or assertion | restates |
| 2453 | <code>// is strictly greater-than), so no finding is produced.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2455 | <code>// exactly 168h</code> | delete | Repeats the test, setup, or assertion | restates |
| 2472 | <code>// Just over the boundary: 169h &gt; 168h is stale, and the rendered age (8)</code> | delete | Repeats the test, setup, or assertion | restates |
| 2473 | <code>// exceeds the rendered max (7).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2475 | <code>// 169h</code> | delete | Repeats the test, setup, or assertion | restates |
| 2493 | <code>// N3 boundary (hours unit): age == max-age-hours is fresh, no finding.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2495 | <code>// exactly 12h</code> | delete | Repeats the test, setup, or assertion | restates |
| 2512 | <code>// N2 vacuous pass: an issue with no `gates_required` and an empty `gates`</code> | delete | Repeats the test, setup, or assertion | restates |
| 2513 | <code>// filter has nothing to check, so it yields zero findings.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2517 | <code>// No gates_required, no gates_status.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2532 | <code>// --- dispatch / scope filtering ----------------------------------------</code> | delete | Banner without evidence | restates |
| 2536 | <code>// A local rule must be ignored even if passed in.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2540 | <code>// An `off` graph rule must be skipped.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2556 | <code>// --- type-hierarchy (injected HierarchyConfig) -------------------------</code> | delete | Banner without evidence | restates |
| 2558 | <code>// --- criteria-to-check -------------------------------------------------</code> | delete | Banner without evidence | restates |
| 2568 | <code>/// Initiative with a Success Criteria section carrying the given criterion line</code> | delete | Repeats the test, setup, or assertion | restates |
| 2585 | <code>// Required gates do not cover criteria; the rule requires a check label.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2606 | <code>// A `&lt;ns&gt;:&lt;own-short-id&gt;/REQ-01` label on the issue that owns the</code> | delete | Repeats the test, setup, or assertion | restates |
| 2607 | <code>// criterion credits it.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2628 | <code>// A qualified check label scoped to a DIFFERENT issue must not credit the</code> | delete | Repeats the test, setup, or assertion | restates |
| 2629 | <code>// criterion on this issue (no spurious pass).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2651 | <code>// An unmapped criterion must be reported with its id in the message.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2677 | <code>// Only [hard] items are required when marker = "[hard]".</code> | delete | Repeats the test, setup, or assertion | restates |
| 2683 | <code>// REQ-01 is unmapped; REQ-02 is [aspirational] and must be ignored.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2711 | <code>// criteria-to-check maps a criterion to the SAME issue's check label and</code> | delete | Repeats the test, setup, or assertion | restates |
| 2712 | <code>// must NOT traverse children. A child carrying the label does not</code> | delete | Repeats the test, setup, or assertion | restates |
| 2713 | <code>// satisfy the parent's criterion -&gt; the parent still reports.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2716 | <code>// A dependent child carries the would-be mapping; per-issue semantics</code> | delete | Repeats the test, setup, or assertion | restates |
| 2717 | <code>// mean this is irrelevant to the initiative.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2744 | <code>// A `type-hierarchy` rule authored in TOML carries only its kind; the</code> | delete | Repeats the test, setup, or assertion | restates |
| 2745 | <code>// HierarchyConfig is injected by `evaluate_graph`. A leaf action with no</code> | delete | Repeats the test, setup, or assertion | restates |
| 2746 | <code>// parent association label is flagged as an orphan.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2766 | <code>// --- criteria-label-match -----------------------------------------------</code> | delete | Banner without evidence | restates |
| 2776 | <code>/// An initiative with `## Success Criteria` items shaped `[hard] &lt;id&gt;: text`.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2792 | <code>// A `req:REQ-77` label on an initiative whose Success Criteria has only REQ-01</code> | delete | Repeats the test, setup, or assertion | restates |
| 2793 | <code>// is stray: no matching criterion id -&gt; finding with the stray message.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2796 | <code>// stray</code> | delete | Repeats the test, setup, or assertion | restates |
| 2797 | <code>// matches criterion</code> | delete | Repeats the test, setup, or assertion | restates |
| 2807 | <code>// REQ-77 is stray; REQ-01 matches.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2840 | <code>// A `req:REQ-01` on an initiative whose criteria contain REQ-01 is fine.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2861 | <code>// Exact string comparison: criterion text `REQ-03` vs label `req:REQ-3`</code> | delete | Repeats the test, setup, or assertion | restates |
| 2862 | <code>// are NOT equal, so `req:REQ-3` is a stray (no normalization).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2865 | <code>// differs by leading zero</code> | delete | Repeats the test, setup, or assertion | restates |
| 2885 | <code>// With marker = "[hard]", an id only on an unmarked item is NOT in the</code> | delete | Repeats the test, setup, or assertion | restates |
| 2886 | <code>// extracted id set, so a label matching it is a stray.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2888 | <code>// Body: REQ-01 is [hard]; REQ-99 is [aspirational] (no marker match).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2913 | <code>// A non-default criteria-section name is reflected in the finding text.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2916 | <code>// stray</code> | delete | Repeats the test, setup, or assertion | restates |
| 2929 | <code>// The section slug `hard_requirements` must render as `Hard Requirements`.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2938 | <code>// An issue with no `req:*` labels at all has nothing to check.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2940 | <code>// labels: just its type</code> | delete | Repeats the test, setup, or assertion | restates |
| 2958 | <code>// criteria-label-match does same-issue stray-label detection. A child's</code> | delete | Repeats the test, setup, or assertion | restates |
| 2959 | <code>// labels must not influence the parent's evaluation: a stray label on the</code> | delete | Repeats the test, setup, or assertion | restates |
| 2960 | <code>// initiative still fires, and a child carrying the criterion id does not make</code> | delete | Repeats the test, setup, or assertion | restates |
| 2961 | <code>// the parent's matching label "non-stray" via traversal (there is no</code> | delete | Repeats the test, setup, or assertion | restates |
| 2962 | <code>// traversal). Here the stray is on the initiative itself.</code> | delete | Repeats the test, setup, or assertion | restates |
| 2965 | <code>// stray on the initiative</code> | delete | Repeats the test, setup, or assertion | restates |
| 2967 | <code>// A child that happens to carry req:REQ-77 must NOT silence the initiative's</code> | delete | Repeats the test, setup, or assertion | restates |
| 2968 | <code>// stray finding (per-issue: the child is never consulted).</code> | delete | Repeats the test, setup, or assertion | restates |
| 2998 | <code>// Two initiatives each declaring a distinct req — no collision.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3019 | <code>// The rule has a strategic-container selector via `rule_from`.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3020 | <code>// An action also carrying req:REQ-01 is NOT included because it fails the</code> | delete | Repeats the test, setup, or assertion | restates |
| 3021 | <code>// `when` selector — only matching issues are checked for uniqueness.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3029 | <code>// not matched</code> | delete | Repeats the test, setup, or assertion | restates |
| 3047 | <code>// Verify the finding message format precisely: names the value and both</code> | delete | Repeats the test, setup, or assertion | restates |
| 3048 | <code>// short-ids so actionable remediation is possible.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3052 | <code>// Use deterministic prefixes so we can assert them in the message.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3084 | <code>// label-uniqueness must return true from is_repo_wide_at_transition so</code> | delete | Transition exclusion | crates/jit/src/validation/graph.rs:288 |
| 3085 | <code>// the transition enforcer skips it and it only runs in `jit validate`.</code> | delete | Transition exclusion | crates/jit/src/validation/graph.rs:288 |
| 3095 | <code>// 400 issues (300 with unique req values, 100 forming 50 collision pairs):</code> | delete | Repeats the test, setup, or assertion | restates |
| 3096 | <code>// the evaluation finds exactly 50 collision findings and the correct values.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3101 | <code>// 300 issues with unique values (no collision).</code> | delete | Repeats the test, setup, or assertion | restates |
| 3106 | <code>// 50 collision pairs: two issues per colliding value.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3122 | <code>// Exactly 50 findings — one per colliding value, none for the unique ones.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3129 | <code>// Every finding names a COLL- value.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3134 | <code>// No finding names a UNIQ- value.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3141 | <code>// --- label-coverage kind expansion --------------------------------------</code> | delete | Banner without evidence | restates |
| 3142 | <code>//</code> | delete | Separator for removed prose | restates |
| 3143 | <code>// `label-coverage` with `kind = "requirement"` yields the same findings as</code> | delete | Repeats the test, setup, or assertion | restates |
| 3144 | <code>// the equivalent explicit triple form in covered and uncovered cases.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3145 | <code>//</code> | delete | Separator for removed prose | restates |
| 3146 | <code>// The configured kind expands to the same section, marker, and ID pattern</code> | delete | Repeats the test, setup, or assertion | restates |
| 3147 | <code>// consumed by typed criteria rules authored with an explicit triple.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3291 | <code>// --- GraphFinding: typed is_config_error field ---------------------------</code> | delete | Banner without evidence | restates |
| 3293 | <code>/// `for_issue()` always produces a non-config-error finding.</code> | delete | Typed constructor invariant | crates/jit/src/validation/graph.rs:110 |
| 3310 | <code>/// `unattributed()` always produces a non-config-error finding, even when</code> | delete | Typed marker independent of prefix | crates/jit/src/validation/graph.rs:110 |
| 3311 | <code>/// the message happens to carry the config-error prefix. The typed field</code> | delete | Typed marker independent of prefix | crates/jit/src/validation/graph.rs:110 |
| 3312 | <code>/// is the only source of truth.</code> | delete | Typed marker independent of prefix | crates/jit/src/validation/graph.rs:110 |
| 3319 | <code>// The prefix alone must NOT trigger the config-error flag.</code> | delete | Repeats the test, setup, or assertion | restates |
| 3331 | <code>// A missing container pointer produces a typed config-error finding,</code> | delete | Repeats the test, setup, or assertion | restates |
| 3332 | <code>// whether the rule targets the container or its breakdown node.</code> | delete | Repeats the test, setup, or assertion | restates |

# Part B

| old line | text (first 80 chars) | verdict |
|---:|---|---|

The intake diff against `c99fc88ee` was empty.

# Edits

```text
deleted L2
deleted L5 (sentence text)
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
deleted L66
deleted L67
deleted L68
deleted L69
deleted L70
deleted L78
deleted L79
deleted L80
deleted L138
deleted L139
deleted L142
deleted L143
deleted L144
deleted L145
deleted L146
deleted L147
deleted L148
deleted L149
deleted L150
deleted L151
deleted L161
deleted L162
deleted L164
deleted L166
deleted L176
deleted L186
deleted L187
deleted L188
deleted L189
deleted L199
deleted L200
deleted L201
deleted L202
deleted L203
deleted L204
deleted L205
deleted L218
deleted L219
deleted L220
deleted L221
deleted L222
deleted L223
deleted L224
deleted L225
deleted L226
deleted L227
deleted L228
deleted L229
deleted L230
deleted L231
deleted L232
deleted L233
deleted L234
deleted L235
deleted L236
deleted L237
deleted L238
deleted L239
deleted L240
deleted L241
deleted L242
deleted L243
deleted L244
deleted L245
deleted L246
deleted L247
deleted L248
deleted L249
deleted L250
deleted L251
deleted L252
deleted L253
deleted L254
deleted L255
deleted L256
deleted L257
deleted L258
deleted L259
deleted L260
deleted L261
deleted L262
deleted L263
deleted L264
deleted L265
deleted L266
deleted L267
deleted L268
deleted L269
deleted L270
deleted L301
deleted L302
deleted L323
deleted L324
deleted L325
deleted L326
deleted L327
deleted L344
deleted L347
deleted L348
deleted L350
deleted L352
deleted L354
deleted L358
deleted L416
deleted L417
deleted L422
deleted L423
deleted L429
deleted L430
deleted L431
deleted L432
deleted L433
deleted L434
deleted L435
deleted L436
deleted L440
deleted L441
deleted L444 (sentence text)
deleted L446
deleted L447
deleted L459 (sentence text)
deleted L484
deleted L493
deleted L498
deleted L499
deleted L500
deleted L501
deleted L502
deleted L503
deleted L513
deleted L514
deleted L515
deleted L517
deleted L518
deleted L519
deleted L520
deleted L521
deleted L522
deleted L528
deleted L529
deleted L530
deleted L531
deleted L532
deleted L533
deleted L534
deleted L535
deleted L536
deleted L537
deleted L538
deleted L539
deleted L540
deleted L541
deleted L542
deleted L543
deleted L547
deleted L548
deleted L549
deleted L550
deleted L551
deleted L552
deleted L553
deleted L554
deleted L555
deleted L559
deleted L594
deleted L595
deleted L596
deleted L597
deleted L640
deleted L641 (sentence text)
deleted L687
deleted L696
deleted L697
deleted L698
deleted L703
deleted L704
deleted L705
deleted L706
deleted L707
deleted L708
deleted L709
deleted L736
deleted L737
deleted L748
deleted L749
deleted L750
deleted L751 (sentence text)
deleted L756
deleted L757
deleted L758 (sentence text)
deleted L784
deleted L785
deleted L786
deleted L788
deleted L789
deleted L790
deleted L791
deleted L792 (sentence text)
deleted L837
deleted L839
deleted L841
deleted L843
deleted L859
deleted L868
deleted L881
deleted L882
deleted L883
deleted L885
deleted L886
deleted L887
deleted L888
deleted L889
deleted L890
deleted L891
deleted L892 (sentence text)
deleted L921
deleted L922
deleted L942
deleted L943
deleted L944
deleted L946
deleted L947
deleted L948
deleted L949
deleted L950
deleted L951
deleted L952
deleted L971
deleted L972
deleted L980
deleted L981
deleted L982
deleted L983
deleted L984
deleted L985
deleted L988 (sentence text)
deleted L1000
deleted L1016
deleted L1038
deleted L1039
deleted L1040
deleted L1042
deleted L1043
deleted L1044
deleted L1045
deleted L1046
deleted L1047
deleted L1048
deleted L1049
deleted L1050
deleted L1051
deleted L1052
deleted L1053
deleted L1054
deleted L1055
deleted L1056
deleted L1057
deleted L1058 (sentence text)
deleted L1059
deleted L1100
deleted L1108
deleted L1109
deleted L1110
deleted L1112
deleted L1113
deleted L1114
deleted L1115
deleted L1116
deleted L1117
deleted L1118
deleted L1119
deleted L1145
deleted L1146
deleted L1147
deleted L1151
deleted L1152
deleted L1153
deleted L1154 (sentence text)
deleted L1158
deleted L1159
deleted L1160
deleted L1161
deleted L1162
deleted L1163
deleted L1164
deleted L1168
deleted L1169
deleted L1170
deleted L1171
deleted L1172
deleted L1183
deleted L1184
deleted L1185 (sentence text)
deleted L1225
deleted L1226
deleted L1227
deleted L1298
deleted L1299
deleted L1305
deleted L1307
deleted L1320
deleted L1340
deleted L1341
deleted L1354
deleted L1355
deleted L1357
deleted L1358
deleted L1359
deleted L1373
deleted L1381
deleted L1382
deleted L1390
deleted L1398
deleted L1453
deleted L1489
deleted L1490
deleted L1491
deleted L1492
deleted L1493
deleted L1496
deleted L1497
deleted L1508
deleted L1509
deleted L1526
deleted L1562
deleted L1563
deleted L1564
deleted L1606
deleted L1630
deleted L1643
deleted L1658
deleted L1682
deleted L1683
deleted L1690
deleted L1717
deleted L1733
deleted L1734
deleted L1741
deleted L1742
deleted L1743
deleted L1744
deleted L1749
deleted L1769
deleted L1773
deleted L1795
deleted L1796
deleted L1797
deleted L1801
deleted L1802
deleted L1822
deleted L1823
deleted L1824
deleted L1853
deleted L1854
deleted L1877
deleted L1881
deleted L1882
deleted L1883
deleted L1892
deleted L1897
deleted L1916
deleted L1917
deleted L1924
deleted L1952
deleted L1953
deleted L1961
deleted L2088
deleted L2115
deleted L2144
deleted L2161
deleted L2163
deleted L2174
deleted L2188
deleted L2222
deleted L2238
deleted L2271
deleted L2282
deleted L2302
deleted L2318
deleted L2341
deleted L2362
deleted L2364
deleted L2365
deleted L2387
deleted L2391
deleted L2409
deleted L2411
deleted L2429
deleted L2452
deleted L2453
deleted L2455
deleted L2472
deleted L2473
deleted L2475
deleted L2493
deleted L2495
deleted L2512
deleted L2513
deleted L2517
deleted L2532
deleted L2536
deleted L2540
deleted L2556
deleted L2558
deleted L2568
deleted L2585
deleted L2606
deleted L2607
deleted L2628
deleted L2629
deleted L2651
deleted L2677
deleted L2683
deleted L2711
deleted L2712
deleted L2713
deleted L2716
deleted L2717
deleted L2744
deleted L2745
deleted L2746
deleted L2766
deleted L2776
deleted L2792
deleted L2793
deleted L2796
deleted L2797
deleted L2807
deleted L2840
deleted L2861
deleted L2862
deleted L2865
deleted L2885
deleted L2886
deleted L2888
deleted L2913
deleted L2916
deleted L2929
deleted L2938
deleted L2940
deleted L2958
deleted L2959
deleted L2960
deleted L2961
deleted L2962
deleted L2965
deleted L2967
deleted L2968
deleted L2998
deleted L3019
deleted L3020
deleted L3021
deleted L3029
deleted L3047
deleted L3048
deleted L3052
deleted L3084
deleted L3085
deleted L3095
deleted L3096
deleted L3101
deleted L3106
deleted L3122
deleted L3129
deleted L3134
deleted L3141
deleted L3142
deleted L3143
deleted L3144
deleted L3145
deleted L3146
deleted L3147
deleted L3291
deleted L3293
deleted L3310
deleted L3311
deleted L3312
deleted L3319
deleted L3331
deleted L3332
kept: 126, deleted: 503, restored: 0
```

12 kept lines also had sentence text removed.



## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 145 | Rather than re-deriving that from the finding's message text (a lossy substring match), [`evaluate_graph`] returns this struct so attribution is exact and structural: | Requires attribution to be carried in structured fields instead of reconstructed from message text. That rationale is no longer stated. | `GraphFinding` |

LOST: 1

## Verbatim restorations applied

restored at L98  
restored: 1

## Lead adjudication

- Lead: the comment "Whole hours elapsed since the gate was recorded." inside the gate-recency `filter_map` closure is kept: deleting it let rustfmt collapse the closure braces, a token change REQ-07 forbids (keeps block).
