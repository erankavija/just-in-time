# CLI friction investigation

> **Diátaxis Type:** Explanation

This study measures where agents operating `jit` fail and retry, so the epic
removes the highest-frequency causes and leaves the long tail alone. Friction is
counted from agent-session transcripts and validated against the installed
binary (built from `e2310c14c`).

## 1. Evidence

### Corpus and method

| Source | Transcripts with a `jit` call | `jit` tool calls |
|--------|------------------------------:|-----------------:|
| Claude sessions and subagents, this repository and gf2 | 842 | 15,112 |
| Codex rollouts whose working directory is this repository, a worktree of it, or gf2 | 5,219 | 22,586 |

1. [`evidence/extract.py`](evidence/extract.py) pairs every shell tool call that
   invokes `jit` with its output and flags candidate failures: nonzero exit,
   clap usage errors, `Error:` lines, jq and Python errors. Of 4,331 candidates,
   169 whose only errors were failing gates or lock timeouts were set aside as
   correct outcomes.
2. Six classifiers (three Claude, three Codex), each over a disjoint set of
   transcript files, labelled the remaining 4,162 records against one shared
   taxonomy. They labelled each record's context (`invocation`, `test-output`,
   `file-content`, `legit`), its cause, the failing and working forms, and
   whether a retry or a `--help` call followed. Only `invocation` records count
   as friction. 1,033 records in 736 transcripts qualified. The rest were help
   text, logs, test fixtures, and correct refusals that the detector had flagged.
3. [`evidence/replay.sh`](evidence/replay.sh) replays each distinct failing form
   against the installed binary in a disposable copy of the store. Its output is
   [`evidence/replay.out`](evidence/replay.out). The replay decides whether a
   cause is still reproducible. A form that succeeds today is resolved friction
   and is not planned.

Transcripts span July to November 2026, and the CLI changed throughout that
period. The table therefore ranks causes by **distinct November sessions**: 1,626
sessions made 14,482 `jit` calls that month. All-time counts are shown for
context.

**Reproducibility.** The per-cause counts come from one classification run by
the six LLM classifiers in step 2. Their labelled records and tally script were
not preserved, so the counts cannot be reproduced from the committed evidence.
Two things can: `extract.py` reproduces the candidate set from the transcripts,
and `replay.sh` reproduces each failing form on the pre-epic binary.

### Tally

Counts are distinct transcripts (sessions) and occurrences. "Retried" counts
occurrences followed by another attempt at the same intent, and "help" counts
occurrences followed by a `--help` call for the same command path.

| Cause | Nov sessions | Nov occ. | All sessions | All occ. | Retried | Help | Reproducible |
|-------|------------:|--------:|------------:|--------:|-------:|----:|:-----------:|
| A. Item-address error names no resolvable address | 44 | 46 | 440 | 501 | 343 | 67 | yes |
| B. `gate status <id>` without a gate key | 20 | 20 | 28 | 34 | 24 | 2 | yes |
| C. JSON shape varies with id count or view (C1 + C2) | 18 | 25 | 27 | 38 | 28 | 0 | yes |
| C1. `issue show`/`issue status` envelope depends on id count | 6 | 10 | 14 | 21 | 13 | 0 | yes |
| C2. `gate status` record vs envelope depends on view | 12 | 15 | 13 | 17 | 13 | 0 | yes |
| D. `dep add` rejects an edge that makes an existing edge redundant | 16 | 18 | 19 | 21 | 15 | 0 | yes |
| Guessed subcommands and flags, long tail | 25 | 26 | 63 | 75 | 32 | 10 | mixed |
| Lease and claim refusals | 13 | 17 | 34 | 53 | 45 | 5 | yes |
| Other JSON-shape assumptions | 13 | 15 | 28 | 36 | 19 | 0 | mixed |
| Missing required argument (empty shell variable) | 11 | 11 | 12 | 17 | 8 | 3 | yes |
| Repository format skew (stale dogfood binary) | 11 | 11 | 33 | 40 | 11 | 0 | environment |
| Claim-status forms (`claim status <id>`, `--all`, no identity) | 8 | 9 | 12 | 13 | 5 | 1 | yes |
| Repository discovery | 8 | 10 | 17 | 20 | 9 | 0 | mixed |
| Other gate misuse | 8 | 10 | 14 | 17 | 10 | 0 | mixed |
| Guessed gate verbs (`pass`, `check`, `history`, `findings`, `status-all`, `list`) | 7 | 10 | 14 | 19 | 6 | 4 | yes |
| Hyphen-leading free-text value | 6 | 6 | 7 | 7 | 4 | 0 | no (fixed by e883614b) |
| Lock files unwritable in a sandbox | 5 | 5 | 46 | 56 | 19 | 1 | environment |
| `dependencies` are objects, `unmet_dependencies` are short ids | 3 | 4 | 9 | 11 | 8 | 0 | yes |
| Storage `gates_required` vs output `gates` | 2 | 2 | 3 | 3 | 2 | 0 | yes |
| Absent item (well-formed address, no target) | 2 | 2 | 37 | 38 | 22 | 0 | correct refusal |

### Frequency floor

A cause is planned when it reaches **at least 10 distinct November sessions**,
reproduces on the installed binary, and comes from the CLI's own surface. Ten
sessions is one session in 160 that month. Below that rate, no single form
recurs often enough to repay a change to a stable contract. Every planned cause
lies at 16 sessions or more, so the floor does not decide a borderline case.

Rows at or above ten sessions that are not planned:

- **Guessed subcommands and flags, long tail (25).** No single guessed form
  reaches the floor: the most frequent, `claim status <id>`, appears in five
  November sessions. The guesses come from agents' priors rather than documentation: a sweep
  of `AGENTS.md`, `CLAUDE.md`, `docs/`, `dev/` and the agent skills finds none
  of the guessed forms taught.
- **Lease and claim refusals (13).** These are correct refusals: a lease held by
  another agent, the per-agent limit on indefinite leases, a missing `--reason`
  for an indefinite lease. Each message names its remedy.
- **Other JSON-shape assumptions (13).** Spread over unrelated fields and
  commands, with no shared form.
- **Missing required argument (11).** An agent's shell variable expanded to
  nothing. Clap's error names the argument.
- **Repository format skew (11).** A dogfood binary older than the repository
  format. The message names the remedy. This is environment, not surface.

### Seed claims from the steward

| Claim | Result |
|-------|--------|
| `jit gate status <id>` errors without `--all`/`--limit` | Holds. The error names the two gate-key forms but not the history view (cause B). |
| Free-text value starting with a hyphen read as a flag | Fixed by e883614b. Replay accepts `--title "-leading hyphen"`. |
| `jit query all` does not exist | Holds. One November session guessed it. It belongs to the long tail. |
| `gates_required` guessed where the field is `gates` | Holds as a naming split: storage records name the field `gates_required` (with `gates_status`), and `issue show --json` names it `gates`. Two November sessions, below the floor. |
| `jit issue status` JSON needed a recursive descent | Holds as cause C1. One id yields a bare object and two or more yield `{"count", "issues"}`. |

### Findings outside the friction tally

- **`--help` examples collapse into one paragraph.** Clap joins indented
  doc-comment lines, so every example block in `crates/jit/src/cli.rs` renders as
  a single run-on line: 91 `///   jit …` lines, none under
  `verbatim_doc_comment`. The `--help` text that agents read after a failure
  shows its examples in that unreadable form (replay of `jit gate status --help`).
- **The breakable-container slug error does not name `--slug`.**
  `jit issue create "…" --type epic` exits 4 with `issue of breakable type 'epic'
  has no slug`. The requirement landed today (cd1da611), so no transcript shows
  it yet.
- **`jit issue release` suggests `delete`.** Clap's similarity tip offers a
  destructive command for a guessed release verb (one session).
- **A capture-depth error prints a Rust `Debug` value.** The `capture path
  VirtualPath { … } exceeds the depth budget` message reached an agent through
  `jit doc add` (two sessions).

## 2. Claim classification

Source baseline: main checkout `2f116ea20237bd7bc604db633e9055cb7d54db92`.
This is source inspection, not a second transcript tally or binary replay.
Classes apply to the five numbered claims, including their qualifications.

| Claim | Class | Finding |
|---|---|---|
| 1. Item errors have identifiable producers and access to declared items | valid-and-open | Each specified input reaches one producer: malformed `@/issue/<id>` reaches the parse-error context in `ItemOps::resolve_item_address` (`crates/jit/src/commands/item.rs:512`); a bare value reaches `InvalidArgumentError` (`crates/jit/src/commands/item.rs:455`); `invariant/<x>` reaches the failed issue-scope lookup in `ItemOps::show_item` (`crates/jit/src/commands/item.rs:369`). The enclosing `ItemOps` has captured declarations, project sources and issue storage (`crates/jit/src/commands/item.rs:338`, `crates/jit/src/commands/item.rs:266`, `crates/jit/src/commands/item.rs:379`). No producer currently names actual replacement items. The generic **prefix** `cannot resolve item address` has three producers, not one (`crates/jit/src/commands/item.rs:463`, `crates/jit/src/commands/item.rs:491`, `crates/jit/src/commands/item.rs:513`); the one-site finding concerns the specified malformed input, not every error sharing that prefix. |
| 2. One no-key rejection; separate JSON assembly; latest derivable from history | invalid-as-stated | The first two parts hold: `resolve_gate_key` has one `(None, None)` rejection (`crates/jit/src/dispatch/mod.rs:317`); history and latest use different branches and output variants (`crates/jit/src/dispatch/gate.rs:131`, `crates/jit/src/dispatch/gate.rs:187`, `crates/jit/src/output/gate.rs:196`). The derivability claim fails under current semantics. History sorts stored records by `started_at` (`crates/jit/src/commands/gate.rs:422`); latest loads the `run_id` named by gate state (`crates/jit/src/commands/gate_check.rs:1834`). Publication order can differ from start order, and history can exist without a state-named run (`crates/jit/src/commands/gate_check.rs:4752`, `crates/jit/src/commands/gate_check.rs:4945`). |
| 3. Issue JSON switches once per command; projection requires one id | valid-and-open | `show` selects the multi-id envelope at one destructuring branch (`crates/jit/src/dispatch/issue.rs:53`); `status` selects bare versus envelope at one match (`crates/jit/src/dispatch/issue.rs:197`). `show` rejects multi-id projection before either branch and projects the serialized single `IssueShowResponse` (`crates/jit/src/dispatch/issue.rs:44`, `crates/jit/src/dispatch/issue.rs:80`). These are dispatch selection sites; serialization is delegated to untagged output enums (`crates/jit/src/output/issue.rs:22`, `crates/jit/src/output/issue.rs:121`). |
| 4. Default rejects redundancy; reduced path computes and reports dropped edges; implied edges detected separately | invalid-as-stated | Reject/Reduce selection and separate `implied`/`shadowed` effects exist (`crates/jit/src/dispatch/dep.rs:15`, `crates/jit/src/graph/mod.rs:130`). The reduced path computes removals, updates issues and records reduction events (`crates/jit/src/commands/dependency.rs:566`, `crates/jit/src/commands/dependency.rs:597`, `crates/jit/src/commands/dependency.rs:655`), but neither command result nor CLI response carries the removed pairs (`crates/jit/src/commands/dependency.rs:49`, `crates/jit/src/output/dep.rs:29`). It does **not** report each removal to the caller. Rejection is also limited to redundancy attributable to this request; unrelated existing redundancy is deliberately retained (`crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:272`). |
| 5. Server and web do not consume these CLI forms | already-done | HTTP issue reads construct `IssueResponse` from library `show_issue`, not CLI `IssueShowOutput` (`crates/server/src/routes.rs:340`). HTTP gate history calls library `list_gate_runs`, returning a bare array; run detail returns a single summary (`crates/server/src/routes.rs:1002`, `crates/server/src/routes.rs:1020`). Web consumes those HTTP contracts (`web/src/api/client.ts:21`, `web/src/api/client.ts:90`). There is shared **record** serialization through `GateRunSummary`, not dependence on the CLI envelope (`crates/server/src/routes.rs:26`, `crates/server/src/routes.rs:1016`). |

Count: **1 already-done; 2 valid-and-open; 2 invalid-as-stated.** No claim is
left unverifiable. Future implementation correctness is not established by this
inspection.

## 3. Prior art

Historical findings below explain existing choices; their old line numbers and
retired command names are not evidence of current behavior.

| Source | Recorded fact or decision |
|---|---|
| `.jit/docs/bba2903f-stable-docs-lean-cli/plan.md:49` | The surviving command surface gives gate inspection one `status` command and issue readiness the strict exit code. Its one-spelling decisions are recorded at `.jit/docs/bba2903f-stable-docs-lean-cli/plan.md:99`. |
| `.jit/docs/bba2903f-stable-docs-lean-cli/handoff-2.md:29` | Session record distinguishes `issue status` readiness (exit 4 on unmet gates, same JSON payload) from inspection; the all-run findings example is assigned at `.jit/docs/bba2903f-stable-docs-lean-cli/handoff-2.md:55`. Completion records those results at `.jit/docs/bba2903f-stable-docs-lean-cli/completion-report.md:17` and `.jit/docs/bba2903f-stable-docs-lean-cli/completion-report.md:44`. |
| `.jit/docs/3d9a0ce3-lead-friction/investigation-children.md:50` | Earlier study identifies manual attestations absent from run-only status and history. Its alternatives at `.jit/docs/3d9a0ce3-lead-friction/investigation-children.md:240` distinguish recording attestations as runs from synthesizing status views. Current attestation visibility is covered by `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:66`. |
| `.jit/docs/3d9a0ce3-lead-friction/plan.md:55` | The error-versus-failed boundary is a checker fault versus a verdict, not merely success versus nonzero exit. Completion records gate reuse and fault reporting at `.jit/docs/3d9a0ce3-lead-friction/completion-report.md:9`. This matters when choosing a run from history: a stored error record is still a historical run. |
| `.jit/docs/53e3fa36-agent-ergonomics/session-mining-jit-improvements.md:3` | Earlier session study records its corpus and provenance. JSON inconsistency and projection suggestions occur at `.jit/docs/53e3fa36-agent-ergonomics/session-mining-jit-improvements.md:82` and `.jit/docs/53e3fa36-agent-ergonomics/session-mining-jit-improvements.md:238`; issue-wide gate status appears at `.jit/docs/53e3fa36-agent-ergonomics/session-mining-jit-improvements.md:115`. These are earlier observations, not additional counts for section 1. |
| `dev/unowned/studies/multi-agent-parallelism-analysis.md:226` | Study records stale gate-history commands in skill references and identifies the existing `results` envelope; its replacement jq example is at `dev/unowned/studies/multi-agent-parallelism-analysis.md:330`. |
| `.jit/docs/2821e177-addressing-v2/2821e177-investigation.md:47` | Addressing study identifies cross-kind self-id collisions. The cutover specification preserves issue sugar, requires explicit project kinds, and rejects a kindless project fallback (`.jit/docs/2821e177-addressing-v2/7f22d6cf-breakdown-spec.md:7`, `.jit/docs/2821e177-addressing-v2/7f22d6cf-breakdown-spec.md:73`). |
| `.jit/docs/5fe00921-production-stability/transitive-reduction-validation-plan.md:18` | Historical study distinguishes sequential-add redundancy from validation and repair; its proposed implementation is superseded by the current effect computation (`crates/jit/src/graph/mod.rs:142`). |
| `docs/reference/item-addresses.md:43` | Canonical address grammar; actual-item disambiguation of sugar at `docs/reference/item-addresses.md:120`; current error cases at `docs/reference/item-addresses.md:165`. |
| `docs/reference/cli-command-grammar.md:64` | Current positional-list convention explicitly includes multi-id `issue show`. Gate inspection/readiness separation is canonical at `docs/reference/cli-command-grammar.md:172`. |
| `docs/reference/storage-format.md:267` | Gate state's `run_id` names the run every latest view shows. Missing local evidence is described at `docs/reference/storage-format.md:463`; this contradicts treating newest history timestamp as the latest published verdict. |
| `dev/vision/9db27a3a-charter.md:361`, `dev/vision/9db27a3a-charter.md:399` | D-18 prefers removal/unification/derivation; D-20 requires one computation per capability. Neither states that chronological history and published gate state are the same capability. |

## 4. Consumers

Inventory groups consumers by the contract being changed. “Retained” means a
caller uses the surface but does not assume the removed form. Historical issue
records, `.jit/docs/` completed work, changelog entries, archived development
documents, generated test logs and build/dependency artifacts are not live
consumers. Prior studies are cited in section 3. Searches cover source, fixtures,
scripts, skills, profiles, instructions, references, CI and web sources.

### Gate status JSON and no-key behavior

| Consumer | Dependency |
|---|---|
| `crates/jit/src/cli.rs:1106`, `crates/jit/src/cli.rs:1150` | Help says exactly one key for latest, key optional for history; Clap stores both key forms as `Option`, so Clap itself does not reject no-key status. |
| `crates/jit/src/dispatch/gate.rs:110`, `crates/jit/src/dispatch/gate.rs:148`, `crates/jit/src/dispatch/gate.rs:187` | View selection, separate history and latest queries/assembly. Flat/findings still require a key at `crates/jit/src/dispatch/gate.rs:166`. Shared key error is `crates/jit/src/dispatch/mod.rs:303`; `gate evaluate` also uses that helper (`crates/jit/src/dispatch/gate.rs:211`). |
| `crates/jit/src/output/gate.rs:147`, `crates/jit/src/output/gate.rs:169`, `crates/jit/src/output/gate.rs:196`, `crates/jit/src/output/gate.rs:205` | Never-run and absent-run payloads, untagged view enum, human render dispatch. Never-run JSON serialization is asserted at `crates/jit/src/output/gate.rs:468`. |
| `crates/jit/src/dispatch/gate.rs:327`, `crates/jit/src/dispatch/gate.rs:350` | Dispatch tests parse root absent-run status/id and never-run key/issue/message. Unknown-issue and transposed-argument tests use the same latest-view arguments (`crates/jit/src/dispatch/gate.rs:365`, `crates/jit/src/dispatch/gate.rs:376`). |
| `crates/jit/src/output.rs:1400`, `crates/jit/src/output.rs:1500`, `crates/jit/src/output.rs:383` | Shared run DTO, history envelope alias and top-level `message` injection. Both successful latest and history branches set a top-level message; latest is a run DTO plus that message, not raw stored `GateRunResult` (`crates/jit/src/dispatch/gate.rs:194`). |
| `contrib/gates/ai-review-ancestry.py:19` | **Affected executable parser.** `run_commit` invokes keyed latest JSON, reads root `key/status/started_at/exit_code/commit` (`contrib/gates/ai-review-ancestry.py:27`). `ai-review.sh` invokes this enrichment at `contrib/gates/ai-review.sh:100`; stub run fixtures assume the bare object (`contrib/gates/test-ai-review.py:121`, `contrib/gates/test-ai-review.py:129`, `contrib/gates/test-ai-review.py:139`). |
| `crates/jit/tests/cli_gate/gate_key_flag_test.rs:186`, `crates/jit/tests/cli_gate/gate_key_flag_test.rs:243`, `crates/jit/tests/cli_gate/gate_key_flag_test.rs:282` | Root keyed-run comparison and explicit rejection of no-key status in human/JSON forms. Positional/flag acceptance and dual-key rejection remain distinct properties (`crates/jit/tests/cli_gate/gate_key_flag_test.rs:151`, `crates/jit/tests/cli_gate/gate_key_flag_test.rs:171`, `crates/jit/tests/cli_gate/gate_key_flag_test.rs:229`). |
| `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:21`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:39`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:75` | Latest human output and root `run_id`/`started_at` parsers for reused and attested runs. History consumers start at `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:97`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:128`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:153`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:175`. Flat JSON and conflicting views have separate contracts (`crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:313`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:339`, `crates/jit/tests/cli_gate/gate_status_history_flat_test.rs:359`). |
| `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:25`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:98`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:116`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:308`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:335`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:405`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:465`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:487` | Latest never-run, human result, non-mutation, root JSON fields, environment report and full report text. Failure remediation also names status/history (`crates/jit/tests/cli_gate/gate_cli_integration_test.rs:204`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:232`). |
| `crates/jit/tests/cli_gate/gate_findings_test.rs:42`, `crates/jit/tests/cli_gate/gate_findings_test.rs:82`, `crates/jit/tests/cli_gate/gate_findings_test.rs:183` | Latest root findings/report parsers. History and explicit findings views are separate consumers (`crates/jit/tests/cli_gate/gate_findings_test.rs:106`, `crates/jit/tests/cli_gate/gate_findings_test.rs:131`, `crates/jit/tests/cli_gate/gate_findings_test.rs:159`, `crates/jit/tests/cli_gate/gate_findings_test.rs:207`, `crates/jit/tests/cli_gate/gate_findings_test.rs:221`, `crates/jit/tests/cli_gate/gate_findings_test.rs:269`). |
| `crates/jit/tests/cli_gate/gate_evaluate_exit_code_test.rs:115`, `crates/jit/tests/cli_gate/nested_checker_recovery_test.rs:69`, `crates/jit/tests/cli_gate/bracket_coverage_gate_run_test.rs:174`, `crates/jit/tests/cli_gate/bracket_coverage_gate_run_test.rs:230`, `crates/jit/tests/cli_item_validate/validate_checker_parity_tests.rs:61` | Additional latest root status/findings consumers. |
| `crates/jit/tests/fast_issue/short_hash_tests.rs:73`, `crates/jit/tests/fast_issue/short_hash_tests.rs:338`, `crates/jit/tests/cli_gate/gate_modification_cli_tests.rs:454`, `crates/jit/tests/cli_repo_workflow/first_guess_residuals_test.rs:27`, `crates/jit/tests/cli_repo_workflow/lease_enforcement_tests.rs:89` | Retained identifier, gate-token, transposed-argument and read classification consumers. |
| `crates/jit/tests/cli_issue/list_envelope_tests.rs:68`, `crates/jit/tests/cli_repo_workflow/external_data_root_tests.rs:57`, `crates/jit/tests/cli_repo_workflow/external_data_root_tests.rs:101`, `crates/jit/tests/cli_gate/gate_evaluation_durability_test.rs:126`, `crates/jit/tests/cli_issue/failure_lever_registry.toml:180` | History envelope consumers and history failure probe. |
| `crates/jit/tests/fixtures/steering/bracket-plan-rejected/scenario.toml:41` | Keyed latest JSON fixture checks exit 0 and `failed` text; it does not parse the bare root. |
| `.agents/skills/jit-execution-lead/references/lead-review-protocol.md:11`, `.agents/skills/jit-execution-lead/references/rework-prompt-template.md:15` | Retained history consumers: every failed run, each result's findings. |
| `dev/unowned/studies/multi-agent-parallelism-analysis.md:229`, `dev/unowned/studies/multi-agent-parallelism-analysis.md:330` | Retained study examples state the history envelope and parse `.results[].run_id`. |
| `AGENTS.md:75`, `CLAUDE.md:75`, `README.md:158` | Retained history guidance and keyed latest examples; no bare-run JSON parser. |
| `docs/reference/cli-commands.md:1267`, `docs/reference/cli-commands.md:1317`, `docs/reference/cli-commands.md:1321`, `docs/reference/cli-commands.md:1427`, `docs/reference/cli-commands.md:2623` | Reference for key requirement, view JSON, absent-run payload, per-run provenance and list-envelope mapping. |
| `docs/how-to/custom-gates.md:234`, `docs/how-to/custom-gates.md:402`, `docs/how-to/custom-gates.md:429`, `docs/how-to/custom-gates.md:501`, `docs/how-to/custom-gates.md:509` | Provenance, timeout, findings and all-run jq examples. The jq reads `.results[]`, already the history envelope. |
| `docs/concepts/core-model.md:645`, `docs/reference/storage-records.md:144`, `docs/reference/storage-format.md:490`, `docs/reference/cli-command-grammar.md:175` | Retained history, explicit findings and inspection semantics. |
| `crates/jit/src/commands/gate.rs:14`, `crates/jit/src/errors.rs:879`, `crates/jit/src/output/failure.rs:1495`, `crates/jit/tests/cli_issue/error_json_tests.rs:249` | Error/remediation producers and their tests name keyed latest/history forms. |
| `crates/server/src/routes.rs:1002`, `crates/server/src/routes.rs:1020`, `web/src/api/client.ts:90`, `web/src/types/models.ts:34`, `web/src/components/Issue/IssueDetail.tsx:172` | HTTP array/detail and shared record consumers; no CLI envelope or no-key dependency. HTTP tests also use the library named-run getter (`crates/server/src/routes.rs:1324`, `crates/server/src/routes.rs:1614`). |

### Issue show multi-id and issue status single-id JSON

| Consumer | Dependency |
|---|---|
| `crates/jit/src/cli.rs:682`, `crates/jit/src/cli.rs:690`, `crates/jit/src/cli.rs:726` | Multi-id `show` grammar/help and single-versus-many status JSON promise. |
| `crates/jit/src/dispatch/issue.rs:37`, `crates/jit/src/dispatch/issue.rs:179`, `crates/jit/src/output/issue.rs:22`, `crates/jit/src/output/issue.rs:121`, `crates/jit/src/output.rs:1075` | Cardinality selection, output enums and list aliases. Projection reads a single response (`crates/jit/src/dispatch/issue.rs:80`); it is not an envelope projection. |
| `crates/jit/tests/cli_issue/issue_show_projection_test.rs:88`, `crates/jit/tests/cli_issue/issue_show_projection_test.rs:172`, `crates/jit/tests/cli_issue/list_envelope_tests.rs:66`, `crates/jit/tests/cli_issue/issue_read_failure_tests.rs:68` | All located multi-id `show` executable consumers: successful envelope, multi-id projection error, envelope matrix, and failed multi-id load context. Single-id projection is retained (`crates/jit/tests/cli_issue/issue_show_projection_test.rs:11`, `crates/jit/tests/cli_issue/issue_show_projection_test.rs:66`). |
| `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:82`, `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:128`, `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:194`, `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:247` | Single-id status root fields and unmet-dependency parsers. Multi-id order/envelope and failure behavior are retained consumers (`crates/jit/tests/cli_issue/issue_status_projection_tests.rs:146`, `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:436`, `crates/jit/tests/cli_issue/issue_status_projection_tests.rs:461`). |
| `crates/jit/tests/cli_issue/gate_field_contract_test.rs:75`, `crates/jit/tests/cli_gate/gate_evaluation_durability_test.rs:112`, `crates/jit/tests/cli_repo_workflow/history_isolation_tests.rs:89` | Additional single-id status `.gates` root parsers. |
| `crates/jit/src/dispatch/issue.rs:648`, `crates/jit/src/dispatch/issue.rs:663` | Dispatch readiness test constructs a single-id status command and parses root `.gates[0].status`. |
| `crates/jit/tests/cli_issue/command_exit_code_projection_tests.rs:436`, `crates/jit/tests/cli_gate/gate_cli_integration_test.rs:564`, `crates/jit/tests/fast_issue/short_hash_tests.rs:57`, `crates/jit/tests/cli_issue/failure_lever_registry.toml:220`, `crates/jit/tests/cli_repo_workflow/lease_enforcement_tests.rs:96` | Retained single-id status exit, history isolation, prefix, missing-id and read classification consumers; not all parse a successful root. |
| `crates/jit/tests/cli_issue/list_envelope_tests.rs:67`, `crates/jit/tests/cli_repo_workflow/profile_acceptance_tests.rs:695` | Retained multi-id status envelope consumers. |
| `docs/reference/cli-commands.md:964`, `docs/reference/cli-commands.md:982`, `docs/reference/cli-commands.md:1040`, `docs/reference/cli-commands.md:1058`, `docs/reference/cli-commands.md:2616`, `docs/reference/cli-command-grammar.md:67`, `docs/reference/cli-command-grammar.md:204` | Multi-id `show` prose/examples and cardinality-dependent envelope documentation. |
| `docs/how-to/software-development.md:579` | **Affected runnable documentation:** single-id status redirects JSON to a file, then reads root `.gates[]` at `docs/how-to/software-development.md:587`. |
| `README.md:74`, `README.md:176`, `AGENTS.md:75`, `CLAUDE.md:75`, `.agents/skills/jit-execution-lead/references/lead-review-protocol.md:7`, `scripts/doc-review-prompt.md:29` | Retained multi-id or single-id status guidance; no successful JSON-root parser. Other inspection-only prompts allow both reads (`contrib/gates/code-review-prompt.md:7`, `scripts/holistic-review-prompt.md:7`). |
| `.agents/skills/jit-project-lead/scripts/standards-fix.sh:432`, `.agents/skills/jit-project-lead/scripts/standards-fix.sh:456`, `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh:62`, `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh:122`, `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh:219`, `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh:256`, `.agents/skills/jit-project-lead/scripts/test-standards-fix.sh:288`, `scripts/test-label-hierarchy-walkthrough.sh:108` | Retained one-id `show`/projection callers, not consumers of multi-id `show`. |
| `profiles/jit-dogfood/assets/regions/agents-jit-guidance.md:13`, `AGENTS.md:172`, `CLAUDE.md:172` | Profile source and projected guidance select work with `issue status`; no JSON shape promise. |
| `crates/server/src/routes.rs:268`, `crates/server/src/routes.rs:340`, `web/src/api/client.ts:21`, `web/src/components/Issue/IssueDetail.tsx:202` | Independent HTTP issue object; no CLI cardinality dependence. Server document parity test uses library `show_response`, not CLI serialization (`crates/server/src/routes.rs:3073`). |

### Dependency add reduction flag and rejection

| Consumer | Dependency |
|---|---|
| `crates/jit/src/cli.rs:961`, `crates/jit/src/dispatch/dep.rs:15`, `crates/jit/src/dispatch/dep.rs:74` | Flag declaration, policy selection, handler registration. |
| `crates/jit/src/commands/mod.rs:2399`, `crates/jit/src/commands/dependency.rs:68`, `crates/jit/src/commands/dependency.rs:160`, `crates/jit/src/commands/dependency.rs:545` | Library policy enum, requested/resolved batch entry points, rejection branch. |
| `crates/jit/src/errors.rs:510`, `crates/jit/src/errors.rs:528`, `crates/jit/src/output/failure.rs:373`, `crates/jit/src/output/failure.rs:951` | Typed redundancy error, obsolete flag remedy, failure classification and classification fixture. |
| `crates/jit/src/output/dep.rs:29`, `crates/jit/src/output/dep.rs:36`, `crates/jit/src/output/dep.rs:94` | Response, human renderer and renderer fixture expose added/existing/skipped; none exposes reduced pairs. |
| `crates/jit/src/commands/template.rs:1148`, `crates/jit/src/commands/graph.rs:367`, `crates/jit/src/test_utils.rs:44` | Template expansion, rustdoc example and shared test helper use library Reduce policy. The template directly shares `derive_dependency_edits`; no CLI flag invocation is involved. |
| `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:11`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:39`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:63`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:94`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:208` | Rejection text/JSON, flag success, mixed valid/redundant atomic rejection, cycle/redundancy aggregation. Resolution-only tests are distinct (`crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:149`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:263`, `crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:312`). |
| `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs:87`, `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs:130`, `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs:162`, `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs:203`, `crates/jit/tests/fast_issue/transitive_reduction_validation_tests.rs:240` | Harness rejection, implied rejection, reduction and nonredundant acceptance. |
| `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:34`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:80`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:125`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:160`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:203`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:252`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:272`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:330`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:368`, `crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:406` | Policy-aware atomicity, rejection attribution, unrelated-redundancy boundary, implied skip and shadow removal consumers. |
| `crates/jit/tests/fast_issue/bulk_operations_tests.rs:266`, `crates/jit/tests/fast_issue/bulk_operations_tests.rs:296`, `crates/jit/tests/fast_issue/bulk_operations_tests.rs:317`, `crates/jit/tests/fast_issue/bulk_operations_tests.rs:361`, `crates/jit/tests/fast_issue/bulk_operations_tests.rs:417`, `crates/jit/src/commands/dependency.rs:760` | Additional library Reduce callers, including lease enforcement. |
| `crates/jit/tests/cli_repo_workflow/profile_acceptance_tests.rs:638`, `crates/jit/tests/cli_repo_workflow/integration_schema.rs:30` | Executable flag caller in bracket acceptance and derived response-schema consumer. |
| `.agents/skills/jit-planning-lead/references/bracket-spine.md:9`, `.agents/skills/jit-planning-lead/references/breakdown.md:75`, `.jit/reference/content-standards.md:172` | Agent-facing instructions teach the flag and default rejection. The manifest validator's own redundancy rejection is a different contract (`.agents/skills/jit-planning-lead/scripts/breakdown_manifest.py:109`, `.agents/skills/jit-planning-lead/evals/test-manifest-tool.sh:86`). |
| `README.md:78`, `README.md:134`, `docs/reference/cli-commands.md:1575`, `docs/reference/cli-commands.md:1590`, `docs/reference/cli-commands.md:1606` | Flag syntax, default rejection and reducing examples. |
| `docs/concepts/guarantees.md:54`, `docs/concepts/core-model.md:459`, `docs/concepts/planning-bracket.md:92`, `docs/concepts/planning-bracket.md:124`, `docs/concepts/planning-bracket.md:140`, `docs/how-to/adopt-planning-bracket.md:393`, `docs/how-to/dependency-management.md:561`, `docs/how-to/dependency-management.md:573` | Explanations and examples tie reduction to explicit opt-in. |
| `scripts/agent-init-demo-project.sh:113`, `scripts/agent-init-demo-project.sh:156`, `scripts/agent-init-demo-project.sh:219`, `scripts/agent-init-demo-project.sh:275`, `scripts/agent-init-demo-project.sh:329`, `scripts/test-label-hierarchy-walkthrough.sh:65`, `.agents/skills/jit-project-lead/evals/setup-test-repo.sh:77` | Retained normal `dep add` consumers; no flag or rejection parser. No gate-checker script under `contrib/` invokes `dep add`; review prompts discuss manifest graph review instead (`contrib/gates/plan-review-prompt.md:46`, `contrib/gates/breakdown-review-prompt.md:61`). |
| `crates/server/src/routes.rs:218`, `crates/server/src/routes.rs:1863` | Server routes expose reads; its graph setup uses shared `add_reducing_edge` only in tests. Web's client exposes issue and gate reads (`web/src/api/client.ts:21`, `web/src/api/client.ts:90`), not the CLI reduction flag. |

### Item-address error text

| Consumer | Dependency |
|---|---|
| `crates/jit/src/commands/item.rs:375`, `crates/jit/src/commands/item.rs:457`, `crates/jit/src/commands/item.rs:463`, `crates/jit/src/commands/item.rs:491`, `crates/jit/src/commands/item.rs:513` | Error/context producers. Pure grammar reasons are produced separately (`crates/jit/src/domain/item.rs:355`, `crates/jit/src/domain/item.rs:375`); these have no storage access. |
| `crates/jit/src/dispatch/item.rs:1`, `crates/jit/src/dispatch/issue.rs:62` | Item read dispatch and the single-id `issue show` item-address shortcut share `ItemOps::show_item`; no second resolver. |
| `crates/jit/src/commands/item.rs:784`, `crates/jit/src/commands/item.rs:1258`, `crates/jit/src/commands/item.rs:1743`, `crates/jit/src/commands/item.rs:1785`, `crates/jit/tests/cli_item_validate/item_cli_tests.rs:417` | Current error substring assertions, including no spurious issue-scope error for project lookups. |
| `crates/jit/tests/cli_issue/failure_lever_registry.toml:297` | Exact bare-input error text is pinned by the negative-lever registry. |
| `crates/jit/tests/cli_item_validate/item_cli_tests.rs:267`, `crates/jit/tests/cli_issue/issue_read_failure_tests.rs:56` | Shared item failure and `issue show` failure-envelope/code consumers; no exact wording dependency. |
| `docs/reference/item-addresses.md:68`, `docs/reference/item-addresses.md:137`, `docs/reference/item-addresses.md:165`, `docs/reference/cli-command-grammar.md:95` | Reserved-segment error, multi-kind ambiguity example, error table and accepted grammar. Address instructions in `AGENTS.md:54` and `CLAUDE.md:54` already use explicit kinds and issue sugar; no error-text parser. |

No live shell/Python consumer of the three exact item error strings was found.
The located exact-text contract is the failure registry above; the other
consumers assert substrings or error classification. No HTTP item route or web
item-error parser appears in the route/client surfaces (`crates/server/src/routes.rs:196`,
`web/src/api/client.ts:15`).

### Schema export and cross-contract checks

`--schema` is computed from Clap and registered response types; there is no
separate checked-in command-schema snapshot to amend. Argument/flag extraction
is `crates/jit/src/schema.rs:295`; output lookup delegates to dispatch at
`crates/jit/src/schema.rs:419`. Relevant registrations are
`crates/jit/src/dispatch/gate.rs:234`, `crates/jit/src/dispatch/issue.rs:562`,
`crates/jit/src/dispatch/issue.rs:571`, `crates/jit/src/dispatch/dep.rs:74`.
Changing an untagged output variant changes the generated success schema
(`crates/jit/src/output/gate.rs:194`, `crates/jit/src/output/issue.rs:20`).

Schema consumers include projected gate-field checks
(`crates/jit/src/schema.rs:1409`, `crates/jit/src/schema.rs:1524`), the
schema-discovered runtime envelope matrix
(`crates/jit/tests/cli_issue/list_envelope_tests.rs:1`), command output/schema
help coverage (`crates/jit/tests/cli_repo_workflow/help_cross_reference_tests.rs:185`),
and schema integration tests
(`crates/jit/tests/cli_repo_workflow/integration_schema.rs:30`,
`crates/jit/tests/cli_repo_workflow/integration_schema.rs:44`). Release smoke
validation exports `schema.json` and checks its major sections
(`.github/workflows/release-artifacts.yml:269`). Root instruction guidance points
agents at that export (`AGENTS.md:71`, `CLAUDE.md:71`).

## 5. Primitives

| Asserted property | Existing operation | Delivers it? |
|---|---|---|
| One envelope for latest and history | `GateRunHistoryResponse`, a `ListEnvelope<ResultsKey, GateRunSummary>` alias | **Representation exists; both-view wiring does not.** Count derives from collection length (`crates/jit/src/output.rs:1500`, `crates/jit/src/domain/list_envelope.rs:60`, `crates/jit/src/domain/list_envelope.rs:76`). Latest selects a different variant (`crates/jit/src/output/gate.rs:197`). `JsonOutput` independently adds `message` to either object (`crates/jit/src/output.rs:383`), so choosing the envelope alone does not yield the exact two-key REQ-03 object. |
| Latest per gate derived from history | `GateOps::list_gate_runs` | **No, for current latest semantics.** It provides newest-first records, optionally by key (`crates/jit/src/commands/gate.rs:422`), without gate-state run pointers or required-gate membership. Taking first per key cannot reproduce publication order or distinguish history-without-state (`crates/jit/src/commands/gate_check.rs:4752`, `crates/jit/src/commands/gate_check.rs:4945`). |
| Latest published runs on an issue | `get_last_gate_run`, `projected_gate_run`, `get_last_gate_runs_for_issue`, `LatestGateRuns` | **Yes, with selection limits.** The shared named-run projection loads the authoritative pointer and distinguishes recorded/absent/none (`crates/jit/src/commands/gate_check.rs:1834`). Bulk lookup also reports `absent` and `not_run` (`crates/jit/src/commands/gate_check.rs:1822`). Its gate set is registered required gates plus remaining state keys: it includes state-only gates and omits unregistered required gates without state (`crates/jit/src/commands/gate_check.rs:1985`). It is not exactly REQ-02's required-gate set. |
| Implied-edge detection | Pure `dependency_add_effects`, through `IssueView::dependency_add_effects` | **Yes.** `DependencyAddEffect` separates requested-edge reachability from shadowed existing edges (`crates/jit/src/graph/mod.rs:130`); the computation includes existing reachability and paths through sibling requested targets (`crates/jit/src/graph/mod.rs:164`, `crates/jit/src/graph/mod.rs:189`). Commands already turn implied effects into `skipped` results under Reduce (`crates/jit/src/commands/dependency.rs:558`). |
| Reduced-edge reporting | `derive_dependency_edits`, `drop_shadowed_dependencies`, `DependenciesAddResult` | **Removal/evidence yes; caller report no.** Shadow pairs are computed once and grouped by source (`crates/jit/src/commands/dependency.rs:566`); other-source removals generate `DependencyReduced` events (`crates/jit/src/commands/dependency.rs:597`, `crates/jit/src/commands/dependency.rs:644`). Same-source removals instead filter the changed source before its ordinary dependency-add event (`crates/jit/src/commands/dependency.rs:588`, `crates/jit/src/commands/dependency.rs:475`). The returned result loses all removed pairs (`crates/jit/src/commands/dependency.rs:49`). |
| Resolver access to declared issue/project items | `ItemOps::capture`, `issue_item_kinds`, `project_items`, domain `index_items` | **Yes at the command boundary.** Capture has declarations and declared project sources (`crates/jit/src/commands/item.rs:83`); issue lookup already loads and indexes the addressed issue (`crates/jit/src/commands/item.rs:379`). Project indexing supports both markdown-first and registry-first sources (`crates/jit/src/commands/item.rs:266`). Items carry derived `qualified_id` (`crates/jit/src/domain/item.rs:1055`) minted by `qualified_id` (`crates/jit/src/domain/item.rs:971`). The static classifier currently receives declarations only and fails before enumeration (`crates/jit/src/commands/item.rs:448`, `crates/jit/src/commands/item.rs:341`); no suggestion computation exists yet. |

An issue with no declared/indexable items has no replacement item address to
name; indexing can itself fail (`crates/jit/src/commands/item.rs:390`). A matching
self-id can belong to multiple kinds; existing resolution reports ambiguity
rather than selecting one (`crates/jit/src/commands/item.rs:419`). The available
primitive is actual indexed items, not a guarantee that every malformed input
has one unique repair.

## 6. Architecture fit

`CLAUDE.md:26` assigns parsing, dispatch and rendering to CLI/output, orchestration
to commands, and pure rules to domain/graph; storage owns persistence
(`CLAUDE.md:30`, `CLAUDE.md:31`, `CLAUDE.md:32`, `CLAUDE.md:33`). The matching
repository invariant is `@/inv/architecture-dependency-direction`
(`AGENTS.md:154`).

| Surface | Reusable construct and boundary |
|---|---|
| Item diagnostics | `ItemOps` already owns capture, source selection, issue resolution and indexing (`crates/jit/src/commands/item.rs:83`, `crates/jit/src/commands/item.rs:338`). Domain grammar/indexers and `qualified_id` are the existing address computation (`crates/jit/src/domain/item.rs:311`, `crates/jit/src/domain/item.rs:971`, `crates/jit/src/domain/item.rs:1164`). Those pure functions cannot enumerate storage. Error advice can consume indexed `qualified_id` values; a second guessed-address resolver is not an existing primitive. |
| Gate views | Command operations distinguish chronological history from named published runs (`crates/jit/src/commands/gate.rs:422`, `crates/jit/src/commands/gate_check.rs:1834`). `GateRunSummary::full` is already the shared run-to-output mapping (`crates/jit/src/output.rs:1464`); `GateRunHistoryResponse` is already the list representation (`crates/jit/src/output.rs:1500`). View/key selection and the top-level message remain dispatch/output concerns (`crates/jit/src/dispatch/gate.rs:110`, `crates/jit/src/output.rs:383`). |
| Issue views | `IssueOps::issue_status_response` supplies reusable status data; id-count wrapping is outside it (`crates/jit/src/commands/issue.rs:644`, `crates/jit/src/dispatch/issue.rs:197`). `FieldProjection` consumes the serialized single show response at dispatch (`crates/jit/src/dispatch/issue.rs:80`). Clap owns the id cardinality (`crates/jit/src/cli.rs:690`). |
| Dependency changes | Pure graph effects own cycle/reachability/shadow attribution (`crates/jit/src/graph/mod.rs:142`, `crates/jit/src/graph/mod.rs:217`); `IssueView` supplies indexed adjacency (`crates/jit/src/domain/queries.rs:492`). `derive_dependency_edits` is shared with template application (`crates/jit/src/commands/template.rs:1148`). Captured publication owns the atomic mutation, events and derived readiness (`crates/jit/src/commands/dependency.rs:209`, `crates/jit/src/commands/dependency.rs:462`). CLI formatting belongs to `DependencyAddResponse::render_human` (`crates/jit/src/output/dep.rs:36`). |
| Server/web | HTTP owns its array/object wrappers and shares run DTOs (`crates/server/src/routes.rs:1006`, `crates/server/src/routes.rs:1023`). Web expects those wrappers (`web/src/api/client.ts:90`, `web/src/api/client.ts:98`). CLI wrapper unification does not require changing the record DTO or HTTP routes. |

The assertion that latest is merely a view of chronological history is not an
established architectural fact. Besides its semantic mismatch, enumerating
history for latest would replace per-key reads with history-dependent work
(`crates/jit/src/commands/gate_check.rs:1839`,
`crates/jit/src/commands/gate.rs:428`), conflicting with
`@/inv/history-independent-cost` (`.jit/invariants.toml:134`).

## 7. Invariants

No design or implementation is produced by this study, so preservation by a
future design cannot yet be verified. The table states current evidence and the
boundary on any preservation verdict, not implementation tasks.

Canonical sources: `@/inv/dag-acyclic` (`.jit/invariants.toml:31`),
`@/inv/one-computation` (`.jit/invariants.toml:140`),
`@/inv/semantic-test-assertions` (`.jit/invariants.toml:67`),
`@/inv/orthogonal-tests` (`.jit/invariants.toml:103`), and
`@/inv/single-source-prose` (`.jit/invariants.toml:128`).

| Protected layer/change | Preservation finding |
|---|---|
| Domain/graph: dependency effects | **DAG: supported by existing primitive.** `dependency_add_order` performs the cycle check before an effect is returned (`crates/jit/src/graph/mod.rs:189`, `crates/jit/src/graph/mod.rs:226`). Command rejection aggregation precedes any mutation intents (`crates/jit/src/commands/dependency.rs:572`). **One computation: supported** by one effects function reached through `IssueView`, with template and CLI sharing `derive_dependency_edits` (`crates/jit/src/domain/queries.rs:500`, `crates/jit/src/commands/template.rs:1148`). Removing a CLI opt-in does not itself justify bypassing those checks. |
| Commands/storage: adding and reducing edges | **DAG and one computation: supported if the existing derivation/publication boundary remains authoritative.** One capture supplies the effects, readiness and intents, finalized/applied together (`crates/jit/src/commands/dependency.rs:209`, `crates/jit/src/commands/dependency.rs:239`, `crates/jit/src/commands/dependency.rs:250`). Removed pairs are already present in that derivation; reconstructing them from an event-log scan would add a second computation (`crates/jit/src/commands/dependency.rs:566`). |
| Commands/domain: item-error advice | **DAG: unaffected by this read path** (`crates/jit/src/commands/item.rs:338`). **One computation: existing access supports preservation**, because candidates already come from the declared issue/project indexers and carry canonical addresses (`crates/jit/src/commands/item.rs:303`, `crates/jit/src/commands/item.rs:390`, `crates/jit/src/domain/item.rs:1064`). A prefix rewrite alone cannot establish that a proposed address resolves; multiple kinds can share a self-id (`crates/jit/src/commands/item.rs:419`). |
| Commands/dispatch/output: gate and issue views | **DAG: unaffected by inspection** (`crates/jit/src/dispatch/gate.rs:148`, `crates/jit/src/dispatch/issue.rs:184`). **One computation: existing DTO/envelope reuse supports preservation** (`crates/jit/src/output.rs:1464`, `crates/jit/src/output.rs:1500`). Replacing state-named latest with first history record does not preserve current semantics, as the publication-order and no-state tests show (`crates/jit/src/commands/gate_check.rs:4752`, `crates/jit/src/commands/gate_check.rs:4945`). |
| Tests: graph properties and command workflows | **Semantic assertions/orthogonality: existing ownership is identifiable.** Graph effect attribution has one reference-model/property check (`crates/jit/src/graph/mod.rs:1097`, `crates/jit/src/graph/mod.rs:1171`). Atomic batch workflows are harness properties (`crates/jit/tests/fast_issue/dep_add_atomic_tests.rs:316`); CLI parsing/serialization is a separate boundary (`crates/jit/tests/cli_query_graph/dep_add_redundancy_cli_tests.rs:63`). A future verdict cannot rely on repeating the graph matrix at CLI/server layers. |
| Tests: response shapes and error advice | **Semantic assertions/orthogonality: use the existing contract owners when judging coverage.** The schema-driven envelope suite owns `count == collection.len()` (`crates/jit/tests/cli_issue/list_envelope_tests.rs:1`); projection, id-count selection and unknown-field behavior are CLI properties (`crates/jit/tests/cli_issue/issue_show_projection_test.rs:66`, `crates/jit/tests/cli_issue/issue_show_projection_test.rs:88`, `crates/jit/tests/cli_issue/issue_show_projection_test.rs:123`). Exact item-error wording is already pinned once in the lever registry (`crates/jit/tests/cli_issue/failure_lever_registry.toml:297`); arbitrary message inventories elsewhere would not prove that suggested addresses resolve. |
| Prose/schema/agent instructions | **Single-source prose: supported by derived schema and declared projection authorities.** `--schema` reads Clap and dispatch response types (`crates/jit/src/schema.rs:203`, `crates/jit/src/schema.rs:419`). Invariant prose is registry-first (`.jit/config.toml:126`); `AGENTS.md` invariant and charter regions are projections (`.jit/config.toml:204`, `.jit/config.toml:222`). Their authorities are `.jit/invariants.toml` and `dev/vision/9db27a3a-charter.md`, not the generated regions. Current live manual examples still teach the removed forms (section 4; `docs/reference/cli-commands.md:982`, `.jit/reference/content-standards.md:172`), so REQ-06 is open. |

Two specification boundaries remain for the owner: whether “latest” retains the
state-named published run, and how a list **of run records** represents a required
gate that never ran or whose record is absent. Those states have explicit
current representations (`crates/jit/src/commands/gate_check.rs:1822`,
`crates/jit/src/output/gate.rs:147`, `crates/jit/src/output/gate.rs:169`); the
criteria do not specify their replacement. The missing reduced-pair response is
an implementation gap, not an existing reporting primitive
(`crates/jit/src/output/dep.rs:29`).
