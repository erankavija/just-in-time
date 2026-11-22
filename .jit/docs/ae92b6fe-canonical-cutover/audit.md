# Canonical-cutover audit

> **Diátaxis Type:** Reference

Audited merged tree: `621deaa6815aa31a2ee9968d37f9f11cecfbf0ca`, 2026-11-22,
plus this audit's own change. All eleven implementation merges below are
ancestors of this tree.
This document closes the [investigation](investigation.md) inventory against
the landed diffs and current files. The required word and store scans pass.

## Methods

| Method | Discovery and closing verification |
|---|---|
| K — keyword sweep | Investigation searched `legacy`, compatibility, fallback, deprecated, migration, superseded, alias, retired, and related terms across Rust, web, scripts, profiles, documentation, prompts, configuration, and skills. Closing sweep uses the exact command below. |
| S — serde and serializer reading | Read defaults, aliases, untagged forms, omitted fields, and decode paths for issues, document references, gate runs/findings/verdicts, events, index, redo records, and declarations. Compare optional-field meanings and gate-run fidelity with current writers. |
| B — parsing-branch reading | Inspect alternative-form branches in container resolution, template application, CLI/profile selectors, item addresses, and the standards scripts. Confirm deletion or the explicit retained-input decision from the merge diff. |
| T — test names and fixtures | Trace tests naming old/removed forms and hand-written JSON through their merge diffs, including negative guards and fixture wording. Review additional removals in schema/graph/profile tests and the standards self-tests added during implementation. |
| W — web/serializer comparison | Compare `web/src/types/models.ts` and UI fallbacks with Rust serializers; inspect the changed `web/src/test/graphNode.ts` fixture prose. |
| D — store scan | Parse every issue and every gate-run JSON outside `verdicts/`; check required fields, writer keys, document formats, headings, and timestamp predicates below. Whole-repository validation supplies the authoritative writer-byte comparison. |
| H — holistic review | The epic's holistic review read the merged tree for tests naming a removed form and comments narrating superseded representations; its findings seeded task 147180f6. |
| N — negative-assertion shape sweep | Read every Rust, web, and shell self-test hit for a negated `contains`, `is_none`, `not(…)`, unknown-field, or `.get("data")` tolerance, plus history words (`no longer`, `previously`, `used to`, `historical`, `migrated`, `former`, `removed`, `now`) in comments and rustdoc. Each hit is judged on whether it exists only because the form was once valid. |
| C — comment triage and judgment pass | A keyword triage listed 1,065 comment and rustdoc lexicon hits in `crates/`, `scripts/`, `web/src/`, `contrib/`, and `.agents/skills/*/scripts/`. The judgment pass reads each hit in context, every further comment matching a history lexicon (replaces, instead of, unlike, the bare, copied, hand-maintained, tolerat, compat, previously, used to, no longer, now, once, former, original, regression, fix, bug, TDD, phase, task, review round, finding labels), and every comment block of `config.rs`, `errors.rs`, `storage/errors.rs`, `commands/claim.rs`, `commands/document.rs`, `document/`, and the claim and document tests. A comment that narrates history, names what it replaced, or contrasts with a removed form is deleted or rewritten as the current contract. |
| P — path-existence check | Every file or path named in those comments is checked against the tracked tree and the paths code writes. Each path absent from both is a reference to a removed artifact (`labels.json`, `.git/jit/locks/rules.lock`, archived `dev/archive/` design docs, `../gf2/scripts/cargo-ci.sh`); every such comment is deleted or rewritten. Example, fixture, and external-tool paths remain. |
| Merge verification | For each listed merge, inspect `git diff <merge>^1 <merge> -- <paths>` (equivalently the first-parent merge change), rather than treating the plan's proposed disposition as evidence. Read current symbols after subsequent merges. |

The non-keyword discoveries are explicitly accounted for:

| Method | Sites the keyword sweep missed | Final disposition |
|---|---|---|
| S, D | `domain/types.rs`: `GateRunResult.origin`, `evaluation_stability`; stored `tree_dirty` keys | Fields required; stored runs rewritten; extra keys removed (4d23b916). |
| S | `validation/record_fidelity.rs::gate_run_drift` earlier-schema exemption | Exemption deleted; every run reproduces writer bytes (4d23b916). |
| B | `commands/profile.rs::TaggedSelector`; `cli.rs::ValidateArgs.divergence` and `dispatch/validate.rs` | Branches/stub and their tests deleted (f93f5bc4). |
| B | `commands/item.rs::RepairTarget::IssueSelfId` kindless-address repair hint | Retained as current error help, explicitly assigned to concurrent epic a03fc676 by DEC-6. |
| D | `.jit/issues/*.json`: 54 alternative criteria headings | Rewritten to `## Success Criteria` (f3563b3c). |
| T | `tests/scratch_build/repository_state_cutover_tests.rs::retired_error_terms` | Removed with its helper and adversarial assertion (f93f5bc4). |
| T | `scripts/docs-policy-phrases.toml` — `forbid` entries guarding removed forms | Removed; current prose constraints retained (9b7b3234). |
| H | `declarations/gates.rs`, `profile/wire.rs`, `output.rs`, `commands/profile.rs`, `tests/fast_rules/project_render_harness_tests.rs` removed-form assertions; `repository_state/rule_serialize.rs` history comment | Assertions deleted or renamed to a neutral field; comment states the current stem contract (147180f6). |
| N | `agent_config.rs` removed agent keys; `repository_state/default_rules.rs` and `tests/cli_query_graph/label_constraints_tests.rs` removed rule-family exclusions; `data`-wrapper tolerance in three CLI test files; envelope comments and history rustdoc listed below | Deleted or rewritten to current behaviour (147180f6). |
| C, P | History-narrating comments and comments naming removed paths across the workspace | Each site listed under "Comment and rustdoc sites" with its disposition (147180f6). |

Rust site paths in the tables below are relative to `crates/jit/src/` unless
they start with `tests/` (relative to `crates/jit/`) or another explicit root.
Deleted full paths use Git’s `revision:path` notation so their cited source
remains inspectable with `git show`.

## Delivery references

| Child task | Merge | Delivered scope |
|---|---|---|
| 52de26ed | `bc7a94769` | Template bracket branch and related prose |
| 125fe588 | `90e5b4072` | Exact short-id container labels |
| ac83353e | `08fe45827` | Item/address/binding tests and prose |
| e17c9607 | `6bf24b452` | Dangling dependencies and fixture wording |
| f3563b3c | `9841e8fac` | Single criteria heading and stored headings |
| f93f5bc4 | `b42e03e5b` | Removed command surfaces and negative guards |
| 9b7b3234 | `800774a3a` | Scripts, policy phrases, documentation, web fixture prose |
| 4d23b916 | `a61acb360` | Required gate-run fields and canonical stored runs |
| 4b83b804 | `a822d291c` | Rule prose and projection absence assertions |
| 87866586 | `17824be9b` | Plain-text gate-run wording |
| 3e06a913 | `0e7716ad9` | Issue/document-reference absence meanings and stored records |
| f5c9711b | this audit's change | Standards self-test non-criteria-heading fixture |
| 147180f6 | `5eb69be4d` | Remaining removed-form assertions and history comments |

Each task citation below identifies its merge through this table.

## Final site dispositions

### Persisted records and gates

| Site / symbol or content | Final disposition | Delivery |
|---|---|---|
| `domain/types.rs::test_old_issue_file_without_timestamps_loads_and_roundtrips` (seed) | Superseded ready-state JSON fixture deleted. Current omission/round-trip property uses a typed unassigned fixture in `test_issue_serialization_omits_unset_lifecycle_timestamps_and_loads_them_unset`. | 3e06a913 |
| `domain/types.rs::test_issue_loads_legacy_offset_timestamp` (seed) | Offset-shape test deleted; no special timestamp parser added. | 3e06a913 |
| `domain/types.rs::Issue`: `description`, `content_format`, `first_ready_at`, `claimed_at`, `done_at` rustdoc | Uses success-criteria terminology and current absence meanings; no justification by earlier records. Timestamp fields remain optional. | 3e06a913 |
| `domain/types.rs::test_document_reference_backward_compatibility` (seed) | Old `.md` fixture deleted. Current unset-format round trip uses `data/report.bin`; populated-format test renamed `test_document_reference_serialization_round_trips_format`. | 3e06a913 |
| `domain/types.rs::DocumentReference.format` | Rustdoc states detection at reference creation and omission when no format was detected. | 3e06a913 |
| `domain/types.rs::Issue.slug`, `content_format`, lifecycle fields, `archived_from`; `GateState.run_id`; `DocumentReference.commit/label/doc_type` | Retained current meanings: optional directory slug; inherited content parser; unreached milestones; archive origin required only when archived; no recorded gate run; nullable reference metadata. Implicit serde handling of absent `Option` keys is retained. | Retained by DEC-3/4; absence prose in 3e06a913 |
| `domain/types.rs::IssueWire` and `GateRunResult` unknown-key reads | Retained cross-version behavior, outside cutover scope (DEC-3). Unknown keys are discarded on write; persisted drift still fails fidelity. | DEC-3; generic gate-run unknown-key test in 4d23b916; storage prose in 3e06a913 |
| `storage/gate_runs.rs`: `test_load_gate_run_without_findings_field_defaults_to_none`, `test_load_legacy_gate_finding_without_references_defaults_empty`, `test_load_gate_run_ignores_retired_tree_dirty_key` (seed) | All three hand-written superseded-shape tests deleted. | 4d23b916 |
| `domain/types.rs::GateRunResult.origin/evaluation_stability`; `GateVerdictOrigin` / `GateEvaluationStability` defaults; missing-origin test | Serde defaults and enum `Default` implementations removed. Test requiring both fields replaces missing-origin acceptance. | 4d23b916 |
| `validation/record_fidelity.rs::gate_run_drift` and exemption test | Key-set exemption and its test deleted. Every run is decoded, identity-checked, and compared byte-for-byte with `serialize_gate_run`; generic extra-key/noncanonical-byte coverage retained. | 4d23b916 |
| `storage/reference.rs::ensure_load_requires_always_fields`; `docs/reference/storage-records.md` gate-run contract | Derived schema now proves the documented always-written fields are required on load; generated reference updated. | 4d23b916 |
| `.jit/gate-runs/` evidence records outside `verdicts/` | Missing verdict origins/stability written explicitly and `tree_dirty` removed; canonical writer bytes restored. Closing counts below include runs added after that rewrite. | 4d23b916 |
| `domain/types.rs::GateRunResult.findings/termination/inputs_digest`; `domain/gate_findings.rs::GateFinding/GateFindings` defaults and omitted `references` | Retained current shapes: plain-text checker, checker not ended by jit, no declared/readable inputs, optional checker findings metadata. Current omission test remains in `gate_findings.rs`; plain-text decoding has a typed-fixture test in `types.rs`. | 4d23b916; prose 87866586 |
| `commands/gate_check.rs::compact_run_history_for_context`; `domain/types.rs::GateContext.run_history` and `GateRunResult.findings` | Plain-text runs described as current checker output; history compaction behavior unchanged. Test renamed `test_check_gate_run_history_keeps_only_latest_plain_text_run_with_stdout`. | 87866586 |
| `domain/gate_findings.rs::GateFinding` rustdoc; `tests/fast_docs_templates/ai_review_verdict_tests.rs::test_wrapper_contract_documents_optional_references_without_requiring_them` | Compatibility rationale removed; current optional-reference contract and its test retained. | 87866586 |
| `contrib/gates/code-review-prompt.md` run-history instruction; `docs/how-to/custom-gates.md` optional references and history example; `dev/TESTING.md` history-test entry | Describe plain-text stdout and optional references without removed-shape rationale. Testing guide names the current test. | 87866586 |
| `declarations/gates.rs::test_gate_registry_parser_rejects_unknown_key_by_name` | `auto` and `example_integration` cases deleted. The test owns gate-entry unknown-key rejection with `undeclared_key` alone. | 147180f6 |
| `agent_config.rs::test_load_from_unknown_key_error_names_the_key` | `[behavior]` and `default_ttl_secs` cases deleted; top-level `[other]` and in-section `undeclared_key` cases keep the current rejection. | 147180f6 |
| `.jit/issues/*.json`: lifecycle timestamps, assignees, `.md` reference formats | Derivable values restored from evidence/detection; 21 unsupported assignments cleared under owner ruling (full list below). | 3e06a913 |

### Container labels, item addressing, rules, templates, and fixtures

| Site / symbol or content | Final disposition | Delivery |
|---|---|---|
| `validation/graph.rs::resolve_container`; `domain/identity.rs::is_short_id_match` | Exact canonical short-id equality replaces generic prefix resolution. Full ids and every other length are unresolvable; an exact short-id collision remains ambiguous. `docs/concepts/planning-bracket.md` documents the exact-length/unique-match contract. | 125fe588 |
| `validation/graph.rs::test_container_indirection_full_id_label_still_resolves` (seed), short-id/prefix tests; `validation/selection_proptests.rs` labels | Full-id acceptance and ambiguous-partial-prefix tests deleted. Properties cover exact short-id resolution and other-length unresolvability; collision test retained. Generated labels use `short_id()`. | 125fe588 |
| `validation/graph.rs::label_credits_id` prose | Describes an unqualified label as crediting nothing and being reported; no migration instruction. Qualified issue addresses and declared short-id sugar remain current inputs. | 125fe588; further prose 4b83b804 |
| `commands/item.rs`: kindless/named-project parse-error tests, generic registry-first issue-kind test, `test_show_item_kindless_at_address_is_parse_error_not_self_id_match`; `domain/item.rs`: parser and invariant-kind tests; `tests/cli_item_validate/item_cli_tests.rs` | Tests retained for current parsing, ordinary configured-kind routing, and qualified-id round trips; names/comments state those properties rather than removal of a fallback/reserved-name branch. | ac83353e |
| `commands/item.rs::RepairTarget::IssueSelfId` | Retained kind-segment repair hint and tests as current error help (DEC-6), owned by concurrent a03fc676. | Explicit retain decision; no removal in ac83353e |
| `validation/drift.rs::test_legacy_bare_name_binding_is_rejected` / `test_legacy_colon_form_binding_is_rejected` | Both removed-form negative tests deleted. | ac83353e |
| `domain/item.rs` module/registry prose; `commands/item.rs` resolution and rule-fixture comments | Historical kindless-path, reserved-name, and migration framing removed; current config/address behavior retained. | ac83353e |
| `declarations/rules.rs::Assertion::TypeHierarchy`, type-hierarchy vocabulary, `RawRule.description`; `repository_state/default_rules.rs` module/default-membership/schema prose | Explain current conditions, rule-name display default, registry-derived membership, and schema assertions; no removed config flags or checks used as rationale. Runtime rules unchanged. | 4b83b804 |
| `validation/graph.rs::warning_message` prose and kind-expansion comments; `tests/cli_query_graph/label_constraints_tests.rs`; `tests/cli_item_validate/validate_cli_rule_tests.rs` | Current validation and scoped-option terminology replaces historical wording. Finding messages unchanged. | 4b83b804 |
| `repository_state/rules_gates_projection.rs::rule_metadata_suffix` and projection tests | Current prose suffix documented; negative `severity:` / `enforce:` assertions deleted. | 4b83b804 |
| `commands/template.rs::derive_template_apply` planning-only bracket branch (seed); `tests/fast_docs_templates/template_apply_tests.rs::test_apply_rejects_legacy_planning_only_bracket` | Branch and test deleted without replacement. Generic application may create another planning node; accepted by DEC-7. | 52de26ed |
| `tests/cli_query_graph/scope_validation_tests.rs` inline-template comment; `docs/how-to/adopt-planning-bracket.md` manifest paragraph; `.agents/skills/jit-planning-lead/references/breakdown.md`; `.agents/skills/jit-planning-lead/evals/evals.json` synthetic result-envelope scenario | Historical/fallback wording removed; current inline-plan, manifest, and synthetic-eval behavior retained. | 52de26ed |
| `repository_state/default_rules.rs::test_fixed_default_contract_mf1` | Exclusions of `require-type-label`, `label-format-custom`, and `namespace-values-`/`-pattern-`/`-required-` rules deleted; the exact rule-list assertion and colon-free names remain. | 147180f6 |
| `tests/cli_query_graph/label_constraints_tests.rs::test_config_show_json_includes_namespace_registry` | The three removed rule-family absence assertions and the "still exposed" comment deleted; registry exposure and the derived uniqueness rule remain. | 147180f6 |
| `repository_state/rule_serialize.rs::render_rule`, `render_label_coverage`, `test_round_trip_canonical_label_format_specifically` | Schema-stem and key-order comments state the origin-qualified stem and alphabetical order without the former colon-qualified name. | 147180f6 |
| `repository_state/projection.rs::test_render_id_anchor_rows_matches_typed_invariant_render`; `config.rs::ProjectionConfig` | Migration and replaced-table rationale deleted; parity oracle and generic projection shape retained. | 147180f6 |
| `tests/fast_rules/project_render_harness_tests.rs`: module doc, parity tests, `test_missing_target_is_typed_error_naming_projection`, `test_two_phase_render_writes_nothing_when_a_later_projection_fails` | Implicit `.jit/<name>.md` absence assertion and its doc clause deleted; typed `MissingTarget` remains. "Migrated", replaced-marker-error wording, and review-round finding labels removed. | 147180f6 |
| `commands/graph.rs` dependency-summary serialization test | `inprogress` key absence assertion deleted; the `in_progress` and `done` key assertions remain. | 147180f6 |
| `tests/cli_item_validate/validate_drift_builtin_tests.rs::test_validate_reports_drift_without_opt_in_rule`, `test_validate_clean_when_no_invariant_is_declared`; `validation/drift.rs::test_unclaimed_rules_and_gates_are_not_drift`; `commands/bulk_update.rs` label-format rejection test | `enforced-but-undeclared` absence assertions deleted; `drift.rs` owns the unclaimed-rule property. Consolidation and removed-check comments rewritten as the current rule. | 147180f6 |
| `tests/fast_docs_templates/template_apply_tests.rs` plan-location test; `schema.rs::test_schema_state_enum_covers_every_state` | ID-prefixed plan filename absence assertion and the special-cased `rejected` assertion deleted; the positive plan path and exact `State::ALL` equality remain. | 147180f6 |
| `commands/graph.rs` summary-key test, `tests/fast_docs_templates/template_apply_atomicity_tests.rs` module doc, `tests/cli_query_graph/scope_validation_tests.rs` plan seeding | Regression-history, superseded-write, and retired-path comments deleted. | 147180f6 |
| `domain/type_taxonomy.rs` tests; `validation/drift.rs::test_advisory_invariant_with_no_binding_is_clean` | Notes about deleted hierarchy-dependency tests deleted; drift comment states that an unclaimed rule is not drift. | 147180f6 |
| `commands/batch_create.rs::test_collect_problems_duplicate_type_label_via_write_validation`; `tests/fast_issue/transition_graph_enforcement_tests.rs` state-arm tests; `tests/fast_issue/readiness_coherence_tests.rs` | Defect-history comments rewritten as the property each test asserts. | 147180f6 |
| `commands/test_helpers.rs::setup` (seed) | Describes lease enforcement off for tests that do not exercise enforcement; behavior retained. | e17c9607 |
| `validation/strictness.rs::Strictness::DEFAULT`, `blocks`, `test_loose_matches_pre_strictness_rule`; `gate_presets/catalog.rs` fixture; `profile/wire.rs` fixture | Current strictness prose and `test_loose_blocks_only_enforced_errors`; neutral `not-a-preset.json` and `incompatible-package` fixture names. | e17c9607 |
| `commands/issue.rs` dependency enrichment/deletion docs/tests; `commands/dependency.rs` stored-edge resolution/removal rustdoc; `output.rs` dangling-dependency test; `tests/fast_issue/short_hash_tests.rs` raw-edit fixture; `docs/reference/cli-commands.md` dangling array and `dep rm` | Dangling ids remain inspectable/removable; rationale and fixtures describe external edits or merge damage. Deletion still cascades. | e17c9607 |

### Comment and rustdoc sites

Found by method C or P. "Deleted" removes narration with no current contract;
"rewritten" states the contract the comment now carries.

| Site / symbol or content | Final disposition | Delivery |
|---|---|---|
| `config.rs::JitConfig.namespaces` (P) | Rewritten: optional label namespace registry, without `labels.json`. | 147180f6 |
| `config.rs::EffectiveConfig::full_snapshot` | Rewritten: `config show` renders this snapshot and resolves sections two ways; the "third merge policy" clause and the default-filled `config show` contrast deleted. | 147180f6 |
| `config.rs` tests: `test_parse_validation_behavioral_fields`, `test_projection_empty_kind_list_is_rejected`, enforcement-token test, `[coordination]`/`[worktree]` and `[project]` banners | Rewritten as the accepted keys and the rejection; "survive", "now caught", review-round, and TDD notes deleted. | 147180f6 |
| `errors.rs::TransitionBlocker` gate mode, `TransitionBlockedError` remediation, `test_gate_block_remediation_names_by_for_manual_gate` | Rewritten: the remediation names the required `--by` form, without the former bare `evaluate`. | 147180f6 |
| `commands/batch_create.rs` module doc; `test_collect_problems_invalid_label_via_write_validation` | Rewritten: the declarative array the command reads, and validation reporting malformed labels as `WriteValidation` problems; replaced loops and "now caught" deleted. | 147180f6 |
| `commands/bulk_update.rs::test_apply_bulk_update_single_issue`; `commands/gate_check.rs::test_check_gate_automated_success`, `test_check_gate_automated_failure`; `commands/claim.rs::test_claim_renew_indefinite_lease` | Step-narration comments deleted. | 147180f6 |
| `commands/claim.rs::test_claim_acquire_synchronized_succeeds_over_an_event_log_past_the_former_ceiling`; `commands/document.rs::test_add_document_reference_succeeds_over_an_event_log_past_the_former_ceiling` | Rewritten: the operation succeeds over a log past 16 MiB / 64 MiB, without the ceiling the log "once held". | 147180f6 |
| `commands/issue.rs::confirm_deletion_allowed`; `tests/cli_repo_workflow/cross_worktree_integration_tests.rs::test_deletion_requires_env_var` | "Phase 3" labels deleted; the deletion-confirmation contract remains. | 147180f6 |
| `commands/issue.rs::test_claim_issue_enforces_prechecks`, `test_claim_issue_succeeds_when_prechecks_pass`, `test_claim_rejects_different_assignee_when_already_assigned`, `test_manual_transition_to_ready_state_actually_changes_state` | "Currently FAILS", "after fix", "BUG", and TDD notes deleted; the assignee test states that a claim names the current holder. | 147180f6 |
| `commands/mod.rs::overrides_from_repo_changes` | Rewritten: a test helper for proposed changes in repository-relative paths, without the former init/profile producer. | 147180f6 |
| `commands/serve.rs::test_inherit_listener_scrubs_inherited_listen_pid`; `gate_execution.rs::test_timeout_kills_process_group_and_does_not_deadlock` | Rewritten as the property (scrubbed at spawn; leader kept alive until the group is signaled) without the fix narrative. | 147180f6 |
| `commands/template.rs::TemplateApplyResult`, `UpstreamMoveReport` | "Now" deleted from the moved-edge field docs. | 147180f6 |
| `document/parser/mod.rs` module doc | "Added by a later task" deleted. | 147180f6 |
| `query_engine/mod.rs::test_parse_invalid_state_value_is_error_not_silent_no_match`; `query_engine/parser.rs::test_parse_error_invalid_state_value` | Fail-open bug history deleted; test names state the property. | 147180f6 |
| `repository_state/default_rules.rs::test_reconcile_adds_rule_for_new_unique_namespace` | Rewritten: adding a unique namespace derives its rule without a file write. | 147180f6 |
| `repository_state/mutation.rs::finalize_delta`; `repository_state/overlay.rs` module doc | Old delete-command and migration-shim framing deleted; overlay doc states what `apply_overlay` returns. | 147180f6 |
| `repository_state/projection.rs::render_invariants_markdown`, `render_full` | "Byte-identical to the original single-style render" clauses deleted. | 147180f6 |
| `storage/claim_coordinator.rs`: `test_acquire_claim_writes_log_under_shared_jit`, the eviction lease-record test, `test_lease_lock_loads_lists_and_applies_without_reading_the_claims_log` | Absence assertions for `.jit/claims.jsonl` and `claims.index.json` deleted, along with the planted index fixture; both tests are renamed for the properties they keep. | 147180f6 |
| `tests/cli_repo_workflow/init_tests.rs::test_init_json_gitattributes_has_no_stale_claims_jsonl_entry` | Deleted: it guarded against a removed claims-log merge-driver entry. The events.jsonl entry is owned by the init test that asserts it. | 147180f6 |
| `storage/claim_coordinator.rs` module doc (P); `test_acquire_claim_writes_log_under_shared_jit` | Archived design-doc path deleted; the claim log is stated to live in the shared control plane, without the former merge-driver entry. | 147180f6 |
| `storage/discovery.rs::test_discover_from_skips_bare_jit_without_index`, `test_discover_jit_dir_real_filesystem_skips_bare_jit`; `tests/cli_repo_workflow/repo_discovery_tests.rs::test_bare_ancestor_jit_is_skipped_not_bound` | Rewritten: a bare `.jit` without an index is skipped; regression narrative deleted. | 147180f6 |
| `storage/json.rs` `cross_worktree_tests`, `schema_v2_tests` banners; `test_equal_version_operates_normally` | Rewritten: TDD label and stale "schema v2" removed; the equal-version property stated. | 147180f6 |
| `storage/path_errors.rs::PathReadError` | Rewritten: typed so callers branch on the failure, without the replaced `anyhow` strings. | 147180f6 |
| `validation/engine.rs` `NonEmpty` and `with_keyword` docs, `humanize_regex`; tests `test_same_name_different_schema_does_not_alias`, `test_degradation_x_jit_keyword_validates_under_standard_validator`, `test_custom_keyword_enforced_end_to_end`, `test_pattern_finding_renders_regex_readably`, `test_sloppy_epic_steering_reaches_valid_write_in_two_iterations` | Task references, regression and "now" wording, and the review-finding banner label deleted; the cache-recompile and pattern-message contracts stated. | 147180f6 |
| `validation/graph.rs::test_gate_recency_stale_age_ceiling_renders_above_max` | Rewritten: ceiling division keeps the displayed stale age above the limit. | 147180f6 |
| `validation/local.rs::with_strictness`, `test_strictness_warn_only_violation_is_distinct_per_level`; `tests/fast_issue/strictness_enforcement_tests.rs::test_absent_strictness_defaults_to_loose` | Rewritten: `Loose` blocks on enforced errors alone; "pre-strictness behavior" and "now blocks" deleted. | 147180f6 |
| `validation/report.rs::test_reported_finding_json_round_trip_byte_identical`, `test_rule_outcome_json_scope_severity_byte_identical` | Rewritten: severity and scope serialize with their declared tokens, without the old string-field layout. | 147180f6 |
| `tests/cli_gate/gate_cli_integration_test.rs::test_gate_status_shows_last_run_after_evaluate`, `test_gate_evaluate_json_failure_suggests_run_history_view`, `test_gate_status_single`, `test_gate_status_shows_complete_report_without_truncation` | "Now" and mining notes deleted; the 25-line checker described without the old truncation limit. | 147180f6 |
| `tests/cli_gate/gate_evaluate_rerun_test.rs::test_manual_redefine_requires_attestation_over_stale_auto_pass`; `tests/cli_gate/gate_key_flag_test.rs` section banners; `tests/cli_gate/nested_checker_recovery_test.rs` module doc | Rewritten as current properties; regression and fix narratives deleted. | 147180f6 |
| `tests/cli_issue/batch_create_tests.rs::test_batch_create_write_time_violation_in_later_entry_zero_created`; `tests/cli_issue/issue_create_json_contract_test.rs` module doc, `test_issue_create_json_dependencies_are_enriched_objects`; `tests/cli_issue/issue_show_shape_test.rs::test_show_labels_and_dependencies_populated` | Rewritten as the rejection and the shared shape; "now" notes deleted. | 147180f6 |
| Module docs of `tests/cli_issue/issue_create_positional_type_tests.rs`, `issue_search_json_tests.rs`, `issue_search_label_filter_tests.rs`, `tests/fast_rules/label_query_tests.rs`, `tests/cli_repo_workflow/test_cli_consistency.rs`, `tests/fast_docs_templates/ai_review_verdict_tests.rs` | TDD, phase, "improvements", and regression labels deleted. | 147180f6 |
| `tests/cli_issue/verb_hint_tests.rs`, `tests/cli_repo_workflow/help_cross_reference_tests.rs` module docs | Session-mining motivation deleted; each states the hint or cross-reference it pins. | 147180f6 |
| `tests/cli_item_validate/decision_kind_tests.rs`, `risk_kind_tests.rs` sole-source tests; `item_cli_tests.rs::test_item_list_kind_invariant_registry_first_through_real_cli`; `project_render_cli_tests.rs::test_project_render_region_mode_byte_preserves_surroundings` | "Now", "stale placeholder", and rework-finding labels deleted. | 147180f6 |
| `tests/cli_item_validate/validate_drift_builtin_tests.rs` module doc | Reviewer-gap framing and "new drift" deleted; states the drift each repository reports. | 147180f6 |
| `tests/cli_query_graph/scope_validation_tests.rs::wire_plan_bracket`, `test_scope_skips_unrelated_breakdown_whose_container_is_out_of_scope…`, `test_scope_reads_criteria_from_external_plan_covered_clean`, `test_scope_relinked_nondefault_plan_covered_is_clean`, `file_backed_external_plan` | Rewritten: template-driven scope types and repository-root plan resolution; before-the-fix and buggy-base-dir narration deleted. | 147180f6 |
| `tests/cli_repo_workflow/apply_cli_tests.rs::test_apply_plan_creates_bracket_nodes`; `divergence_recovery_journey_tests.rs`; `linked_checkout_write_policy_tests.rs`; `integration_schema.rs::test_schema_issue_create_details`; `config_get_tests.rs` scalar get | "Now" and old hand-mapped-key wording deleted. | 147180f6 |
| `tests/cli_repo_workflow/claim_integration_tests.rs`: `issue claim --help` section banner, `test_config_show_reports_the_lease_enforcement_mode_issue_update_applies`, `test_config_show_reports_the_lease_limits_claim_acquire_enforces` | Rewritten: the help property, and `config show` reporting the mode and limits enforcement applies; "replacing the stale wording" and "once diverged" deleted. | 147180f6 |
| `tests/cli_repo_workflow/init_tests.rs::test_init_outside_git_scaffolds_rules_without_creating_dot_git` (P), `test_init_json_appends_to_existing_gitattributes_reports_modified` | Rewritten: init outside Git scaffolds `rules.toml` without a `.git` directory, without the removed scaffold lock `.git/jit/locks/rules.lock`; no temporary sibling remains. | 147180f6 |
| `tests/cli_repo_workflow/integration_test.rs::test_bug_5dbc3548_deleted_issue_not_in_query`; `workflow_tests.rs::test_workflow_gates`; `worktree_identity_tests.rs::test_load_or_create_creates_new_identity`, `test_init_removes_copied_worktree_json_with_wrong_path`; `worktree_cli_tests.rs::test_worktree_info_creates_identity_file`, `test_recover_success` | Bug-history, before/after-fix, "for now", and step comments deleted. | 147180f6 |
| `tests/cli_repo_workflow/external_data_root_tests.rs::test_worktree_info_neither_reads_nor_rewrites_a_stale_store_identity` | Deleted: it planted an identity at the store location D-30 retired and asserted jit ignores it. | 147180f6 |
| `tests/cli_repo_workflow/serve_cli_tests.rs::test_serve_fg_serves_when_child_runs_bootstrap_recovery` | Rewritten: the parent releases its recovery session before waiting; pre-fix symptom narration deleted. | 147180f6 |
| `tests/fast_docs_templates/research_bracket_tests.rs`, `sdd_bracket_tests.rs` module docs (P) | Task and sibling-task notes deleted; the spine cites `docs/concepts/planning-bracket.md` instead of an archived design-doc path; the closure rule's current `child-type-exclude` stated. | 147180f6 |
| `tests/fast_docs_templates/template_apply_tests.rs` module doc, internal `depends_on` edge test, `test_force_finds_breakdown_after_spine_reshaping_no_duplicate`, `test_apply_propagates_malformed_preset_error_instead_of_falling_back_to_registry_key` and its banner | Rewritten as current properties; task ids, "buggy code", and exit-code-fix wording deleted. | 147180f6 |
| `tests/fast_docs_templates/content_parser_cross_format.rs`, `git_module_tests.rs` | "Future regression" wording rewritten as the condition checked. | 147180f6 |
| `tests/fast_issue/state_transition_fix_tests.rs::test_validate_fix_transitions_backlog_to_ready`, `test_validate_fix_complex_dependency_chain`; `tests/fast_issue/test_no_coordinator.rs::test_gates_work_without_coordinator` | "Now" step comments deleted. | 147180f6 |
| `tests/fast_rules/default_rules_registry_derivation_tests.rs` module doc, `test_missing_default_schema_still_validates_and_enforces`, `test_corrupt_default_schema_still_validates_and_enforces` | Rewritten: the rule derives its set from the loaded registry; observed-defect story and finding labels deleted. | 147180f6 |
| `tests/fast_rules/example_rulesets_tests.rs::sdd_criteria_label_match` banner; `tests/fast_rules/local_rule_enforcement_tests.rs` module doc, `test_update_force_noop_logs_bypass_for_each_violated_rule`, `test_force_bypass_event_emitted_after_successful_create_publication`, `test_no_bypass_event_when_publication_fails`; `tests/fast_rules/validate_rule_runner_tests.rs::test_explain_non_matching_rule_is_reported_as_skipped` | Sibling-task merge note, "new" event, regression and "now" wording deleted; bypass-event ordering stated. | 147180f6 |
| `tests/fast_rules/project_render_harness_tests.rs::test_full_style_dispatches_on_registry_source_not_kind_name`, `test_full_style_issue_scoped_kind_is_typed_error_and_writes_nothing`, full-style missing-source test | Review-round finding labels (`F1`, `F2`, `Round-2`) deleted; requirement and invariant citations kept. | 147180f6 |
| `tests/scratch_build/build_profile_policy_tests.rs`, `dependency_feature_policy_tests.rs` module docs | Rewritten as the policy checked and its benchmark evidence, without "regression coverage for" task history. | 147180f6 |
| `crates/server/src/routes.rs::test_get_document_by_path_success`, `test_inject_base_href_handles_non_ascii_in_head`; `crates/server/tests/server_integration/document_api_tests.rs::test_get_document_content_not_yet_implemented`; `crates/server/tests/server_integration/graceful_shutdown_tests.rs::start_server_draining_for`, `test_the_drain_assertion_rejects_a_server_that_force_closes_early` | Rewritten as the resolution, UTF-8 boundary, and early-deadline properties; fix, panic, and "for now" narration deleted. | 147180f6 |
| `scripts/cargo-ci.sh` header (P) | Provenance note naming `../gf2/scripts/cargo-ci.sh` deleted. | 147180f6 |
| `scripts/cargo-ci-selftest.sh` merge-guard fixtures | "Caller of the old form" rewritten as a caller with an incompatible argument list; vacuous-guard history rewritten as what the gate checks. | 147180f6 |
| `scripts/docs-check-canonical.sh` status legend; `scripts/docs-check-citations.sh` rule (c); `scripts/docs-check-policy-phrases.sh` header; `scripts/docs-check-selftest.sh` header and defect labels; `scripts/docs-mechanical.sh` exit-code note; `scripts/rust-build-budget.sh` fixture | "No longer", "gone", "earlier revision", "does not catalog removed forms", `F4`, and "regression" wording rewritten as the current condition. | 147180f6 |
| `.agents/skills/jit-execution-lead/scripts/reclaim-worker-worktree.sh`; `.agents/skills/jit-project-lead/scripts/standards-fix.sh` header; `test-standards-fix.sh`; `test-standards-scan.sh` | "Old file", "no longer holds", "now judgment", and "regression" wording rewritten as current behavior. | 147180f6 |
| `web/src/components/Graph/GraphView.tsx::getClusterAwareLayout`; `web/src/components/Graph/GraphView.collapse.test.tsx` | "New" algorithm, "now positioned", phase label, and TDD placeholder comments deleted or rewritten. | 147180f6 |

### CLI, server, web, and removed-surface guards

| Site / symbol or content | Final disposition | Delivery |
|---|---|---|
| `cli.rs::ValidateArgs.divergence`; `dispatch/validate.rs` hint branch; `tests/cli_repo_workflow/worktree_cli_tests.rs` spelling test | Hidden flag/stub and its test deleted; hint examples removed from `docs/reference/cli-commands.md` and `docs/reference/worktree-validate.md`. | f93f5bc4 |
| `commands/profile.rs::ProfileSelectorError::TaggedSelector`, `parse_profile_selector`, tagged-selector unit test; `tests/cli_repo_workflow/profile_cli_tests.rs` tagged/positional/`--from` tests | Tagged-selector branch/variant and removed-form rejection tests deleted, including `init --from` test. Current directory-selector behavior remains. | f93f5bc4 |
| `tests/cli_issue/removed_commands_tests.rs` and `tests/cli_issue/mod.rs` declaration; `tests/fast_docs_templates/schema_tests.rs::test_schema_omits_removed_commands` | Removed-command negative suite/file and module declaration deleted. | f93f5bc4 |
| `crates/server/src/routes.rs` — `test_create_routes_omits_retired_paths_and_keeps_retained_paths` | Removed-route assertions deleted; current `/gates` property survives in `test_get_gates_returns_ok_with_gate_list`. | f93f5bc4 |
| `tests/cli_repo_workflow/mod.rs::repository_package_at` | Fixture comment now describes a directory path without the removed `path:` selector tag. | f93f5bc4 |
| `tests/cli_repo_workflow/profile_acceptance_tests.rs` schema/release-smoke tests; `tests/cli_repo_workflow/version_cli_tests.rs` withdrawn fields | Removed exact profile/flag inventory assertions, removed-command/status smoke exclusions, and withdrawn git/clock version-field exclusions. Current profile and version presence checks remain. | f93f5bc4 |
| `tests/cli_issue/recover_command_tests.rs` `transactions_recovered` absence assertion | Deleted; current recovery response checks remain. | f93f5bc4 |
| `tests/scratch_build/repository_state_cutover_tests.rs` error-vocabulary helper, assertions, module prose | Retired profile-error term checks deleted; module and test names describe current publication/package boundaries. Current no-embedded-package-bytes property remains. | f93f5bc4 |
| `schema.rs` command/response guards, hidden-item fixture, graph response fields, profile `manifest`; `tests/cli_repo_workflow/integration_schema.rs` profile inventories/`--from`/single-manifest checks; `profile_cli_tests.rs` `applied`; `tests/cli_query_graph/graph_depth_tests.rs` `children` absence | Additional removed-surface assertions deleted. Hidden-argument schema behavior now uses a synthetic current fixture. Current graph/profile response assertions retained. | f93f5bc4 |
| `output.rs` gates-view test; `tests/cli_issue/issue_create_json_contract_test.rs` | Retained view-versus-storage contract: view `gates` differs from current stored `gates_required/gates_status`; wording now names storage fields. | e17c9607 |
| `tests/cli_issue/issue_create_positional_type_tests.rs`; `cli.rs` title inputs; `tests/cli_gate/gate_key_flag_test.rs` and `cli.rs` gate inputs | Positional and declared flag forms retained (DEC-9). Title tests renamed for successful flag input, without historical terminology. | e17c9607; gate forms unchanged |
| `cli.rs::COMMAND_HINTS`, `tests/cli_issue/verb_hint_tests.rs`, command-tree alias convention test | Retained current wrong-verb UX and command convention, not superseded aliases. | Explicit inventory retain decision |
| `tests/cli_gate/gate_evaluate_exit_code_test.rs` former-error comment; `tests/cli_repo_workflow/claim_integration_tests.rs` envelope-removal comments | Historical comments deleted; current behavior/tests unchanged. | e17c9607 |
| `output.rs::JsonOutput`, `JsonError`, `test_json_output_success`, `test_json_output_serialization`, `test_json_error_serialization` | Former-wrapper rustdoc and comments removed. Constructor-only test deleted. `success`/`data`/`metadata`/`exit_code` absence assertions deleted; the serialization test asserts the output equals the data value. | 147180f6 |
| `schema.rs::generate_types` `ErrorResponse` | Removed top-level `success` and singular `suggestion` from the published schema; it now declares the serialized `details` and `suggestions`. `test_generate_types_error_response_properties_match_serialized_error` ties the schema's properties to `JsonError` serialization. | 147180f6 |
| `tests/cli_repo_workflow/apply_cli_tests.rs`, `gate_preset_edit_tests.rs`, `template_binding_cli_tests.rs::data` | `.get("data")` wrapper tolerance and its helper deleted; tests read the top-level response. | 147180f6 |
| `tests/cli_repo_workflow/worktree_cli_tests.rs::test_recover_json_output`, `test_worktree_info_surfaces_relocation_warning`; `tests/cli_issue/bulk_update_cli_tests.rs::test_bulk_update_add_labels`; `tests/cli_repo_workflow/claim_integration_tests.rs::test_claim_acquire_json_output`; `tests/cli_repo_workflow/workflow_tests.rs::test_short_hash_with_json_flag` | Envelope-removal test (duplicating `tests/cli_issue/recover_command_tests.rs::test_recover_with_json_output`) deleted; removed-field and history comments deleted or rewritten. | 147180f6 |
| `tests/cli_item_validate/validate_checker_parity_tests.rs::FOLDED_RULES` | Doc names the folded findings without the removed commands. | 147180f6 |
| `errors.rs::InvalidArgumentError`, `InvalidArgumentError::new`, `InvalidLabelPatternError`, `NotFoundError`, `DeletionNotConfirmedError`, `ValidationFailedError`, `test_invalid_argument_error_display_is_message_verbatim`; `output/failure.rs::classify_code` parser-source, retry-exhaustion, and fallback comments; `storage/errors.rs` module doc, `GateNotFoundError`, `GateRunNotFoundError`, `AmbiguousIdError`; `storage/warnings.rs`; `commands/mod.rs::MUTATION_SESSION_RETRY_LIMIT`, `MutationSessionExhausted`; `storage/memory.rs::test_memory_redo_applier_apply_refuses_a_put_over_a_pre_existing_directory` | Rustdoc describing earlier string errors, `eprintln!` warnings, copied literals, replaced bails, "previous `anyhow!` phrasing", the "Phase 3" label, and the removed migration reader removed; `Display` stated as rendering the message verbatim. | 147180f6 |
| `web/src/test/graphNode.ts` — `graphNode` | Fixture doc now states server-owned resolution fields directly. | 9b7b3234 |
| `web/src/types/models.ts`; `GraphView.tsx`, `IssueDetail.tsx`, `HtmlRenderer.tsx`, `ImageRenderer.tsx` optional-value guards | No superseded server-shape acceptance found. Optional-versus-null type inaccuracies and resulting guards remain outside this cutover's representation-removal scope (INV-2.10). | Retained inventory scope decision |

### Scripts, profiles, standards, and documentation

| Site / symbol or content | Final disposition | Delivery |
|---|---|---|
| `800774a3a^1:scripts/migrate_timestamps.py`, `800774a3a^1:scripts/fix_timestamps.py` (seed) | Both conversion scripts deleted; no committed replacement migration script. | 9b7b3234 |
| `.agents/skills/jit-project-lead/scripts/standards-scan.sh` and `.agents/skills/jit-project-lead/scripts/standards-fix.sh` criteria-section recognition | Alternative-name branches replaced with the parser's normalized `success_criteria` slug. | f3563b3c |
| `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh` / `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh` non-criteria-heading fixture | Built on `## Acceptance Criteria` by f3563b3c, which pinned a superseded heading. The fixture now uses `## Notes` and proves the current property: SC-MISSING fires and bullets under a non-criteria heading are not judged or fixed as criteria. | f5c9711b |
| `.jit/reference/content-standards.md` alternative-heading paragraph; `docs/concepts/core-model.md` criteria prose/example; 54 stored issue descriptions | Alternatives paragraph deleted; docs and stored headings use Success Criteria. Declared task-list checkbox input remains current. | f3563b3c |
| `docs/reference/storage-format.md` lifecycle, format, and compatibility paragraphs | Current absence meanings and unknown-key contract replace older-record explanations; no claim of preserving unknown keys on writes. | 3e06a913 |
| `docs/how-to/separate-store-repository.md` manual `move-claims.sh`; `dev/vision/9db27a3a-charter.md` D-30 | Owner selected option (a): procedure deleted and D-30 amended. Abandon claims left at the former location; agents re-acquire leases, and checkouts receive new identities. No migration boundary. | 9b7b3234 |
| `docs/reference/compatibility.md` explicit/idempotent migrations claim | Claim removed; current format-version refusal contract retained. | 9b7b3234 |
| `docs/concepts/core-model.md` `component:legacy`; `docs/reference/profiles.md` `legacy-workflow`; `docs/how-to/dependency-management.md` deprecated-type wording | Neutral storage/example-workflow values and current validation wording. | 9b7b3234 |
| `scripts/docs-policy-phrases.toml` header and removed-form `forbid` rows; `scripts/docs-check-policy-phrases.sh` header/diagnostic | Removed-rule/form guards deleted, including approval-vocabulary rows and placeholder/single-verdict/profile-install exclusions. Remaining `forbid` entries enforce current prose constraints. | 9b7b3234 |
| `800774a3a^1:dev/architecture/cli-and-mcp-strategy.md`; `800774a3a^1:dev/unowned/studies/multi-agent-parallelism-analysis.md`; `dev/index.md` strategy entry | Documents moved unchanged to `dev/unowned/archive/studies/cli-and-mcp-strategy.md` and `dev/unowned/archive/studies/multi-agent-parallelism-analysis.md`; live index entry removed. Link in `dev/unowned/archive/features/json-schema-api.md` adjusted. | 9b7b3234 |
| `dev/architecture/core-system-design.md` deprecated-field warning; `dev/unowned/studies/perf/session-cost-27ffbd2d.md` sidecar cleanup note | Obsolete clauses removed. | 9b7b3234 |
| `dev/vision/knowledge-management-vision.md` migration/git2 notes; `dev/eval/lead-skills-eval-baseline.md` former skill names | Historical notes/names removed; remaining current content retained. | 9b7b3234 |
| `dev/TESTING.md:237,424` migrated CLI tests / pre-redo benchmark wording | Retained verbatim: the first names adoption of the current shared subprocess harness; the second qualifies stale benchmark evidence. Neither accepts or tests a superseded record shape. The investigation's proposed prose rewrites were not delivered. | Retained; `800774a3a` changes only the history-test entry, finalized by 87866586 |
| `profile/wire.rs::test_decode_manifest_rejects_unknown_field_and_missing_field_by_name` | Superseded `jit` field replaced by neutral `undeclared-field`; unknown- and missing-field rejection remain. | 147180f6 |
| `commands/profile.rs::test_jit_default_states_the_coordination_guidance_without_its_engine_defaults`; `test_package_tree_capture_spec_admits_a_file_count_of_unshared_directory_chains` | Exclusion of three removed coordination keys deleted; test renamed `test_jit_default_coordination_guidance_cites_the_runtime_defaults_reference`. "Used to be refused" rationale removed. | 147180f6 |
| `scripts/cargo-ci-selftest.sh` build-only helper | Comment names a build-only check rather than a removed merge guard. | 147180f6 |
| `profiles/jit-default`, `profiles/jit-dogfood` | No superseded-shape acceptance found. Canonical-cutover invariant is current policy; removed policy-phrase guards targeting the dogfood manifest are covered above. | Retained; guard removal 9b7b3234 |
| `storage/redo_record.rs` format-version guard; `storage/json.rs` index-version refusal; schema-version fields in `config.rs`, `domain/types.rs`, `storage/worktree_identity.rs`, `storage/claim_coordinator.rs` | Retained current protocol/versioning concepts, outside cutover scope. | Explicit inventory scope decision |

## Remaining word occurrences

Closing command: `git grep -n -i -E 'legacy|backward[- ]compatib|compatibility fallback'`.
The one-off `$TMPDIR/word_sweep.py` runs that command and drops paths under
`.jit/issues/`, `.jit/docs/`, `.jit/gate-runs/`, `dev/unowned/archive/`, and
`dev/benchmarks/`, plus `.jit/events.jsonl` and `CHANGELOG.md` (DEC-11).
Git history is not searched. All five included matching lines are below.

| Path:line | Occurrence | Current documented concept / reason retained |
|---|---|---|
| `AGENTS.md:9` | “Do not plan for backward compatibility” | Current greenfield policy, citing the canonical-cutover invariant. `CLAUDE.md` is a tracked symlink to `AGENTS.md`, not a second grep hit. |
| `web/package-lock.json:3021` | `node_modules/character-entities-legacy` | Third-party package identity recorded by the dependency lockfile. |
| `web/package-lock.json:3023` | Resolved tarball URL for `character-entities-legacy` | Third-party package artifact location. |
| `web/package-lock.json:6367` | `character-entities-legacy` dependency | Current locked package dependency. |
| `web/package-lock.json:7047` | `character-entities-legacy` dependency | Current locked package dependency. |

There are no included superseded-representation word hits. Excluded
`dev/benchmarks` raw logs still name old test names; they are archive evidence,
not live test declarations. Tracker descriptions, documents, gate evidence,
and the append-only event log likewise remain excluded archive content.

## Merged-store verification

One-off script `$TMPDIR/cutover_scan.py` (not committed), run with
`python3 "$TMPDIR/cutover_scan.py"`, parses `.jit/issues/*.json` and recursively
parses `.jit/gate-runs/**/*.json`, excluding the `verdicts/` subtree for run
checks. It derives allowed top-level run keys from the current
`GateRunResult` fields and counts missing/null required fields and extra keys.
It tests `.md` suffixes case-insensitively for missing/null/empty `format`.
For headings it inspects every description line matching `^#{2,}[ \t]+`,
removes optional closing hashes, and compares heading text case-insensitively
for a `criteria` suffix or exact `definition of done`; only literal
`## Success Criteria` is exempt. This stronger raw-line scan also inspects
fenced examples rather than overlooking them.

Timestamp predicates come from `Issue` field rustdoc in
`crates/jit/src/domain/types.rs`: `created_at` and `updated_at` are always
present; `ready` requires `first_ready_at`; any non-null assignee requires
`claimed_at`; `done` and `archived` from `done` require `done_at`. Other states
can currently lack those optional milestone timestamps. Archived records
also require their non-timestamp `archived_from` field.

`jit validate` is authoritative for writer keys and byte equality: current
`validation/record_fidelity.rs::gate_run_drift` decodes each record, checks
path identity, and compares its bytes with `serialize_gate_run`. A passing
whole-repository run therefore establishes zero nonwriter keys (including
nested fields) and zero byte mismatches; the independent key scan below
checks top-level fields only.

| Check | Records inspected / applicable population | Violations |
|---|---|---|
| Store JSON loads in independent scan | 2,048 issues; 7,872 gate runs | 0 |
| Gate runs missing `origin` | 7,872 runs | 0 |
| Gate runs missing `evaluation_stability` | 7,872 runs | 0 |
| Gate runs carrying a nonwriter top-level key, independent scan | 7,872 runs | 0 |
| Gate runs carrying nonwriter keys, authoritative record fidelity | Every run in whole-repository `jit validate` | 0 |
| Gate runs not byte-equal to writer output, authoritative record fidelity | Every run in whole-repository `jit validate` | 0 |
| `.md` document references without `format` | 349 `.md` paths out of 418 references | 0 |
| Noncanonical criteria / definition-of-done headings | 1,864 matching headings across 2,048 descriptions | 0 |
| Missing `created_at` | 2,048 issues | 0 |
| Missing `updated_at` | 2,048 issues | 0 |
| `ready` without `first_ready_at` | All 2,048 issues tested against predicate | 0 |
| Assigned issue without `claimed_at` | All 2,048 issues tested against predicate | 0 |
| `done`, or `archived` from `done`, without `done_at` | All 2,048 issues tested against predicate | 0 |
| Archived issue without `archived_from` | All 2,048 issues tested against predicate | 0 |

### Remaining document-format occurrences

The independent scan finds 33 references on non-`.md` paths without `format`.
Five match the current `MarkdownAdapter::detect` content heuristic (`# `,
`](`, or `![`) despite their extensions; these are the owner-identified
remaining occurrences, explicitly outside REQ-04's `.md` check. No reference
is rewritten by this audit.

| Issue | Reference path without `format` | Reason outside required zero count |
|---|---|---|
| 110a4a2f | `.jit/docs/0f8efc37-frontends-share-core/breakdown.json` | Non-`.md` JSON; current content detection recognizes markdown syntax. |
| e90b9a3b | `scripts/docs-canonical-homes.toml` | Non-`.md` TOML; current content detection recognizes markdown syntax. |
| e90b9a3b | `scripts/docs-check-canonical.sh` | Non-`.md` shell source; current content detection recognizes markdown syntax. |
| f9af9788 | `.github/workflows/release-publish.yml` | Non-`.md` workflow; current content detection recognizes markdown syntax. |
| f9af9788 | `.github/workflows/release-artifacts.yml` | Non-`.md` workflow; current content detection recognizes markdown syntax. |

### Cleared assignments preserved by owner ruling

Merge `0e7716ad9` clears these 21 terminal assignees: no `claimed_at` and no
recorded claim supports them. The owner directs clearing the assignment,
without inventing a claim time. Former values below are independently
confirmed against that merge's first-parent issue-record diff.

| Issue | Former assignee | State |
|---|---|---|
| 0af646d5 | `agent:claude-1` | done |
| 2821e177 | `agent:jit-execution-lead` | archived |
| 304573c5 | `agent:main-agent` | done |
| 3450ad64 | `agent:copilot-claim-coordination` | done |
| 3f2cf966 | `agent:copilot-cli-commands` | done |
| 42898915 | `agent:claude` | done |
| 4b090868 | `agent:claude-opus` | done |
| 542f8b6d | `agent:claude` | done |
| 6eb585bc | `agent:jit-execution-lead` | archived |
| 7004d5b6 | `agent:copilot-7004d5b6` | done |
| 7095769d | `agent:project-lead` | archived |
| 783a8086 | `agent:copilot-session` | done |
| 8646a474 | `agent:claude-opus` | done |
| 943abd0b | `agent:claude` | done |
| 94d26c42 | `agent:project-lead` | archived |
| 991c8a17 | `agent:claude-1` | done |
| b74af86f | `agent:copilot-claim-coordination` | done |
| ba97487f | `agent:claude-opus-1m` | done |
| cdc33a0f | `agent:claude` | done |
| ee20327b | `agent:copilot-cli-commands` | done |
| f2532a2d | `agent:jit-execution-lead` | archived |

## Verification verdicts

| Command | Result |
|---|---|
| `python3 "$TMPDIR/word_sweep.py"` | Pass: five included lines, all current concepts, enumerated above. |
| `python3 "$TMPDIR/cutover_scan.py"` | Pass: every required violation count is zero; remaining non-`.md` references recorded above. |
| `./scripts/docs-mechanical.sh` | Exit 0: links, citations, projections, canonical homes, package content, and policy phrases pass. |
| `./scripts/docs-mechanical.sh .jit/docs/ae92b6fe-canonical-cutover/audit.md` | Exit 0. |
| `git diff --check` | Exit 0. |
| `jit validate`, run with a binary built from the audited tree (`cargo build -p jit --bin jit`) | Exit 0: `Repository validation passed`; store loads and whole-repository validation, including strict record fidelity, pass. |

