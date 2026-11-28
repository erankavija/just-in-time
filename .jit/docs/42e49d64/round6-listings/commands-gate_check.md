# crates/jit/src/commands/gate_check.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited gate_check.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-gate-check/crates/jit/src/commands/gate_check.rs`). Part A uses the pre-edit line numbers. Homes use final line numbers under `crates/jit/src`, with `gate_check.rs` relative to `commands/`. Five rows marked `keep` had sentence text removed, as recorded in the edit log.

The non-comment bytes match `c99fc88ee`, both JIT evidence IDs remain, and `git diff --check` passed. Builds and tests were deferred to the lead as requested.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! Gate checking and execution operations | keep | orientation | |
| 20 | /// Where an evaluation is allowed to obtain its verdict. | delete | restates | restates |
| 23 | /// Take the verdict of a prior run of this gate whose declared inputs | delete | duplicate | gate_check.rs:1285 |
| 24 | /// digest to the same value, executing the checker only when no such run | delete | duplicate | gate_check.rs:1285 |
| 25 | /// exists. A gate declaring no inputs has nothing to match, so it executes. | delete | duplicate | gate_check.rs:1520 |
| 27 | /// Execute the checker, whatever any prior run recorded. | keep | contract | |
| 31 | /// Build the record for a verdict taken from `source` rather than derived by | delete | restates | restates |
| 32 | /// executing a checker. | delete | restates | restates |
| 33 | /// | delete | restates | restates |
| 34 | /// The verdict, the command behind it, and the checker's structured findings | keep | contract | |
| 35 | /// come from the run that produced them; the timing is this record's own, and | keep | contract | |
| 36 | /// no exit code is claimed, because no process ran here. The raw report text | keep | contract | |
| 37 | /// stays at the source run, which [`crate::domain::GateVerdictOrigin::Reused`] | keep | contract | |
| 38 | /// than being copied into every record that carries the verdict. | keep | contract | |
| 83 | /// The configuration assembled from `image`. | delete | duplicate | gate_check.rs:466 |
| 89 | /// The issue's documents as the evidence capture resolved them from `image`. | delete | duplicate | gate_check.rs:841 |
| 92 | /// The validation reports of `image` its built-in checkers share. | delete | duplicate | gate_check.rs:86 |
| 96 | /// What a batch of built-in checkers judges, each computed on first use and | keep | invariant | |
| 97 | /// shared by every checker run in the batch: the report of the batch's | keep | invariant | |
| 98 | /// captured image under its configuration, which each checker selects its | keep | invariant | |
| 99 | /// findings from, and the whole-repository judgement of that image with | keep | invariant | |
| 100 | /// `history`, the event log read in the session that captured it, taken once | keep | invariant | |
| 101 | /// per batch. Gate-recency rules in either evaluate at the time of its first | keep | invariant | |
| 102 | /// use. Both read `records`, the issue records the batch's image decoded once, | keep | invariant | |
| 103 | /// when the caller holds them, and otherwise decode the image's own. | keep | invariant | |
| 107 | /// The subjects selected by the batch's scoped checkers, whose document | keep | contract | |
| 108 | /// references and named latest runs they judge. | keep | contract | |
| 112 | /// The registry the caller resolved from the image, when it did. | delete | duplicate | validation/repository.rs:94 |
| 114 | /// The image's index and gate registry, read by both validations. | delete | duplicate | validation/repository.rs:84 |
| 122 | /// A built-in checker's findings and whether they fail its gate. | keep | contract | |
| 125 | /// The document-link findings of the issues a validation judges, read through | keep | contract | |
| 126 | /// the executor that runs the checker. | keep | contract | |
| 141 | /// The [`ReportInputs`](crate::validation::ReportInputs) of `issues`' | delete | duplicate | validation/repository.rs:209 |
| 142 | /// captured evidence and document links beside `history`, gate run records | delete | duplicate | validation/repository.rs:216 |
| 143 | /// judged under `residence`; whole-repository judgement (with `history`) | delete | duplicate | commands/validate.rs:1362 |
| 144 | /// also judges the image's gate presets. | delete | duplicate | validation/repository.rs:221 |
| 183 | /// Reports over a batch's image, whose issue records are `records`, and | delete | duplicate | gate_check.rs:86 |
| 184 | /// whose whole-repository judgement reads `history`. | delete | duplicate | gate_check.rs:86 |
| 298 | /// What evaluating a set of gates on one issue read from a captured image: | keep | invariant | |
| 299 | /// the gate definitions, the identity of each of the issue's inputs and its | keep | invariant | |
| 300 | /// pinned documents, and the repository-wide evidence a broad checker judges. | keep | invariant | |
| 309 | /// Every captured entry, pinned document and directory listing of one image: | keep | invariant | |
| 310 | /// the evidence a broad checker judges beyond its issue's own, captured once | keep | invariant | |
| 311 | /// and shared by every gate evidence taken from that image. | keep | invariant | |
| 343 | /// Whether `image` holds `inputs` and `pinned` unchanged, compared over the | keep | contract | |
| 344 | /// entries and pinned documents its capture spec requests. | keep | contract | |
| 369 | /// One image against which a session compares gate evidence, comparing each | keep | invariant | |
| 370 | /// shared [`RepositoryEvidence`] once. | keep | invariant | |
| 378 | /// A comparison against `image`, whose planned issues' documents discovery | delete | duplicate | gate_check.rs:422 |
| 379 | /// derived into `documents`. | delete | duplicate | gate_check.rs:422 |
| 395 | /// `issue`'s documents as discovery derived them from the image, if it did. | delete | duplicate | gate_check.rs:422 |
| 428 | /// Whether `comparison`'s image holds this evidence unchanged, compared | delete | duplicate | gate_check.rs:325 |
| 429 | /// over the entries and pinned documents its capture spec requests. | delete | duplicate | gate_check.rs:325 |
| 438 | /// [`GateEvidence`] with the prompt each automatic gate passes its checker, | delete | restates | restates |
| 439 | /// the issue's latest run of each gate a checker reads as history, and the | delete | duplicate | commands/mod.rs:2359 |
| 440 | /// documents resolved from the image for an exec checker. | delete | duplicate | gate_check.rs:841 |
| 448 | /// The document sets and validation subjects selected from a discovery image. | keep | invariant | |
| 449 | /// | keep | invariant | |
| 450 | /// A round on another image replaces the sets, so they are held only for the | keep | invariant | |
| 451 | /// image of the latest round, the one discovery returns. Each set belongs to | keep | invariant | |
| 452 | /// the issue it was derived for, as that issue stood. | keep | invariant | |
| 480 | /// `issue`'s document set derived from `image`, when discovery derived one. | delete | duplicate | gate_check.rs:422 |
| 493 | /// An evaluation's captured image with its configuration, the bound issue, the | keep | invariant | |
| 494 | /// gate registry and the required automated gate resolved from it. | keep | invariant | |
| 501 | /// The document inputs discovery selected from `image`. | delete | duplicate | gate_check.rs:422 |
| 503 | /// The issue records `image` holds, decoded once by the validation base a | delete | duplicate | commands/validate.rs:457 |
| 504 | /// built-in checker judges; `None` when no base was decoded. | delete | duplicate | gate_check.rs:92 |
| 579 | /// Add to `spec` what evaluating `gates` on `issue` reads from `image` beside | keep | contract | |
| 580 | /// its base: the dependency records a non-broad gate reads, an exec checker's | keep | contract | |
| 581 | /// documents and prompt file, the runs a history-consuming checker reads, and | keep | contract | |
| 582 | /// the history repository validation judges. `issues` holds the image's issues | keep | contract | |
| 583 | /// and `config` its configuration. The documents derived from `image` are | delete | restates | restates |
| 584 | /// recorded in `documents`. | delete | duplicate | gate_check.rs:422 |
| 667 | // Invalid selections are recorded by the checker as error runs. | keep | rationale | |
| 753 | /// Select and sanitize `gate_key`'s run among `runs`, which hold at most one | delete | restates | restates |
| 754 | /// latest run per gate, before it enters checker context. | delete | duplicate | commands/mod.rs:2359 |
| 755 | /// | delete | restates | restates |
| 756 | /// Stored results are never mutated. Structured findings replace verbose stdout | keep | contract | |
| 757 | /// a plain-text checker's run, which has no findings, keeps its stdout. Stderr | keep | contract | |
| 758 | /// always diagnostic noise and is removed from the context copy. | keep | contract | |
| 777 | /// Make `fresh` its gate's run in `history`, keeping one run per gate. | keep | invariant | |
| 783 | /// The run the verdict record of `(gate_key, digest)` names, captured with that | keep | contract | |
| 784 | /// record and nothing else. `Ok(None)` is a retryable conflict; the inner | keep | contract | |
| 785 | /// `None` means no record names a run reusable for that key. | keep | contract | |
| 837 | /// Read the run each required gate's state on `issue` names from `image`. | delete | duplicate | commands/mod.rs:2359 |
| 838 | /// | delete | restates | restates |
| 839 | /// A named record that is absent, or that does not record that gate's run on | keep | contract | |
| 840 | /// `issue`, contributes no result; its path is still an input. | keep | contract | |
| 874 | /// Capture the evidence evaluating `gates` on `issue` reads from `image`, | keep | contract | |
| 875 | /// whose configuration is `config`, refusing a prompt file over | keep | contract | |
| 876 | /// [`MAX_PROMPT_FILE_SIZE`]. | keep | contract | |
| 877 | /// | keep | contract | |
| 878 | /// An automatic exec checker contributes every document | keep | contract | |
| 879 | /// [`captured_issue_documents`](super::document::captured_issue_documents) | keep | contract | |
| 880 | /// discovers in `image`, or `documents`, the set discovery derived from it. | keep | contract | |
| 898 | /// [`captured_gate_evidence`] whose repository-wide part, when a gate is | delete | duplicate | gate_check.rs:291 |
| 899 | /// broad, is `repository`'s, captured from `image` on first use. | delete | duplicate | gate_check.rs:291 |
| 1028 | /// Remove the gate currently being evaluated from the issue's gate projections. | delete | restates | restates |
| 1029 | /// | delete | restates | restates |
| 1030 | /// Its recorded status necessarily predates the in-flight evaluation and is not | keep | rationale | |
| 1031 | /// current evidence. The gate definition identifies the active gate, while its | keep | rationale | |
| 1032 | /// compact prior result remains available through `run_history`. | keep | rationale | |
| 1063 | /// The gate findings `selection` admits from `report`, and whether they fail th | delete | duplicate | gate_check.rs:110 |
| 1064 | /// gate. | delete | duplicate | gate_check.rs:110 |
| 1065 | /// | delete | restates | restates |
| 1066 | /// A structural failure judging the repository wrong is a verdict, reported bes | keep | contract | |
| 1067 | /// the findings. A selection error, an unloadable rule set, and any other | keep | contract | |
| 1068 | /// structural failure are faults the checker cannot judge through, so they retu | keep | contract | |
| 1069 | /// `Err`. | keep | contract | |
| 1109 | /// The target named by the gated issue's single `<namespace>:<target-id>` label | keep | contract | |
| 1110 | /// a full id or unique prefix, as templates write short ids. A missing, repeate | keep | contract | |
| 1111 | /// or malformed target is a configuration fault. | keep | contract | |
| 1134 | /// The `error` run of a built-in checker that could not judge the repository, | keep | contract | |
| 1135 | /// distinct from a `failed` verdict on its content. | keep | contract | |
| 1176 | /// Refuse a foreign invoking checkout before resolving the checker directory. | keep | contract | |
| 1204 | /// The explicit on-disk repository layout, or `None` for a non-file-backed | keep | contract | |
| 1205 | /// store. | keep | contract | |
| 1206 | /// | keep | contract | |
| 1207 | /// Input digesting needs a real repository even when a memory-backed | keep | rationale | |
| 1208 | /// executor supplies an explicit checker directory. | keep | rationale | |
| 1218 | /// Capture the resolved issue and the inputs `gate_key` evaluates, with | delete | duplicate | gate_check.rs:549 |
| 1219 | /// the configuration, issue, gate registry and gate the capture resolved. | delete | duplicate | gate_check.rs:466 |
| 1220 | /// | delete | restates | restates |
| 1221 | /// The declarations come from the image's own declaration files; an | delete | duplicate | gate_check.rs:466 |
| 1222 | /// unloadable rules source is left for a checker that reads rules to judge. | delete | duplicate | gate_check.rs:1208 |
| 1257 | // A built-in checker records unloadable declarations as an error | keep | rationale | |
| 1258 | // run, so the evaluation plans past the failure and | keep | rationale | |
| 1259 | // `validation_declarations_with_config` reads its memoized outcome. | keep | rationale | |
| 1284 | // A record that does not decode ends the evaluation with its | keep | contract | |
| 1285 | // error: validation never judges this base. | keep | contract | |
| 1328 | /// Runs the configured native or `exec` checker for an automated gate, | keep | contract | |
| 1329 | /// updates the issue status, and returns the run result. When an `exec` | keep | contract | |
| 1330 | /// checker has `pass_context: true`, builds structured context (issue data, | keep | contract | |
| 1331 | /// gate definition, prompt, run history) and passes it to the checker | keep | contract | |
| 1332 | /// process via a temp file. | keep | contract | |
| 1333 | /// | keep | contract | |
| 1334 | /// The checker executes at most once per invocation. Its verdict is recorded ag | delete | duplicate | gate_check.rs:1299 |
| 1335 | /// image captured before the checker started; if the repository changes while i | delete | duplicate | gate_check.rs:1301 |
| 1336 | /// record reports that drift. | delete | duplicate | gate_check.rs:1302 |
| 1337 | /// | delete | restates | restates |
| 1338 | /// Equivalent to [`check_gate_with`](Self::check_gate_with) under | keep | contract | |
| 1339 | /// [`VerdictSource::ReuseUnchangedInputs`]: a gate declaring inputs whose | keep | contract | |
| 1340 | /// digest a prior run of that gate already recorded takes that run's | keep | contract | |
| 1341 | /// verdict instead of executing its checker again. | keep | contract | |
| 1350 | /// Check a single gate, choosing whether a recorded verdict may stand in | delete | restates | restates |
| 1351 | /// for executing the checker. | delete | restates | restates |
| 1352 | /// | delete | restates | restates |
| 1353 | /// See [`check_gate`](Self::check_gate) for what an evaluation does; | keep | contract | |
| 1354 | /// `source` governs only whether reuse is considered. | keep | contract | |
| 1355 | /// [`VerdictSource::Execute`] runs the checker whatever any prior run | delete | duplicate | gate_check.rs:23 |
| 1356 | /// recorded, which is what an explicit re-run request asks for. The checker sti | keep | contract | |
| 1357 | /// at most once during this invocation: publication races retry the cheap recor | keep | contract | |
| 1358 | /// without re-running it. The verdict is recorded against the image captured be | keep | contract | |
| 1359 | /// checker started, with any post-run input drift reported on the record. | keep | contract | |
| 1360 | /// | keep | contract | |
| 1361 | /// The issue's lease is checked under a claims guard in the inputs session, | keep | contract | |
| 1362 | /// before any verdict lookup or checker run, and again in the session that | keep | contract | |
| 1363 | /// records the run; the result carries each lease warning either session | keep | contract | |
| 1364 | /// raised, once. | keep | contract | |
| 1446 | // Digest the declared inputs BEFORE the checker runs: the value must name the c | delete | duplicate | domain/types.rs:881 |
| 1447 | // the verdict was derived over, not what the checker left behind. | delete | duplicate | domain/types.rs:881 |
| 1574 | /// Digest the repository files `gate` declares its checker reads. | delete | restates | restates |
| 1575 | /// | delete | restates | restates |
| 1576 | /// The digest is bound to the gate's own declaration | keep | contract | |
| 1577 | /// ([`GateDefinition::verdict_declaration`](crate::declarations::GateDefinition | keep | contract | |
| 1578 | /// so an edit to the checker yields a different digest over identical | keep | contract | |
| 1579 | /// files and cannot inherit a verdict the edited checker never produced. | keep | contract | |
| 1580 | /// | keep | contract | |
| 1581 | /// `None` when the gate declares no inputs — the case that keeps a checker | keep | contract | |
| 1582 | /// whose verdict is not a function of repository content running every | keep | contract | |
| 1583 | /// time — or when this executor is not rooted at a real worktree, where | keep | contract | |
| 1584 | /// there is no content to digest and so nothing a later run could prove | keep | contract | |
| 1585 | /// identical. Repository validation is also `None` whatever it declares: its | keep | contract | |
| 1586 | /// verdict depends on the records the digest excludes. | keep | contract | |
| 1613 | /// Execute a built-in checker against one exact repository image, | delete | duplicate | gate_check.rs:86 |
| 1614 | /// selecting its findings from `validation`'s reports of that image. | delete | duplicate | gate_check.rs:86 |
| 1646 | // An `Err` is a fault: the checker could not judge the repository. | delete | duplicate | gate_check.rs:1022 |
| 1647 | // An `Ok` carries a verdict on the content. | delete | duplicate | gate_check.rs:1022 |
| 1693 | // Stable ids make findings useful as data regardless of the configured | keep | rationale | |
| 1694 | // gate key. Preserve explicit ids used for configuration/integrity | keep | rationale | |
| 1695 | // failures and number ordinary rule findings in evaluation order. | delete | restates | restates |
| 1741 | // In-process built-in checker: it stamps no commit, so there is no | keep | rationale | |
| 1742 | // named commit for the tree to match. | keep | rationale | |
| 1767 | // Stamped by the evaluator, which holds the gate declaration the | keep | rationale | |
| 1768 | // digest is taken over. | keep | rationale | |
| 1777 | /// Return the latest published run of `gate_key` on an issue: the run its | keep | contract | |
| 1778 | /// recorded gate status was projected from, so this view and readiness agree. | keep | contract | |
| 1779 | /// | keep | contract | |
| 1780 | /// Returns `Ok(None)` if no run has been recorded since the gate became | keep | contract | |
| 1781 | /// required. | keep | contract | |
| 1792 | /// The latest run a gate state names, as its reader found it. | delete | duplicate | gate_check.rs:1711 |
| 1796 | /// The state records `status` from `run_id`, whose record is absent. | keep | contract | |
| 1812 | /// A selected gate's run or never-run status from the same issue observation. | keep | contract | |
| 1819 | /// Each gate's latest run on one issue, from | delete | duplicate | gate_check.rs:1933 |
| 1820 | /// [`GateOps::get_last_gate_runs_for_issue`], in gate order. | delete | duplicate | gate_check.rs:1935 |
| 1824 | /// Each gate whose state names a run whose record is absent, with that run. | delete | duplicate | gate_check.rs:1729 |
| 1826 | /// Each gate with no latest run: its state names none, or names another | keep | contract | |
| 1827 | /// gate's run. | keep | contract | |
| 1992 | /// Project only `key`, or all required gates in stored order, from one issue lo | keep | contract | |
| 2003 | /// Load the run named by every gate state, without listing run history. | keep | contract | |
| 2004 | /// | keep | contract | |
| 2005 | /// Registered required gates come first on priority ties; unregistered | keep | contract | |
| 2006 | /// states sort last. [`LatestGateRuns::not_run`] includes registered | keep | contract | |
| 2007 | /// required gates with no state. | keep | contract | |
| 2065 | /// Execute `precheck`'s gates from its closed repository image and the | keep | contract | |
| 2066 | /// evidence captured from it without publishing, deriving run ids from | keep | contract | |
| 2067 | /// index `first_run` of `mutation`. | keep | contract | |
| 2090 | // Collect precheck gates and sort by priority (stable sort preserves insertion | keep | contract | |
| 2232 | /// The image and history an evaluation of `issue_id`'s repository | delete | duplicate | commands/validate.rs:1471 |
| 2233 | /// validation gate captures in one session. | delete | duplicate | commands/validate.rs:1471 |
| 2642 | /// An issue requiring an automated gate whose checker runs `command`, in a | keep | contract | |
| 2643 | /// Git checkout enforcing `mode`, leased by another agent; answers the | keep | contract | |
| 2644 | /// executor, issue, gate key and holder. | keep | contract | |
| 2886 | /// REQ-04 (jit:7ca9a0dd): the evaluation publishes the gate run, the issue's | keep | evidence | |
| 2887 | /// gate status, and the event as one coupled plan before it returns, so a | keep | evidence | |
| 2888 | /// caller that sees success can read all three. A path that reported success | keep | evidence | |
| 2889 | /// ahead of any one of them would fail here. | delete | restates | restates |
| 3308 | /// Restoring an input set a checker has already been run over reuses that | delete | duplicate | domain/types.rs:881 |
| 3309 | /// run: the digest identifies content, not the sequence of edits that | delete | duplicate | domain/types.rs:881 |
| 3310 | /// produced it. | delete | duplicate | domain/types.rs:881 |
| 3329 | /// Reuse reads only the verdict record for its key and the run it names. | delete | duplicate | gate_check.rs:748 |
| 3441 | /// Replaces a verdict record at the first commit check, as an evaluation | keep | contract | |
| 3442 | /// racing to record the same key would. | keep | contract | |
| 3518 | /// A run that errored reached no verdict about the inputs, so it is never | delete | duplicate | domain/types.rs:918 |
| 3519 | /// reused: the next evaluation executes the checker again. | delete | duplicate | domain/types.rs:918 |
| 3522 | // Exit 127 is the shell's "command not found": a runner error, not a | keep | rationale | |
| 3523 | // checker verdict. | keep | rationale | |
| 3594 | /// Make `issue_id`'s state of `gate_key` name `run_id`, written past the | keep | rationale | |
| 3595 | /// executor so no record of that run need exist. | keep | rationale | |
| 3639 | /// Shell commands a checker runs to publish `concurrent-run.json` as the | keep | contract | |
| 3640 | /// record of `issue`'s run `run_id`. | keep | contract | |
| 3969 | /// Whether `jit validate` passes after `change`, and the built-in checker's run | keep | contract | |
| 4019 | // Each judgment owns its repository, so they run concurrently. | keep | rationale | |
| 4299 | // The repository checker judges its evaluation's capture, which adds | delete | duplicate | commands/validate.rs:1471 |
| 4300 | // the history `jit validate` reads to the same unchanged repository. | delete | duplicate | commands/validate.rs:1471 |
| 4585 | /// An issue requiring the manual gate `review`, whose registry also declares | keep | contract | |
| 4586 | /// the automated gate `tests`. | keep | contract | |
| 4707 | /// Runs publish in an order their start times do not follow: automated run A | delete | duplicate | gate_check.rs:4651 |
| 4708 | /// starts first and publishes after a later-started B, and attestation A | delete | duplicate | gate_check.rs:4651 |
| 4709 | /// retries its publication after a concurrent attestation B. The latest-run | delete | duplicate | gate_check.rs:4673 |
| 4710 | /// view must select what readiness reflects, the last publication. | delete | duplicate | gate_check.rs:1711 |
| 4736 | // Automated B starts after A's checker ran and publishes before A's | keep | rationale | |
| 4737 | // record session captures. | keep | rationale | |
| 4758 | // Attestation A conflicts on its first apply; B publishes before A's | keep | rationale | |
| 4759 | // retry captures. | keep | rationale | |
| 5234 | /// A `Ready` issue and a declared automatic precheck gate whose checker | keep | contract | |
| 5235 | /// fails, required by the issue when `required` holds. | keep | contract | |
| 5643 | /// A file repository with an issue owning one document in its directory; | keep | contract | |
| 5644 | /// returns that document's repository-relative path. | keep | contract | |
| 5907 | /// The state of a seeded issue requiring `first` and `last`, and of its | keep | contract | |
| 5908 | /// `Backlog` dependent, after `complete` runs on it; answers those states | keep | contract | |
| 5909 | /// and the types of the events `complete` appended. | keep | contract | |
| 5959 | /// The pass that clears the last unpassed gate of an `InProgress` or | delete | duplicate | commands/gate.rs:223 |
| 5960 | /// `Gated` issue completes it as a `done` request does: the same states | delete | restates | restates |
| 5961 | /// and the same completion events, after the pass's own. | delete | restates | restates |
| 5997 | /// An enforcing `done` rule that blocks the completion of an `InProgress` | delete | duplicate | commands/gate.rs:228 |
| 5998 | /// issue is reported, records the block, and leaves the pass recorded and | delete | restates | restates |
| 5999 | /// the issue `InProgress`. | delete | restates | restates |
| 6461 | // The evaluated gate's own definition, then another registered gate. | keep | rationale | |
| 7100 | // REQ-01 (jit:4af511fd): a gate checker process receives the issue's | keep | evidence | |
| 7101 | // linked-document list (paths + doc types + labels) via JIT_ISSUE_DOCS, | keep | evidence | |
| 7102 | // wired end to end through `check_gate` from `issue.documents`. | keep | evidence | |
| 7139 | // Link a document via the same accessor `jit doc add` uses. | delete | restates | restates |
| 7167 | // REQ-01 empty case: an issue with no linked documents still gets | delete | restates | restates |
| 7168 | // JIT_ISSUE_DOCS set, to an empty JSON array (never absent/unset). | delete | restates | restates |

## Part B

Old line numbers refer to `c99fc88ee`. The named “Check the gate” example is the deletion at old line 2800.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 18 | /// Maximum prompt file size in bytes (~1000 lines of 80 chars). | restates |
| 21 | /// Where an evaluation is allowed to obtain its verdict. | restates |
| 24 | /// Take the verdict of a prior run of this gate whose declared inputs | home gate_check.rs:1285 |
| 25 | /// digest to the same value, executing the checker only when no such run | home gate_check.rs:1285 |
| 26 | /// exists. A gate declaring no inputs has nothing to match, so it executes. | home gate_check.rs:1520 |
| 32 | /// Build the record for a verdict taken from `source` rather than derived by | restates |
| 33 | /// executing a checker. | restates |
| 34 | /// | restates |
| 84 | /// The configuration assembled from `image`. | home gate_check.rs:466 |
| 90 | /// The issue's documents as the evidence capture resolved them from `image`. | home gate_check.rs:841 |
| 93 | /// The validation reports of `image` its built-in checkers share. | home gate_check.rs:86 |
| 113 | /// The registry the caller resolved from the image, when it did. | home validation/repository.rs:94 |
| 115 | /// The image's index and gate registry, read by both validations. | home validation/repository.rs:84 |
| 142 | /// The [`ReportInputs`](crate::validation::ReportInputs) of `issues`' | home validation/repository.rs:209 |
| 143 | /// captured evidence and document links beside `history`, gate run records | home validation/repository.rs:216 |
| 144 | /// judged under `residence`; whole-repository judgement (with `history`) | home commands/validate.rs:1362 |
| 145 | /// also judges the image's gate presets. | home validation/repository.rs:221 |
| 184 | /// Reports over a batch's image, whose issue records are `records`, and | home gate_check.rs:86 |
| 185 | /// whose whole-repository judgement reads `history`. | home gate_check.rs:86 |
| 379 | /// A comparison against `image`, whose planned issues' documents discovery | home gate_check.rs:422 |
| 380 | /// derived into `documents`. | home gate_check.rs:422 |
| 396 | /// `issue`'s documents as discovery derived them from the image, if it did. | home gate_check.rs:422 |
| 425 | /// Whether these inputs judge the whole repository. | restates |
| 430 | /// Whether `comparison`'s image holds this evidence unchanged, compared | home gate_check.rs:325 |
| 431 | /// over the entries and pinned documents its capture spec requests. | home gate_check.rs:325 |
| 440 | /// [`GateEvidence`] with the prompt each automatic gate passes its checker, | restates |
| 441 | /// the issue's latest run of each gate a checker reads as history, and the | home commands/mod.rs:2359 |
| 442 | /// documents resolved from the image for an exec checker. | home gate_check.rs:841 |
| 482 | /// `issue`'s document set derived from `image`, when discovery derived one. | home gate_check.rs:422 |
| 503 | /// The document inputs discovery selected from `image`. | home gate_check.rs:422 |
| 505 | /// The issue records `image` holds, decoded once by the validation base a | home commands/validate.rs:457 |
| 506 | /// built-in checker judges; `None` when no base was decoded. | home gate_check.rs:92 |
| 511 | /// Whether `other` resolved the same issue, gate registry and gate. | restates |
| 585 | /// the history repository validation judges. `issues` holds the image's issues | restates |
| 586 | /// and `config` its configuration. The documents derived from `image` are | restates |
| 587 | /// recorded in `documents`. | home gate_check.rs:422 |
| 756 | /// Select and sanitize `gate_key`'s run among `runs`, which hold at most one | restates |
| 757 | /// latest run per gate, before it enters checker context. | home commands/mod.rs:2359 |
| 758 | /// | restates |
| 759 | /// Stored results are never mutated. Structured findings replace verbose stdout | restates |
| 840 | /// Read the run each required gate's state on `issue` names from `image`. | home commands/mod.rs:2359 |
| 841 | /// | restates |
| 901 | /// [`captured_gate_evidence`] whose repository-wide part, when a gate is | home gate_check.rs:291 |
| 902 | /// broad, is `repository`'s, captured from `image` on first use. | home gate_check.rs:291 |
| 1031 | /// Remove the gate currently being evaluated from the issue's gate projections. | restates |
| 1032 | /// | restates |
| 1040 | /// Convert validation findings into the gate-run finding contract. | restates |
| 1067 | /// The gate findings `selection` admits from `report`, and whether they fail th | home gate_check.rs:110 |
| 1068 | /// gate. | home gate_check.rs:110 |
| 1069 | /// | restates |
| 1222 | /// Capture the resolved issue and the inputs `gate_key` evaluates, with | home gate_check.rs:549 |
| 1223 | /// the configuration, issue, gate registry and gate the capture resolved. | home gate_check.rs:466 |
| 1224 | /// | restates |
| 1225 | /// The declarations come from the image's own declaration files; an | home gate_check.rs:466 |
| 1226 | /// unloadable rules source is left for a checker that reads rules to judge. | home gate_check.rs:1208 |
| 1332 | /// Check a single gate for an issue | restates |
| 1333 | /// | restates |
| 1340 | /// The checker executes at most once per invocation. Its verdict is recorded ag | home gate_check.rs:1299 |
| 1341 | /// image captured before the checker started; if the repository changes while i | home gate_check.rs:1301 |
| 1342 | /// record reports that drift. | home gate_check.rs:1302 |
| 1343 | /// | restates |
| 1356 | /// Check a single gate, choosing whether a recorded verdict may stand in | restates |
| 1357 | /// for executing the checker. | restates |
| 1358 | /// | restates |
| 1361 | /// [`VerdictSource::Execute`] runs the checker whatever any prior run | home gate_check.rs:23 |
| 1362 | /// recorded, which is what an explicit re-run request asks for. The checker sti | home gate_check.rs:23 |
| 1452 | // Digest the declared inputs BEFORE the checker runs: the value must name the c | home domain/types.rs:881 |
| 1453 | // the verdict was derived over, not what the checker left behind. | home domain/types.rs:881 |
| 1580 | /// Digest the repository files `gate` declares its checker reads. | restates |
| 1581 | /// | restates |
| 1619 | /// Execute a built-in checker against one exact repository image, | home gate_check.rs:86 |
| 1620 | /// selecting its findings from `validation`'s reports of that image. | home gate_check.rs:86 |
| 1652 | // An `Err` is a fault: the checker could not judge the repository. | home gate_check.rs:1022 |
| 1653 | // An `Ok` carries a verdict on the content. | home gate_check.rs:1022 |
| 1700 | // gate key. Preserve explicit ids used for configuration/integrity | restates |
| 1701 | // failures and number ordinary rule findings in evaluation order. | restates |
| 1798 | /// The latest run a gate state names, as its reader found it. | home gate_check.rs:1711 |
| 1810 | /// The run's record, when present. | restates |
| 1826 | /// Each gate's latest run on one issue, from | home gate_check.rs:1933 |
| 1827 | /// [`GateOps::get_last_gate_runs_for_issue`], in gate order. | home gate_check.rs:1935 |
| 1830 | /// The recorded latest runs. | restates |
| 1832 | /// Each gate whose state names a run whose record is absent, with that run. | home gate_check.rs:1729 |
| 1863 | /// Load the run `issue`'s recorded status for `gate_key` names. | home gate_check.rs:1711 |
| 2154 | // Check if manual precheck already passed | restates |
| 2242 | /// The image and history an evaluation of `issue_id`'s repository | home commands/validate.rs:1471 |
| 2243 | /// validation gate captures in one session. | home commands/validate.rs:1471 |
| 2764 | // Define an automated gate | restates |
| 2791 | // Create issue with gate | restates |
| 2800 | // Check the gate | restates |
| 2901 | /// caller that sees success can read all three. A path that reported success | restates |
| 2902 | /// ahead of any one of them would fail here. | restates |
| 3194 | /// REQ-03/REQ-04: a second issue's evaluation over an unchanged declared | restates |
| 3195 | /// input set carries the first run's verdict, names it, and never reaches | restates |
| 3196 | /// the checker. | restates |
| 3221 | // Each issue carries its own record of the gate's outcome. | restates |
| 3285 | /// REQ-04: a reused verdict carries the source run's status whether it | home domain/types.rs:918 |
| 3286 | /// passed or failed — a recorded failure is not quietly dropped. | home domain/types.rs:918 |
| 3303 | /// REQ-06: an edit, an addition, and a removal beneath a declared root each | restates |
| 3304 | /// change the digest, so the next evaluation executes the checker. | restates |
| 3329 | /// Restoring an input set a checker has already been run over reuses that | home domain/types.rs:881 |
| 3330 | /// run: the digest identifies content, not the sequence of edits that | home domain/types.rs:881 |
| 3331 | /// produced it. | home domain/types.rs:881 |
| 3350 | /// Reuse reads only the verdict record for its key and the run it names. | home gate_check.rs:748 |
| 3397 | /// REQ-07: changes outside the effective declared input set leave its | restates |
| 3398 | /// digest alone, so the next evaluation reuses instead of re-executing. | restates |
| 3427 | /// REQ-08: a gate declaring no inputs has nothing to prove unchanged, so | home gate_check.rs:1520 |
| 3428 | /// every evaluation executes its checker and records no digest. | home gate_check.rs:1520 |
| 3442 | /// REQ-08: an explicit re-run request executes the checker even where the | home gate_check.rs:23 |
| 3443 | /// declared inputs would otherwise license reuse. | home gate_check.rs:23 |
| 3545 | /// A run that errored reached no verdict about the inputs, so it is never | home domain/types.rs:918 |
| 3546 | /// reused: the next evaluation executes the checker again. | home domain/types.rs:918 |
| 3562 | /// A verdict is a function of the checker as well as its inputs: editing | home gate_check.rs:1515 |
| 3563 | /// the checker over an unchanged tree executes rather than inheriting a | home gate_check.rs:1515 |
| 3564 | /// verdict the edited checker never produced. | home gate_check.rs:1515 |
| 4116 | // Each judgment owns its repository, so they run concurrently. | home gate_check.rs:3940 |
| 4255 | /// REQ-02: over one image, each built-in validation checker reports the | restates |
| 4256 | /// findings `jit validate` reports for its selection. | restates |
| 4332 | // The repository checker judges its evaluation's capture, which adds | home commands/validate.rs:1471 |
| 4333 | // the history `jit validate` reads to the same unchanged repository. | home commands/validate.rs:1471 |
| 4523 | // Define an automated gate that fails | restates |
| 4550 | // Create issue with gate | restates |
| 4559 | // Check the gate | restates |
| 4580 | // Define a manual gate | restates |
| 4599 | // Create issue with gate | restates |
| 4608 | // Try to check the gate - should fail | restates |
| 4746 | /// Runs publish in an order their start times do not follow: automated run A | home gate_check.rs:4651 |
| 4747 | /// starts first and publishes after a later-started B, and attestation A | home gate_check.rs:4651 |
| 4748 | /// retries its publication after a concurrent attestation B. The latest-run | home gate_check.rs:4673 |
| 4749 | /// view must select what readiness reflects, the last publication. | home gate_check.rs:1711 |
| 4983 | // Define two automated gates | restates |
| 5014 | // Create issue with both gates | restates |
| 5097 | // Define a precheck gate | restates |
| 5147 | // Create issue with precheck | restates |
| 5161 | // Try to start work - should run prechecks | restates |
| 5170 | // Verify prechecks ran and issue transitioned | restates |
| 5233 | // Define a failing precheck gate | restates |
| 5260 | // Create issue with failing precheck | restates |
| 5270 | // Try to start work - should fail | restates |
| 5278 | // Verify issue didn't transition | restates |
| 5327 | /// A manual `check_gate` and an automatic precheck, over an exec gate and | restates |
| 5328 | /// over a built-in validation gate, each resolve every issue record, the | restates |
| 5329 | /// gate registry with its gate definition, and the issue's documents once | restates |
| 5330 | /// per captured image, an issue record that fails to decode included. | restates |
| 5875 | /// A broad precheck remains stable when the issue has document references. | restates |
| 6013 | /// The pass that clears the last unpassed gate of an `InProgress` or | home commands/gate.rs:223 |
| 6014 | /// `Gated` issue completes it as a `done` request does: the same states | restates |
| 6015 | /// and the same completion events, after the pass's own. | restates |
| 6051 | /// An enforcing `done` rule that blocks the completion of an `InProgress` | home commands/gate.rs:228 |
| 6052 | /// issue is reported, records the block, and leaves the pass recorded and | restates |
| 6053 | /// the issue `InProgress`. | restates |
| 6099 | /// A pass on an issue outside `InProgress` and `Gated`, and a failed gate | restates |
| 6100 | /// in any state, leave the issue's state unchanged. | restates |
| 6235 | // Define a gate with pass_context that reads the context file | restates |
| 6262 | // Create an issue with the gate | restates |
| 6275 | // Check the gate - should build context and pass it | restates |
| 6282 | // Parse the context JSON from stdout | restates |
| 6308 | // Write a prompt file relative to repo root | restates |
| 6315 | // Define a gate with prompt_file | restates |
| 6342 | // Create issue | restates |
| 6358 | // prompt_file takes precedence over inline prompt | restates |
| 6950 | // Define a gate with pass_context that always fails (exit 1) but outputs contex | restates |
| 6977 | // Create issue | restates |
| 6991 | // The second invocation receives the stored first run. | restates |
| 7002 | // The next invocation receives the most recent stored run. | restates |
| 7068 | // Write a prompt file that exceeds the size limit (~100KB, well over 1000 lines | restates |
| 7072 | `.join("\n");` // 1100 lines of 100 chars = ~110KB | restates |
| 7125 | // Define a normal gate without pass_context | restates |
| 7165 | // JIT_CONTEXT_FILE should not be set when pass_context is false | restates |
| 7210 | // Link a document via the same accessor `jit doc add` uses. | restates |
| 7238 | // REQ-01 empty case: an issue with no linked documents still gets | restates |
| 7239 | // JIT_ISSUE_DOCS set, to an empty JSON array (never absent/unset). | restates |
| 7288 | // Create two dependency issues | restates |
| 7303 | // Create main issue that depends on both | restates |
| 7314 | // Define a context-aware gate | restates |
| 7367 | // Define 3 auto gates with priorities 30, 10, 20 | restates |
| 7398 | // Create issue with gates added in priority 30, 10, 20 order | restates |
| 7435 | // Results should arrive in priority order: 10, 20, 30 | restates |
| 7446 | // Define 3 auto gates all with default priority 100 | restates |
| 7475 | // Add gates in specific insertion order | restates |
| 7512 | // Same-priority gates should maintain insertion order | restates |
| 7521 | // Deserialize Gate JSON without priority field — should default to 100 | restates |

## Edits:

```text
deleted L20
deleted L23
deleted L24
deleted L25
deleted L31
deleted L32
deleted L33
deleted L83
deleted L89
deleted L92
deleted L112
deleted L114
deleted L141
deleted L142
deleted L143
deleted L144
deleted L183
deleted L184
deleted L378
deleted L379
deleted L395
deleted L428
deleted L429
deleted L438
deleted L439
deleted L440
deleted L480
deleted L501
deleted L503
deleted L504
deleted L582 (sentence text only)
deleted L583
deleted L584
deleted L753
deleted L754
deleted L755
deleted L756 (sentence text only)
deleted L837
deleted L838
deleted L898
deleted L899
deleted L1028
deleted L1029
deleted L1063
deleted L1064
deleted L1065
deleted L1218
deleted L1219
deleted L1220
deleted L1221
deleted L1222
deleted L1334
deleted L1335
deleted L1336
deleted L1337
deleted L1350
deleted L1351
deleted L1352
deleted L1355
deleted L1356 (sentence text only)
deleted L1446
deleted L1447
deleted L1574
deleted L1575
deleted L1613
deleted L1614
deleted L1646
deleted L1647
deleted L1694 (sentence text only)
deleted L1695
deleted L1792
deleted L1819
deleted L1820
deleted L1824
deleted L2232
deleted L2233
deleted L2888 (sentence text only)
deleted L2889
deleted L3308
deleted L3309
deleted L3310
deleted L3329
deleted L3518
deleted L3519
deleted L4299
deleted L4300
deleted L4707
deleted L4708
deleted L4709
deleted L4710
deleted L5959
deleted L5960
deleted L5961
deleted L5997
deleted L5998
deleted L5999
deleted L7139
deleted L7167
deleted L7168
```

kept: 171, deleted: 94, restored: 0

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
