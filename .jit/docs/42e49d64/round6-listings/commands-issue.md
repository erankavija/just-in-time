# crates/jit/src/commands/issue.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Line numbers are from `issue.rs` at dispatch. Homes use current line numbers. A keep row can include a sentence removed from that line, as recorded under Edits.

| Line | Text (first 80 chars) | Decision | Category or delete reason | Home |
|---:|---|---|---|---|
| 1 | //! Issue CRUD operations and lifecycle management | keep | orientation | |
| 10 | /// Per-gate view emitted in `issue show --json`. | keep | excluded | |
| 11 | /// | keep | excluded | |
| 12 | /// One entry per gate in the issue's `gates_required`. `status` reflects the | keep | excluded | |
| 13 | /// gate's [`GateState`] (or `pending` when none exists). `last_run_at` and | keep | excluded | |
| 14 | /// `exit_code` come from the gate's latest [`GateRunResult`] and are both | keep | excluded | |
| 15 | /// `null` when no run has been recorded; a manual gate's attestation is a run | keep | excluded | |
| 16 | /// whose `exit_code` is `null`. A gate whose state names a run with no record | keep | excluded | |
| 17 | /// keeps its status and carries that run as `absent_run_id`. | keep | excluded | |
| 20 | /// Gate key. | keep | excluded | |
| 22 | /// Gate status. | keep | excluded | |
| 24 | /// Timestamp of the gate's latest run, or `null` when never run. | keep | excluded | |
| 26 | /// Exit code of the gate's latest run, or `null` when never run. | keep | excluded | |
| 28 | /// The run the gate state names, when that run's record is absent. | keep | excluded | |
| 34 | /// Build the per-gate view for a single required gate. | delete | restates | restates |
| 35 | /// | delete | separator for deleted prose | restates |
| 36 | /// `latest` is the run named by `state`, loaded by the latest-run accessor. | delete | duplicate | gate_check.rs:1819 |
| 56 | /// A single unmet dependency, as projected into `issue show --json` and the | keep | excluded | |
| 57 | /// compact `issue status` view. | keep | excluded | |
| 58 | /// | keep | excluded | |
| 59 | /// A dependency is *unmet* when it is not effectively terminal (`Done`, | keep | excluded | |
| 60 | /// `Rejected`, or `Archived` retired from one of those — | keep | excluded | |
| 61 | /// [`Issue::is_effectively_terminal`]) — the exact same readiness test as | keep | excluded | |
| 62 | /// [`Issue::is_blocked`] and | keep | excluded | |
| 63 | /// [`query_ready`](crate::domain::queries::query_ready): an effectively termina | keep | excluded | |
| 64 | /// dependency unblocks its dependents, so it is never listed here. The shape is | keep | excluded | |
| 65 | /// the enriched `dependencies` entries (`id`, `short_id`, `title`, `state`), | keep | excluded | |
| 66 | /// carrying only what an orchestrator needs to see what is still blocking work. | keep | excluded | |
| 70 | /// Short ID (first 8 chars of the full UUID), for human-readable references. | keep | excluded | |
| 87 | /// Response for `issue show` command with enriched dependencies | keep | excluded | |
| 91 | /// Short ID (first 8 chars of the full UUID), for human-readable references. | keep | excluded | |
| 94 | /// Document directory slug chosen at creation; absent when none was. | keep | excluded | |
| 102 | /// Enriched dependency list with full metadata | keep | excluded | |
| 104 | /// Dependency ids in the stored `dependencies` array whose issue records | keep | excluded | |
| 105 | /// are absent. External edits or a merge can leave such references in the | keep | excluded | |
| 106 | /// repository; this view reports them rather than silently omitting them. | keep | excluded | |
| 109 | /// The subset of `dependencies` that are not yet met (not effectively terminal) | keep | excluded | |
| 110 | /// consistent with readiness — see [`UnmetDependency`]. Always an array, | keep | excluded | |
| 111 | /// empty when every dependency is effectively terminal (`Done`, `Rejected`, | keep | excluded | |
| 112 | /// or `Archived` from one of those) or there are none. | keep | excluded | |
| 114 | /// Per-gate view, one entry per required gate, enriched from each gate's | keep | excluded | |
| 115 | /// latest run. | keep | excluded | |
| 118 | /// The issue's document listing ([`DocumentOps::issue_documents`]). | keep | excluded | |
| 121 | /// Per-issue content format override; absent means the repo default applies. | keep | excluded | |
| 126 | /// When the issue FIRST entered `ready` (RFC 3339); absent when unset. | keep | excluded | |
| 129 | /// When the issue was FIRST claimed/assigned (RFC 3339); absent when unset. | keep | excluded | |
| 132 | /// When the issue FIRST reached `done` (RFC 3339); absent when unset. | keep | excluded | |
| 138 | /// Create from Issue with enriched dependencies and the issue's gate runs. | delete | restates | restates |
| 139 | /// | delete | separator for deleted prose | restates |
| 140 | /// `gate_runs` contains one latest run per gate, the | keep | contract | |
| 141 | /// [`LatestGateRuns::recorded`](crate::commands::LatestGateRuns::recorded) | keep | contract | |
| 142 | /// runs; [`Self::with_absent_runs`] marks the gates whose run is absent. | keep | contract | |
| 143 | /// Pass an empty slice when no gate state names a recorded run. | keep | contract | |
| 144 | /// | delete | separator for deleted prose | restates |
| 145 | /// `enriched_deps` contains only ids that resolve to stored issues. A | delete | duplicate | issue.rs:537 |
| 146 | /// missing target can result from an external edit or a merge that leaves | delete | duplicate | issue.rs:101 |
| 147 | /// the issue records inconsistent. This constructor compares the enriched | delete | duplicate | issue.rs:101 |
| 148 | /// list with `issue.dependencies` and reports unresolved ids through | delete | duplicate | issue.rs:101 |
| 149 | /// `dangling_dependency_ids`. | delete | duplicate | issue.rs:101 |
| 178 | // Unmet by the one predicate `Issue::is_blocked` and the transition | delete | duplicate | issue.rs:53 |
| 179 | // blockers apply. Dangling ids are reported separately above rather than | delete | duplicate | issue.rs:101 |
| 180 | // projected here. | delete | duplicate | issue.rs:101 |
| 204 | // The stored references alone; `show_response` lists the directory. | keep | contract | |
| 220 | /// Mark each gate of `absent` with the run its state names, whose record | delete | duplicate | gate_check.rs:1824 |
| 221 | /// is absent. | delete | duplicate | gate_check.rs:1824 |
| 233 | /// Compact orchestration status for one issue: where it stands in one glance. | keep | excluded | |
| 234 | /// | keep | excluded | |
| 235 | /// This is the small shape behind `jit issue status` (text one-liner and | keep | excluded | |
| 236 | /// `--json` object). It projects an [`IssueShowResponse`] down to the fields an | keep | excluded | |
| 237 | /// agent reconstructs by hand when it only needs "state, per-gate status, and | keep | excluded | |
| 238 | /// what is still blocking": `state`, a `{key, status}` entry per required gate | keep | excluded | |
| 239 | /// (b1586c0d convention), and the `short_id`s of the [unmet | keep | excluded | |
| 240 | /// dependencies]\(UnmetDependency). It carries no run history, description, or | keep | excluded | |
| 241 | /// enriched dependency metadata. | keep | excluded | |
| 242 | /// | keep | excluded | |
| 243 | /// # Examples | keep | excluded | |
| 244 | /// | keep | excluded | |
| 245 | /// \`\`\` | keep | excluded | |
| 246 | /// use jit::domain::identity::GateKey; | keep | excluded | |
| 247 | /// use jit::domain::{GateStatus, Issue, State}; | keep | excluded | |
| 248 | /// use jit::commands::{IssueShowResponse, IssueStatusResponse}; | keep | excluded | |
| 249 | /// | keep | excluded | |
| 250 | /// let id = jit::test_utils::issue_id(1); | keep | excluded | |
| 251 | /// let mut issue = Issue::draft(id, "Build parser".into(), "Body".into()); | keep | excluded | |
| 252 | /// issue.state = State::Ready; | keep | excluded | |
| 253 | /// let gate: GateKey = "tests".parse().unwrap(); | keep | excluded | |
| 254 | /// issue.gates_required = vec![gate.clone()]; | keep | excluded | |
| 255 | /// let show = IssueShowResponse::from_issue(issue, vec![], &[]); | keep | excluded | |
| 256 | /// | keep | excluded | |
| 257 | /// let status = IssueStatusResponse::from_show(&show); | keep | excluded | |
| 258 | /// assert_eq!(status.state, State::Ready); | keep | excluded | |
| 259 | /// assert_eq!(status.gates.len(), 1); | keep | excluded | |
| 260 | /// assert_eq!(status.gates[0].key, gate); | keep | excluded | |
| 261 | /// assert_eq!(status.gates[0].status, GateStatus::Pending); | keep | excluded | |
| 262 | /// assert!(status.unmet_dependencies.is_empty()); | keep | excluded | |
| 263 | /// | keep | excluded | |
| 264 | /// // The one-line render is stable and greppable; empty sections read `none`. | keep | excluded | |
| 265 | /// let line = status.to_line(); | keep | excluded | |
| 266 | /// assert!(line.contains("[ready]")); | keep | excluded | |
| 267 | /// assert!(line.contains("gates: tests=pending")); | keep | excluded | |
| 268 | /// assert!(line.contains("unmet: none")); | keep | excluded | |
| 269 | /// assert!(line.ends_with("title: Build parser")); | keep | excluded | |
| 270 | /// \`\`\` | keep | excluded | |
| 273 | /// Short ID (first 8 chars of the full UUID). | keep | excluded | |
| 276 | /// One entry per required gate, `{key, status}` only. | keep | excluded | |
| 278 | /// Short ids of the dependencies that are not yet met (not effectively terminal | keep | excluded | |
| 279 | /// consistent with readiness. Empty when nothing is blocking. | keep | excluded | |
| 285 | /// Project a full [`IssueShowResponse`] down to the compact status shape. | delete | restates | restates |
| 309 | /// Per-required-gate readiness entry in `issue status`. | keep | excluded | |
| 310 | /// | keep | excluded | |
| 311 | /// Reports one required gate's authoritative per-issue [`GateStatus`] so a | keep | excluded | |
| 312 | /// `--json` consumer can distinguish a gate that | keep | excluded | |
| 313 | /// ran and failed from one that has never run/attested, both of which map to | keep | excluded | |
| 314 | /// the single nonzero exit code of `issue status`. | keep | excluded | |
| 319 | /// The run the gate state names, when the view read that run's record and | keep | excluded | |
| 320 | /// found it absent. | keep | excluded | |
| 326 | /// Build the `{key, status}` entry for one required gate: its recorded | delete | duplicate | issue.rs:12 |
| 327 | /// [`GateState`] status, or `pending` when no run or attestation exists. | delete | duplicate | issue.rs:12 |
| 328 | /// | delete | separator for deleted prose | restates |
| 329 | /// Centralizes the pending-default so the compact `gates` projection shared | delete | stale centralization claim | issue.rs:12 |
| 330 | /// by `issue status` and `issue show --summary` matches the status the full | delete | stale centralization claim | issue.rs:12 |
| 331 | /// [`GateView`] reports for the same gate. | delete | stale centralization claim | issue.rs:12 |
| 341 | /// How `update_issue` should apply a new description value. | delete | restates | restates |
| 342 | /// | delete | separator for deleted prose | restates |
| 343 | /// `Replace` overwrites the existing description entirely (`--description` / | delete | duplicate | cli.rs:785 |
| 344 | /// `--description-file`). `Append` adds text to the end of whatever | keep | contract | |
| 345 | /// description already exists (`--append-description` / | keep | contract | |
| 346 | /// `--append-description-file`), separated by exactly one blank line; when | keep | contract | |
| 347 | /// the existing description is empty the result is just the new text, with | keep | contract | |
| 348 | /// no leading blank line. | keep | contract | |
| 365 | /// Gate and assignee changes an `issue update` applies, in this order, before | keep | contract | |
| 366 | /// its field changes. `unassign` takes precedence over `assignee`. | keep | contract | |
| 397 | /// Derive deletion, dependent-edge cleanup, and resulting automatic readiness | delete | restates operations | restates |
| 398 | /// transitions from one captured active graph and its declarations. | delete | duplicate capture contract | validate.rs:481 |
| 466 | /// The issue as persisted by creation, with its advisory findings. | keep | contract | |
| 470 | /// Local-rule findings, then graph-rule findings. | keep | contract | |
| 474 | /// The issue as persisted by a mutation, with its advisory warnings. | keep | contract | |
| 513 | /// Resolve a full issue ID or unique prefix in this repository. | delete | duplicate | storage/mod.rs:261 |
| 549 | // REQ-02: when `--type` was explicitly provided, hard-reject an undeclared | keep | contract | |
| 550 | // kind through the SAME rule engine the write uses | keep | contract | |
| 551 | // (`type-hierarchy-known`), which only warns on the normal path. | keep | contract | |
| 552 | // Scoped to the explicit-type path so non-`--type` writes keep warn-only | keep | contract | |
| 553 | // behavior; runs before the write so a bad type changes nothing. | keep | contract | |
| 580 | /// Build the [`IssueShowResponse`] for one | delete | restates | restates |
| 581 | /// already-loaded issue: enriched dependencies, gate runs, and the | delete | restates | restates |
| 582 | /// documents every reader reports ([`DocumentOps::issue_documents`]). | delete | duplicate | document.rs:188 |
| 594 | /// The [`IssueShowResponse`](crate::commands::IssueShowResponse) of | delete | restates | restates |
| 595 | /// `issue` with its enriched dependencies and latest gate runs, marking | delete | duplicate | issue.rs:111 |
| 596 | /// each gate whose named run record is absent. | delete | duplicate | issue.rs:16 |
| 612 | /// Build the compact [`IssueStatusResponse`] | delete | restates | restates |
| 613 | /// for one already-loaded issue. | delete | restates | restates |
| 614 | /// | delete | separator for deleted prose | restates |
| 615 | /// Loads the issue's enriched dependencies and gate runs, builds the full | delete | duplicate | issue.rs:219 |
| 616 | /// [`IssueShowResponse`], and projects it | delete | duplicate | issue.rs:219 |
| 617 | /// down to the compact status shape — so the projection is byte-for-byte the | delete | duplicate | issue.rs:219 |
| 618 | /// same one `jit issue show`/`jit issue status` produce. | delete | duplicate | issue.rs:219 |
| 631 | /// Note: This function has 9 parameters (exceeds clippy's 7-parameter guideline | delete | stale parameter count | history |
| 632 | /// This is intentional because: | delete | narration | history |
| 633 | /// - Each parameter corresponds to a distinct CLI flag (--title, --desc, --prio | delete | stale CLI mapping | history |
| 634 | /// - Grouping into a struct would obscure the 1:1 CLI mapping | delete | hypothetical alternative | history |
| 635 | /// - All parameters are optional (except id), making a builder pattern overkill | delete | hypothetical alternative | history |
| 636 | /// - The function is only called from CLI parsing, not used as a general API | delete | stale caller claim | history |
| 647 | // Tri-state: `None` leaves the field unchanged; `Some(None)` clears the | delete | moved to the update entry point | issue.rs:645 |
| 648 | // override back to repo-default inheritance; `Some(Some(fmt))` sets it. | delete | moved to the update entry point | issue.rs:645 |
| 672 | /// [`Self::update_issue`] combined with `local` gate and assignee changes, | keep | contract | |
| 673 | /// published as one mutation: either every requested change applies or | keep | contract | |
| 674 | /// none does. Returns the issue as persisted by the mutation. | keep | contract | |
| 716 | /// Confirm operator intent for the destructive `jit issue delete` command | keep | evidence | |
| 717 | /// (jit:0daba57d). | keep | evidence | |
| 718 | /// | keep | contract | |
| 719 | /// Deletion is disabled by default: the caller must pass | keep | contract | |
| 720 | /// `allowed = true`, which the CLI dispatch derives from the process | keep | contract | |
| 721 | /// environment (`JIT_ALLOW_DELETION=1`). Reading that environment variable | keep | contract | |
| 722 | /// is left to the caller — mirroring `resolve_gate_key`'s | keep | rationale | |
| 723 | /// already-resolved-input pattern — so this stays a pure decision, testable | keep | rationale | |
| 724 | /// without mutating global process state. Returns | keep | rationale | |
| 725 | /// [`DeletionNotConfirmedError`] (classified by `output::failure::classify` as | delete | duplicate | errors.rs:207 |
| 726 | /// `ExitCode::InvalidArgument`, exit code 2) rather than performing the | delete | duplicate | errors.rs:207 |
| 727 | /// delete when `allowed` is `false`; the resolved `id` names the refused deleti | delete | duplicate | errors.rs:207 |
| 740 | /// Delete the issue `requested` resolves to, once `allowed` confirms | delete | duplicate | issue.rs:678 |
| 741 | /// operator intent ([`Self::confirm_deletion_allowed`]). | delete | duplicate | issue.rs:678 |
| 742 | /// | delete | separator for deleted prose | restates |
| 743 | /// Returns the deleted id and any warnings (e.g., lease warnings). | delete | duplicate lease contract | commands/mod.rs:838 |
| 744 | /// | delete | separator for deleted prose | restates |
| 745 | /// Also removes `id` from the stored dependencies of every issue that | keep | contract | |
| 746 | /// referenced it. The requested issue's lease is checked; the dependent | keep | contract | |
| 747 | /// rewrites are part of the same deletion and do not check each dependent's | keep | contract | |
| 748 | /// lease. The dependent rewrites, deletion, tombstone, and audit events | keep | contract | |
| 749 | /// publish through one redo record. `jit dep rm` matches stored dependency | keep | contract | |
| 750 | /// ids without resolving their targets, and `jit issue show --json` reports | delete | duplicate | dependency.rs:353 |
| 751 | /// ids whose target records are absent. These behaviors make externally | delete | duplicate | issue.rs:101 |
| 752 | /// edited or merge-damaged repository data inspectable and repairable. | delete | duplicate | issue.rs:101 |
| 775 | // Claims coordination is acquired before repository serialization; | delete | duplicate lock order | storage/claim_coordinator.rs:593 |
| 776 | // the target and policy are then re-resolved from the held image. | delete | restates | restates |
| 814 | /// Reject an issue, recording `reason` as a label under the namespace that | keep | contract | |
| 815 | /// declares the [`NamespaceRole::RejectionReason`](crate::domain::NamespaceRole | keep | contract | |
| 816 | /// role, and promoting each dependent it unblocks, all in one redo record. | keep | contract | |
| 817 | /// A `reason` that cannot form a label value, or that no single declaring | keep | contract | |
| 818 | /// namespace can record, is refused before anything is written. Rejection | keep | contract | |
| 819 | /// bypasses rule enforcement, so other label-rule findings surface as | keep | contract | |
| 820 | /// warnings. | keep | contract | |
| 866 | // The captured claim owns the precheck capture/checker/recapture loop so | delete | duplicate | commands/mod.rs:1055 |
| 867 | // checker success and coordinator evidence cannot be applied to a | delete | duplicate | commands/mod.rs:1055 |
| 868 | // different captured source state. | delete | duplicate | commands/mod.rs:1055 |
| 896 | /// Claim the highest-priority ready issue matching `filter`, a | keep | contract | |
| 897 | /// [`QueryFilter`](crate::query_engine::QueryFilter) expression. | keep | contract | |
| 898 | /// | keep | contract | |
| 899 | /// The filter is parsed before anything is claimed; a parse failure is an | keep | contract | |
| 900 | /// [`InvalidArgumentError`](crate::errors::InvalidArgumentError). | keep | contract | |
| 934 | /// Move an `InProgress` or `Gated` issue whose gates all passed to `Done` | keep | contract | |
| 935 | /// through the transition a `done` request takes, with the readiness | keep | contract | |
| 936 | /// corrections its dependents need, in one redo record. | keep | contract | |
| 1131 | /// Enforcement off, plus the type vocabulary these tests assert on: an | delete | restates fixture | restates |
| 1132 | /// explicit `--type` is accepted or rejected against what this | delete | restates fixture | restates |
| 1133 | /// configuration declares. | delete | restates fixture | restates |
| 1141 | /// `reason` as the label the scenario vocabulary records it under. | delete | restates | restates |
| 1149 | /// A repository with leases off whose namespaces each declare the | delete | restates fixture | restates |
| 1150 | /// rejection-reason role. | delete | restates fixture | restates |
| 1484 | // Assign while the dependency is still open. The issue remains Backlog | keep | rationale | |
| 1485 | // (a full claim here would exit 4 on the blocked in_progress transition). | keep | rationale | |
| 1538 | /// Claiming an issue assigned to another identity fails and names its | keep | evidence | |
| 1539 | /// current holder; a claim by that holder succeeds (jit:30a3b5c1). | keep | evidence | |
| 2397 | // Index lookups made by deleting a Done target with `dependents` | keep | rationale | |
| 2398 | // dependents, each also depending on `dependencies - 1` Done issues. | keep | rationale | |
| 2420 | // Half are promoted once unblocked; half need no transition. | keep | rationale | |
| 2466 | // A stale backlog issue a whole-repository readiness pass would | keep | rationale | |
| 2467 | // promote, and a transitive dependent of the target. | keep | rationale | |
| 2824 | // Snapshot AFTER the add so we isolate the removal's event. | delete | restates | restates |
| 2934 | // --- jit:f847df3f: delete must not leave dangling dependency edges ----- | keep | evidence | |
| 2938 | // A depends on B. Deleting B must remove B's id from A's stored | keep | evidence | |
| 2939 | // `dependencies`, not just B's own file — otherwise A is left with a | keep | evidence | |
| 2940 | // dangling edge that corrupts the graph (jit:f847df3f). | keep | evidence | |
| 2973 | // The cascade edit is itself event-logged (in addition to the | keep | evidence | |
| 2974 | // `issue_deleted` event for B), preserving @/inv/event-log. | keep | evidence | |
| 3011 | // After deleting a dependency through the executor, `jit validate` | keep | evidence | |
| 3012 | // must not report "depends on ... which does not exist" (jit:f847df3f). | keep | evidence | |
| 3074 | /// Seeds a stored dependency id without a target through `InMemoryStorage`, | keep | rationale | |
| 3075 | /// bypassing commands to model externally edited or merge-damaged data. | keep | rationale | |
| 3689 | /// Move a `Done` blocker back to `InProgress`, optionally with a `Ready` | keep | contract | |
| 3690 | /// dependent; returns the session opens the update took and the | keep | contract | |
| 3691 | /// dependent's state. | keep | contract | |
| 3746 | /// Reject a blocker with `reason`, optionally blocking a `Backlog` | keep | contract | |
| 3747 | /// dependent; returns the session opens the rejection took and the | keep | contract | |
| 3748 | /// dependent's state. | keep | contract | |
| 4075 | /// Reject `reason` in a repository declaring `config`, asserting the | keep | contract | |
| 4076 | /// refusal writes nothing, and answer the error. | keep | contract | |
| 4181 | // The declarations change after any read that precedes the mutation | delete | duplicate race timing | test_helpers.rs:310 |
| 4182 | // session and before the session captures. | delete | duplicate race timing | test_helpers.rs:310 |

## Part B

Old line numbers refer to `c99fc88ee`. The table includes removals from earlier passes and this audit.

| Old line | Text (first 80 chars) | Verdict |
|---:|---|---|
| 34 | /// Build the per-gate view for a single required gate. | restates |
| 35 | /// | restates |
| 36 | /// `latest` is the run named by `state`, loaded by the latest-run accessor. | home gate_check.rs:1819 |
| 138 | /// Create from Issue with enriched dependencies and the issue's gate runs. | restates |
| 139 | /// | restates |
| 144 | /// | restates |
| 145 | /// `enriched_deps` contains only ids that resolve to stored issues. A | home issue.rs:537 |
| 146 | /// missing target can result from an external edit or a merge that leaves | home issue.rs:101 |
| 147 | /// the issue records inconsistent. This constructor compares the enriched | home issue.rs:101 |
| 148 | /// list with `issue.dependencies` and reports unresolved ids through | home issue.rs:101 |
| 149 | /// `dangling_dependency_ids`. | home issue.rs:101 |
| 178 | // Unmet by the one predicate `Issue::is_blocked` and the transition | home issue.rs:53 |
| 179 | // blockers apply. Dangling ids are reported separately above rather than | home issue.rs:101 |
| 180 | // projected here. | home issue.rs:101 |
| 220 | /// Mark each gate of `absent` with the run its state names, whose record | home gate_check.rs:1824 |
| 221 | /// is absent. | home gate_check.rs:1824 |
| 285 | /// Project a full [`IssueShowResponse`] down to the compact status shape. | restates |
| 326 | /// Build the `{key, status}` entry for one required gate: its recorded | home issue.rs:12 |
| 327 | /// [`GateState`] status, or `pending` when no run or attestation exists. | home issue.rs:12 |
| 328 | /// | restates |
| 329 | /// Centralizes the pending-default so the compact `gates` projection shared | home issue.rs:12 |
| 330 | /// by `issue status` and `issue show --summary` matches the status the full | home issue.rs:12 |
| 331 | /// [`GateView`] reports for the same gate. | home issue.rs:12 |
| 341 | /// How `update_issue` should apply a new description value. | restates |
| 342 | /// | restates |
| 343 | /// `Replace` overwrites the existing description entirely (`--description` / | home cli.rs:785 |
| 344 | /// `--description-file`). `Append` adds text to the end of whatever | home cli.rs:785 |
| 356 | /// Apply this operation against an existing description, returning the | restates |
| 357 | /// resulting description text. | restates |
| 399 | /// Derive deletion, dependent-edge cleanup, and resulting automatic readiness | restates |
| 400 | /// transitions from one captured active graph and its declarations. | home validate.rs:481 |
| 483 | /// The id a deletion removed, with its advisory warnings. | restates |
| 490 | /// Issue lifecycle operations of a [`CommandExecutor`]. | restates |
| 511 | /// The issue-lifecycle family. | restates |
| 518 | /// Resolve a full issue ID or unique prefix in this repository. | home storage/mod.rs:261 |
| 571 | /// Get enriched dependency information for an issue. | restates |
| 572 | /// | restates |
| 573 | /// Only ids that resolve to a stored issue are returned. External edits or | restore |
| 574 | /// a merge can leave a stored dependency id without a target record; | home issue.rs:101 |
| 575 | /// [`IssueShowResponse::from_issue`](crate::commands::IssueShowResponse::from_i | home issue.rs:101 |
| 576 | /// reports that id through `dangling_dependency_ids` instead of hiding it. | home issue.rs:101 |
| 591 | /// Build the [`IssueShowResponse`] for one | restates |
| 592 | /// already-loaded issue: enriched dependencies, gate runs, and the | restates |
| 593 | /// documents every reader reports ([`DocumentOps::issue_documents`]). | home document.rs:188 |
| 605 | /// The [`IssueShowResponse`](crate::commands::IssueShowResponse) of | restates |
| 606 | /// `issue` with its enriched dependencies and latest gate runs, marking | home issue.rs:111 |
| 607 | /// each gate whose named run record is absent. | home issue.rs:16 |
| 623 | /// Build the compact [`IssueStatusResponse`] | restates |
| 624 | /// for one already-loaded issue. | restates |
| 625 | /// | restates |
| 626 | /// Loads the issue's enriched dependencies and gate runs, builds the full | home issue.rs:219 |
| 627 | /// [`IssueShowResponse`], and projects it | home issue.rs:219 |
| 628 | /// down to the compact status shape — so the projection is byte-for-byte the | home issue.rs:219 |
| 629 | /// same one `jit issue show`/`jit issue status` produce. | home issue.rs:219 |
| 642 | /// Update issue fields. | restates |
| 643 | /// | restates |
| 644 | /// Note: This function has 9 parameters (exceeds clippy's 7-parameter guideline | history |
| 645 | /// This is intentional because: | history |
| 646 | /// - Each parameter corresponds to a distinct CLI flag (--title, --desc, --prio | history |
| 647 | /// - Grouping into a struct would obscure the 1:1 CLI mapping | history |
| 648 | /// - All parameters are optional (except id), making a builder pattern overkill | history |
| 649 | /// - The function is only called from CLI parsing, not used as a general API | history |
| 660 | // Tri-state: `None` leaves the field unchanged; `Some(None)` clears the | home issue.rs:645 |
| 661 | // override back to repo-default inheritance; `Some(Some(fmt))` sets it. | home issue.rs:645 |
| 687 | /// none does. Returns the issue as persisted by the mutation. | home issue.rs:446 |
| 737 | /// without mutating global process state. Returns | home errors.rs:207 |
| 738 | /// [`DeletionNotConfirmedError`] (classified by `output::failure::classify` as | home errors.rs:207 |
| 739 | /// `ExitCode::InvalidArgument`, exit code 2) rather than performing the | home errors.rs:207 |
| 740 | /// delete when `allowed` is `false`; the resolved `id` names the refused deleti | home errors.rs:207 |
| 753 | /// Delete the issue `requested` resolves to, once `allowed` confirms | home issue.rs:678 |
| 754 | /// operator intent ([`Self::confirm_deletion_allowed`]). | home issue.rs:678 |
| 755 | /// | restates |
| 756 | /// Returns the deleted id and any warnings (e.g., lease warnings). | home commands/mod.rs:838 |
| 757 | /// | restates |
| 762 | /// publish through one redo record. `jit dep rm` matches stored dependency | home dependency.rs:353 |
| 763 | /// ids without resolving their targets, and `jit issue show --json` reports | home dependency.rs:353 |
| 764 | /// ids whose target records are absent. These behaviors make externally | home issue.rs:101 |
| 765 | /// edited or merge-damaged repository data inspectable and repairable. | home issue.rs:101 |
| 788 | // Claims coordination is acquired before repository serialization; | home storage/claim_coordinator.rs:593 |
| 789 | // the target and policy are then re-resolved from the held image. | restates |
| 854 | /// Assign an issue to someone. | restates |
| 855 | /// | restates |
| 856 | /// Returns the persisted issue and any lease warnings. | home commands/mod.rs:838 |
| 874 | /// Claim an issue for `assignee`. | restates |
| 875 | /// | restates |
| 876 | /// Returns the persisted issue. | home issue.rs:446 |
| 885 | // The captured claim owns the precheck capture/checker/recapture loop so | home commands/mod.rs:1055 |
| 886 | // checker success and coordinator evidence cannot be applied to a | home commands/mod.rs:1055 |
| 887 | // different captured source state. | home commands/mod.rs:1055 |
| 1150 | /// Enforcement off, plus the type vocabulary these tests assert on: an | restates |
| 1151 | /// explicit `--type` is accepted or rejected against what this | restates |
| 1152 | /// configuration declares. | restates |
| 1160 | /// `reason` as the label the scenario vocabulary records it under. | restates |
| 1168 | /// A repository with leases off whose namespaces each declare the | restates |
| 1169 | /// rejection-reason role. | restates |
| 1216 | /// Seed one issue in `state` that depends on `dependencies`. | restates |
| 1231 | /// The status projection carries the issue's per-gate status and its | home issue.rs:220 |
| 1232 | /// non-terminal dependencies as unmet. | home issue.rs:220 |
| 1369 | // Define a manual precheck gate | restates |
| 1388 | // Create issue with precheck gate | restates |
| 1399 | // Try to claim the issue - should fail because precheck hasn't passed | restates |
| 1411 | // Verify issue is still ready, not in_progress | restates |
| 1436 | // Define a manual precheck gate | restates |
| 1455 | // Create issue with precheck gate | restates |
| 1466 | // Pass the precheck manually | restates |
| 1486 | // Verify issue transitioned to in_progress and is assigned | restates |
| 1492 | /// REQ-01: an issue assigned to X while its dependency was still open | restore |
| 1493 | /// (leaving the issue Backlog and blocked) must be claimable by that SAME | restore |
| 1494 | /// assignee once the dependency reaches a terminal state, instead of | restore |
| 1495 | /// hard-failing with "already assigned". This is the assign-then-claim | restore |
| 1496 | /// promotion sequence container stewardship produces. | restore |
| 1519 | // Assign while the dependency is still open. The issue remains Backlog | restates |
| 1532 | // Complete the dependency: this auto-promotes the dependent to Ready. | restates |
| 1555 | // Claim as the SAME assignee: must proceed rather than erroring. | restates |
| 1575 | /// REQ-02: claiming an issue already assigned to a DIFFERENT assignee must | restates |
| 1768 | // Create issue with gates | restates |
| 1774 | // Add gates that haven't been passed | restates |
| 1784 | // Transition to Rejected should succeed without passing gates | restates |
| 1791 | // Verify state is Rejected | restates |
| 1808 | // Create dependency | restates |
| 1810 | dep.state = State::InProgress; // Not done | restates |
| 1814 | // Create issue that depends on it | restates |
| 1817 | issue.state = State::Backlog; // Blocked | restates |
| 1821 | // Transition to Rejected should succeed even with unmet dependencies | restates |
| 1828 | // Verify state is Rejected | restates |
| 1845 | // Create issue with unpassed gates | restates |
| 1855 | // Transition to Done should fail (gates not passed) | restates |
| 1862 | // Verify state transitioned to Gated (not Done) | restates |
| 1899 | /// The CLI path `jit issue update <id> --state done` goes through | history |
| 1900 | /// `update_issue`. A pure retry (no field edits) on an already-gated issue | restore |
| 1901 | /// must be a no-op for the audit log and timestamp. | restore |
| 1923 | // First done attempt: genuine transition to Gated. | restates |
| 1944 | // Pure retry via update_issue (all fields None) must not save or log. | restates |
| 1973 | /// `content_format` update is tri-state: `None` leaves it unchanged, | home issue.rs:645 |
| 1974 | /// `Some(Some(fmt))` sets the override, and `Some(None)` clears it back to | home issue.rs:645 |
| 1975 | /// repo-default inheritance. The CLI maps `--content-format inherit` to the | home cli.rs:897 |
| 1976 | /// clear case — this is the only path back to `None` after an override was set. | home cli.rs:897 |
| 1995 | // Set the override to Html. | restates |
| 2020 | // `None` leaves it unchanged (e.g. a title-only edit). | restates |
| 2046 | // `Some(None)` clears back to inherit. | restates |
| 2073 | /// A gate-blocked `--state done` that *also* carries field edits must still | restore |
| 2074 | /// persist those edits (they must not be silently dropped), while not | restore |
| 2075 | /// logging a spurious `gated -> gated` state-change event. | restore |
| 2098 | // Move to Gated via a first blocked done attempt. | restates |
| 2116 | // Retry done together with a title edit on the already-gated issue. | restates |
| 2137 | // The persisted title edit is event-logged (no spurious gated -> gated | restates |
| 2138 | // state-change event, but the field edit itself must be recorded). | restates |
| 2161 | /// Providing an edit flag whose value matches the current value (e.g. | restore |
| 2162 | /// `--title <same>`) is a semantic no-op and must not bump `updated_at` or | restore |
| 2163 | /// emit an event on a gate-blocked `--state done` retry. | restore |
| 2186 | // First blocked done attempt: transition to Gated. | restates |
| 2206 | // Retry with the SAME title value: no real change, so it must be a no-op. | restates |
| 2253 | // No fields and no state change: pure no-op. | restates |
| 2298 | // A real description edit must be captured in the event log, not only | restates |
| 2299 | // state transitions (mirrors the bulk-update event-logging contract). | restates |
| 2394 | // Deletion is a state change and must be captured in the event log. | restates |
| 2847 | // Adding a dependency edits `A`; the change must be event-logged. | restates |
| 2902 | // Snapshot AFTER the add so we isolate the removal's event. | restates |
| 2906 | // Removing a dependency edits `A`; the change must be event-logged. | restates |
| 2929 | // The CLI `jit dep rm` path goes through the plural `remove_dependencies`, | home dependency.rs:156 |
| 2930 | // which must also event-log the edit. | restates |
| 2977 | // Removing an edge that is not present must not persist (no `updated_at` | restates |
| 2978 | // bump) and must not append an event, both for the single and bulk paths. | restates |
| 2992 | // B exists but A does NOT depend on it, so removing B from A is a no-op. | restates |
| 3022 | // A depends on B. Deleting B must remove B's id from A's stored | restates |
| 3200 | /// Seeds the issue through `InMemoryStorage`, bypassing commands, so its | home issue.rs:3018 |
| 3201 | /// unresolved stored id models an external edit or merge-damaged data. | home issue.rs:3018 |
| 3306 | /// REQ-02: an explicit `--type` whose kind IS declared in the configured | restates |
| 3307 | /// `[type_hierarchy]` is accepted and the canonical `type:<kind>` label is | restates |
| 3308 | /// written. Acceptance is decided by the rule engine: the | home issue.rs:520 |
| 3309 | /// `type-hierarchy-known` rule produces no finding for a declared | home issue.rs:520 |
| 3310 | /// kind, the SAME validation layer the write path uses. | home issue.rs:520 |
| 3322 | // The kind the fixture repository declares at the leaf level, read from | restates |
| 3323 | // the declaration it was configured from. | restates |
| 3350 | /// REQ-02: an explicit `--type` whose kind is NOT declared is hard-rejected | home issue.rs:520 |
| 3351 | /// through the existing rule engine (the `type-hierarchy-known` | home issue.rs:520 |
| 3352 | /// finding), surfacing as a `ValidationFailedError` (exit 4) and persisting | home output/failure.rs:924 |
| 3353 | /// nothing — NOT via a parallel config containment check. | home issue.rs:524 |
| 3392 | /// REQ-02: `issue update --type <declared>` is accepted via the rule engine | restates |
| 3393 | /// and leaves exactly one canonical `type:` label. | restates |
| 3436 | /// REQ-02: `issue update --type <undeclared>` is hard-rejected through the | restates |
| 3437 | /// rule engine (mirroring create), as a `ValidationFailedError`. | restates |
| 3487 | // Create dependency issue that is Done | restates |
| 3493 | // Create issue in Backlog that depends on the Done dependency | restates |
| 3500 | // Manually transition to Ready should succeed (dependency is done) | restates |
| 3503 | None,               // title | restates |
| 3504 | None,               // description | restates |
| 3505 | None,               // priority | restates |
| 3506 | Some(State::Ready), // state | restates |
| 3507 | vec![],             // add_labels | restates |
| 3508 | vec![],             // remove_labels | restates |
| 3511 | false, // force | restates |
| 4285 | // The declarations change after any read that precedes the mutation | home test_helpers.rs:310 |
| 4286 | // session and before the session captures. | home test_helpers.rs:310 |

## Edits

Only `crates/jit/src/commands/issue.rs` was edited. `git diff --check` passed. I verified byte-identical code and attributes against dispatch, and byte-identical protected documentation and evidence pointer counts against `c99fc88ee`. The changes are uncommitted. Build, test, and runtime schema verification remain with the lead.

Deletion locations refer to the audit input. Restoration locations refer to the edited file.

```text
deleted L34
deleted L35
deleted L36
deleted L138
deleted L139
deleted L144
deleted L145
deleted L146
deleted L147
deleted L148
deleted L149
deleted L178
deleted L179
deleted L180
deleted L220
deleted L221
deleted L285
deleted L326
deleted L327
deleted L328
deleted L329
deleted L330
deleted L331
deleted L341
deleted L342
deleted L343
deleted L344 (end of the Replace sentence)
deleted L397
deleted L398
deleted L513
deleted L580
deleted L581
deleted L582
deleted L594
deleted L595
deleted L596
deleted L612
deleted L613
deleted L614
deleted L615
deleted L616
deleted L617
deleted L618
deleted L631
deleted L632
deleted L633
deleted L634
deleted L635
deleted L636
deleted L647
deleted L648
deleted L674 (Returns sentence)
deleted L724 (start of the Returns sentence)
deleted L725
deleted L726
deleted L727
deleted L740
deleted L741
deleted L742
deleted L743
deleted L744
deleted L749 (start of the jit dep rm sentence)
deleted L750
deleted L751
deleted L752
deleted L775
deleted L776
deleted L866
deleted L867
deleted L868
deleted L1131
deleted L1132
deleted L1133
deleted L1141
deleted L1149
deleted L1150
deleted L1484 (Assign sentence)
deleted L2824
deleted L2938 (A depends on B. sentence)
deleted L4181
deleted L4182
restored /// Only ids that resolve to a stored issue are returned. at L537
restored /// at L626
restored /// A gate-blocked `--state done` that *also* carries field edits must still at L627
restored /// persist those edits (they must not be silently dropped), while not at L628
restored /// logging a spurious `gated -> gated` state-change event. at L629
restored /// A pure retry (no field edits) on an already-gated issue at L630
restored /// must be a no-op for the audit log and timestamp. at L631
restored /// Providing an edit flag whose value matches the current value (e.g. at L632
restored /// `--title <same>`) is a semantic no-op and must not bump `updated_at` or at L633
restored /// emit an event on a gate-blocked `--state done` retry. at L634
restored // Tri-state: `None` leaves the field unchanged; `Some(None)` clears the at L645
restored // override back to repo-default inheritance; `Some(Some(fmt))` sets it. at L646
restored /// REQ-01: an issue assigned to X while its dependency was still open at L807
restored /// (leaving the issue Backlog and blocked) must be claimable by that SAME at L808
restored /// assignee once the dependency reaches a terminal state, instead of at L809
restored /// hard-failing with "already assigned". This is the assign-then-claim at L810
restored /// promotion sequence container stewardship produces. at L811
```

Six kept lines had sentence text removed. The restored count includes the two relocated lines and the rustdoc paragraph separator.

kept: 173, deleted: 75, restored: 17

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---|---|---|---|
| 644–649 | `Note: This function has 9 parameters (exceeds clippy's 7-parameter guideline). This is intentional because:`<br>`- Each parameter corresponds to a distinct CLI flag (--title, --desc, --priority, etc.)`<br>`- Grouping into a struct would obscure the 1:1 CLI mapping`<br>`- All parameters are optional (except id), making a builder pattern overkill`<br>`- The function is only called from CLI parsing, not used as a general API` | This is the rationale for the `too_many_arguments` allowance and the function’s parameter shape; that rationale is no longer stated. | `IssueOps::update_issue` |
| 885–887 | `The captured claim owns the precheck capture/checker/recapture loop so`<br>`checker success and coordinator evidence cannot be applied to a`<br>`different captured source state.` | This states that claim checker results and coordinator evidence must remain bound to the same captured source state. The surviving precheck documentation covers checker evidence, but not coordinator evidence. | `IssueOps::claim_issue` |

LOST: 2

## Verbatim restorations applied

restored at L820  
restored: 1

## Screen items rejected by the lead

- old 644–649 ("This is intentional because:" clippy note): the issue names issue.rs:644 as a History or narration example; stays deleted.
