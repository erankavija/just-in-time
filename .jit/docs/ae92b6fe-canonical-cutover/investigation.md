# Investigation: superseded representations (ae92b6fe)

Facts about the current tree at `484198567` (main, 2026-11-22). This document is
the REQ-01 audit inventory. It records what exists and proposes a disposition
per site. It is not a plan.

## Methods

Each inventory row names the method that found it:

- **K**: keyword sweep (`legacy|backward compat|backwards|compatib|fallback|deprecat|old format|older|predat|migrat|supersed|shim|tolerat|alias`, plus `retired|no longer|still (loads|resolves|works)|formerly`), over crates, web, scripts, profiles, docs, dev, `.jit/` configuration, and `.agents/`.
- **S**: serde structure. Every `#[serde(default | alias | untagged)]` and `skip_serializing_if` on persisted types was read, along with each decode path for issue, gate run, verdict record, event, index, redo record, config, rules, gates, and templates.
- **B**: parsing branches that accept or reject two forms of one thing.
- **T**: test-name sweep (`fn test_*(legacy|retired|supersed|removed|old|still|no_longer|compat|alias|pre_)*`) and hand-written fixture JSON.
- **W**: web UI types and fallbacks, read against the Rust serializers.
- **D**: data scan of this repository's `.jit/issues` and `.jit/gate-runs` with Python.

The keyword sweep missed these sites, which the other methods found:

- the record-fidelity earlier-schema exemption (S);
- `origin` and `evaluation_stability` defaults (S, D);
- the retired `tree_dirty` key (S, D);
- the `--profile id:`/`path:` selector branch (B);
- the hidden `jit validate --divergence` stub (B);
- the item-address repair hint for a kindless issue address (B);
- the 54 stored `## Acceptance Criteria` issues (D);
- the retired profile-error terms in `repository_state_cutover_tests.rs` (T);
- the `forbid` entries in `scripts/docs-policy-phrases.toml` (T).

## 1. Claim classification

Counts: 10 `valid-and-open`, 0 `already-done`, 0 `invalid-as-stated`. Claims 4 and 6 hold with a qualification, given below.

| # | Claim | Class | Evidence |
|---|---|---|---|
| 1 | `scripts/migrate_timestamps.py` and `scripts/fix_timestamps.py` are one-off migrations that nothing references | valid-and-open | `scripts/migrate_timestamps.py:1-11` adds `created_at`/`updated_at` to issue files. `scripts/fix_timestamps.py:1-6` re-derives timestamps from the event log. A tree-wide grep finds only the self-reference `migrate_timestamps.py:11`, the epic, the closed issue d8de0f33's description, and two `.jit/docs` audits (`f8a6b298…/drift-audit.md:293`, `2d109173-investigation.md:191`). No gate, CI, or test invokes them. |
| 2 | `domain/types.rs` tests load an issue without lifecycle timestamps, an issue with `+00:00` offsets, and a document reference without `format` | valid-and-open | `test_old_issue_file_without_timestamps_loads_and_roundtrips` `types.rs:2055-2086`. `test_issue_loads_legacy_offset_timestamp` `types.rs:2634-2657`. `test_document_reference_backward_compatibility` `types.rs:2497-2513`. The offset test pins chrono's RFC 3339 parse, not a jit branch: no code special-cases `+00:00`. Missed by the sweep: `test_gate_run_result_missing_origin_decodes_as_executed` `types.rs:1785-1800` pins the `origin` default. |
| 3 | `storage/gate_runs.rs` tests load runs written before `findings` and `references` existed | valid-and-open | `test_load_gate_run_without_findings_field_defaults_to_none` `gate_runs.rs:127-151`. `test_load_legacy_gate_finding_without_references_defaults_empty` `gate_runs.rs:184-213`. Missed by the sweep: `test_load_gate_run_ignores_retired_tree_dirty_key` `gate_runs.rs:154-180`. |
| 4 | `validation/graph.rs` tests that a full-id `brackets:` label still resolves | valid-and-open (qualified) | The test is `graph.rs:2229-2259`. **Qualification:** no branch is written for the full id. `resolve_container` (`graph.rs:889-901`) parses the value as `Scope::parse` → `IssueIdPrefix` (`domain/item.rs:92-98`, `domain/identity.rs:320-388`) and calls `IssueView::resolve_prefix` (`domain/queries.rs:523`). That accepts **any** prefix of 4 or more characters, and a full id is the longest prefix. REQ-04 therefore needs a new exact-short-id match. That match also rejects partial prefixes, the behaviour `test_container_indirection_ambiguous_prefix_is_config_error` (`graph.rs:2262-2293`) pins. See Needs-decision N1. |
| 5 | `commands/template.rs` has an error branch for a "legacy P-only bracket" | valid-and-open | Branch at `commands/template.rs:682-695` (message at :690). Test at `tests/fast_docs_templates/template_apply_tests.rs:484-524`. |
| 6 | `commands/test_helpers.rs` documents its default executor as "for backward compatibility tests" | valid-and-open | `commands/test_helpers.rs:486-489`. `setup()` = `setup_with_enforcement("off")`, with about 76 `setup()` call sites in `crates/jit/src`. Qualification: wording only; the behaviour is current. |
| 7 | A gate run without structured findings is current; only the wording calls it legacy or a fallback | valid-and-open | Behaviour: `compact_run_history_for_context` `commands/gate_check.rs:756-777` clears stdout only when `findings.is_some()`. Wrong wording: `gate_check.rs:758-760`; `domain/types.rs:837-839` (`GateContext.run_history`); `types.rs:902-904` ("runs recorded before this field existed"); test name `gate_check.rs:7005` and `dev/TESTING.md:597`; `contrib/gates/code-review-prompt.md:82`; `docs/how-to/custom-gates.md:717`; `domain/gate_findings.rs:85-86` ("older checkers and stored findings remain compatible"). |
| 8 | The dangling-dependency report and raw-id dependency removal stay; their legacy-data justification goes | valid-and-open | Legacy wording: `commands/issue.rs:104-111`, `:585-588`, `:788-790`, `:3246-3247`; `output.rs:1956-1960`. Deletion-based justification, which REQ-09 also excludes because deletion cascades (`issue.rs:775-786`): `docs/reference/cli-commands.md:1652-1655` ("whose target issue was deleted"). How the tests build the state: `issue.rs:3244-3289` seeds A with a dependency on a never-stored B through `seed_issue`, a storage-level edit. `output.rs:1955-1980` builds the response directly. `tests/fast_issue/short_hash_tests.rs:189-208` hand-edits the issue file, the external-edit form REQ-09 asks for. |
| 9 | Rule declarations and default rules are described as mirroring legacy checks or legacy wording | valid-and-open | `repository_state/default_rules.rs:12-16` ("After the backward-compat hard removal (issue d4188154)"), `:41-43` ("DROPPED (no longer config-derivable)"), `:52-53`, `:400`, `:414`, `:445`; `declarations/rules.rs:584`, `:662-663`, `:1064` ("so existing repos stay valid"); `validation/graph.rs:1288-1289` ("preserving the legacy wording"); `tests/cli_query_graph/label_constraints_tests.rs:1-2`. Finding messages are untouched (REQ-10). |
| 10 | `## Success Criteria` is the single accepted heading; the content-standards paragraph on alternatives describes behaviour no code has | valid-and-open, but "no code has" is false | The paragraph is `.jit/reference/content-standards.md:183-187`. No Rust code maps alternatives: section slugs come from heading text, and `"success_criteria"` is read at `document/parser/markdown.rs:161,238,262` and `parser/xml.rs:210,291`. **One code path does accept them:** `.agents/skills/jit-project-lead/scripts/standards-scan.sh:221-226` matches `acceptance criteria` and `definition of done`. **The store holds 54 issues headed `## Acceptance Criteria`** (50 capitalized, 4 lowercase `criteria`; all `done`; see §7). |

The epic's store statement ("no issue file without timestamps, none with offset timestamps, and no full-id `brackets:` label") holds for `created_at`/`updated_at` (0 missing), offsets (0), and `brackets:` (37 labels, all 8-hex short ids). It does not hold for the lifecycle timestamps. Issue `0ab468ba` (done) carries none of `first_ready_at`/`claimed_at`/`done_at`, and 158 done issues lack `first_ready_at` (§7).

## 2. Audit inventory

Dispositions: **DT** delete test · **RF** require field · **DB** delete branch · **RP** rewrite prose · **K** keep (current concept, reason given) · **OOS** out of scope (reason given). The method letters are defined under Methods.

### 2.1 Issue record (domain/types.rs)

| Site | What it accepts, tests, or describes | Method | Disposition | REQ |
|---|---|---|---|---|
| `types.rs:2055-2086` `test_old_issue_file_without_timestamps_loads_and_roundtrips` | ready-state issue without lifecycle keys loads and round-trips | K,T | DT | 02 |
| `types.rs:2634-2657` `test_issue_loads_legacy_offset_timestamp` | `+00:00` offsets "predating the DateTime migration" | K,T | DT | 02 |
| `types.rs:377-402` rustdoc of `first_ready_at`/`claimed_at`/`done_at` | "issues predating this field", "pre-existing issues", "old issue files round-trip unchanged" | K | RP: absence means the milestone was never reached (current) | 03 |
| `types.rs:385-402,436-442` serde default on the three timestamps | absence = never reached | S | K (current meaning). Requiring them conditionally is not derivable: 158 done records lack `first_ready_at`; see N4 | 03 |
| `types.rs:365-372` `content_format` rustdoc | "Existing issue files without this field … are NOT rewritten" | K | RP: absence = inherit `[validation].content_format` (current; all 2035 stored issues omit it) | 03 |
| `types.rs:341-343,422-423` `slug` default | absence = created without slug (`domain/issue_documents.rs:79-90`) | S | K | 03 |
| `types.rs:412-413,444-445` `archived_from` | absence required off-`archived`; enforced by `IssueWire` `TryFrom` (`types.rs:417-470`) | S | K | — |
| `types.rs:327-328` `GateState.run_id` default | absent while no run recorded since the gate became required | S | K | 03 |
| `types.rs:417-446` `IssueWire` without `deny_unknown_fields` | unknown keys ignored on read; documented as contract in `docs/reference/storage-format.md:320-336` | S | Decision N3 | 03 |
| `types.rs:344` "Detailed description and acceptance criteria" | generic rustdoc | K | RP ("success criteria") | 11 |

### 2.2 Document reference

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `types.rs:2497-2513` `test_document_reference_backward_compatibility` | reference without `format` loads | K,T | DT | 02 |
| `types.rs:817-819` `format` field doc | no absence meaning stated | S | RP: `None` = no adapter recognised the file (`commands/document.rs:1196-1220`) | 03 |
| `types.rs:810-816` `commit`/`label`/`doc_type` | `Option` without `skip_serializing_if`: always written as `null`, but serde derive also accepts a missing key | S | K (null is current). Implicit serde tolerance of missing `Option` keys: see §5 | 03 |

### 2.3 Gate-run record, findings, fidelity

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `storage/gate_runs.rs:127-151` | run without `findings` loads | K,T | DT | 02 |
| `storage/gate_runs.rs:154-180` | retired `tree_dirty` key ignored | K,T | DT | 02 |
| `storage/gate_runs.rs:184-213` | finding without `references` loads | K,T | DT (owner `gate_findings.rs:331-347` keeps the current omit-when-empty property) | 02 |
| `types.rs:906-907` `findings` default and doc `:902-904` | absence = plain-text checker (current) | S,K | K field; RP "runs recorded before this field existed" | 03,08 |
| `types.rs:920-921` `origin: #[serde(default)]` | serializer always writes it (no skip), so absence occurs only in records written before the field. Store: 3560 of 7769 runs lack it | S,D | RF + rewrite records (N2) | 03,12 |
| `types.rs:924-925` `evaluation_stability: #[serde(default)]` | same; 4348 of 7769 runs lack it | S,D | RF + rewrite records (N2) | 03,12 |
| `types.rs:1785-1800` `test_gate_run_result_missing_origin_decodes_as_executed` | pins the `origin` default | S,T | DT | 02 |
| `types.rs:890-891,916-917` `termination`, `inputs_digest` | absence = jit did not end the checker / no inputs declared | S | K | 03 |
| `validation/record_fidelity.rs:98-126` `gate_run_drift` | **earlier-schema exemption**: a record whose key set differs from the writer's is exempt from byte fidelity. That exemption is what makes 2289 `tree_dirty` records and the origin-less records pass `jit validate` | S | DB once records are rewritten (N2) | 03,12 |
| `record_fidelity.rs:284-298` `test_gate_run_drift_exempts_an_earlier_schema_from_bytes_but_not_identity` | pins the exemption | T | DT | 02 |
| `domain/gate_findings.rs:79-114,151-161` defaults on `GateFinding`/`GateFindings` | parsed from checker stdout (external protocol); absence is current checker input | S | K fields; RP `:85-86` | 08 |
| `commands/gate_check.rs:756-760` rustdoc | "legacy unstructured runs … compatibility signal" | K | RP | 08 |
| `domain/types.rs:837-839` `GateContext.run_history` doc | "legacy unstructured runs … compatibility fallback" | K | RP | 08 |
| `gate_check.rs:7005` `test_check_gate_run_history_keeps_only_latest_legacy_run` | current behaviour, legacy name | K,T | rename; update `dev/TESTING.md:597` | 08 |
| `contrib/gates/code-review-prompt.md:82` | "compatibility fallback for an unstructured legacy run" | K | RP | 08 |
| `docs/how-to/custom-gates.md:716-717` | "Legacy unstructured runs retain stdout" | K | RP | 08 |
| `docs/how-to/custom-gates.md:553-555` | justifies optional `references` by "existing checkers and stored findings remain compatible" | K | RP: `references` is optional, with no compatibility justification | 08,13 |
| `tests/fast_docs_templates/ai_review_verdict_tests.rs:202` | assertion message "legacy findings without references must remain valid"; the property (wrapper documents `references` as optional) is current | K | RP message | 02,13 |
| `storage/redo_record.rs:547-554` `test_parse_rejects_unbound_pre_cutover_format` | format-version guard (`FORMAT_VERSION = 2`, `redo_record.rs:28,299-300`) | T | OOS (versioning); optional rename | — |
| `storage/json.rs:3088-3103` older index schema refused | repository-format guard | K | OOS | — |

### 2.4 Labels, container indirection, item addresses

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `validation/graph.rs:2229-2259` | full-id `brackets:` resolves | K,T | DT | 02,04 |
| `validation/graph.rs:874-901` `resolve_container` via `IssueIdPrefix` | accepts any 4+ prefix and the full id | B | change to exact short-id match (N1) | 04 |
| `validation/graph.rs:2262-2293` ambiguous-prefix test | pins prefix acceptance; becomes "unresolvable" under REQ-04 | B,T | rewrite or delete with N1 | 04 |
| `validation/graph.rs:2296-2337` exact short-id collision is ambiguous | current under REQ-04 | T | K | 04 |
| `validation/selection_proptests.rs:111-117` | proptest builds `brackets:{full id}` (`ids[i]` are `IssueId`s) | T | switch to `short_id()` | 04 |
| `validation/graph.rs:79-80` `label_credits_id` doc | "validation reports it for migration" | K | RP (`domain/item.rs:997-1045` reports a bare self-id as addressing nothing: current) | 13 |
| `validation/graph.rs:81-102` qualified/`@` crediting by id prefix | `@/issue/<prefix>/…` and `<prefix>/<self-id>` sugar | B | OOS (declared sugar) / K | — |
| `commands/item.rs:648-689` `RepairTarget::IssueSelfId` | repair hint for `@/issue/<ref>/<self-id>`, the pre-kind-segment address form | B | decision N6 | 02 |
| `commands/item.rs:464-467,503-508` comments | "retired the legacy kind-agnostic path", "once the legacy project form" | K | RP (history) | 13 |
| `commands/item.rs:1174-1185` `test_show_item_named_project_two_segment_form_is_not_legacy_project` | names a removed fallback | K,T | DT or rename to its current property (InvalidAddress for `@name/<self-id>`) | 02 |
| `commands/item.rs:2108-2116`, `domain/item.rs:2332-2340`, `commands/item.rs:1816-1822`, `tests/cli_item_validate/item_cli_tests.rs:568` | "legacy kind-agnostic arm is gone", "no longer reserved" | K,T | rename/RP to the current property; delete where only absence of the old branch is asserted (N5) | 02 |
| `domain/item.rs:29,1560,2188` | "no backward-compat layer" | K | RP (state the single-consumer design) | 13 |
| `repository_state/default_rules.rs` (rows in claim 9) | legacy wording | K | RP | 10 |
| `declarations/rules.rs:584,662,1064` | legacy wording | K | RP | 10 |
| `validation/graph.rs:1288-1289` | "preserving the legacy wording" | K | RP | 10 |
| `tests/cli_query_graph/label_constraints_tests.rs:1-6` | module doc "after the backward-compat hard removal" | K | RP | 10,13 |
| `tests/cli_item_validate/validate_cli_rule_tests.rs:398` | "id + legacy flags must be rejected" | K | RP | 13 |
| `validation/drift.rs:328-368` `test_legacy_bare_name_binding_is_rejected`, `test_legacy_colon_form_binding_is_rejected` | superseded `enforced-by` forms are unresolved (generic path, no branch) | K,T | DT (owner ruling), N5 | 02 |
| `repository_state/rules_gates_projection.rs:340-342` | comment "The legacy key/value metadata form is gone", then assertions that `severity:`/`enforce:` are absent from the projection | K,T | RP the comment; DT the absence assertions (N5) | 02,10,13 |

### 2.5 Templates and brackets

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `commands/template.rs:682-695` | P-only bracket error branch | K,B | DB; behaviour change N7 | 05 |
| `tests/fast_docs_templates/template_apply_tests.rs:484-524` | pins it | K,T | DT | 02,05 |
| `tests/cli_query_graph/scope_validation_tests.rs:950-953` | "reproduces the legacy behavior" (inline plan read from body: current) | K | RP | 13 |
| `docs/how-to/adopt-planning-bracket.md:387-388` | "there is no legacy reinterpretation path" | K | RP | 13 |
| `.agents/skills/jit-planning-lead/references/breakdown.md:19` | "no compatibility fallback or automated backfill" | K | RP (delete sentence) | 13 |

### 2.6 CLI surfaces (removed or alternative forms)

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `cli.rs:212-214` + `dispatch/validate.rs:20-32` hidden `--divergence` | stub for the flag renamed in `5c2ca732d`; errors with a hint | B | DB, decision N8 | 02 |
| `tests/cli_repo_workflow/worktree_cli_tests.rs:466` | exercises the stub | T | DT with the stub | 02 |
| `commands/profile.rs:72-82,91-95` `ProfileSelectorError::TaggedSelector` | branch for retired `id:`/`path:` selector tags | B | DB, decision N8 | 02 |
| `commands/profile.rs:2118-2131`, `tests/cli_repo_workflow/profile_cli_tests.rs:286-305` | pin the tagged-selector branch | T | DT | 02 |
| `tests/cli_repo_workflow/profile_cli_tests.rs:252-284` | superseded positional/`--from` surface rejected (generic clap) | T | DT (N5) | 02 |
| `tests/cli_issue/removed_commands_tests.rs:1-39`, `tests/fast_docs_templates/schema_tests.rs:137-160`, `crates/server/src/routes.rs:1447-1463` | removed commands/routes are absent | T | DT (N5) | 02 |
| `tests/cli_issue/recover_command_tests.rs:123-127` | asserts superseded key `transactions_recovered` absent | T | delete assertion (N5) | 02 |
| `tests/cli_issue/mod.rs:31` `mod removed_commands_tests;` | declares the file deleted above | T | delete with the file | 02 |
| `tests/scratch_build/repository_state_cutover_tests.rs:202-208` `retired_error_terms`; module doc `:1-9` | asserts the profile resolution error names no retired term (`embedded`, `compiled`, `provenance`); the doc frames the file as guarding deleted modules and wrappers | T | DT the absence assertions (N5); RP the module doc to the current properties | 02,13 |
| `tests/cli_issue/issue_create_json_contract_test.rs:6,14,64`, `output.rs:2027-2040` | "legacy fields" `gates_required`/`gates_status` absent from show/create JSON. Those are the current **storage** names; the view uses `gates` | K | RP (call them storage fields); tests K (current view contract) | 13 |
| `tests/cli_issue/issue_create_positional_type_tests.rs:74-108` | "Legacy `--title` flag"; `cli.rs:548-562` declares positional and `-t/--title` as alternatives | K | RP; K both forms (declared input), N9 | 13 |
| `tests/cli_gate/gate_key_flag_test.rs:17,145`; `cli.rs:1086-1131,1215-1219` | positional and `--gate` forms | B | K (declared input), N9 | — |
| `cli.rs:61-74` `COMMAND_HINTS`; `tests/cli_issue/verb_hint_tests.rs` | wrong-verb guess hints, "hints, not aliases" | K | K (current UX for guesses, not superseded verbs) | — |
| `cli.rs:2397` `test_command_tree_has_no_aliases_or_top_level_duplicates` | convention guard | T | K | — |
| `tests/cli_gate/gate_evaluate_exit_code_test.rs:158` | "Formerly reported as the GATE_ERROR fallback" | K | RP | 13 |
| `tests/cli_repo_workflow/claim_integration_tests.rs:528,848,1050` | "Envelope removed - success field no longer present" | K | RP | 13 |

### 2.7 Test fixtures

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `commands/test_helpers.rs:486` | "for backward compatibility tests" | K | RP: "enforcement mode `off`; for tests that do not exercise lease enforcement" | 07 |
| `validation/strictness.rs:81` `test_loose_matches_pre_strictness_rule` | name references the pre-strictness rule | T | rename | 13 |
| `gate_presets/catalog.rs:155` `legacy.json` | fixture filename for a non-preset file | K | rename (REQ-13 noise) | 13 |
| `profile/wire.rs:165,181` `legacy-package` | incompatibility fixture id | K | rename | 13 |

### 2.8 Scripts, skills, profiles

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `scripts/migrate_timestamps.py`, `scripts/fix_timestamps.py` | data conversion | K | delete | 06 |
| `.agents/skills/jit-project-lead/scripts/standards-scan.sh:221-226` | accepts `acceptance criteria` / `definition of done` | K,B | DB (match `success criteria` only); its self-test `test-standards-scan.sh` has no case for the alternatives | 11 |
| `docs/how-to/separate-store-repository.md:84-139` | inline `move-claims.sh` moving claims from `<git-common-dir>/jit/` to `.jit/control/` (superseded layout) | K | decision N10 (charter `dev/vision/9db27a3a-charter.md:591-594` mandates this procedure) | 06 |
| `profiles/jit-dogfood`, `profiles/jit-default` | no superseded-shape acceptance found; `canonical-cutover` invariant text at `profiles/jit-dogfood/manifest.toml:414` | K | K | — |
| `.agents/skills/jit-planning-lead/evals/evals.json:46,53,55` | eval scenario subject ("legacy result envelope") | K | RP: state the same scenario without "legacy" | 13 |

### 2.9 Documentation and gate prompts

| Site | What | Method | Disposition | REQ |
|---|---|---|---|---|
| `.jit/reference/content-standards.md:183-187` | alternative criteria headings, "legacy variants" | K | delete paragraph | 11 |
| `.jit/reference/content-standards.md:47` | checkbox prefix tolerated | K | OOS (declared input) | — |
| `docs/reference/storage-format.md:317-336` | "one predating these fields"; **Compatibility** paragraph on older readers/writers | K | RP; ties to N3 | 03,13 |
| `docs/reference/compatibility.md:34-37` | "Data migrations are explicit and idempotent" | K | RP (no migrations exist) | 06 |
| `docs/reference/cli-commands.md:1652-1655` | dangling edge "whose target issue was deleted" | K | RP | 09 |
| `docs/concepts/core-model.md:64,77` | "Acceptance criteria" and an example `## Acceptance Criteria` body | K | RP to `## Success Criteria` | 11 |
| `docs/concepts/core-model.md:1005` | example label `component:legacy` | K | rename | 13 |
| `docs/reference/profiles.md:108` | example id `legacy-workflow` | K | rename | 13 |
| `docs/how-to/dependency-management.md:225` | "unknown/deprecated type label" (no deprecated concept in code) | K | RP | 13 |
| `dev/architecture/cli-and-mcp-strategy.md:4,643-644`; `dev/index.md:106` | historical doc superseded by D-23, "Backward compatibility" question | K | archive the doc (move under `dev/unowned/archive`) or delete it, with its index entry | 13 |
| `dev/architecture/core-system-design.md:161` | "deprecated fields present" | K | RP | 13 |
| `dev/unowned/studies/perf/session-cost-27ffbd2d.md:7-11` | "one-time cleanup of legacy empty UUID sidecars" | K | RP or archive | 13 |
| `dev/unowned/studies/multi-agent-parallelism-analysis.md:244-336` | describes CLI aliases that no longer exist | K | archive | 13 |
| `dev/vision/knowledge-management-vision.md:75,123,130,352,539` | superseded migration/git2 notes | K | RP | 13 |
| `dev/eval/lead-skills-eval-baseline.md:3-4`, `dev/TESTING.md:237,424` | "formerly", "migrated CLI tests", "predates the redo-record cutover" | K | RP | 13 |
| `web/src/test/graphNode.ts:9-10` | "the client-side resolver the web UI stopped carrying" | K,W | RP | 13 |
| `scripts/docs-policy-phrases.toml` `forbid` entries and header (`:4-6`) | phrases the docs check forbids; the header calls `forbid` "a rule this repository removed" | T | DT each entry that exists only to keep a removed rule or form out of the docs (N5); K entries that encode current documentation style; RP the header | 02,13 |
| `config.rs:17`, `types.rs:2776`, `storage/worktree_identity.rs:35`, `storage/claim_coordinator.rs:144` | "Schema version for migrations / future compatibility" | K | OOS (schema-version fields); optional RP of "migrations" | — |

### 2.10 Web UI

No branch in `web/src` accepts a superseded server shape: no two-field-name fallbacks, no `'field' in obj`, no string-or-array, no full/short id switching, and no older-shape fixtures (W). Optional markers such as `models.ts:6-8,21,90,113,147,188` disagree with the current serializers (`Option` without skip is sent as `null`). That is type inaccuracy, not tolerance of an older shape: OOS for this epic, worth a separate issue. Guards that follow from it, such as `GraphView.tsx:594,596`, `IssueDetail.tsx:472,692`, and `HtmlRenderer.tsx:18-19`/`ImageRenderer.tsx:11-12` `?? undefined`, are dead defensive code of the same class.

### 2.11 Remaining occurrences of the REQ-13 words

Live tree, excluding CHANGELOG, `dev/unowned/archive`, `dev/benchmarks`, `.jit/docs`, `.jit/gate-runs`, `.jit/events.jsonl`, and `.jit/issues`: 87 lines. Every one appears in the tables above or in the table below.

| Site | Disposition |
|---|---|
| `CLAUDE.md:9`, `AGENTS.md:9` "Do not plan for backward compatibility" | K: names the current policy |
| `web/package-lock.json:3021-7047` `character-entities-legacy` | K: third-party package name |
| `docs/how-to/separate-store-repository.md:95-118` `legacy` shell variable | with N10 |

Out-of-sweep stores that carry the words, recorded for completeness: `.jit/issues` 83 lines (issue descriptions); `.jit/events.jsonl` 7 lines (event titles; append-only log); `.jit/docs` and `.jit/gate-runs` (issue documents and evidence); `dev/benchmarks` (raw test-name logs). Whether issue documents of terminal issues count as "archived documents" is decision N11.

## 3. Prior art

- `.jit/docs/842b0ac6-greenfield-cutover/` (epic 842b0ac6, archived): "Remove dead code and compatibility shims across the workspace". Read its `investigation.md`, `sweep-66bd4b5c.md`, and `completion-report.md` for sites already removed.
- Issue d4188154 (done): "Hard-remove legacy config + migration backward-compat (rules.toml sole source)". It is the origin of the default-rules wording in claim 9.
- Issue f847df3f (done): delete cascade for dependency edges, the origin of the dangling-dependency defense-in-depth prose (claim 8).
- Issue def64ac4 (done): repository-format guard (OOS); `storage/json.rs:2958`.
- `.jit/docs/f8a6b298-history-independent-reads/f8a6b298-history-independent-reads/drift-audit.md:39`. It records the same store facts (3,560 runs without `origin`, 2,289 with `tree_dirty`, which "fidelity tolerates") and the record-fidelity reader of every run (`:28,35,60`).
- `.jit/docs/2821e177-addressing-v2/` and story 7f22d6cf: retirement of the kindless address forms behind the item.rs comments.
- Commit `5c2ca732d` (issue bbaedb0f): rename of `jit validate --divergence`, which left the hidden stub.
- Charter `dev/vision/9db27a3a-charter.md:589-594` (D-30): mandates the manual claims-move procedure in the separate-store guide. D-29 makes gate verdicts repository data and run records evidence.
- `@/inv/canonical-cutover` (`.jit/invariants.toml:83`): compatibility only in a named, versioned migration boundary.

## 4. Consumers

| Removed or required | Consumers |
|---|---|
| `GateRunResult.origin` / `evaluation_stability` required | Decoders: `storage/gate_runs.rs` (load), `validation/record_fidelity.rs:101-126`, `repository_state` capture `captured_gate_run_ids` (`repository_state/mutation.rs:520`), `crates/server/src/watcher.rs:324`, `storage/issue_store_conformance.rs:254,740,818`. Writers always set both (`GateRunResult::attestation`, executor paths), so typed fixtures are unaffected. Hand-written JSON: `types.rs:1795` (removes `origin`), `gate_runs.rs:131,158,185` (all slated DT). Store: 3560 / 4348 records (§7). Docs: `docs/reference/storage-format.md` gate-run table (generated by `scripts/generate-storage-records-reference.sh`; guarded by `storage::reference::tests::test_gate_run_fields_match_derived_schema`, `types.rs:850-856`). Web: `web/src/types/models.ts:50-51` already required. |
| Earlier-schema exemption in `gate_run_drift` | `commands/validate.rs:948-957` (record-fidelity capture); test `record_fidelity.rs:284-298`; the repo-validate gate (`.jit/gates.toml:392,570`). |
| Full-id or prefix `brackets:` resolution | `validation/graph.rs:624`; proptest `selection_proptests.rs:111-117`; tests `graph.rs:2229-2293`; rule declarations `.jit/rules.toml:84`, `profiles/jit-dogfood/manifest.toml:102`, `docs/examples/sdd/rules.toml`, `docs/examples/research/rules.toml`; label writers `templates.rs:1292`, `commands/template_expand.rs:505,577`, `.jit/templates.toml:49`, `profiles/jit-dogfood/manifest.toml:268` (all `{container.short_id}`); `commands/gate_check.rs:4324`, `commands/mod.rs:3992` (short id). Store: 37 labels, all short. |
| P-only branch | `commands/template.rs:682-695`; `template_apply_tests.rs:484-524`. |
| `--divergence` stub | `cli.rs:212-214`, `dispatch/validate.rs:20-32`, `worktree_cli_tests.rs:466`; schema output (`jit --schema`, hidden flags excluded: verify). |
| `TaggedSelector` | `commands/profile.rs:72-95,2118-2131`; `profile_cli_tests.rs:286-305`. |
| Criteria headings | `standards-scan.sh:221-226`; `content-standards.md:183-187`; `docs/concepts/core-model.md:64,77`; 54 stored issues (§7). |
| Timestamp scripts | none in code; text references in `.jit/issues/d8de0f33…json`, `.jit/docs/f8a6b298…/drift-audit.md:293`, `.jit/docs/2d109173-docs-exhaustive-audit/2d109173-investigation.md:191`. |
| `setup()` doc | 76 `setup()` uses in `crates/jit/src`; doc only. |
| Renamed tests | `dev/TESTING.md:597` lists `test_check_gate_run_history_keeps_only_latest_legacy_run`; `dev/benchmarks/*` raw logs name many tests (evidence, K). |

Test files with hand-written record JSON that a newly required field would break: `storage/gate_runs.rs` (3 fixtures, all DT), `domain/types.rs:2055-2085,2497-2511,2634-2655` (DT), `domain/types.rs:1785-1800` (DT). Hand-edits of real records in CLI tests: `tests/fast_issue/short_hash_tests.rs:195-199` (issue `dependencies` only) and `validation/record_fidelity.rs:284-298`. Other tests build records through typed constructors (`test_utils::fixture_issue`, `GateRunResult::attestation`), so a required `origin` does not affect them.

## 5. Primitives

- **Issue decode:** `#[serde(try_from = "IssueWire")]` (`types.rs:333`, wire at `:417-446`). `TryFrom` enforces `archived_from` for archived records (`MissingArchivedFrom`, `types.rs:451`). A missing required non-`Option` field fails decode with serde's "missing field" error; `test_issue_decode_rejects_archived_record_without_archived_from` (`types.rs:1841`) is the model for a required-on-load test.
- **Serde trap:** serde derive treats a missing `Option<T>` field as `None` even without `#[serde(default)]`. Removing `default` from an `Option` field does **not** make it required. Requiring presence needs a non-`Option` type, `#[serde(deserialize_with)]` (`serde_with::rust::double_option`-style), or a wire mirror with `TryFrom`. `origin` and `evaluation_stability` are non-`Option` with `Default`, so deleting `#[serde(default)]` (`types.rs:920,924`) makes them required.
- **Gate-run decode:** plain `Deserialize` without `deny_unknown_fields` (`types.rs:857-926`). Unknown keys (`tree_dirty`) are dropped, and fidelity exempts them (`record_fidelity.rs:98-126`). `GateVerdictOrigin` is `deny_unknown_fields` (`types.rs:1022`).
- **Record fidelity:** `validation/record_fidelity.rs:24-60`: issue (canonical compare, `:93-96`), index (byte, `:89`), gate run (`:101-126`), verdict (byte, `:128-132`), event log (`:136-`). It runs in whole-repository `jit validate` (`commands/validate.rs:948-957`).
- **Event log:** `domain/event_log.rs:52-77` rejects unknown tags and ill-typed known events; no tolerance to remove.
- **Shared fixtures:** `commands/test_helpers.rs:474-489` (`setup_with_enforcement`, `setup`), `memory_executor_declaring` + `MemoryDeclarations`, `seed_issue`; `test_utils.rs:90-120` (`document_reference*`, `format: None`), `test_utils::fixture_issue`, `test_utils::issue_id`, `test_utils::gate_run_id`; `test_harness::seed_memory_issue` (server tests); `test_cli::JitCli` (CLI tests).

## 6. Architecture fit and invariants

- Layers touched: domain (`types.rs`, `gate_findings.rs`, `item.rs`), validation (`graph.rs`, `record_fidelity.rs`, `drift.rs`), commands (`template.rs`, `profile.rs`, `issue.rs`, `item.rs`), dispatch/CLI (`validate.rs`, `cli.rs`), storage tests, docs, skills. No removal crosses a layer boundary. REQ-04 stays inside the pure graph evaluator, though it should not fork `IssueIdPrefix` ad hoc (`@/inv/convention-convergence`); it needs a named exact-short-id predicate.
- `@/inv/canonical-cutover`: every DB/DT/RF above moves the tree toward it. N3 (unknown-key tolerance) and N10 (manual claims-move procedure) are compatibility mechanisms documented as current. Under the invariant they need a ruling, or citation as a migration boundary.
- `@/inv/orthogonal-tests`: `gate_runs.rs:184-213` duplicates `gate_findings.rs:331-347`; delete the former. Renamed tests must keep one owner per property, which is why the drift and item "no longer" tests need checking for sole ownership before deletion (N5).
- `@/inv/semantic-test-assertions`: unaffected.
- Gate semantics: unaffected. Making `origin` required changes no verdict selection, because the absent value already decodes as `Executed`.
- **Removals that change shipped behaviour beyond the criteria:**
  1. REQ-04 also stops `brackets:` from resolving 4-to-7-character and 9-to-35-character prefixes (N1).
  2. Removing the P-only branch makes `jit template apply` on a container that already depends on a planning-typed issue silently create a second planning node (N7).
  3. Requiring `origin`/`evaluation_stability` and dropping the fidelity exemption makes `jit validate` and gate-run loads fail on any store holding older records, adopters included. In this repository that is 3,560 or 4,348 evidence records and 2,289 `tree_dirty` records to rewrite (N2).
  4. Deleting the `--divergence` stub and the `TaggedSelector` branch changes the error text for those inputs: clap's generic error, or a missing-directory error for `id:x` (N8).
  5. Deleting the claims-move procedure removes the documented path off the pre-`.jit/control/` layout (N10).

## 7. Store state

Scan of `.jit/issues` (2035 records) and `.jit/gate-runs` (9362 files, all tracked in git).

| Check | Count |
|---|---|
| issues missing `created_at`/`updated_at` | 0 |
| issues with `+00:00` offset timestamps | 0 |
| archived without `archived_from` | 0 |
| issues with `slug` | 70 (absence current) |
| issues with `content_format` | 0 (absence current) |
| done without `done_at` | 1 |
| done/in_progress/ready without `first_ready_at` | 158 (all done) |
| in_progress/gated/done without `claimed_at` | 122 |
| done with none of the three lifecycle timestamps | 1 (`0ab468ba`, created 2026-07-05) |
| document references | 415; 56 without `format` (23 `.md` that detection would type `markdown`, i.e. written before detection; 33 non-markup files where absence is current) |
| `brackets:` labels | 37, all 8-hex short ids; 0 full-id |
| dangling dependency ids | 0 |
| `satisfies:` unqualified / full-id scoped | 0 / 0 |
| criteria headings `## Success Criteria` | 1797 |
| criteria headings `## Acceptance Criteria` (case-insensitive) | 54 issues (50 + 4 lowercase), all `done`; none is a `brackets:` target, none carries `[hard] REQ-`, none also has `## Success Criteria`. Rewriting them touches no `coverage-preview` evaluation (`.jit/rules.toml:69-84`) |
| `Definition of Done` headings | 0 |
| gate runs (excluding `verdicts/`) | 7769, all `schema_version` 1 |
| runs without `findings` | 5028 (current shape) |
| runs without `origin` | 3560 |
| runs without `evaluation_stability` | 4348 (788 have `origin` but not stability) |
| runs with retired `tree_dirty` | 2289 (the only unknown key) |
| findings entries without `references` | 882 of 1978 (current: omitted when empty) |
| verdict records | 1593, keys `issue_id`,`run_id` only |

## Needs decision

- **N1 (REQ-04 scope).** Exact short-id matching also rejects every other prefix length. Options: (a) exact 8-character short-id equality, which rejects full ids and other prefixes and fits the criterion literally; (b) keep prefix matching and reject only the 36-character form, which special-cases the superseded form. Recommend (a), as a named predicate beside `IssueIdPrefix`. Rewrite `graph.rs:2262-2293` to expect "unresolvable".
- **N2 (gate-run records).** REQ-03 and REQ-12 require `origin` and `evaluation_stability` on load and the rewrite of 3,560 and 4,348 evidence records. They also require deleting the fidelity exemption, which needs the 2,289 `tree_dirty` records rewritten. Options: rewrite the records in the same change (recommended; it follows the criteria literally), or rule these fields' absence a current meaning (it is not: the writer never omits them).
- **N3 (unknown keys).** `IssueWire` and `GateRunResult` ignore unknown keys, and `storage-format.md:320-336` documents that as the contract for differing binaries. Options: add `deny_unknown_fields` (strict cutover; record fidelity already flags issue drift), or keep it as current versioning behaviour (OOS). Recommend `deny_unknown_fields` on `GateRunResult` after N2, and an owner ruling for `Issue`.
- **N4 (lifecycle timestamps).** Absence has a current meaning, but 158 done records lack `first_ready_at` and 1 lacks all three. Recommend keeping the fields optional, rewriting the prose, and leaving the records as they are: a value cannot be derived from code.
- **N5 (negative guards).** These tests assert a removed form fails through the generic path: `drift.rs:328-368`, `removed_commands_tests.rs`, `schema_tests.rs:137`, `routes.rs:1447`, `profile_cli_tests.rs:252`, `recover_command_tests.rs:123-127`, and the item "no longer" tests. REQ-02 does not require deleting them; the owner ruling does. Recommend deleting them, keeping any current property they solely own under a current name.
- **N6.** The repair hint for `@/issue/<ref>/<self-id>` (`item.rs:648-689`) answers a superseded address form. Keep it as error help, or delete it with its tests.
- **N7.** Removing the P-only branch exposes the duplicate-planning-node outcome. Accept it (REQ-05 literal), or replace the branch with a generic role-collision check that names no historical shape.
- **N8.** Delete the `--divergence` stub and `TaggedSelector` (recommended), or keep them as current hints.
- **N9.** Dual declared input forms (positional or `--title`, positional or `--gate`) are not in the epic's out-of-scope list. Recommend keeping them and rewriting only the word "Legacy".
- **N10.** The separate-store claims-move procedure is a charter-mandated (D-30) data-conversion procedure in docs. REQ-06 names scripts "in the repository". Options: delete it and amend D-30, or keep it as a named migration boundary per `@/inv/canonical-cutover`.
- **N11.** Do `.jit/docs` of terminal issues and `.jit/issues` descriptions count as "archived documents" for REQ-13? Recommend yes (historical records).
