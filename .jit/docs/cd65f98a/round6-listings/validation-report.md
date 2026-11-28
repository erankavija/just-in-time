# crates/jit/src/validation/report.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Line numbers refer to `report.rs` before this audit. Homes refer to final line numbers under `crates/jit/src/validation/` or `crates/jit/src/declarations/`. The named line at issue-start L119 is pre-edit L111 and final L107. It belongs to `ReportedFinding`, which derives `schemars::JsonSchema`.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! Validation report types: the findings a report holds with their provenance,` | keep | orientation | — |
| 2 | ``//! the wire [`RuleReport`] and [`ExplainReport`] it projects to, and the`` | keep | orientation | — |
| 3 | `//! selections every validation view computes from one` | keep | orientation | — |
| 4 | ``//! [`ValidationReport`].`` | keep | orientation | — |
| 22 | `    /// Rule names emitted by the built-in repository validation passes.` | keep | contract | — |
| 42 | `        /// Whether the rule needs the whole repository at transition time.` | delete | Duplicate transition scope | declarations/rules.rs:846 |
| 48 | `/// A report finding with the provenance selections filter on.` | keep | rationale | — |
| 52 | `    /// The issue whose rule application fired the finding.` | delete | Duplicate firing-issue definition | validation/graph.rs:155 |
| 54 | `    /// Whether the finding reports unusable configuration.` | delete | Duplicate config-error definition | validation/graph.rs:168 |
| 56 | ``    /// The wire form; its `issue_id` is the attribution.`` | delete | Duplicate attribution definition | validation/report.rs:99 |
| 101 | `/// One reported finding, scoped to the issue it concerns (if any).` | keep | excluded | — |
| 102 | `///` | keep | excluded | — |
| 103 | ``/// `issue_id` is the full id of the issue that produced the finding for a`` | keep | excluded | — |
| 104 | ``/// local rule, or the issue named in a graph-rule message; it is `None` for a`` | keep | excluded | — |
| 105 | `/// finding that is not attributable to a single issue. The remaining fields` | keep | excluded | — |
| 106 | ``/// mirror the originating [`Finding`].`` | keep | excluded | — |
| 109 | `    /// Full id of the issue this finding concerns, when attributable.` | keep | excluded | — |
| 111 | `    /// Name of the rule that produced this finding.` | keep | excluded | — |
| 113 | `    /// Severity of this finding, serialized as its token.` | keep | excluded | — |
| 115 | `    /// Human-readable message.` | keep | excluded | — |
| 129 | `    /// Whether this finding is error-severity (the threshold that fails` | delete | Duplicate failure threshold | validation/report.rs:143 |
| 130 | ``    /// `jit validate`).`` | delete | Duplicate failure threshold | validation/report.rs:143 |
| 136 | ``/// The full result of a `jit validate` rule run (per-issue or whole-repo).`` | keep | excluded | — |
| 137 | `///` | keep | excluded | — |
| 138 | `/// Carries every reported finding across the local and graph rules that were` | keep | excluded | — |
| 139 | `/// evaluated. The command layer decides the process exit code from` | keep | excluded | — |
| 140 | ``/// [`RuleReport::has_errors`] and renders [`RuleReport::findings`] in human or`` | keep | excluded | — |
| 141 | ``/// `--json` form.`` | keep | excluded | — |
| 144 | `    /// Every finding produced, local then graph, in evaluation order.` | keep | excluded | — |
| 149 | ``    /// Whether any finding is error-severity, which fails `jit validate`.`` | keep | contract | — |
| 159 | ``/// One rule's outcome for a single issue under `--explain`.`` | keep | excluded | — |
| 160 | `///` | keep | excluded | — |
| 161 | `/// Records the rule's name, scope, severity, the authored selector (rendered fo` | keep | excluded | — |
| 162 | `/// display), whether the rule's selector matched the issue, whether it passed (` | keep | excluded | — |
| 163 | `/// matched rules), the reason it was skipped (for non-matched rules), and any` | keep | excluded | — |
| 164 | `/// messages it produced. This is the per-issue debugging view that justifies no` | keep | excluded | — |
| 165 | ``/// having a separate `jit rule` subcommand (DR §9.1).`` | keep | excluded | — |
| 166 | `///` | keep | excluded | — |
| 167 | ``/// Every rule in the ruleset becomes a `RuleOutcome`, not just the ones whose`` | keep | excluded | — |
| 168 | ``/// selector matched: a rule that does not apply is reported with `matched =`` | keep | excluded | — |
| 169 | ``/// false` and a [`RuleOutcome::skip_reason`] naming the selector dimension(s)`` | keep | excluded | — |
| 170 | ``/// that excluded the issue, so `--explain` can show "the state predicate did no`` | keep | excluded | — |
| 171 | ``/// match". For a matched rule, `matched` is `true`, `skip_reason` is `None`, an`` | keep | excluded | — |
| 172 | ``/// `passed`/`messages` carry the PASS/FAIL result as before.`` | keep | excluded | — |
| 175 | `    /// Name of the rule.` | keep | excluded | — |
| 177 | `    /// Evaluation scope, serialized as its token.` | keep | excluded | — |
| 179 | `    /// Severity, serialized as its token.` | keep | excluded | — |
| 181 | `    /// Human-readable rendering of the rule's authored selector.` | keep | excluded | — |
| 183 | ``    /// Whether the rule's selector matched the issue. When `false`, the rule di`` | keep | excluded | — |
| 184 | ``    /// not execute and [`RuleOutcome::skip_reason`] explains why.`` | keep | excluded | — |
| 186 | ``    /// Why the rule was skipped, when its selector did not match (`None` for a`` | keep | excluded | — |
| 187 | ``    /// matched rule). Names the excluding dimension(s), e.g. `"state predicate`` | keep | excluded | — |
| 188 | ``    /// did not match: issue is 'in_progress', wants 'done'"`.`` | keep | excluded | — |
| 191 | ``    /// Whether the rule passed for this issue (no findings). Always `true` for `` | keep | excluded | — |
| 192 | `    /// skipped (non-matched) rule, which produces no findings.` | keep | excluded | — |
| 194 | `    /// Messages produced by the rule for this issue (empty when it passed or wa` | keep | excluded | — |
| 195 | `    /// skipped).` | keep | excluded | — |
| 199 | ``/// The `--explain` report for one issue: every matching rule and its outcome.`` | keep | excluded | — |
| 202 | `    /// Full id of the explained issue.` | keep | excluded | — |
| 204 | `    /// One outcome per rule in the ruleset, in rule order. Matched rules carry ` | keep | excluded | — |
| 205 | `    /// PASS/FAIL result; non-matched rules carry a skip reason.` | keep | excluded | — |
| 210 | `    /// Whether any matched rule failed for the issue.` | delete | Duplicate matched-only failure condition | validation/report.rs:185 |
| 215 | `    /// Whether any matched rule failed with error severity (fails` | keep | contract | — |
| 216 | ``    /// `jit validate <id> --explain`).`` | keep | contract | — |
| 224 | ``/// A validation view, computed by [`ValidationReport::select`].`` | delete | Restates the type and its use in `select` | restates |
| 227 | ``    /// Every finding, and the structural failure as [`StructuralFailure`].`` | delete | Duplicate whole-report and structural-error behavior | validation/report.rs:370, validation/report.rs:971 |
| 229 | `    /// The findings concerning one issue, reported as that issue's.` | keep | contract | — |
| 231 | `    /// The findings of a container's bracket scope.` | keep | contract | — |
| 233 | `    /// One graph rule's findings fired by one issue.` | keep | contract | — |
| 241 | `    /// The issue records whose document references and named latest runs this` | keep | contract | — |
| 242 | `    /// view can judge.` | keep | contract | — |
| 275 | ``/// What selections other than [`Selection::Whole`] read besides the findings.`` | delete | Duplicate scoped selection data requirement | validation/report.rs:469 |
| 279 | ``    /// The rule set, or the `rules-file` message when it did not load.`` | delete | Duplicate rule-load error message | validation/report.rs:496 |
| 285 | `/// Positions of a report's findings by the issues they name, so a selection` | keep | rationale | — |
| 286 | `/// of a few issues reads only theirs.` | keep | rationale | — |
| 289 | `    /// Each finding attributed to or fired by an issue, under that issue.` | keep | contract | — |
| 291 | `    /// The findings every non-whole selection considers: those naming no` | keep | contract | — |
| 292 | `    /// issue and the repository-level built-in passes.` | keep | contract | — |
| 324 | ``    /// The positions of the findings a selection of `issues` can admit, in`` | keep | contract | — |
| 325 | `    /// report order.` | keep | contract | — |
| 345 | ``    /// Names of the graph rules whose selector matches any of `issues`.`` | keep | contract | — |
| 376 | `/// A whole-repository selection from a report computed without the history` | delete | Duplicate missing-history condition | validation/report.rs:470 |
| 377 | `/// verdicts.` | delete | Duplicate missing-history condition | validation/report.rs:470 |
| 382 | `/// A whole-repository selection from a report with a structural failure,` | keep | contract | — |
| 383 | `/// holding the findings collected beside it.` | keep | contract | — |
| 391 | `/// A configured rule that cannot be evaluated against the selected issue.` | delete | Duplicate rule-selection error condition | validation/report.rs:472 |
| 395 | `    /// The selected issue.` | delete | Restates the field | restates |
| 397 | `    /// The requested rule.` | delete | Restates the field | restates |
| 399 | `    /// Why the rule cannot be selected.` | delete | Restates the error message field | restates |
| 404 | `    /// The fault as the one error finding the CLI reports.` | keep | contract | — |
| 434 | ``    /// The wire form of `finding` when the selection admits it.`` | delete | Restates the method and return type | restates |
| 483 | `    /// # Errors` | keep | contract | — |
| 484 | `    ///` | keep | contract | — |
| 485 | `    /// A prefix naming no issue or several fails with the lookup error. A` | keep | contract | — |
| 486 | `    /// report without parsed declarations or records fails every selection but` | keep | contract | — |
| 487 | ``    /// `Whole` with its structural failure; `Whole` from a report without`` | keep | contract | — |
| 488 | ``    /// history fails with [`MissingHistoryError`], and from a report with a`` | keep | contract | — |
| 489 | ``    /// structural failure with [`StructuralFailure`]; a rule that cannot be`` | keep | contract | — |
| 490 | ``    /// selected for the issue fails with its [`RuleSelectionFault`].`` | keep | contract | — |
| 509 | `    /// Every rule's outcome for one issue; a matched rule fails exactly when` | keep | contract | — |
| 510 | `    /// the issue's selection holds a finding of it.` | keep | contract | — |
| 511 | `    /// # Errors` | keep | contract | — |
| 512 | `    ///` | keep | contract | — |
| 513 | ``    /// As [`Self::select`] for an issue, and the `rules-file` message when the`` | keep | contract | — |
| 514 | `    /// rule set did not load.` | keep | contract | — |
| 555 | `    ///` | delete | Separator for a deleted summary | restates |
| 556 | `    /// # Errors` | keep | contract | — |
| 557 | `    ///` | keep | contract | — |
| 558 | `    /// The structural failure of a report without parsed records, or` | keep | contract | — |
| 559 | ``    /// [`IssueNotFoundError`](crate::storage::IssueNotFoundError) when no`` | keep | contract | — |
| 560 | ``    /// record has `id`.`` | keep | contract | — |
| 568 | ``    /// The findings `membership` can admit: every finding for the whole`` | delete | Duplicate whole-selection behavior | validation/report.rs:971 |
| 569 | `    /// report, else those its issues' index entries name.` | delete | Duplicate index lookup | validation/report.rs:275 |
| 632 | ``/// Group `(rule_name, message)` pairs by rule name, preserving first-seen`` | keep | contract | — |
| 633 | `/// order within each rule.` | keep | contract | — |
| 645 | ``/// Render a rule selector for `--explain`: `"*"` when empty, otherwise the`` | keep | contract | — |
| 646 | ``/// present dimensions joined with `", "` (e.g. `"type=epic, state=ready"`).`` | keep | contract | — |
| 676 | ``    /// Serialized `severity` MUST be the snake_case token, not the enum variant`` | delete | Restates the serialization test | restates |
| 677 | `    /// name. This test locks the JSON output so the refactoring cannot silently` | delete | Serialization test restatement and refactoring narration | history |
| 678 | `    /// change the wire format.` | delete | Refactoring narration | history |
| 845 | ``    /// Container `c` depends on `a`; `x` is a coverage child of `c` outside`` | delete | Restates fixture setup and the coverage test | restates |
| 846 | ``    /// its dependency closure and shares the prefix `c000` with it; `o` is`` | delete | Restates fixture IDs and the prefix assertion | restates |
| 847 | `    /// unrelated.` | delete | Restates fixture setup | restates |
| 881 | `        /// Each finding's message names it.` | delete | Restates the fixture's message assignments | restates |

## Part B

Old line numbers refer to `c99fc88ee`. The table includes the previously deleted line restored during this audit.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 38 | `/// Where a report finding came from.` | restates |
| 41 | `    /// A local rule.` | restates |
| 43 | `    /// A graph rule.` | restates |
| 45 | `        /// Whether the rule needs the whole repository at transition time.` | home declarations/rules.rs:846 |
| 48 | `    /// A built-in validation pass.` | restates |
| 55 | `    /// Where the finding came from.` | restates |
| 57 | `    /// The issue whose rule application fired the finding.` | home validation/graph.rs:155 |
| 59 | `    /// Whether the finding reports unusable configuration.` | home validation/graph.rs:168 |
| 61 | ``    /// The wire form; its `issue_id` is the attribution.`` | home validation/report.rs:99 |
| 66 | ``    /// A local rule's finding on `issue_id`.`` | restates |
| 76 | `    /// A graph rule's finding.` | restates |
| 88 | ``    /// A built-in pass's finding, fired by and attributed to `issue_id`.`` | restates |
| 128 | ``    /// Build a [`ReportedFinding`] from a [`Finding`] and an optional issue id.`` | restates |
| 138 | `    /// Whether this finding is error-severity (the threshold that fails` | home validation/report.rs:143 |
| 139 | ``    /// `jit validate`).`` | home validation/report.rs:143 |
| 163 | `    /// The number of error-severity findings.` | restates |
| 220 | `    /// Whether any matched rule failed for the issue.` | home validation/report.rs:185 |
| 234 | ``/// A validation view, computed by [`ValidationReport::select`].`` | restates |
| 237 | ``    /// Every finding, and the structural failure as [`StructuralFailure`].`` | home validation/report.rs:370, validation/report.rs:971 |
| 245 | `        /// The firing issue.` | restates |
| 247 | `        /// The rule's name.` | restates |
| 287 | ``/// What selections other than [`Selection::Whole`] read besides the findings.`` | home validation/report.rs:469 |
| 291 | ``    /// The rule set, or the `rules-file` message when it did not load.`` | home validation/report.rs:496 |
| 294 | `    /// The report's findings by the issues they concern, built on first use.` | restore |
| 389 | `/// A whole-repository selection from a report computed without the history` | home validation/report.rs:470 |
| 390 | `/// verdicts.` | home validation/report.rs:470 |
| 400 | `    /// The report's structural failure.` | restates |
| 402 | `    /// Every finding of the report.` | home validation/report.rs:370 |
| 406 | `/// A configured rule that cannot be evaluated against the selected issue.` | home validation/report.rs:472 |
| 410 | `    /// The selected issue.` | restates |
| 412 | `    /// The requested rule.` | restates |
| 414 | `    /// Why the rule cannot be selected.` | restates |
| 432 | ``/// The membership predicate of one resolved [`Selection`].`` | restates |
| 450 | ``    /// The wire form of `finding` when the selection admits it.`` | restates |
| 499 | ``    /// The findings `selection` admits.`` | restates |
| 500 | `    ///` | restates |
| 529 | `    ///` | restates |
| 574 | ``    /// The parsed record of `id`.`` | restates |
| 575 | `    ///` | restates |
| 588 | ``    /// The findings `membership` can admit: every finding for the whole`` | home validation/report.rs:971 |
| 589 | `    /// report, else those its issues' index entries name.` | home validation/report.rs:275 |
| 696 | `    // --- ReportedFinding JSON byte-identical round-trip ----------------------` | restates |
| 698 | ``    /// Serialized `severity` MUST be the snake_case token, not the enum variant`` | restates |
| 699 | `    /// name. This test locks the JSON output so the refactoring cannot silently` | history |
| 700 | `    /// change the wire format.` | history |
| 723 | ``    /// `severity` serializes with the vocabulary's explicit token spelling.`` | restates |
| 741 | `    // --- RuleOutcome JSON byte-identical round-trip --------------------------` | restates |
| 743 | ``    /// `scope` and `severity` serialize with their declared snake_case tokens.`` | restates |
| 760 | `        // Local scope too.` | restates |
| 775 | `    // --- is_error / has_errors enum comparisons ------------------------------` | restates |
| 777 | ``    /// `is_error()` must use enum comparison, not a string round-trip.`` | restates |
| 795 | ``    /// `RuleReport::has_errors()` delegates to `ReportedFinding::is_error()`.`` | restates |
| 811 | ``    /// `ExplainReport::has_errors()` uses enum comparison on `severity`.`` | restates |
| 861 | `    // --- Selection membership ------------------------------------------------` | restates |
| 879 | ``    /// Container `c` depends on `a`; `x` is a coverage child of `c` outside`` | restates |
| 880 | ``    /// its dependency closure and shares the prefix `c000` with it; `o` is`` | restates |
| 881 | `    /// unrelated.` | restates |
| 915 | `        /// Each finding's message names it.` | restates |
| 970 | `        /// A report whose rule set did not load.` | restates |

## Edits:

Only `crates/jit/src/validation/report.rs` changed. I verified byte equality for the pre-edit code and all four protected schema documentation blocks against `c99fc88ee`. `git diff --check` passed. Build and test validation remains with the lead.

```text
deleted L42
deleted L52
deleted L54
deleted L56
deleted L129
deleted L130
deleted L210
deleted L224
deleted L227
deleted L275
deleted L279
deleted L376
deleted L377
deleted L391
deleted L395
deleted L397
deleted L399
deleted L434
deleted L555
deleted L568
deleted L569
deleted L676
deleted L677
deleted L678
deleted L845
deleted L846
deleted L847
deleted L881
restored     /// The report's findings by the issues they concern, built on first use. at L271
kept: 96, deleted: 28, restored: 1
```

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
