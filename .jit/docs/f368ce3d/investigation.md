# f368ce3d investigation: engine vocabulary and test switches

> **Diátaxis Type:** Reference

Fact base for planning epic f368ce3d, verified against source at `ecf4712cb`
(2026-11-21; `6aff22bd6`, which landed during verification, changes only
tracker records). The container's Background cites lines at `79c177fbd`; every
reference below is current. "Production" means a `src/` file outside a
`#[cfg(test)]` module, a `*_tests.rs` file, `test_*`/`test_harness` modules,
and `cfg(any(test, feature = "test-support"))` items. Paths are relative to
`crates/jit/src/` unless they name another root. "a69e3988 branch" means
`worktree-agent-a69e3988` at `62027f14b`, in progress and not on main.

## 1. Claim classification

Counts: 35 claims (23 Background claims, 12 criteria):
**already-done 10**, **valid-and-open 24**, **invalid-as-stated 1**.
Sweep rows S1-S7 are classified in §3.1 (open 2, done 3, exempt 2).

### Background claims

| # | Claim | Class | Evidence at HEAD |
|---|---|---|---|
| C1 | `issue reject --reason` writes `resolution:<reason>` | valid-and-open | `labels.rs:108-125` `resolution_label` (`format!` at `:115`); called before capture by `commands/issue.rs:845` (`reject_issue`, `:836-853`); label carried as a pre-formed `String` by `CapturedFieldUpdate::rejection` (`commands/mod.rs:1347-1355`). A neutral repository (no namespace declared) records `resolution:duplicate` (observed with installed binary 1.0.0). |
| C2 | `resolution` is declared by the default profile | valid-and-open | `profiles/jit-default/manifest.toml:160-168` (identity `:163`). Neutral `jit init` writes only `[version]` and `[project]` (`repository_state/initialize.rs:59,69-71`). This repository declares it at `.jit/config.toml:68-71`. |
| C3 | `extract_hard_criteria` collects literal `[hard]` lines | valid-and-open | `templates.rs:886-895` (filter `:892`), scans the whole description; field `:795`, built at `:813`, token substituted at `:846`. |
| C4 | Markers are declared per item kind | valid-and-open | `ItemKindConfig::markers` `config.rs:366`; resolved `ItemKind::markers` `domain/item.rs:860-862`; matching `marker_matches` `:924-929`. |
| C5 | `LinkValidator::is_permanent_path` hardcodes `docs/`, `README.md`, `CONTRIBUTING.md`, `LICENSE`, `dev/architecture/` | valid-and-open | `document/link_validator.rs:215-227`, used at `:166-168` (comment `:167`). Effect: an untracked root-relative target under those prefixes is `Valid` instead of `Risky` (`:169-176`). The a69e3988 branch deletes `is_permanent_path`, `is_risky_path` and `LinkValidationResult::Risky`. |
| C24 | A declared registry `DocumentationConfig::permanent_paths()` sits beside the list | **invalid-as-stated** | Removed by `029b6f9e8` (jit:0efc3ea2, archival removal). `DocumentationConfig` (`config.rs:270-276`) holds only `root`; no `permanent` key exists in `crates/`, `docs/`, `profiles/` or `.jit/config.toml`. |
| C6 | `suggest_label_fix` always suggests `component:<label>` | valid-and-open (wording) | `labels.rs:128-136` suggests `type:<label>` **and** `component:<label>` for a colon-less label, never consulting the registry; neither namespace is declared in a neutral repository (observed). "Always" overstates the trigger. Dead branch `:139-142` (colon-less case returned at `:130`). |
| C7 | `query_strategic` falls back to levels 1-2 | valid-and-open, moved | `commands/query.rs:159-170` inside `QueryOps::list_issues` (`level <= 2` at `:165`), reached as `jit issue list --strategic` (`cli.rs:968-970`); `jit query strategic` no longer exists. Pure `domain/queries.rs:825-840` returns empty for an empty type list (`:828`). |
| C8 | Web picks level 2 as cluster level | valid-and-open | `web/src/utils/subgraphClustering.ts:62-66` (`uniqueLevels.includes(2) ? 2 : …` at `:66`). |
| C9 | `web/src/types/hierarchy.ts` repeats `level <= 2` | already-done | Deleted; `web/src/types/` holds `models.ts`, `subgraphCluster.ts`. |
| C10 | Snapshot README lists `docs/`, `dev/` | already-done | `snapshot export` and `commands/snapshot.rs` removed by `2092d3f13` (jit:f8077672, done). No README generator or `SnapshotManifest` exists in `crates/`. |
| C11 | Production reads `JIT_TEST_MODE` at three sites | already-done | No reader in `crates/`, `web/`, `scripts/`, `docs/`; only `.jit/` records and `dev/archive/` mention it. Claims-index check deleted. |
| C12 | Guard runs on gate define, update, remove | valid-and-open | `commands/gate.rs:1045` (`define_gate`), `:1142` (`update_gate`), `:1161` (`remove_gate_definition`). The a69e3988 branch deletes the three commands and the guard. |
| C13 | Guard compares `HEAD` with literal `origin/main` | valid-and-open | `commands/worktree.rs:111-129` `require_common_history_with_main`; literal `:117`; message `:121-125`. |
| C14 | Guard spawns git in the process working directory | already-done | Uses `require_worktree_paths()?.git()` (`worktree.rs:114`; `storage/worktree_paths.rs:367-370`); `compare_with_base` runs git at `self.worktree_root` (`storage/git.rs:376`). |
| C15 | Guard rustdoc claims a `cfg(test)` skip | already-done | Rustdoc `worktree.rs:111-112` describes the code. |
| C16 | Public doctest sets `JIT_TEST_MODE` | already-done | No `JIT_TEST_MODE` in `crates/`; default executor paths are `WorktreePaths::non_git` (`commands/mod.rs:2698-2715`), which skip the guard. |
| C17 | `validate --branch-drift` hardcodes `origin/main` | valid-and-open | `commands/validate.rs:1552-1592` (literal `:1570`; messages `:1572`, `:1575`, `:1582-1585`; rustdoc `:1552-1556`). Runs on `code_checkout()` (`:1567`, `worktree_paths.rs:373-376`). |
| C18 | Help text names `origin/main` | valid-and-open, moved | `cli.rs:215-220` (`ValidateArgs::branch_drift`). |
| C19 | Drift message names `origin/main` | valid-and-open, moved | `output/validate.rs:152`. |
| C20 | Shipped pre-commit compares against `origin/main` or `main` | valid-and-open | `scripts/hooks/pre-commit:24-37` (`:25-26` resolve `origin/main` then `main`; messages `:29-33`); embedded by `commands/hooks.rs:7` `include_str!`. |
| C21 | Config accepts `[global_operations] require_main_history`, `allowed_branches` | already-done | No match in `crates/`, `docs/`, `profiles/`, `scripts/`, `.jit/config.toml`. |
| C22 | `type` namespace, per-level default icons, storage paths are mechanism | already-done (holds, no work) | `labels.rs:166` `TYPE_NAMESPACE`; `type_icons.rs:15-23,54-73` (applies to declared types only); data-root `VirtualPath` constructors `repository_state/path.rs:129-160`. |

### Criteria

| REQ | Class | Gap at HEAD |
|---|---|---|
| REQ-01 | valid-and-open | Sites C1, C3, C5, C6, C7, C8, C13, C17-C20 and sweep S2, S7 (§3.1). |
| REQ-02 | valid-and-open | No declaration names a reason namespace; `reject_issue` forms `resolution:` before the captured attempt (`issue.rs:845`) and the rejection bypasses rule enforcement (`issue.rs:836-839`). |
| REQ-04 | valid-and-open | Token is `{container.hard_criteria}` (`templates.rs:846`); must become `{container.criteria}` with no alias, expanded from declared kinds' markers and sections instead of `[hard]` (`:886-895`). |
| REQ-05 | valid-and-open | Hardcoded list (C5); no declaration exists to read (C24). Met by deletion if REQ-05 is amended (§8 D4). |
| REQ-06 | valid-and-open | `labels.rs:128-136`; no registry reaches `validate_label` (`:50-63`) or `validate_label_pattern` (`:73-90`). |
| REQ-07 | valid-and-open | `commands/query.rs:161-168`; `docs/reference/cli-commands.md:2134-2135` documents the fallback. |
| REQ-08 | valid-and-open | `subgraphClustering.ts:66`, `clusteredGraphLayout.ts:68` (`primaryContainerLevel + 1`); served `strategic_types` fetched and dropped (`web/src/components/Graph/GraphView.tsx:587-592`). |
| REQ-09 | **already-done** | Vacuous: no snapshot or README exists (C10). |
| REQ-10 | **already-done** | C11, C14, C16. Guard runs only with caller-supplied git `WorktreePaths` (`commands/mod.rs:2668-2671`); claims-index check deleted. Every production env read is product input (§3.10). |
| REQ-11 | valid-and-open | No base-branch declaration; literals in guard (C13, deleted on a69e3988 branch), drift (C17) and hook (C20). Guard and drift already run git against the invocation's repository. |
| REQ-12 | valid-and-open | `origin/main` claims: `worktree.rs:111-112,121-125`; `validate.rs:1552-1556`; `cli.rs:215`; `output/validate.rs:152`; `scripts/hooks/pre-commit:2-3,29-33`; `scripts/hooks/README.md:8-9`. Hook described as "branch-drift validation": `cli.rs:2021,2026`, `commands/hooks.rs:9,16`, `docs/reference/cli-commands.md:2980`; it gates commits of `.jit/config.toml`/`.jit/gates.toml`. Comments "common history with main": `gate.rs:1044,1141,1160`. |
| REQ-13 | valid-and-open | No test exercises an open site over declarations differing from this repository's or over a repository declaring none (§3 per site). |

## 2. Prior art

| Source | Fact recorded |
|---|---|
| 09974ad1 (done) | `GitCheckout::compare_with_base(base)`; Notes defer "which base branch, and whether they run" to this epic. |
| fb5e8e8d (done) | Guard uses `paths.git()`, not the code checkout: "A relocated code checkout does not lend history to an external non-Git data store." On `BaseUnresolved`/`NoMergeBase` it allows. |
| f8077672 (done), `2092d3f13` | Removed `snapshot export` with its library, README generator and tests (C10, S5). |
| 0efc3ea2 (done), `029b6f9e8` | Removed archival, artifact classification and the `permanent_paths` configuration (C24). |
| a69e3988 (in progress, bba2903f) | Removes `gate define/update/remove/show/list`, `gate preset`, `config set`, `config show-hierarchy`, `config validate`, `invariant check`, `doc check-links`; folds link checking into `jit validate`. Branch deletes the guard (`worktree.rs`) and link permanence/riskiness. |
| 3204f6a5 (in progress) | Plan `.jit/docs/f368ce3d/plan.md` and `breakdown.json`; D3 row and `container-criteria-token` contract (`plan.md:46,124`, `breakdown.json:69`) still name `{container.hard_criteria}`. |
| `graph/hierarchy.rs:93-100` (module rustdoc) | "Deliberate divergence": web clusters at level 2, core `cluster` is the strategic root. A REQ-08 consumer. |

## 3. Consumer sweep

### 3.1 REQ-01 sweep beyond the Background

Searched: `crates/*/src` (production as defined above), `web/src` (tests excluded), `scripts/hooks/`.

| Id | Site | Construct | Class |
|---|---|---|---|
| S1 | `templates.rs:757` `PLAN_DOC_LABEL = "plan"`, read at `:783` (`plan_document_ref`, consumed by `commands/validate.rs:1503`, `validation/repository.rs:876`) | const | Exempt (D5): document label, outside REQ-01's categories. |
| S2 | `commands/init.rs:301-306` `.unwrap_or_else(\|\| "main".to_string())` | string literal | valid-and-open: fabricated branch label written to worktree identity when `HEAD` has no branch. Test `init.rs:540-551` asserts `"main"`. |
| S3 | `profile/registry_region.rs` `REGION_PACKAGE_ID` | const | already-done: module gated `cfg(any(test, feature = "test-support"))` (`profile/mod.rs:26-27`). |
| S4 | `cli.rs:687,935,946,1698,1714-1715` | rustdoc help | Illustrative prose (`type:epic`, `resolution:REASON`, `milestone:m1`, `epic:foo`); `cli.rs:935` changes with REQ-02. |
| S5 | snapshot `find_remote("origin")` via `git2` | string literal | already-done: removed with snapshot export (`2092d3f13`); no `origin` remote literal in `crates/*/src`. |
| S6 | `JIT_SERVER_REPORT_FIRST_READS` | env read | already-done: `first_read` module gated `cfg(feature = "test-support")` (`crates/server/src/lib.rs:10-11`), wired only under that feature (`crates/server/src/main.rs:163-164`). |
| S7 | `scripts/hooks/pre-commit:16-22,24` | shell | valid-and-open: hardcodes `.jit/(config\|gates).toml` (ignores a data root elsewhere in the checkout) and runs the base check only unless `worktree.enforce_leases` is `off`. |

**Mechanism vocabulary (exempt under `@/inv/domain-agnostic`):** role and anchor defaults `templates.rs:242,246,250`; rule-parameter defaults inside a declared rule (`declarations/rules.rs:704,718,1226,1665`; `repository_state/rule_serialize.rs:334,363`); built-in rules over the registry `repository_state/default_rules.rs:89` (`label-format`, always), `:107` (`namespace-registry`, only with a non-empty registry), `:127` (`type-hierarchy-known`, only with a declared hierarchy); C22. Documentation-path consts are test-support only (`output.rs:785-788`, `gate_presets.rs:7-8`, `storage/mod.rs:39-40`, `domain/event_catalog.rs:22-23`, `runtime_defaults.rs:61-62`, `schema.rs:652-653`, `lib.rs:22-23`). No production source names a repository gate key or a repository-declared rule.

**Web residue:** level literals in comments `subgraphClustering.ts:38,63-65,78,85`, `types/subgraphCluster.ts:5,35`, `clusteredGraphLayout.ts:66`; example labels in comments `graphFilter.ts:13,88,102`, `components/Graph/nodes/ClusterNode.tsx:16`.

### 3.2 Reason label (REQ-02)

- Code: `labels.rs:108-125`; `commands/issue.rs:836-853` (rustdoc `:836` names `resolution:`); `commands/mod.rs:1240` (`CapturedFieldUpdate`), `:1347-1355`; dispatch `dispatch/issue.rs:522`; help `cli.rs:935`.
- Unit tests: `labels.rs:267-279`; `commands/issue.rs:3431,3612,3675-3710` (asserts `:3703,3741`), `:3712,3746,3780,3869-3900`.
- Integration: `tests/cli_repo_workflow/workflow_tests.rs:269-345,417`; `lease_enforcement_tests.rs:44`; `tests/fast_issue/mutation_result_tests.rs:25-32`; `tests/cli_issue/list_flag_tests.rs:71` (label literal only).
- Declarations: `.jit/config.toml:68-71`; `profiles/jit-default/manifest.toml:160-168`; `.jit/rules.toml` `namespace-unique-resolution` (projected `docs/reference/rules-and-gates.md:29`).
- Docs: `docs/reference/cli-commands.md:1125-1176` (`:1138` states the label); `docs/concepts/core-model.md:678,808,845-863,933`; `docs/reference/glossary.md:32`; `docs/reference/labels.md:162,699`; `docs/reference/example-config.toml:138`.
- Agent skills: none.

### 3.3 Criteria token (REQ-04)

Every producer and consumer of `{container.hard_criteria}`:

- Code: `templates.rs:795,813,846,886-895`. Context constructors: `InterpolationContext::for_node` `templates.rs:803`, `for_container` `:809` (also used by `declared_container_label` `:870`). Callers: `commands/template.rs:882`; `commands/template_expand.rs:185,309`; `expand_template` (pub, doctest `template_expand.rs:140-173`) called at `commands/template.rs:717`, `template_expand.rs:569`; `node_document_path` at `commands/template.rs:555`.
- Tests: `templates.rs:984-1010` (`test_extract_hard_criteria_pulls_only_hard_items`, `_empty_when_none`, interpolation fixture `:1010`); `tests/fast_docs_templates/template_apply_tests.rs:59` (fixture template).
- Shipped and repository consumers: none in `.jit/templates.toml`, `profiles/`, `docs/`, `.agents/skills/`, `docs/examples/`.
- Planning documents: `.jit/docs/f368ce3d/plan.md:46,124`; `breakdown.json:69`. Archived and benchmark records under `dev/archive/`, `dev/benchmarks/` name the test functions only.
- `{container.criteria}` occurs nowhere yet.

### 3.4 Permanent link paths (REQ-05)

- Code: `document/link_validator.rs:166-168,215-227`; constructors `commands/document.rs:606` (`doc check-links`), `:1946` (test). `Risky` consumed only at `commands/document.rs:831` as a non-fatal `risky_link` warning (`docs/reference/exit-codes.md:41`).
- Tests: none asserts the permanent branch (`link_validator.rs:458-462` tests `resolve_target` only).
- Docs: no document describes permanence. `docs/reference/cli-commands.md:2335-2367` describes `doc check-links` warnings.
- Pending: the a69e3988 branch deletes the permanent and risky classifications and `doc check-links`.

### 3.5 Label suggestion (REQ-06)

- Code: `labels.rs:50-63,128-160`. User-visible through `validate_label_pattern` (`labels.rs:73-90`), called by `cli.rs:126`, `commands/query.rs:153,187,204,261`, `commands/search.rs:117`. `parse_label`, `matches_pattern`, `type_value_of` discard the message.
- Tests: `labels.rs:441-445` (`test_suggest_label_fix_missing_namespace` asserts `type:auth`), `:448-459`.
- Docs: `docs/how-to/custom-gates.md:1122-1129` shows the error without a suggestion.

### 3.6 Strategic fallback (REQ-07)

- Code: `commands/query.rs:159-170`; dispatch `dispatch/issue.rs:114,126,552`; flag `cli.rs:968-970`.
- Tests: `commands/query.rs:331-352` (declares `strategic_types`); `domain/queries.rs:1655,1831-1860` (pure). No test covers the fallback or an undeclared `strategic_types`.
- Docs: `docs/reference/cli-commands.md:2134-2135` (states the fallback); `docs/reference/labels.md:292-298,565`; `docs/reference/configuration.md:106`; `docs/reference/example-config.toml:31`.

### 3.7 Web cluster level (REQ-08)

- Code: `web/src/utils/subgraphClustering.ts:35-70`; `clusteredGraphLayout.ts:56-70`; `GraphView.tsx:582-598,635`; `types/models.ts:185-189` (`strategic_types` typed); `types/subgraphCluster.ts:4-36`.
- Tests: `web/src/utils/subgraphClustering.test.ts` (`:465` milestone-orphan case), `clusteredGraphLayout.test.ts`, `clusteredGraphLayout.integration.test.ts`, `clusterAwareLayout.test.ts`, `utils/__tests__/graphFocus.test.ts`, `components/Graph/__tests__/GraphView.test.tsx:103,155-186`, `GraphView.layoutCache.test.tsx:147`.
- Prose: `graph/hierarchy.rs:93-100`; `docs/concepts/hierarchy-resolution.md:79-80`.

### 3.8 Snapshot README (REQ-09)

None: the site and its consumers were deleted (C10).

### 3.9 Branch comparisons (REQ-11, REQ-12)

- Code: `commands/worktree.rs:111-129`; `commands/gate.rs:1044-1045,1141-1142,1160-1161`; `commands/validate.rs:1552-1592`; `output/validate.rs:139,152`; `cli.rs:215-220,2021-2033`; `commands/hooks.rs:7-16`; `scripts/hooks/pre-commit`; `scripts/hooks/README.md:8-11`.
- Tests: `commands/gate.rs:1440-1485` (`test_gate_registry_guard_maps_supplied_checkout_comparisons`, writes `refs/remotes/origin/main`); `commands/worktree.rs:415`; `commands/validate.rs:1728`; `output/validate.rs:321-360`; `tests/cli_repo_workflow/worktree_cli_tests.rs:469-700` (`test_git_guards_act_on_the_repository_they_serve_rather_than_the_working_directory`, four `test_validate_branch_drift_*`); `tests/cli_issue/top_level_failure_envelope_tests.rs:224-242` and `command_exit_code_projection_tests.rs:441-444` (rely on absent `origin/main`); `tests/cli_item_validate/validate_cli_rule_tests.rs:617-626`; `tests/cli_repo_workflow/git_hook_tests.rs:26-57,99-120` (rely on the hook's local `main` fallback); `tests/fast_docs_templates/git_module_tests.rs:1559-1644` (primitive, base-agnostic). The a69e3988 branch deletes the guard tests.
- Docs: `docs/reference/cli-commands.md:2563,2574,2599-2600,2972-2980`; `docs/reference/worktree-validate.md:408,411`; `docs/how-to/troubleshooting.md:310-339`; `docs/reference/exit-codes.md:54`; `docs/reference/storage-format.md:347` (store repository: `hooks install` refuses).
- CI and gates: no workflow or `.jit/gates.toml` entry runs `--branch-drift` or installs hooks.

### 3.10 Environment reads (REQ-10)

| Site | Variable | Class |
|---|---|---|
| `agent_config.rs:96,105` | `JIT_AGENT_ID` | product (`docs/reference/configuration.md:557`) |
| `dispatch/mod.rs:142-143,152`, `dispatch/init.rs:28-29,36`, `commands/config.rs:424,428`, `crates/server/src/lib.rs:85` | `JIT_DATA_DIR`, `JIT_WORKTREE_ROOT`, `JIT_WORKTREE_WRITE_POLICY` | product (`docs/how-to/deployment.md:215`; `docs/reference/storage-format.md:322`) |
| `storage/lock.rs:82` | `JIT_LOCK_TIMEOUT` | product (`docs/how-to/deployment.md:217`) |
| `dispatch/issue.rs:452` | `JIT_ALLOW_DELETION` | product (`docs/reference/cli-commands.md:1186`) |
| `commands/profile.rs:284` | package-declared `env` names | product (declaration-driven) |
| `crates/server/src/shutdown.rs:62` | `JIT_SERVER_DRAIN_DEADLINE_MS` | test switch, `cfg(feature = "test-support")` only (`:44,59`) |
| `crates/server/src/first_read.rs:38` | `JIT_SERVER_REPORT_FIRST_READS` | test switch, `cfg(feature = "test-support")` only (S6) |

`web/src` and `scripts/hooks/` read no environment variable. `storage/redo_record.rs:615` is inside its test module.

## 4. Primitive verification

| Primitive | Location | Delivers | Must grow |
|---|---|---|---|
| Item-kind markers | `domain/item.rs:855-862` (`section`, `markers`), `:924-929` `marker_matches` (one checkbox token skipped) | Declared section and markers per kind | No kind is designated the criteria kind; selection must be by declared fields (scope, non-empty markers). `marker_matches` is private. |
| Item extraction | `domain/item.rs:1155-1164` `index_items(issue, kinds, parser)`, `:1176-1205` `extract_raw_items` (private) | Section-scoped, marker-filtered items with source text | Drops a marked line without an id-pattern match. |
| Captured declarations | `repository_state/mod.rs:366` `CapturedRepositoryDeclarations`; `item_kinds()` `:426` (`pub(crate)`), `namespaces()`, `config()`; executor `commands/mod.rs:2720` | Item kinds, namespaces, config from one captured image; template apply holds them (`commands/template.rs:283-287,353-387`) | `InterpolationContext::for_node/for_container` (`templates.rs:803,809`), `expand_template` (`template_expand.rs:174-180`, pub with doctest) and `node_document_path` take no declarations. |
| Namespace registry | `config.rs:282-290` `NamespaceConfig {description, unique, examples}` (`deny_unknown_fields`); domain `LabelNamespace {description, unique}` `domain/types.rs:2887-2892`; `config_manager.rs:69` `namespaces_from_config` | Declared namespaces | No role field. A role needs fields on both structs and the mapping. Profiles contribute whole namespace entries (`repository_state/profile_apply.rs:1544`). |
| Strategic types | `config.rs:219`; `LabelNamespaces::strategic_types` `domain/types.rs:2921`; server `GET /config/hierarchy` `crates/server/src/routes.rs:221,1036-1060` → `{types, strategic_types, icons}` | Declared list; server maps `None` to `[]` (`:1054`) | Nothing. |
| Served hierarchy | `GET /graph` `routes.rs:204,415-460` (nodes carry `type`, `parent`, `children`, `cluster`, `rank`); `graph/hierarchy.rs:72-75,207,264` | `cluster` = topmost container of the parent chain | `cluster` is the milestone when one exists, not the epic the UI clusters on. |
| `SnapshotManifest` | — | Removed with snapshot export | n/a |
| Base comparison | `storage/git.rs:183-196` `BaseComparison`; `:369-398` `compare_with_base(&self, base: &str)` | Typed outcome; git runs at the checkout root | Base is a caller argument; no declaration feeds it. Guard uses `WorktreePaths::git()` (`worktree_paths.rs:367`), drift uses `code_checkout()` (`:373`). |
| Effective config / `jit config get` | `config.rs:1221-1330` `EffectiveConfig::full_snapshot`; `worktree` object carries only `enforce_leases` (`:1319-1324`); `commands/config.rs:201-230` `resolve_dotted_key`, `:474-486` `get_config`; renderer `output.rs:1266-1274` | Absent key: `INVALID_ARGUMENT`, exit 2 (`unknown config key 'worktree.base_branch': no 'base_branch' under 'worktree'`, observed). A present JSON `null` leaf prints `null`, exit 0. | A new key must be inserted into the `worktree` object for the hook to read it with exit 0. |
| Configuration tables | `WorktreeConfig {root, enforce_leases, write_policy}` `config.rs:958-969` (`deny_unknown_fields`) | Only existing table with branch/checkout scope | Profiles have no scalar target for `[worktree]` (`ScalarTarget` `profile_apply.rs:340-343`: validation strictness and default type only). |
| Hook config read | `scripts/hooks/pre-commit:16-22` | `jit config get worktree.enforce_leases 2>/dev/null`; any non-zero exit warns and allows | — |

## 5. Architecture fit

- **Pure sites.** `labels.rs` suggestion, `templates.rs` interpolation and `domain/queries.rs:825` are pure; rebinding passes declarations as arguments. `templates.rs` is a top-level module used by commands; adding a `ContentParser`/`ItemKind` dependency there reaches `domain/item.rs` and `document/` (inward).
- **Commands orchestrate.** `reject_issue` forms the label before the captured attempt (`issue.rs:845`). A role lookup inside the attempt (captured namespaces) keeps `@/inv/derived-state-coherence`; a lookup before it reads declarations twice.
- **Git.** Guard and drift reach git only through `storage/git.rs` (`@/charter/D-21`). The hook calls git directly as a shell script outside the engine.
- **Web.** Served `strategic_types` reaches `GraphView.tsx:587` and is dropped; using it needs no server change.
- **Profiles.** A namespace role field travels with existing map-entry values; a `[worktree]` key is adopter-authored (`profiles/jit-default/manifest.toml:302-310`).

## 6. Architectural-invariant check

| Invariant | Status at HEAD |
|---|---|
| `@/inv/domain-agnostic` | Violated by C1, C3, C5, C6, C7, C8, C13, C17-C20, S2, S7. |
| `@/inv/architecture-dependency-direction` | Held: guard switch is a caller input (`with_worktree_paths`, `commands/mod.rs:2668`); server test seams are feature-gated (§3.10). |
| `@/charter/D-21` | Held for guard and drift; no `git2` remote lookup remains. |
| `@/charter/D-4` | Held: without git the guard allows (`worktree.rs:114-116`); drift fails "requires a git repository" (`validate.rs:1564-1568`). |
| `@/inv/canonical-cutover` | `[global_operations]` and `permanent_paths` removed; REQ-04 rename removes the old token with no alias. |
| `@/charter/D-18` | Candidates for deletion: link permanence (no declaration, deleted on a69e3988 branch), guard (deleted on a69e3988 branch), strategic fallback. |

## 7. Coordination overlaps

Open issues only. bba2903f open children: a69e3988 (in progress), 47f1f24a (ready), 77194044 (ready). 16c53cc2 open children listed where they touch a file.

| REQ | Files | Overlapping open issue |
|---|---|---|
| REQ-02 | `labels.rs`, `commands/issue.rs:836-853`, `commands/mod.rs:1240,1347-1355`, `config.rs:282-290`, `domain/types.rs:2887-2892`, `config_manager.rs:69`, `cli.rs:935`, `profiles/jit-default/manifest.toml:160-168`, `.jit/config.toml:68-71`, docs §3.2 | a69e3988 (in progress; `cli.rs`, `config.rs` rustdoc, `commands/issue.rs` rustdoc, docs, profiles); 3788798d "Issue deletion finds dependents through the reverse index" (in progress, 16c53cc2; `commands/issue.rs`, `commands/mod.rs`) |
| REQ-04 | `templates.rs:795-895`, `commands/template_expand.rs:140-185,300-312`, `commands/template.rs:555,717,882`, `tests/fast_docs_templates/template_apply_tests.rs` | cd1da611 "Human-readable slug for containers…" (in progress; adds `{container.slug}` to `InterpolationContext`, `commands/template.rs`); 4827ea01 "One iterative cycle detector…" (in progress, 16c53cc2; `template_expand.rs`, `template.rs`); 466b103b "Batch create, template and profile graphs on the one cycle detector" (backlog, 16c53cc2; `templates.rs:694-717`, `template_expand.rs:423-439`); a69e3988 (`templates.rs` `deny_unknown_fields`) |
| REQ-05 | `document/link_validator.rs`, `commands/document.rs:606,831` | a69e3988 (deletes the classification; folds `doc check-links` into `validate`); f14fe734 "Converge lexical path normalization on one primitive" (ready; `link_validator.rs` `normalize_path`) |
| REQ-06 | `labels.rs`, `cli.rs:126`, `commands/query.rs`, `commands/search.rs` | a69e3988 (`cli.rs`) |
| REQ-07 | `commands/query.rs:159-170`, `docs/reference/cli-commands.md:2134-2135` | a69e3988 (`docs/reference/cli-commands.md`) |
| REQ-08 | `web/src/utils/subgraphClustering.ts`, `clusteredGraphLayout.ts`, `types/subgraphCluster.ts`, `GraphView.tsx`; `graph/hierarchy.rs:93-100` | 93c58b0d "Hierarchy resolution over graph nodes and the shared traversal" (backlog, 16c53cc2; `graph/hierarchy.rs`) |
| REQ-11/12 | `commands/worktree.rs:111-129`, `commands/gate.rs`, `commands/validate.rs:1552-1592`, `cli.rs:215-220,2021-2033`, `output/validate.rs:152`, `commands/hooks.rs`, `scripts/hooks/`, `config.rs` (`WorktreeConfig`, `full_snapshot`), docs §3.9 | a69e3988 (deletes guard and `gate define/update/remove`; `cli.rs`, `commands/config.rs`, `commands/validate.rs`, docs); f532daf2 "Lock guards verify the identity of the lock file they hold" (ready; `commands/worktree.rs`) |
| S2 | `commands/init.rs:301-306,540-551` | none |

47f1f24a moves `dev/` issue documents and edits agent guidance and skills; no source file above. 77194044 touches `scripts/agent-init-demo-project.sh` and an eval fixture only.

## 8. Open decisions

Numbered as the plan's decisions table.

- **D1 Reason-namespace declaration (REQ-02).** Facts unchanged. Homes: (a) role field on `NamespaceConfig` (`config.rs:282-290`) plus `LabelNamespace` (`domain/types.rs:2887`); (b) a binding table like `[type_hierarchy.label_associations]` or templates' `[roles]`; (c) delete `--reason` (contradicts REQ-02). Constraint: the label is formed before capture (`issue.rs:845`).
- **D2 Base branch (REQ-11, REQ-12).** Facts changed. The a69e3988 branch deletes the gate-registry guard with `gate define/update/remove`; gate edits become file edits, leaving `validate --branch-drift` and the hook. `[worktree]` (`config.rs:958-969`) is the only table with checkout scope; the hook reads it through `jit config get`, which exits 2 for an absent key and prints `null` for a present null leaf; `full_snapshot`'s `worktree` object holds only `enforce_leases`. `hooks install` refuses for a store repository. Option (c), deleting the remaining two comparisons, is permitted by REQ-11.
- **D3 Token (REQ-04).** Settled: `{container.criteria}`, no alias. Consumers to change: `templates.rs` and `template_apply_tests.rs:59` only; plan `container-criteria-token` and D3 row, `breakdown.json:69`.
- **D4 Permanent links (REQ-05).** Facts changed. No declaration exists (C24); the only consumer of the permanent classification is the non-fatal `Risky` warning; the a69e3988 branch deletes permanence, riskiness and `doc check-links`. REQ-05 as written requires a declared path set no configuration provides.
- **D5 Sweep (REQ-01).** S3, S5, S6 now done; S1, S4 exempt; S2, S7 open. C23 (`mcp-server/`) dropped: REQ-01 no longer names it.
- **D6 REQ-10.** Unchanged: met (C11, C14, C16; §3.10).
- **D7 Web cluster source (REQ-08).** Unchanged: served `cluster` (topmost container) or served `strategic_types` (dropped at `GraphView.tsx:587-592`).
- **D8 REQ-13 test ownership.** Unchanged.
- **D9 REQ-09 (new).** The criterion is vacuous: snapshot export is deleted (C10).
