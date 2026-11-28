# crates/jit/src/output.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited output.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-src-output/crates/jit/src/output.rs`). `git diff --check` passed. All non-comment lines match the dispatched revision byte-for-byte. All 18 protected derive blocks and both evidence references match the start commit. Build, test, and `jit --schema` execution remain with the lead.

Part A uses dispatch line numbers. `+` marks a restoration at its final line number. A `keep` row can include a sentence deletion, recorded in Parts B and Edits. Snippets omit leading indentation. All `home` paths are relative to `crates/jit/src` and use final line numbers.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---|---|---|---|---|
| 1 | `//! Structured output formatting for CLI commands.` | keep | orientation | — |
| 66 | ``/// A column printed after `{id} \| {title}` in a human issue-list row.`` | delete | duplicate | output.rs:108 |
| 73 | `/// The fields a human issue-list row shows.` | delete | restates | restates |
| 102 | `/// One row of a human issue list: the issue and its optional reason lines.` | keep | contract | — |
| +103 | `/// Rows with no reason lines.` | keep | contract | — |
| 109 | ``/// Render a human issue list: `header`, two-space-indented rows (`id \| title` `` | keep | contract | — |
| 110 | ``/// plus `columns`, then one `    - reason` line per reason), and a blank-line`` | keep | contract | — |
| 111 | ``/// separated `Total: N` footer. `quiet` drops the header and footer.`` | keep | contract | — |
| 147 | ``/// Which run-status line [`render_gate_run_status`] renders.`` | delete | restates | restates |
| 154 | `/// The human status line for a gate's run, preserving the requested text.` | keep | contract | — |
| 168 | ``/// Closing lines of a findings block: `pass` when there are no findings,`` | keep | contract | — |
| 169 | ``/// `"{failure} with N error(s)"` on stderr when any finding is an error.`` | keep | contract | — |
| 182 | ``/// One `{severity} [{rule}] {message}` line per finding, then the summary.`` | keep | contract | — |
| 183 | ``/// Warnings-only findings get no pass line; `summary: None` renders the lines a`` | keep | contract | — |
| 184 | `/// for commands that frame the block themselves.` | keep | contract | — |
| 303 | `/// The global output flags of one invocation, built once from the parsed` | keep | invariant | — |
| 304 | ``/// command line; the only source of `--json` for dispatch and for rendering a`` | keep | invariant | — |
| 305 | `/// failure that escapes it.` | keep | invariant | — |
| 312 | ``/// True when a panic `payload` is the one std's `print!`/`println!`/`eprint!`/`` | keep | contract | — |
| 313 | ``/// `eprintln!` machinery raises when a stream write fails on a closed pipe`` | keep | contract | — |
| 314 | ``/// (`library/std/src/io/stdio.rs`: `panic!("failed printing to {label}: {e}")`)`` | keep | contract | — |
| 315 | ``/// A payload is an opaque `dyn Any` holding a `String` or `&str`, so detection`` | keep | rationale | — |
| 316 | ``/// matches std's long-stable wording. `main`'s panic hook uses it to turn the`` | keep | rationale | — |
| 317 | ``/// remaining raw print sites' broken-pipe panic into [`ExitCode::BrokenPipe`].`` | delete | duplicate | main.rs:9 |
| 328 | `/// The top-level success-envelope property carrying a success outcome's` | delete | duplicate | schema.rs:86 |
| 329 | `/// warnings; the schema generator declares it for every success schema.` | delete | duplicate | schema.rs:86 |
| 332 | `/// Successful command output, serialized as its data value.` | keep | contract | — |
| 349 | `///` | delete | separator | restates |
| 350 | ``/// The message is injected as a top-level `"message"` field in the`` | delete | duplicate | output.rs:356 |
| 351 | `/// serialized JSON object. If the data serializes to a non-object` | keep | contract | — |
| 352 | `/// (e.g. an array), the message is silently dropped.` | keep | contract | — |
| 358 | ``/// Add the warnings listed as the top-level `warnings` array.`` | delete | duplicate | output.rs:356 |
| 364 | `/// Serialize the data as pretty JSON. A set message is injected as` | keep | contract | — |
| 365 | ``/// `message`, and non-empty warnings as the `warnings` array, into the`` | keep | contract | — |
| 366 | `/// top-level object.` | keep | contract | — |
| 381 | `/// Error output with suggestions.` | delete | restates | restates |
| 385 | ``/// Serialized as the top-level `warnings` array only when non-empty.`` | keep | contract | — |
| 391 | `/// Create an error whose code belongs to the registered vocabulary.` | delete | restates | restates |
| 392 | `///` | delete | separator | restates |
| 393 | ``/// The status comes from [`ErrorCode::exit_code`], so registered envelopes`` | keep | invariant | — |
| 394 | `/// cannot carry a status that disagrees with their code.` | keep | invariant | — |
| +416 | `/// Serialize to JSON string with pretty formatting` | keep | contract | — |
| 431 | `/// Return the process exit status selected by the envelope's error code.` | delete | duplicate | output.rs:382 |
| 447 | `/// Standardized exit codes for the JIT CLI` | keep | excluded | — |
| 448 | `///` | keep | excluded | — |
| 449 | `/// These codes follow process exit conventions and provide consistent error rep` | keep | excluded | — |
| 450 | ``/// for automation and scripting. [`ExitCode::ALL`] is checked against this`` | keep | excluded | — |
| 451 | `/// enum's test-only derived schema.` | keep | excluded | — |
| 456 | `/// Command succeeded (0)` | keep | excluded | — |
| 459 | `/// Generic error (1)` | keep | excluded | — |
| 462 | `/// Invalid arguments or usage error (2)` | keep | excluded | — |
| 465 | `/// Resource not found - issue, gate, etc. (3)` | keep | excluded | — |
| 468 | `/// Validation failed - cycle detected, broken refs, etc. (4)` | keep | excluded | — |
| 471 | `/// Permission denied (5)` | keep | excluded | — |
| 474 | `/// Resource already exists (6)` | keep | excluded | — |
| 477 | `/// External dependency failed - git, file system, etc. (10)` | keep | excluded | — |
| 480 | `/// A lock wait expired while another jit process held the lock (11)` | keep | excluded | — |
| 483 | `/// A repository read or mutation conflicted and may be retried (12).` | keep | excluded | — |
| 486 | `/// A downstream reader closed the pipe while jit was writing (141)` | keep | excluded | — |
| 487 | `///` | keep | excluded | — |
| 488 | ``/// `128 + SIGPIPE (13) = 141`: the exit status a shell reports for a`` | keep | excluded | — |
| 489 | `/// process terminated by SIGPIPE, returned as a status rather than by` | keep | excluded | — |
| 490 | `/// altering this process's own` | keep | excluded | — |
| 491 | `/// signal disposition (resetting SIGPIPE disposition needs an unsafe` | keep | excluded | — |
| 492 | `/// FFI call, and this crate forbids unsafe code).` | keep | excluded | — |
| 497 | `/// Every exit code, in documentation order.` | keep | contract | — |
| 512 | `/// The process exit status.` | delete | restates | restates |
| 540 | `/// The status a run exits with: a taxonomy code, or a status another program` | keep | contract | — |
| 541 | ``/// decided (the `worktree exec` child, or clap rejecting the command line).`` | keep | contract | — |
| 564 | `/// Standard error-code vocabulary for JIT's machine-readable responses.` | keep | excluded | — |
| 565 | `///` | keep | excluded | — |
| 566 | `/// The declared names are the strings carried in JSON error envelopes.` | keep | excluded | — |
| 569 | `/// The requested issue does not exist.` | keep | excluded | — |
| 571 | `/// The requested gate does not exist.` | keep | excluded | — |
| 573 | `/// The requested dependency would make the graph cyclic.` | keep | excluded | — |
| 575 | `/// An argument or invocation is invalid.` | keep | excluded | — |
| 577 | `/// A label query filter is not in the accepted namespace/value form.` | keep | excluded | — |
| 579 | `/// Repository or domain validation failed.` | keep | excluded | — |
| 581 | `/// The requested resource already exists.` | keep | excluded | — |
| 583 | `/// Unfinished dependencies block the requested operation.` | keep | excluded | — |
| 585 | `/// A quality-gate checker completed without passing.` | keep | excluded | — |
| 587 | `/// An input/output or external-system operation failed.` | keep | excluded | — |
| 589 | `/// An operation was denied by filesystem or operating-system permissions.` | keep | excluded | — |
| 591 | `/// Input data could not be parsed.` | keep | excluded | — |
| 593 | `/// The command requires a Git repository.` | keep | excluded | — |
| 595 | `/// An ID prefix matched more than one candidate.` | keep | excluded | — |
| 597 | `/// An ID prefix was shorter than the accepted minimum.` | keep | excluded | — |
| 599 | ``/// No `.jit` repository exists at the resolved data directory.`` | keep | excluded | — |
| 601 | `/// A document or file addressed by path or commit does not exist.` | keep | excluded | — |
| 603 | `/// The repository format is not the one this binary supports.` | keep | excluded | — |
| 605 | `/// Issue deletion was refused because operator confirmation was absent.` | keep | excluded | — |
| 607 | `/// A state-mutating command was refused because it ran inside a linked` | keep | excluded | — |
| 608 | `/// non-primary checkout whose write stance refuses one.` | keep | excluded | — |
| 610 | `/// The server refused a request whose HTTP method its route does not serve.` | keep | excluded | — |
| 612 | `/// Profile planning or final-state validation rejected the operation.` | keep | excluded | — |
| 614 | `/// A profile application was refused because a path it writes differs` | keep | excluded | — |
| 615 | ``/// from `HEAD`.`` | keep | excluded | — |
| 617 | `/// An issue item-address lookup failed before resolving an item.` | keep | excluded | — |
| 619 | `/// A profile command failed without a more specific public classification.` | keep | excluded | — |
| 621 | `/// The search backend failed while executing a query.` | keep | excluded | — |
| 623 | `/// The external ripgrep search tool could not be found.` | keep | excluded | — |
| 625 | `/// A command failed without a more specific public classification.` | keep | excluded | — |
| 627 | `/// Repository recovery failed.` | keep | excluded | — |
| 629 | `/// The foreground server process exited with a failure status.` | keep | excluded | — |
| 631 | `/// A lock wait expired while another jit process held the lock.` | keep | excluded | — |
| 633 | `/// A repository read or mutation conflicted and may be retried.` | keep | excluded | — |
| 639 | `/// Return the process exit status associated with this error code.` | delete | restates | restates |
| 640 | `///` | delete | separator | restates |
| 641 | `/// The match is exhaustive so adding a member requires choosing its status.` | delete | restates | restates |
| 679 | `/// Return a concise description of the failure this member names.` | delete | restates | restates |
| 680 | `///` | delete | separator | restates |
| 681 | `/// The match is exhaustive so adding a member requires describing it.` | delete | restates | restates |
| 752 | ``/// Repo-relative path of the committed adopter reference for [`super::ErrorCode`` | delete | restates | restates |
| 755 | ``/// The command that renders [`ERROR_CODE_REFERENCE_PATH`] from [`super::ErrorCo`` | delete | restates | restates |
| 756 | `/// named in the conformance test's message so a stale reference carries its own` | delete | restates | restates |
| 757 | `/// repair.` | delete | restates | restates |
| 761 | `/// Render the complete machine-readable error-code vocabulary as adopter` | delete | restates | restates |
| 762 | `/// documentation.` | delete | restates | restates |
| 763 | `///` | delete | separator | restates |
| 764 | `/// Each row reads its wire spelling, meaning, and numeric exit status from` | delete | restates | restates |
| 765 | ``/// [`ErrorCode::as_str`], [`ErrorCode::description`], and`` | delete | restates | restates |
| 766 | ``/// [`ErrorCode::exit_code`] respectively. Iterating [`ErrorCode::ALL`] keeps th`` | keep | rationale | — |
| 767 | `/// page coupled to the runtime vocabulary declaration.` | keep | rationale | — |
| 808 | `/// Preserve unresolved request text in the lookup diagnostic.` | keep | contract | — |
| 819 | `/// Build a JSON error for a blocked state transition.` | delete | restates | restates |
| 820 | `///` | delete | separator | restates |
| 821 | `/// This keeps machine-readable error shaping in the output layer while the` | delete | duplicate | errors.rs:521 |
| 822 | `/// command layer returns typed blocker data.` | delete | duplicate | errors.rs:521 |
| 883 | ``/// Machine-readable result of `jit init`.`` | keep | excluded | — |
| 886 | `/// Repository directory initialization ran against.` | keep | excluded | — |
| 888 | `/// Selected repository data directory.` | keep | excluded | — |
| 890 | `/// Machine-local worktree identity, when inside a Git worktree.` | keep | excluded | — |
| 892 | `/// Exact disposition of the worktree Git-attributes claim.` | keep | excluded | — |
| 894 | `/// Files absent before this run and created by it.` | keep | excluded | — |
| 896 | `/// Existing files modified by this run.` | keep | excluded | — |
| 898 | `/// Applied profile results when initialization included a profile, one per` | keep | excluded | — |
| 899 | `/// package of its dependency closure.` | keep | excluded | — |
| 903 | ``/// Response for `status` command`` | keep | excluded | — |
| 950 | `/// The query an issue search echoes beside its matches.` | keep | excluded | — |
| 957 | ``/// Collection key of [`GraphDownstreamResponse`].`` | delete | restates | restates |
| 960 | ``/// Collection key of [`IssueListResponse`].`` | delete | restates | restates |
| 962 | ``/// Collection key of [`BlockedListResponse`].`` | delete | restates | restates |
| 964 | ``/// Collection key of [`IssueSearchResponse`].`` | delete | restates | restates |
| 970 | `/// Generic response for issue list queries (available, all, ready, etc.)` | delete | duplicate binding | dispatch/query.rs:78 |
| 971 | `/// Uses MinimalIssue for efficiency - contains only id, title, state, priority` | delete | duplicate rationale and stale field list | domain/types.rs:630 |
| 974 | ``/// Full-record response for `jit query … --full --json`.`` | delete | duplicate | dispatch/query.rs:78 |
| 975 | `///` | delete | separator | restates |
| 976 | ``/// Where the default query shape ([`IssueListResponse`]) emits lean`` | delete | duplicate | dispatch/issue.rs:79 |
| 977 | ``/// [`MinimalIssue`] entries with no gate fields, `--full` hands back complete`` | delete | duplicate | dispatch/issue.rs:79 |
| 978 | ``/// stored [`Issue`] records, so the gate list appears under the storage names`` | delete | duplicate | dispatch/issue.rs:79 |
| 979 | ``/// `gates_required` / `gates_status` — the same shape `.jit/issues/<id>.json` `` | delete | duplicate | dispatch/issue.rs:79 |
| 980 | ``/// carries. The two shapes are declared side by side in `jit --schema` `` | keep | evidence | — |
| 981 | ``/// (@/inv/single-source-prose: the full arm is derived from the [`Issue`]`` | keep | evidence | — |
| 982 | `/// struct, not a hand-written mirror).` | keep | evidence | — |
| 985 | ``/// Summary response for `jit issue search … --json` (no `--full`).`` | delete | duplicate | dispatch/issue.rs:574 |
| 986 | `///` | delete | separator | restates |
| 987 | ``/// The [`IssueListResponse`] shape plus the echoed `query`: lean`` | delete | duplicate | dispatch/issue.rs:576 |
| 988 | ``/// [`MinimalIssue`] entries with no gate fields.`` | delete | duplicate | dispatch/issue.rs:576 |
| 991 | ``/// Full-record response for `jit issue search … --full --json`.`` | delete | duplicate | dispatch/issue.rs:574 |
| 992 | `///` | delete | separator | restates |
| 993 | ``/// The search counterpart of [`IssueListFullResponse`]: complete stored`` | delete | duplicate | dispatch/issue.rs:576 |
| 994 | ``/// [`Issue`] records (gate list under the storage names `gates_required` /`` | delete | duplicate | dispatch/issue.rs:576 |
| 995 | ``/// `gates_status`) plus the echoed `query`. Declared alongside`` | delete | duplicate | dispatch/issue.rs:576 |
| 996 | ``/// [`IssueSearchResponse`] in `jit --schema`.`` | delete | duplicate | dispatch/issue.rs:575 |
| 999 | ``/// Response for `jit apply --json`.`` | keep | excluded | — |
| 1000 | `///` | keep | excluded | — |
| 1001 | ``/// `created_issues` maps each template role to the complete stored [`Issue`]`` | keep | excluded | — |
| 1002 | `/// record created for it, so each carries the gate list under the storage names` | keep | excluded | — |
| 1003 | ``/// `gates_required` / `gates_status` (the raw-record shape). Declared in`` | keep | excluded | — |
| 1004 | ``/// `jit --schema`; deriving `created_issues` from [`Issue`] keeps the gate fiel`` | keep | excluded | — |
| 1005 | `/// names in lockstep with the serialized record.` | keep | excluded | — |
| 1014 | `/// Container dependencies a transform moved onto a created node; absent` | keep | excluded | — |
| 1015 | `/// when nothing moved.` | keep | excluded | — |
| 1018 | `/// Template edges the graph already implied, left unwritten.` | keep | excluded | — |
| 1020 | `/// Existing edges the template's edges made redundant, removed in the same publ` | keep | excluded | — |
| 1025 | ``/// The `--json` envelope's `message`.`` | keep | contract | — |
| 1031 | `/// Response for blocked query with reasons (minimal issue + reasons)` | delete | duplicate | dispatch/query.rs:83 |
| 1034 | ``/// One [`BlockedListResponse`] reason string. A gate reason keeps the status`` | keep | contract | — |
| 1035 | ``/// variant name (`gate:<key> (Pending)`) the JSON contract carries; human outpu`` | keep | contract | — |
| 1036 | ``/// renders the wire token through [`BlockingReason`]'s `Display`.`` | keep | contract | — |
| 1044 | ``/// Envelope for every `issue status` id count, preserving argument order.`` | delete | duplicate | dispatch/issue.rs:580 |
| 1047 | ``/// Response for `query blocked --full`: reason-enriched entries. Neither`` | delete | duplicate | dispatch/query.rs:83 |
| 1048 | `/// blocked shape carries the issue's gate-list fields — a blocking gate` | delete | duplicate | dispatch/query.rs:83 |
| 1049 | `/// appears only as a structured reason — so this command belongs to neither` | delete | duplicate | dispatch/query.rs:83 |
| 1050 | `/// gate-field rule in the storage reference.` | delete | duplicate | dispatch/query.rs:83 |
| 1053 | `/// Issue with blocking reasons (minimal version for lists)` | keep | excluded | — |
| 1061 | `/// Reason why an issue is blocked` | keep | excluded | — |
| 1084 | `/// Type of blocking reason` | keep | excluded | — |
| 1092 | ``/// Response for `graph rdeps` command`` | delete | duplicate | dispatch/graph.rs:65 |
| 1095 | `/// The issue a graph traversal starts from.` | keep | excluded | — |
| 1123 | ``/// Response for `issue create`: the created issue's view and its findings.`` | keep | excluded | — |
| 1129 | `/// Advice for a creation that omitted an optional input, such as a slug.` | keep | excluded | — |
| 1134 | `/// Render a single top-level field of a serialized issue value as plain text.` | keep | contract | — |
| 1135 | `///` | keep | contract | — |
| 1136 | ``/// `value` must be the JSON object produced by serializing an`` | keep | contract | — |
| 1137 | ``/// [`IssueShowResponse`]. The field is looked up by its serialized key (e.g.`` | keep | contract | — |
| 1138 | ``/// `state`, `title`, `labels`). String fields render as their raw contents and`` | keep | contract | — |
| 1139 | `/// scalar fields (number/bool/null) as their textual value; array and object` | keep | contract | — |
| 1140 | `/// fields fall back to compact JSON, since a plain-text rendering of those is` | keep | contract | — |
| 1141 | ``/// ambiguous. An unknown key returns `None` so callers can signal a usage error`` | keep | contract | — |
| 1152 | `/// Error returned when a requested projection field is not a known top-level` | keep | contract | — |
| 1153 | `/// field of the serialized response. Carries the offending field name.` | keep | contract | — |
| 1158 | `/// Render the named top-level fields of a serialized response as a single` | delete | duplicate | output.rs:1100 |
| 1159 | `/// compact JSON object, preserving the requested order.` | delete | duplicate | output.rs:1101 |
| 1160 | `///` | delete | separator | restates |
| 1161 | ``/// `value` must be a serialized JSON object. Each name is looked up by its key.`` | keep | contract | — |
| 1162 | ``/// first unknown key is returned as `Err(UnknownFieldError(name))` so callers`` | keep | contract | — |
| 1163 | `/// can signal a usage error; otherwise the result is a compact object` | keep | contract | — |
| 1164 | ``/// `{"a":...,"b":...}` whose keys keep the requested order (so the output is`` | keep | contract | — |
| 1165 | ``/// stable regardless of the `serde_json` map-ordering feature).`` | keep | contract | — |
| 1177 | `// Build the object by hand so the requested key order is preserved` | delete | duplicate | output.rs:1101 |
| 1178 | ``// regardless of whether `serde_json`'s `preserve_order` feature is enabled.`` | delete | duplicate | output.rs:1102 |
| 1179 | ``// `Value::to_string` yields compact JSON for both the key and the value.`` | delete | restates | restates |
| 1188 | ``/// Render a resolved `jit config get` value as plain text.`` | delete | restates | restates |
| 1189 | `///` | delete | separator | restates |
| 1190 | `/// A scalar (string/number/bool/null) renders bare, mirroring` | keep | contract | — |
| 1191 | ``/// [`project_field`]'s convention (a string's raw contents, unquoted, rather`` | keep | contract | — |
| 1192 | ``/// than its `Display` which would include the JSON quotes). An array or`` | keep | contract | — |
| 1193 | ``/// object — returned for an intermediate key, e.g. `jit config get`` | keep | contract | — |
| 1194 | ``/// documentation` — has no sensible bare rendering, so it falls back to`` | keep | contract | — |
| 1195 | ``/// PRETTY-printed JSON (unlike [`project_field`]'s compact fallback): a`` | keep | contract | — |
| 1196 | `/// config section is read by a human at a terminal far more often than` | keep | rationale | — |
| 1197 | ``/// parsed by a script, and scripts should pass `--json` anyway.`` | keep | rationale | — |
| 1208 | ``/// Render an effective-configuration snapshot (the `jit config get` surface)`` | keep | contract | — |
| 1209 | ``/// as `[section]` blocks of `key = value` lines; a nested value renders as`` | keep | contract | — |
| 1210 | `/// compact JSON.` | keep | contract | — |
| 1233 | ``/// Lightweight confirmation returned by `jit issue update --json`.`` | keep | excluded | — |
| 1234 | `///` | keep | excluded | — |
| 1235 | `/// Mutating an issue does not need to echo the full body back; agents that` | keep | excluded | — |
| 1236 | ``/// need it can call `jit issue show`.`` | keep | excluded | — |
| 1256 | ``/// Compact response returned by `jit issue show --summary --json`.`` | keep | excluded | — |
| 1257 | `///` | keep | excluded | — |
| 1258 | ``/// Carries the `MinimalIssue` fields plus the issue's `gates` list, but omits`` | keep | excluded | — |
| 1259 | ``/// the description and enriched dependency list. `gates` is the same field name`` | keep | excluded | — |
| 1260 | ``/// the full `issue show --json` ([`IssueShowResponse`]) exposes, projected to`` | keep | excluded | — |
| 1261 | ``/// `{key, status}` per gate: the summary drops the `last_run_at`/`exit_code` `` | keep | excluded | — |
| 1262 | ``/// run enrichment that the full view's [`crate::commands::GateView`] carries, s`` | keep | excluded | — |
| 1263 | `/// only needs per-gate status reads it identically on both shapes.` | keep | excluded | — |
| 1275 | ``/// One `{key, status}` entry per required gate — the summary projection of`` | keep | excluded | — |
| 1276 | ``/// the full view's `gates`, without run enrichment.`` | keep | excluded | — |
| 1302 | `/// Summary of a single gate run.` | keep | excluded | — |
| 1303 | `///` | keep | excluded | — |
| 1304 | ``/// `stdout` and `stderr` are optional so the same shape can carry either a`` | keep | excluded | — |
| 1305 | ``/// lean (passing) record or a full (failing or `--full`) record. Build via`` | keep | excluded | — |
| 1306 | ``/// [`GateRunSummary::lean`] or [`GateRunSummary::full`].`` | keep | excluded | — |
| 1307 | `///` | keep | excluded | — |
| 1308 | `/// # Examples` | keep | excluded | — |
| 1309 | `///` | keep | excluded | — |
| 1310 | ``/// ``` `` | keep | excluded | — |
| 1311 | `/// use chrono::Utc;` | keep | excluded | — |
| 1312 | `/// use jit::declarations::GateStage;` | keep | excluded | — |
| 1313 | `/// use jit::domain::{GateEvaluationStability, GateRunResult, GateRunStatus, Gat` | keep | excluded | — |
| 1314 | `/// use jit::output::GateRunSummary;` | keep | excluded | — |
| 1315 | `///` | keep | excluded | — |
| 1316 | `/// let run = GateRunResult {` | keep | excluded | — |
| 1317 | `///     schema_version: 1,` | keep | excluded | — |
| 1318 | `///     run_id: jit::test_utils::gate_run_id(1),` | keep | excluded | — |
| 1319 | `///     gate_key: "tests".parse().unwrap(),` | keep | excluded | — |
| 1320 | `///     stage: GateStage::Postcheck,` | keep | excluded | — |
| 1321 | `///     issue_id: jit::test_utils::issue_id(0x4000_8000_0000_0001_1234_5678` | keep | excluded | — |
| 1322 | `///     commit: None,` | keep | excluded | — |
| 1323 | `///     branch: None,` | keep | excluded | — |
| 1324 | `///     status: GateRunStatus::Passed,` | keep | excluded | — |
| 1325 | `///     started_at: Utc::now(),` | keep | excluded | — |
| 1326 | `///     completed_at: None,` | keep | excluded | — |
| 1327 | `///     duration_ms: None,` | keep | excluded | — |
| 1328 | `///     exit_code: Some(0),` | keep | excluded | — |
| 1329 | `///     termination: None,` | keep | excluded | — |
| 1330 | `///     stdout: "lots of output".into(),` | keep | excluded | — |
| 1331 | `///     stderr: String::new(),` | keep | excluded | — |
| 1332 | `///     command: "cargo test".into(),` | keep | excluded | — |
| 1333 | `///     by: None,` | keep | excluded | — |
| 1334 | `///     message: None,` | keep | excluded | — |
| 1335 | `///     findings: None,` | keep | excluded | — |
| 1336 | `///     inputs_digest: None,` | keep | excluded | — |
| 1337 | `///     origin: GateVerdictOrigin::Executed,` | keep | excluded | — |
| 1338 | `///     evaluation_stability: GateEvaluationStability::Stable,` | keep | excluded | — |
| 1339 | `/// };` | keep | excluded | — |
| 1340 | `/// // Lean form drops stdout/stderr for passing runs.` | keep | excluded | — |
| 1341 | `/// let lean = GateRunSummary::lean(&run);` | keep | excluded | — |
| 1342 | `/// assert!(lean.stdout.is_none());` | keep | excluded | — |
| 1343 | `/// // Full form keeps everything.` | keep | excluded | — |
| 1344 | `/// let full = GateRunSummary::full(&run);` | keep | excluded | — |
| 1345 | `/// assert_eq!(full.stdout.as_deref(), Some("lots of output"));` | keep | excluded | — |
| 1346 | ``/// ``` `` | keep | excluded | — |
| 1360 | `/// What ended the checker when jit ended it; omitted when the checker` | keep | excluded | — |
| 1361 | `/// exited on its own.` | keep | excluded | — |
| 1377 | `/// Structured findings parsed from the checker's machine-readable block, if` | keep | excluded | — |
| 1378 | `/// one was emitted. Kept even in the lean form (which drops the raw` | keep | excluded | — |
| 1379 | `/// stdout/stderr blob), so rework loops read verdict + findings as data` | keep | excluded | — |
| 1380 | `/// without re-grepping a report that a passing lean summary omits entirely.` | keep | excluded | — |
| 1383 | `/// Digest of the repository files the gate declares its checker reads.` | keep | excluded | — |
| 1384 | `/// Omitted when the gate declares none. Two summaries carrying the same` | keep | excluded | — |
| 1385 | `/// value describe evaluations over identical content.` | keep | excluded | — |
| 1388 | ``/// Whether this run executed the checker (`{"derivation": "executed"}`),`` | keep | excluded | — |
| 1389 | `/// carried an earlier run's verdict` | keep | excluded | — |
| 1390 | ``/// (`{"derivation": "reused", "source_issue": "<issue-id>", "source_run": "<run`` | keep | excluded | — |
| 1391 | ``/// manual gate's attestation (`{"derivation": "attested"}`). A reader`` | keep | excluded | — |
| 1392 | `/// tallying how many times a gate was actually verified counts the executed` | keep | excluded | — |
| 1393 | `/// and attested ones and follows the named run for the report text behind a` | keep | excluded | — |
| 1394 | `/// reused verdict.` | keep | excluded | — |
| 1396 | `/// Whether the evaluation inputs still matched the repository when the run` | keep | excluded | — |
| 1397 | ``/// was recorded. `inputs_moved` means the verdict remains the checker's`` | keep | excluded | — |
| 1398 | `/// verdict over the pre-run image, while publication used a later image.` | keep | excluded | — |
| 1403 | `/// Build a summary that drops stdout/stderr for passing runs but keeps` | keep | contract | — |
| 1404 | `/// them for failed/error runs so diagnostics survive. Structured findings` | keep | contract | — |
| 1405 | `/// are retained regardless of status.` | delete | duplicate | output.rs:1309 |
| 1411 | `/// Build a summary that always includes stdout/stderr.` | keep | contract | — |
| 1442 | ``/// Shared latest/history envelope for `jit gate status`. Recorded entries use`` | keep | contract | — |
| 1443 | `/// full run summaries; latest entries without records carry the gate state.` | keep | contract | — |
| 1446 | ``/// JSON payload of `jit gate status`'s flat report-text view`` | keep | excluded | — |
| 1447 | ``/// (`--stdout` / `--stderr` / `--tail`).`` | keep | excluded | — |
| 1448 | `///` | keep | excluded | — |
| 1449 | `/// Carries the latest run's stored report text for the selected stream(s),` | keep | excluded | — |
| 1450 | ``/// already tail-trimmed when `--tail <N>` was supplied. `stdout` / `stderr` are`` | keep | excluded | — |
| 1451 | `/// present only for the streams the caller asked for, so the JSON mirrors the` | keep | excluded | — |
| 1452 | `/// plain verbatim output exactly.` | keep | excluded | — |
| 1463 | ``/// JSON payload of `jit gate status <id> <gate> --findings`.`` | keep | excluded | — |
| 1464 | `///` | keep | excluded | — |
| 1465 | ``/// The structured-findings view of a single gate's latest run. `verdict`,`` | keep | excluded | — |
| 1466 | ``/// `summary`, and `findings` come straight from the checker's machine-readable`` | keep | excluded | — |
| 1467 | ``/// block ([`GateFindings`]); they are present only`` | keep | excluded | — |
| 1468 | ``/// when that run carried a block. `has_findings` is `false` for a plain-text`` | keep | excluded | — |
| 1469 | `/// checker (no block emitted) so a consumer can distinguish "ran, no structured` | keep | excluded | — |
| 1470 | `/// findings" from "no findings recorded", without inspecting the optional` | keep | excluded | — |
| 1471 | `/// fields.` | keep | excluded | — |
| 1476 | `/// Whether the latest run carried a machine-readable findings block.` | keep | excluded | — |
| 1478 | ``/// Checker-declared verdict; `None` when no block was emitted.`` | keep | excluded | — |
| 1481 | ``/// One-line run summary; `None` when no block was emitted.`` | keep | excluded | — |
| 1484 | `/// Individual findings; empty when no block was emitted.` | keep | excluded | — |
| 1504 | ``/// `worktree exec` writes no response: its child owns stdout and stderr, and`` | keep | excluded | — |
| 1505 | `/// the child's exit status is the run's.` | keep | excluded | — |
| 1509 | ``/// Response for `worktree store-divergence`: every record the two stores`` | delete | duplicate | cli.rs:1737 |
| 1510 | `/// disagree about, beside the stores that were compared.` | delete | duplicate | output.rs:1443 |
| 1514 | ``/// The stores a [`WorktreeStoreDivergenceResponse`] compared.`` | keep | excluded | — |
| 1517 | `/// The store the inspected checkout owns.` | keep | excluded | — |
| 1519 | `/// The store it was compared against, absent when the checkout has none.` | keep | excluded | — |
| 1739 | `/// jit:45a140ae REQ-02: a dependency-tree node archived from a terminal` | keep | evidence | — |
| 1740 | `/// state renders and serializes as effectively terminal; one archived from a` | keep | evidence | — |
| 1741 | `/// non-terminal state stays non-terminal.` | keep | evidence | — |
| 1759 | `/// Status markers (check marks, crosses, warning and info signs, circles,` | delete | restates | restates |
| 1760 | `/// status-colored squares). Type icons are a separate, allowed mechanism.` | keep | rationale | — |
| 1810 | `.filter(\|(_, line)\| !line.trim_start().starts_with("//"))` | not-a-comment | string literal | — |
| 1890 | ``/// Seeds a dangling id through `InMemoryStorage`, bypassing commands, to`` | delete | duplicate | commands/issue.rs:104 |
| 1891 | `/// model issue data edited externally or damaged by a merge.` | delete | duplicate | commands/issue.rs:104 |
| 2352 | `/// The wire-contract test above pins the declaration order; a new member also` | delete | duplicate | output.rs:2209 |
| 2353 | `/// changes this projection until the committed page is regenerated.` | delete | restates | restates |
| 2389 | `/// The process status is a semantic projection of the typed classification.` | delete | duplicate | output.rs:382 |
| 2390 | `///` | delete | separator | restates |
| 2391 | ``/// Assigning an [`ErrorCode`] directly to the envelope makes a textual code`` | delete | restates | restates |
| 2392 | `/// representation fail at compile time. Changing between classifications` | delete | restates | restates |
| 2393 | `/// with different exit classes then proves that no constructor-selected` | delete | restates | restates |
| 2394 | `/// status can override the current typed code.` | delete | restates | restates |
| 2431 | ``/// `count` is owned by `ListEnvelope`; each distinct response shape owns`` | delete | duplicate | domain/list_envelope.rs:46 |
| 2432 | `/// only its collection key and the extras beside it.` | delete | duplicate | domain/list_envelope.rs:46 |
| 2463 | `/// Render the stable, greppable one-line text form:` | keep | contract | — |
| 2464 | `///` | keep | contract | — |
| 2465 | ``/// ```text`` | keep | doctest | — |
| 2466 | `/// <short_id> [<state>] gates: <key>=<status>,... unmet: <short_id>,... title: ` | keep | doctest | — |
| 2467 | ``/// ``` `` | keep | doctest | — |
| 2468 | `///` | keep | contract | — |
| 2469 | ``/// The `gates:` and `unmet:` sections each render `none` when empty, so the`` | keep | contract | — |
| 2470 | ``/// field order and separators are fixed regardless of content. `state` and`` | keep | contract | — |
| 2471 | ``/// each gate `status` use their canonical snake_case names; a gate whose`` | keep | contract | — |
| 2472 | ``/// named run record is absent renders `<key>=<status>(run-record-absent)`.`` | keep | contract | — |
| 2516 | `/// Render the two-line greppable text form:` | keep | contract | — |
| 2517 | `///` | keep | contract | — |
| 2518 | ``/// ```text`` | keep | doctest | — |
| 2519 | `/// by state: backlog=0 ready=1 in_progress=1 gated=0 done=2 rejected=1 archived` | keep | doctest | — |
| 2520 | `/// done 2/5 (40%)  open 1  rejected 1` | keep | doctest | — |
| 2521 | ``/// ``` `` | keep | doctest | — |
| 2522 | `///` | delete | separator | restates |
| 2523 | ``/// The `by state:` line lists every state as `<state>=<count>` in canonical`` | delete | duplicate | commands/query.rs:32 |
| 2524 | `/// order (states enumerated from the domain, not hardcoded), so its columns` | delete | duplicate | commands/query.rs:32 |
| 2525 | `/// are fixed regardless of which states are populated.` | delete | duplicate | commands/query.rs:32 |

## Part B

Old lines refer to `9aee8fecb`. For a partially retained line, the verdict applies to the removed text. The two restorations are included.

| old line | text (first 80 chars) | verdict |
|---|---|---|
| 2 | `//!` | restates |
| 3 | `//! This module provides consistent JSON output formatting for both success` | home output/emit.rs:80 |
| 4 | `//! and error cases, ensuring machine-readable output that works well with` | home output/emit.rs:83 |
| 5 | `//! AI agents and automation tools.` | restates |
| 70 | ``/// A column printed after `{id} \| {title}` in a human issue-list row.`` | home output.rs:108 |
| 77 | `/// The fields a human issue-list row shows.` | restates |
| 109 | `/// Rows with no reason lines.` | restore |
| 152 | ``/// Which run-status line [`render_gate_run_status`] renders.`` | restates |
| 181 | `/// The human findings block, split by destination stream.` | restates |
| 309 | `// ============================================================================` | restates |
| 310 | `// Output Context for Quiet Mode` | restates |
| 311 | `// ============================================================================` | restates |
| 326 | ``/// matches std's long-stable wording. `main`'s panic hook uses it to turn the`` | home main.rs:9 |
| 327 | ``/// remaining raw print sites' broken-pipe panic into [`ExitCode::BrokenPipe`].`` | home main.rs:9 |
| 338 | `// ============================================================================` | restates |
| 339 | `// JSON Output Types` | restates |
| 340 | `// ============================================================================` | restates |
| 342 | `/// The top-level success-envelope property carrying a success outcome's` | home schema.rs:86 |
| 343 | `/// warnings; the schema generator declares it for every success schema.` | home schema.rs:86 |
| 355 | `/// Create a new successful output with the given data` | restates |
| 364 | `/// Add a human-readable message to the JSON output.` | restates |
| 365 | `///` | restates |
| 366 | ``/// The message is injected as a top-level `"message"` field in the`` | home output.rs:356 |
| 367 | `/// serialized JSON object. If the data serializes to a non-object` | home output.rs:356 |
| 374 | ``/// Add the warnings listed as the top-level `warnings` array.`` | home output.rs:357 |
| 397 | `/// Error output with suggestions.` | restates |
| 407 | `/// Create an error whose code belongs to the registered vocabulary.` | restates |
| 408 | `///` | restates |
| 423 | ``/// Add the warnings listed beside `error`.`` | home output.rs:376 |
| 429 | `/// Add details to the error` | restates |
| 435 | `/// Add a suggestion to the error` | restates |
| 441 | `/// Add multiple suggestions to the error` | restates |
| 447 | `/// Serialize to JSON string with pretty formatting` | restore |
| 452 | `/// Return the process exit status selected by the envelope's error code.` | home output.rs:382 |
| 458 | `/// Error details including code, message, and suggestions` | restates |
| 461 | `/// Typed error code serialized using its registered wire spelling.` | home output.rs:554 |
| 463 | `/// Human-readable error message` | restates |
| 465 | `/// Optional additional error details` | restates |
| 468 | `/// Suggested actions to resolve the error` | restates |
| 473 | `// ============================================================================` | restates |
| 474 | `// Exit Codes` | restates |
| 475 | `// ============================================================================` | restates |
| 542 | `/// The process exit status.` | restates |
| 547 | `/// Get a description of what this exit code means` | restates |
| 586 | `/// The process exit status.` | restates |
| 595 | `// ============================================================================` | restates |
| 596 | `// Error Codes (JSON responses)` | restates |
| 597 | `// ============================================================================` | restates |
| 675 | `/// Return the process exit status associated with this error code.` | restates |
| 676 | `///` | restates |
| 677 | `/// The match is exhaustive so adding a member requires choosing its status.` | restates |
| 715 | `/// Return a concise description of the failure this member names.` | restates |
| 716 | `///` | restates |
| 717 | `/// The match is exhaustive so adding a member requires describing it.` | restates |
| 788 | ``/// Repo-relative path of the committed adopter reference for [`super::ErrorCode`` | restates |
| 791 | ``/// The command that renders [`ERROR_CODE_REFERENCE_PATH`] from [`super::ErrorCo`` | restates |
| 792 | `/// named in the conformance test's message so a stale reference carries its own` | restates |
| 793 | `/// repair.` | restates |
| 797 | `/// Render the complete machine-readable error-code vocabulary as adopter` | restates |
| 798 | `/// documentation.` | restates |
| 799 | `///` | restates |
| 800 | `/// Each row reads its wire spelling, meaning, and numeric exit status from` | restates |
| 801 | ``/// [`ErrorCode::as_str`], [`ErrorCode::description`], and`` | restates |
| 802 | ``/// [`ErrorCode::exit_code`] respectively. Iterating [`ErrorCode::ALL`] keeps th`` | restates |
| 843 | `/// Helper to create common error responses` | restates |
| 856 | `/// Build a JSON error for a blocked state transition.` | restates |
| 857 | `///` | restates |
| 858 | `/// This keeps machine-readable error shaping in the output layer while the` | home errors.rs:521 |
| 859 | `/// command layer returns typed blocker data.` | home errors.rs:521 |
| 920 | `// ============================================================================` | restates |
| 921 | `// Query Response Types` | restates |
| 922 | `// ============================================================================` | restates |
| 998 | ``/// Collection key of [`GraphDownstreamResponse`].`` | restates |
| 1001 | ``/// Collection key of [`IssueListResponse`].`` | restates |
| 1003 | ``/// Collection key of [`BlockedListResponse`].`` | restates |
| 1005 | ``/// Collection key of [`IssueSearchResponse`].`` | restates |
| 1011 | `/// Generic response for issue list queries (available, all, ready, etc.)` | home dispatch/query.rs:78 |
| 1012 | `/// Uses MinimalIssue for efficiency - contains only id, title, state, priority` | home domain/types.rs:630 |
| 1015 | ``/// Full-record response for `jit query … --full --json`.`` | home dispatch/query.rs:78 |
| 1016 | `///` | restates |
| 1017 | ``/// Where the default query shape ([`IssueListResponse`]) emits lean`` | home dispatch/issue.rs:79 |
| 1018 | ``/// [`MinimalIssue`] entries with no gate fields, `--full` hands back complete`` | home dispatch/issue.rs:79 |
| 1019 | ``/// stored [`Issue`] records, so the gate list appears under the storage names`` | home dispatch/issue.rs:79 |
| 1020 | ``/// `gates_required` / `gates_status` — the same shape `.jit/issues/<id>.json` `` | home dispatch/issue.rs:79 |
| 1021 | ``/// carries. The two shapes are declared side by side in `jit --schema` `` | home dispatch/issue.rs:79 |
| 1026 | ``/// Summary response for `jit issue search … --json` (no `--full`).`` | home dispatch/issue.rs:574 |
| 1027 | `///` | restates |
| 1028 | ``/// The [`IssueListResponse`] shape plus the echoed `query`: lean`` | home dispatch/issue.rs:576 |
| 1029 | ``/// [`MinimalIssue`] entries with no gate fields.`` | home dispatch/issue.rs:576 |
| 1032 | ``/// Full-record response for `jit issue search … --full --json`.`` | home dispatch/issue.rs:574 |
| 1033 | `///` | restates |
| 1034 | ``/// The search counterpart of [`IssueListFullResponse`]: complete stored`` | home dispatch/issue.rs:576 |
| 1035 | ``/// [`Issue`] records (gate list under the storage names `gates_required` /`` | home dispatch/issue.rs:576 |
| 1036 | ``/// `gates_status`) plus the echoed `query`. Declared alongside`` | home dispatch/issue.rs:576 |
| 1037 | ``/// [`IssueSearchResponse`] in `jit --schema`.`` | home dispatch/issue.rs:575 |
| 1072 | `/// Response for blocked query with reasons (minimal issue + reasons)` | home dispatch/query.rs:83 |
| 1075 | ``/// One [`BlockedListResponse`] reason string. A gate reason keeps the status`` | restates |
| 1085 | ``/// Envelope for every `issue status` id count, preserving argument order.`` | home dispatch/issue.rs:580 |
| 1088 | ``/// Response for `query blocked --full`: reason-enriched entries. Neither`` | home dispatch/query.rs:83 |
| 1089 | `/// blocked shape carries the issue's gate-list fields — a blocking gate` | home dispatch/query.rs:83 |
| 1090 | `/// appears only as a structured reason — so this command belongs to neither` | home dispatch/query.rs:83 |
| 1091 | `/// gate-field rule in the storage reference.` | home dispatch/query.rs:83 |
| 1133 | `// ============================================================================` | restates |
| 1134 | `// Graph Response Types` | restates |
| 1135 | `// ============================================================================` | restates |
| 1137 | ``/// Response for `graph rdeps` command`` | home dispatch/graph.rs:65 |
| 1168 | `// ============================================================================` | restates |
| 1169 | `// Issue Show Response` | restates |
| 1170 | `// ============================================================================` | restates |
| 1202 | `/// field of the serialized response. Carries the offending field name.` | restates |
| 1207 | `/// Render the named top-level fields of a serialized response as a single` | home output.rs:1100 |
| 1208 | `/// compact JSON object, preserving the requested order.` | home output.rs:1101 |
| 1209 | `///` | restates |
| 1210 | ``/// `value` must be a serialized JSON object. Each name is looked up by its key.`` | restates |
| 1226 | `// Build the object by hand so the requested key order is preserved` | home output.rs:1101 |
| 1227 | ``// regardless of whether `serde_json`'s `preserve_order` feature is enabled.`` | home output.rs:1102 |
| 1228 | ``// `Value::to_string` yields compact JSON for both the key and the value.`` | restates |
| 1237 | ``/// Render a resolved `jit config get` value as plain text.`` | restates |
| 1238 | `///` | restates |
| 1282 | `// ============================================================================` | restates |
| 1283 | `// Lean Issue Update / Show Summary Responses` | restates |
| 1284 | `// ============================================================================` | restates |
| 1355 | `// ============================================================================` | restates |
| 1356 | `// Lean Gate Run Summary` | restates |
| 1357 | `// ============================================================================` | restates |
| 1461 | `/// them for failed/error runs so diagnostics survive. Structured findings` | home output.rs:1309 |
| 1462 | `/// are retained regardless of status.` | home output.rs:1309 |
| 1499 | ``/// Shared latest/history envelope for `jit gate status`. Recorded entries use`` | home output/gate.rs:223 |
| 1546 | ``/// The findings view of `run`.`` | restates |
| 1562 | `// ============================================================================` | restates |
| 1563 | `// Document Response Types` | restates |
| 1564 | `// ============================================================================` | restates |
| 1571 | ``/// Response for `worktree store-divergence`: every record the two stores`` | home cli.rs:1737 |
| 1572 | `/// disagree about, beside the stores that were compared.` | home output.rs:1443 |
| 1589 | `/// REQ-05: the machine-readable status of a reused verdict is` | restates |
| 1590 | `/// distinguishable from a derived one and names the run behind it.` | restates |
| 1794 | `/// An empty container reports percent 0 and still enumerates every state.` | restates |
| 1824 | `/// Status markers (check marks, crosses, warning and info signs, circles,` | restates |
| 1825 | `/// status-colored squares). Type icons are a separate, allowed mechanism.` | restates |
| 1912 | `// 128 + SIGPIPE(13) = 141: the exit status a shell reports for a` | home output.rs:477 |
| 1913 | `// process terminated by SIGPIPE, adopted here without altering this` | home output.rs:478 |
| 1914 | `// process's own signal disposition.` | home output.rs:480 |
| 1920 | `// Labels and dependencies always serialize as arrays.` | restates |
| 1934 | `// A clean issue has no dangling deps, so the field is omitted from` | home commands/issue.rs:107 |
| 1935 | ``// the JSON entirely (`skip_serializing_if = "Vec::is_empty"`).`` | home commands/issue.rs:107 |
| 1937 | `// Unset lifecycle timestamps are omitted from the show shape.` | home commands/issue.rs:126 |
| 1962 | ``/// Seeds a dangling id through `InMemoryStorage`, bypassing commands, to`` | home commands/issue.rs:104 |
| 1963 | `/// model issue data edited externally or damaged by a merge.` | home commands/issue.rs:105 |
| 2023 | ``// Set -> appears in `jit issue show --json` (create/show parity).`` | home commands/issue.rs:94 |
| 2030 | `// Absent -> omitted (existing issues without the field stay clean).` | home commands/issue.rs:94 |
| 2057 | `// Required-but-never-run gate: status pending, last_run_at/exit_code null.` | home commands/issue.rs:12 |
| 2104 | `// A gate that has run: status from GateState, last_run_at/exit_code from` | home commands/issue.rs:13 |
| 2105 | `// the GateRunResult the state names.` | home commands/issue.rs:36 |
| 2233 | `// When data serializes to a JSON array (not object), message cannot be injected` | home output.rs:344 |
| 2234 | `// Verify the output is still valid JSON (the array), just without message.` | restates |
| 2243 | `// message is silently dropped for non-object payloads` | home output.rs:344 |
| 2414 | `/// Every generated row is composed from the vocabulary accessors used by` | home output.rs:739 |
| 2415 | `/// runtime envelopes, rather than from a second description or status map.` | home output.rs:739 |
| 2434 | `/// The wire-contract test above pins the declaration order; a new member also` | home output.rs:2209 |
| 2435 | `/// changes this projection until the committed page is regenerated.` | restates |
| 2466 | ``/// Every error code `main.rs` emits comes from `classify` or a typed `ErrorCode`` | restates |
| 2472 | `/// The process status is a semantic projection of the typed classification.` | home output.rs:382 |
| 2473 | `///` | restates |
| 2474 | ``/// Assigning an [`ErrorCode`] directly to the envelope makes a textual code`` | restates |
| 2475 | `/// representation fail at compile time. Changing between classifications` | restates |
| 2476 | `/// with different exit classes then proves that no constructor-selected` | restates |
| 2477 | `/// status can override the current typed code.` | restates |
| 2492 | `// ========================================================================` | restates |
| 2493 | `// Query Response Tests` | restates |
| 2494 | `// ========================================================================` | restates |
| 2518 | ``/// `count` is owned by `ListEnvelope`; each distinct response shape owns`` | home domain/list_envelope.rs:46 |
| 2519 | `/// only its collection key and the extras beside it.` | home domain/list_envelope.rs:46 |
| 2609 | `///` | restates |
| 2610 | ``/// The `by state:` line lists every state as `<state>=<count>` in canonical`` | home commands/query.rs:32 |
| 2611 | `/// order (states enumerated from the domain, not hardcoded), so its columns` | home commands/query.rs:32 |
| 2612 | `/// are fixed regardless of which states are populated.` | home commands/query.rs:32 |

## Edits:

```text
deleted L66
deleted L73
restored /// Rows with no reason lines. at L103
deleted L147
deleted L316 (sentence text)
deleted L317
deleted L328
deleted L329
deleted L349
deleted L350
deleted L351 (sentence text)
deleted L358
deleted L381
deleted L391
deleted L392
restored /// Serialize to JSON string with pretty formatting at L416
deleted L431
deleted L512
deleted L639
deleted L640
deleted L641
deleted L679
deleted L680
deleted L681
deleted L752
deleted L755
deleted L756
deleted L757
deleted L761
deleted L762
deleted L763
deleted L764
deleted L765
deleted L766 (sentence text)
deleted L819
deleted L820
deleted L821
deleted L822
deleted L957
deleted L960
deleted L962
deleted L964
deleted L970
deleted L971
deleted L974
deleted L975
deleted L976
deleted L977
deleted L978
deleted L979
deleted L980 (sentence text)
deleted L985
deleted L986
deleted L987
deleted L988
deleted L991
deleted L992
deleted L993
deleted L994
deleted L995
deleted L996
deleted L1031
deleted L1034 (sentence text)
deleted L1044
deleted L1047
deleted L1048
deleted L1049
deleted L1050
deleted L1092
deleted L1153 (sentence text)
deleted L1158
deleted L1159
deleted L1160
deleted L1161 (sentence text)
deleted L1177
deleted L1178
deleted L1179
deleted L1188
deleted L1189
deleted L1404 (sentence text)
deleted L1405
deleted L1442 (sentence text)
deleted L1509
deleted L1510
deleted L1759
deleted L1760 (sentence text)
deleted L1890
deleted L1891
deleted L2352
deleted L2353
deleted L2389
deleted L2390
deleted L2391
deleted L2392
deleted L2393
deleted L2394
deleted L2431
deleted L2432
deleted L2522
deleted L2523
deleted L2524
deleted L2525
```

`kept: 282, deleted: 90, restored: 2`

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
