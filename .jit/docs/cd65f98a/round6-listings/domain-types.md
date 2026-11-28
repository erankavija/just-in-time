# crates/jit/src/domain/types.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Full table of 601 pre-edit comment lines (`/tmp/cd65f98a-types-comment-audit-_vhkl2ds.md:5`). “Issue priority level” is `keep / excluded` because `Priority` derives `JsonSchema`. types.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-cd65f98a-domain-types/crates/jit/src/domain/types.rs:88`)

## Part B

Full table of 232 removed comment lines since `c99fc88ee` (`/tmp/cd65f98a-types-comment-audit-_vhkl2ds.md:613`), including the original lines for the four sentence-only cuts.

## Edits

Line-by-line edit list (`/tmp/cd65f98a-types-comment-audit-_vhkl2ds.md:852`). Only `types.rs` changed in the worktree. Code, all 336 protected rustdoc lines, and evidence citations are byte-identical to `c99fc88ee`. `git diff --check` passed. Builds and tests were left to the lead as requested.

kept: 453, deleted: 148, restored: 0

## Full audit tables (the auditor wrote them to a side file)

# `types.rs` comment audit for cd65f98a

Verified byte-identical code, protected rustdoc, and evidence citations against `c99fc88ee`. `git diff --check` passed. Build and tests were assigned to the lead.

## Part A

Pre-edit line numbers. The four rows with sentence-only cuts are marked `keep` because the comment line remains. Homes in `types.rs` use final line numbers. Other homes are relative to `crates/jit/src/`.

| line | text (first 80 chars) | decision | category or delete reason | home |
| --- | --- | --- | --- | --- |
| 1 | //! Core domain types for the issue tracker. | keep | orientation | — |
| 2 | //! This module defines the fundamental data structures used throughout the syst | delete | restates | restates |
| 3 | //! issues, gates, events, and their associated states and priorities. | delete | restates | restates |
| 16 | /// Length of short issue ID (git-style short hash) | delete | restates | restates |
| 20 | /// Issue lifecycle state | keep | excluded | — |
| 21 | /// | keep | excluded | — |
| 22 | /// &#96;PartialOrd&#96;/&#96;Ord&#96; follow the declaration order, which is the lifecycle orde | keep | excluded | — |
| 23 | /// (&#96;Backlog &lt; Ready &lt; InProgress &lt; Gated &lt; Done &lt; Rejected &lt; Archived&#96;); this | keep | excluded | — |
| 24 | /// lets states be stored in ordered collections such as &#96;BTreeSet&lt;State&gt;&#96;. | keep | excluded | — |
| 29 | /// Created but not actionable yet (blocked by dependencies) | keep | excluded | — |
| 31 | /// All dependencies in a terminal state, ready for work (gates gate completion, | keep | excluded | — |
| 33 | /// Currently being worked on | keep | excluded | — |
| 35 | /// Work complete, awaiting quality gate approval | keep | excluded | — |
| 37 | /// Completed successfully | keep | excluded | — |
| 39 | /// Won't implement (bypasses gates) | keep | excluded | — |
| 41 | /// No longer relevant | keep | excluded | — |
| 47 | /// Check if this state is terminal (Done or Rejected) | delete | restates | restates |
| 48 | /// | delete | restates | restates |
| 49 | /// Terminal states represent closure - either successful completion (Done) | delete | duplicate | domain/types.rs:49 |
| 50 | /// or decision not to implement (Rejected). Both unblock dependent issues. | delete | duplicate | domain/types.rs:49 |
| 56 | /// The terminal state an issue counts as for dependency, readiness, and | keep | contract | — |
| 57 | /// delivery-accounting purposes — its *effective* terminal state. | keep | contract | — |
| 58 | /// | keep | contract | — |
| 59 | /// &#96;Archived&#96; is terminality-preserving (&#96;jit:45a140ae&#96;): archiving preserves | keep | evidence | — |
| 60 | /// whatever was true before it. So the effective terminal state is: | keep | evidence | — |
| 61 | /// | keep | contract | — |
| 62 | /// - &#96;Some(Done)&#96; / &#96;Some(Rejected)&#96; for a literally terminal issue, | keep | contract | — |
| 63 | /// - &#96;archived_from&#96; for an &#96;Archived&#96; issue, but only when that recorded | keep | contract | — |
| 64 | ///   pre-archive state was itself terminal (&#96;Done&#96;/&#96;Rejected&#96;), | keep | contract | — |
| 65 | /// - &#96;None&#96; otherwise — including an &#96;Archived&#96; issue parked from a non-termina | keep | contract | — |
| 66 | ///   state. | keep | contract | — |
| 67 | /// | keep | contract | — |
| 68 | /// &#96;state&#96; is the issue's lifecycle state and &#96;archived_from&#96; its | keep | contract | — |
| 69 | /// [&#96;Issue::archived_from&#96;]; passing &#96;archived_from&#96; for a non-&#96;Archived&#96; &#96;stat | keep | contract | — |
| 70 | /// is ignored. | keep | contract | — |
| 79 | /// Whether an issue in &#96;state&#96; (archived from &#96;archived_from&#96;) is terminal for | delete | duplicate | domain/types.rs:49 |
| 80 | /// dependency and readiness purposes. | delete | duplicate | domain/types.rs:49 |
| 81 | /// | delete | duplicate | domain/types.rs:49 |
| 82 | /// The single archived-aware terminality predicate: true exactly when | delete | duplicate | domain/types.rs:49 |
| 83 | /// [&#96;effective_terminal_state&#96;] resolves to a terminal state. Prefer the | delete | duplicate | domain/types.rs:49 |
| 84 | /// convenience methods [&#96;Issue::is_effectively_terminal&#96;] / | delete | duplicate | domain/types.rs:49 |
| 85 | /// [&#96;MinimalIssue::is_effectively_terminal&#96;] when a whole record is in hand. | delete | duplicate | domain/types.rs:49 |
| 90 | /// Whether a dependency whose target sits in &#96;state&#96; (archived from | delete | restates | restates |
| 91 | /// &#96;archived_from&#96;) is met. | delete | restates | restates |
| 92 | /// | delete | restates | restates |
| 93 | /// This is the single definition of dependency satisfaction: a dependency is me | delete | duplicate | domain/types.rs:76 |
| 94 | /// exactly when its target reached an *effective* terminal state | delete | duplicate | domain/types.rs:49 |
| 95 | /// ([&#96;is_effectively_terminal&#96;] — &#96;Done&#96;, &#96;Rejected&#96;, or &#96;Archived&#96; from one of | delete | duplicate | domain/types.rs:49 |
| 96 | /// those). Every surface that asks whether a dependency still holds work back | keep | invariant | — |
| 97 | /// routes through here: [&#96;Issue::is_blocked&#96;], the blocked-reason enumeration, | keep | invariant | — |
| 98 | /// the transition blockers, and unmet-dependency rendering. | keep | invariant | — |
| 99 | /// | keep | contract | — |
| 100 | /// A dependency id that resolves to no issue is dangling. That is a separate | keep | contract | — |
| 101 | /// condition, reported on each surface's own terms, so it is not this predicate | keep | contract | — |
| 102 | /// input. | keep | contract | — |
| 108 | /// Issue priority level | keep | excluded | — |
| 111 | /// Low priority | keep | excluded | — |
| 113 | /// Normal priority (default) | keep | excluded | — |
| 115 | /// High priority | keep | excluded | — |
| 117 | /// Critical priority | keep | excluded | — |
| 123 | /// The content format of an issue body, selecting which [&#96;crate::document::Cont | keep | excluded | — |
| 124 | /// validation projection uses to extract &#96;sections&#96;. | keep | excluded | — |
| 125 | /// | keep | excluded | — |
| 126 | /// When absent on an issue the repo default (&#96;[validation].content_format&#96;) | keep | excluded | — |
| 127 | /// applies; the final fallback is [&#96;ContentFormat::DEFAULT&#96;]. A markup format | keep | excluded | — |
| 128 | /// other than the default is usable only when its cargo feature is built (see | keep | excluded | — |
| 129 | /// [&#96;content_parser_for&#96;](crate::document::content_parser_for)). | keep | excluded | — |
| 132 | /// Markdown body (always available). | keep | excluded | — |
| 134 | /// HTML body (requires the &#96;html&#96; cargo feature to parse). | keep | excluded | — |
| 136 | /// XML body (requires the &#96;xml&#96; cargo feature to parse). | keep | excluded | — |
| 142 | /// Format applied when neither the issue nor &#96;[validation]&#96; declares one. | delete | duplicate | domain/types.rs:106 |
| 143 | /// It must be a format that is always compiled in. | keep | invariant | — |
| 154 | /// Quality gate status | keep | excluded | — |
| 157 | /// Gate not yet evaluated | keep | excluded | — |
| 159 | /// Gate passed successfully | keep | excluded | — |
| 161 | /// Gate failed | keep | excluded | — |
| 166 | /// A parsed assignee in the documented &#96;{kind}:{identifier}&#96; form. | keep | contract | — |
| 167 | /// | delete | restates | restates |
| 168 | /// Issues and gate states identify the responsible agent or person with a | delete | duplicate | domain/types.rs:303 |
| 169 | /// &#96;kind:identifier&#96; string (e.g. &#96;agent:copilot&#96;, &#96;human:alice&#96;, | delete | duplicate | domain/types.rs:303 |
| 170 | /// &#96;ci:github-actions&#96;). This newtype is the single place that format is parsed | delete | duplicate | domain/types.rs:166 |
| 171 | /// and validated: every value stored in [&#96;Issue::assignee&#96;] or | delete | duplicate | domain/types.rs:166 |
| 172 | /// [&#96;GateState::updated_by&#96;] is built through [&#96;Assignee::from_str&#96;] (directly  | delete | duplicate | domain/types.rs:166 |
| 173 | /// via deserialization), so a raw, unvalidated string can never reach storage. | delete | duplicate | domain/types.rs:166 |
| 174 | /// | delete | restates | restates |
| 175 | /// The fields are private; construct an &#96;Assignee&#96; by parsing (&#96;str::parse&#96; / | delete | restates | restates |
| 176 | /// [&#96;FromStr&#96;]) or take an engine-owned actor from its associated constant, and | delete | restates | restates |
| 177 | /// read the parts via [&#96;Assignee::kind&#96;] / [&#96;Assignee::identifier&#96;]. It | delete | restates | restates |
| 178 | /// serializes transparently as the &#96;kind:identifier&#96; string (through | delete | duplicate | domain/types.rs:245 |
| 179 | /// [&#96;std::fmt::Display&#96;] / [&#96;FromStr&#96;]), so on-disk issue JSON is unchanged. | delete | duplicate | domain/types.rs:245 |
| 187 | /// Coordinator actor for checking a lease. | keep | contract | — |
| 189 | /// Coordinator actor for force-evicting a lease. | keep | contract | — |
| 191 | /// Coordinator actor for claims and lease recovery. | keep | contract | — |
| 193 | /// Coordinator actor guarding a repository mutation when no agent identity | keep | contract | — |
| 194 | /// resolves. | keep | contract | — |
| 196 | /// Actor stamped on the &#96;by&#96; field of a gate run recorded by the automated | keep | contract | — |
| 197 | /// executor (as opposed to a human or agent attestation). A recorded pass | keep | contract | — |
| 198 | /// whose &#96;updated_by&#96; equals this value is an auto-era pass with no human | delete | history | history |
| 199 | /// attestation behind it, which matters when a gate is later redefined to | delete | history | history |
| 200 | /// manual mode. | delete | history | history |
| 203 | /// Builds an engine-owned actor without parsing. Private so that only the | keep | invariant | — |
| 204 | /// constants above use it; each must equal the parse of its spelling: a | keep | invariant | — |
| 205 | /// non-empty, colon-free &#96;kind&#96; and a non-empty &#96;identifier&#96;. | keep | invariant | — |
| 213 | /// The kind segment before the first colon (e.g. &#96;agent&#96; in &#96;agent:copilot&#96;). | delete | duplicate | domain/types.rs:209 |
| 218 | /// The identifier segment after the first colon (e.g. &#96;copilot&#96;). | delete | duplicate | domain/types.rs:209 |
| 224 | /// Error returned when a string cannot be parsed as an [&#96;Assignee&#96;]. | delete | restates | restates |
| 225 | /// | delete | restates | restates |
| 226 | /// Distinguishes the failure modes so callers (e.g. agent-identity validation) | keep | rationale | — |
| 227 | /// can map them to their own user-facing messages while reusing the one parse | keep | rationale | — |
| 228 | /// path. | keep | rationale | — |
| 250 | /// Parse a &#96;kind:identifier&#96; assignee, splitting on the first colon only. | keep | contract | — |
| 272 | /// Render as the canonical &#96;kind:identifier&#96; string. | delete | duplicate | domain/types.rs:245 |
| 287 | /// Schema for the &#96;{type}:{identifier}&#96; string form &#96;Serialize&#96; writes and | keep | evidence | — |
| 288 | /// &#96;Deserialize&#96; reads, hand-written because the serde impls are (@/inv/assigne | keep | evidence | — |
| 309 | /// State of a quality gate for a specific issue | keep | excluded | — |
| 312 | /// Current status of the gate | keep | excluded | — |
| 314 | /// Who updated the gate status (e.g., "human:alice", "ci:github-actions") | keep | excluded | — |
| 317 | /// When the gate was last updated | keep | excluded | — |
| 319 | /// The gate run this status was projected from, which every latest-run view | keep | excluded | — |
| 320 | /// selects; absent while no run has been recorded since the gate became | keep | excluded | — |
| 321 | /// required. | keep | excluded | — |
| 326 | /// An issue representing a unit of work | keep | excluded | — |
| 330 | /// Unique identifier (UUID) | keep | excluded | — |
| 332 | /// Short summary of the issue | keep | excluded | — |
| 334 | /// Name its document directory carries after the short id, chosen at | keep | excluded | — |
| 335 | /// creation ([&#96;DocumentDirectoryName&#96;](crate::domain::issue_documents::Document | keep | excluded | — |
| 339 | /// Detailed description and success criteria | keep | excluded | — |
| 341 | /// Current lifecycle state | keep | excluded | — |
| 343 | /// Priority level | keep | excluded | — |
| 345 | /// Assigned agent or person (format: "type:identifier") | keep | excluded | — |
| 348 | /// IDs of issues that must be done first | keep | excluded | — |
| 350 | /// Gate keys that must pass before ready/done | keep | excluded | — |
| 352 | /// Current status of each required gate | keep | excluded | — |
| 354 | /// Flexible key-value storage for agent-specific data | keep | excluded | — |
| 356 | /// References to design documents, notes, and artifacts | keep | excluded | — |
| 358 | /// Labels for categorization and hierarchy (format: "namespace:value") | keep | excluded | — |
| 360 | /// Content format of the &#96;description&#96; body, selecting the parser used to | keep | excluded | — |
| 361 | /// extract &#96;sections&#96; during validation. Absent (&#96;None&#96;) means inherit the | keep | excluded | — |
| 362 | /// repo default (&#96;[validation].content_format&#96;), falling back to | keep | excluded | — |
| 363 | /// [&#96;ContentFormat::DEFAULT&#96;]. Skipped on serialize when absent. | keep | excluded | — |
| 366 | /// When the issue was created (serialized as an RFC 3339 timestamp) | keep | excluded | — |
| 368 | /// When the issue was last updated (serialized as an RFC 3339 timestamp) | keep | excluded | — |
| 370 | /// When the issue FIRST entered [&#96;State::Ready&#96;] (RFC 3339 timestamp). | keep | excluded | — |
| 371 | /// | keep | excluded | — |
| 372 | /// Set once, at the first Ready transition (including the auto-promotion of a | keep | excluded | — |
| 373 | /// dependency-free issue at creation); a later cycle back through Ready leaves | keep | excluded | — |
| 374 | /// the original value intact ("first occurrence" semantics). Absent (&#96;None&#96;) | keep | excluded | — |
| 375 | /// while the issue has never been Ready, which current writers leave in | keep | excluded | — |
| 376 | /// every state except &#96;ready&#96;. Skipped on serialize when absent. | keep | excluded | — |
| 379 | /// When the issue was FIRST claimed/assigned (RFC 3339 timestamp). | keep | excluded | — |
| 380 | /// | keep | excluded | — |
| 381 | /// Set once, at the first assignment (&#96;jit issue claim&#96;/&#96;assign&#96;); a later | keep | excluded | — |
| 382 | /// re-assignment or an unassignment leaves the original value intact. Absent | keep | excluded | — |
| 383 | /// (&#96;None&#96;) while the issue has never had an assignee, which current writers | keep | excluded | — |
| 384 | /// leave in every state; never while an assignee is set. Skipped on serialize | keep | excluded | — |
| 385 | /// when absent. | keep | excluded | — |
| 388 | /// When the issue FIRST reached [&#96;State::Done&#96;] (RFC 3339 timestamp). | keep | excluded | — |
| 389 | /// | keep | excluded | — |
| 390 | /// Set once, at the first Done transition; re-opening and re-completing does | keep | excluded | — |
| 391 | /// NOT overwrite it ("first occurrence" semantics). Absent (&#96;None&#96;) while the | keep | excluded | — |
| 392 | /// issue has never been Done, which current writers leave in every state | keep | excluded | — |
| 393 | /// except &#96;done&#96; and an &#96;archived&#96; state entered from &#96;done&#96;. Skipped on | keep | excluded | — |
| 394 | /// serialize when absent. | keep | excluded | — |
| 397 | /// The lifecycle state this issue held immediately before entering | keep | excluded | — |
| 398 | /// [&#96;State::Archived&#96;], making &#96;Archived&#96; terminality-preserving | keep | excluded | — |
| 399 | /// (&#96;jit:45a140ae&#96;). | keep | excluded | — |
| 400 | /// | keep | excluded | — |
| 401 | /// Set when the issue transitions into &#96;Archived&#96; (recording the state it | keep | excluded | — |
| 402 | /// left) and cleared on revive. It drives the issue's effective terminal | keep | excluded | — |
| 403 | /// state ([&#96;Issue::effective_terminal_state&#96;]) and constrains revive to the | keep | excluded | — |
| 404 | /// recorded origin. Absent (&#96;None&#96;) for every non-&#96;Archived&#96; issue; decoding | keep | excluded | — |
| 405 | /// an &#96;Archived&#96; record without it fails. Skipped on serialize when absent. | keep | excluded | — |
| 410 | /// Decode-boundary mirror of [&#96;Issue&#96;]; [&#96;TryFrom&#96;] enforces that an &#96;Archived&#96; | delete | duplicate | domain/types.rs:359 |
| 411 | /// record carries &#96;archived_from&#96;. | delete | duplicate | domain/types.rs:359 |
| 478 | /// The readiness change the dependency graph demands for a stored issue. | delete | restates | restates |
| 479 | /// | delete | restates | restates |
| 480 | /// Readiness is stored on the issue and is also derivable from the graph, so th | delete | duplicate | validation/repository.rs:754 |
| 481 | /// two views must agree. [&#96;Issue::derive_readiness_correction&#96;] names the chang | delete | duplicate | validation/repository.rs:754 |
| 482 | /// that restores agreement for one issue; | delete | duplicate | domain/types.rs:520 |
| 483 | /// [&#96;derive_readiness_corrections&#96;](crate::domain::queries::derive_readiness_co | delete | duplicate | domain/queries.rs:655 |
| 484 | /// collects them for the issues a mutation can affect. | delete | duplicate | domain/queries.rs:655 |
| 487 | /// A [&#96;State::Backlog&#96;] issue nothing blocks belongs in [&#96;State::Ready&#96;]. | keep | contract | — |
| 489 | /// A [&#96;State::Ready&#96;] issue with at least one unmet dependency belongs in | keep | contract | — |
| 490 | /// [&#96;State::Backlog&#96;]. | keep | contract | — |
| 495 | /// Draft issue &#96;id&#96; carrying no authoritative lifecycle timestamps. | delete | duplicate | domain/types.rs:444 |
| 496 | /// | delete | restates | restates |
| 497 | /// The lifecycle timestamps hold a sentinel epoch; the repository | keep | contract | — |
| 498 | /// finalizer stamps &#96;created_at&#96;, &#96;updated_at&#96;, and &#96;first_ready_at&#96;, so time | keep | contract | — |
| 499 | /// authority stays solely in the finalizer. A created issue's &#96;id&#96; is the one | keep | contract | — |
| 500 | /// its mutation context derived for it. | keep | contract | — |
| 527 | /// Get short ID (first 8 characters of UUID) | delete | duplicate | domain/identity.rs:40 |
| 528 | /// | delete | restates | restates |
| 529 | /// Returns a git-style short hash for human-readable output. | delete | duplicate | domain/identity.rs:40 |
| 530 | /// Minimum length is 8 characters for reasonable collision resistance. | keep | rationale | — |
| 543 | /// Returns true if any dependency is unmet by [&#96;is_dependency_met&#96;], including | keep | contract | — |
| 544 | /// a dependency whose id resolves to no issue. | keep | contract | — |
| 545 | /// Note: Gates do not block work from starting, only from completing. | delete | duplicate | domain/types.rs:28 |
| 552 | /// Returns true if any required gate hasn't passed. | delete | restates | restates |
| 553 | /// Used to determine if issue can transition to Done. | delete | duplicate | domain/types.rs:541 |
| 568 | /// Each gate state's key with the latest run it names, ordered by key. | keep | contract | — |
| 579 | /// Derive the readiness correction the dependency graph demands for this | keep | contract | — |
| 580 | /// issue, or &#96;None&#96; when the stored state already agrees with the graph. | keep | contract | — |
| 581 | /// | keep | contract | — |
| 582 | /// This is the single derivation of readiness from the graph, so no two | keep | evidence | — |
| 583 | /// paths can drift (&#96;@/invariant/derived-state-coherence&#96;). The | keep | evidence | — |
| 584 | /// whole-repository check reports any correction as a violation. | delete | duplicate | validation/repository.rs:785 |
| 585 | /// | keep | contract | — |
| 586 | /// Only [&#96;State::Backlog&#96;] and [&#96;State::Ready&#96;] are graph-derived. Every | keep | contract | — |
| 587 | /// other state is owned by an explicit transition — an issue already claimed, | keep | contract | — |
| 588 | /// gated, or terminal is not re-derived from its dependencies — and yields | keep | contract | — |
| 589 | /// &#96;None&#96;. | keep | contract | — |
| 601 | /// Whether a gate pass completes this issue: an &#96;InProgress&#96; or &#96;Gated&#96; | keep | contract | — |
| 602 | /// issue with no unpassed gate moves to &#96;Done&#96;. | keep | contract | — |
| 607 | /// Stamp [&#96;first_ready_at&#96;](Self::first_ready_at) at the FIRST Ready | delete | duplicate | domain/types.rs:330 |
| 608 | /// transition; a later cycle back through Ready is a no-op. | delete | duplicate | domain/types.rs:330 |
| 609 | /// | delete | duplicate | domain/types.rs:330 |
| 610 | /// Uses [&#96;Option::get_or_insert&#96;], so it records &#96;at&#96; only when the field is | delete | duplicate | domain/types.rs:330 |
| 611 | /// still absent — the "first occurrence" semantics the lifecycle timestamps | delete | duplicate | domain/types.rs:330 |
| 612 | /// require. Call at every path that lands [&#96;State::Ready&#96;]. | delete | duplicate | domain/types.rs:330 |
| 617 | /// Stamp [&#96;claimed_at&#96;](Self::claimed_at) at the FIRST claim/assignment; a | delete | duplicate | domain/types.rs:339 |
| 618 | /// later re-assignment is a no-op. | delete | duplicate | domain/types.rs:339 |
| 623 | /// Stamp [&#96;done_at&#96;](Self::done_at) at the FIRST Done transition; re-opening | delete | duplicate | domain/types.rs:348 |
| 624 | /// and re-completing does NOT overwrite it. | delete | duplicate | domain/types.rs:348 |
| 630 | /// Minimal issue representation for efficient list queries | keep | excluded | — |
| 631 | /// | keep | excluded | — |
| 632 | /// Returns only essential fields to reduce token usage. Use &#96;jit issue show&#96; | keep | excluded | — |
| 633 | /// for full details. | keep | excluded | — |
| 640 | /// Assigned agent or person (optional for context) | keep | excluded | — |
| 644 | /// Labels for categorization (optional for context) | keep | excluded | — |
| 647 | /// Pre-archive origin state, carried so a dependency projection can decide | keep | excluded | — |
| 648 | /// effective terminality without the full record. Mirrors | keep | excluded | — |
| 649 | /// [&#96;Issue::archived_from&#96;]: &#96;Some&#96; exactly for an &#96;Archived&#96; issue. | keep | excluded | — |
| 705 | /// Minimal blocked issue for queries - includes blocking reasons | keep | excluded | — |
| 775 | /// A reference to a document (design doc, notes, artifact) in the repository | keep | excluded | — |
| 776 | /// | keep | excluded | — |
| 777 | /// Documents can reference files at HEAD or specific git commits for | keep | excluded | — |
| 778 | /// version-aware knowledge management. | keep | excluded | — |
| 781 | /// Path relative to repository root (e.g., "docs/api-design.md") | keep | excluded | — |
| 783 | /// Optional git commit hash (None = HEAD, Some("a1b2c3d") = specific commit) | keep | excluded | — |
| 785 | /// Human-readable label (e.g., "API Design Document") | keep | excluded | — |
| 787 | /// Document type hint (e.g., "design", "implementation", "notes") | keep | excluded | — |
| 789 | /// Document format detected when the reference was added (e.g., | keep | excluded | — |
| 790 | /// "markdown", "html"). Absent (&#96;None&#96;) when no format was detected. Skipped | keep | excluded | — |
| 791 | /// on serialize when absent. | keep | excluded | — |
| 796 | /// Structured context passed to gate checker processes | delete | duplicate | domain/types.rs:726 |
| 797 | /// | delete | restates | restates |
| 798 | /// When &#96;pass_context&#96; is enabled on a gate checker, this context is serialized | keep | contract | — |
| 799 | /// to a JSON file and made available via the &#96;JIT_CONTEXT_FILE&#96; env var. | keep | contract | — |
| 802 | /// Schema version for forward compatibility | delete | restates | restates |
| 804 | /// Resolved prompt (from inline &#96;prompt&#96; or &#96;prompt_file&#96;) | keep | contract | — |
| 806 | /// Full issue data as JSON, excluding the current gate's stale pre-run | keep | contract | — |
| 807 | /// projection; the current gate is identified by [&#96;Self::gate&#96;]. | keep | contract | — |
| 809 | /// Gate definition as JSON value | delete | restates | restates |
| 811 | /// Latest run for this gate+issue pair, or an empty vector when none exists. | keep | contract | — |
| 812 | /// Structured runs retain findings and metadata but omit stdout and stderr; | keep | contract | — |
| 813 | /// a plain-text checker's run, which has no findings, retains stdout. | keep | contract | — |
| 817 | /// Record-format version stamped into every [&#96;GateRunResult&#96;] a gate execution | keep | contract | — |
| 818 | /// records, and the version this binary writes into | keep | contract | — |
| 819 | /// &#96;.jit/gate-runs/&lt;issue-id&gt;/&lt;run-id&gt;.json&#96;. | keep | contract | — |
| 822 | /// Result of a gate execution, as persisted to | keep | excluded | — |
| 823 | /// &#96;.jit/gate-runs/&lt;issue-id&gt;/&lt;run-id&gt;.json&#96;; an issue's run history is one | keep | excluded | — |
| 824 | /// listing of its &#96;.jit/gate-runs/&lt;issue-id&gt;/&#96; directory. | keep | excluded | — |
| 825 | /// | keep | excluded | — |
| 826 | /// &#96;JsonSchema&#96; is derived so the storage reference's freshness guard can read | keep | excluded | — |
| 827 | /// this record's field set off the derived schema | keep | excluded | — |
| 828 | /// (&#96;storage::reference::tests::test_gate_run_fields_match_derived_schema&#96;): a | keep | excluded | — |
| 829 | /// field added here appears there, and the projection fails until the field is | keep | excluded | — |
| 830 | /// documented. | keep | excluded | — |
| 833 | /// Schema version for future evolution ([&#96;GATE_RUN_SCHEMA_VERSION&#96;]) | keep | excluded | — |
| 835 | /// Unique run identifier | keep | excluded | — |
| 837 | /// Gate key that was executed | keep | excluded | — |
| 839 | /// Stage at which gate was executed | keep | excluded | — |
| 841 | /// Issue ID | keep | excluded | — |
| 843 | /// Git commit the checker was launched at, when one was available. &#96;None&#96; | keep | excluded | — |
| 844 | /// for a run that launched no checker — a verdict taken from an earlier run | keep | excluded | — |
| 845 | /// ([&#96;origin&#96;](Self::origin)) ran at no commit of its own, and the run it | keep | excluded | — |
| 846 | /// names carries the one its checker was launched at. | keep | excluded | — |
| 848 | /// Git branch the checker was launched on, under the same conditions as | keep | excluded | — |
| 849 | /// [&#96;commit&#96;](Self::commit). | keep | excluded | — |
| 851 | /// Result status | keep | excluded | — |
| 853 | /// When execution started | keep | excluded | — |
| 855 | /// When execution completed | keep | excluded | — |
| 857 | /// Duration in milliseconds | keep | excluded | — |
| 859 | /// Exit code (for command execution) | keep | excluded | — |
| 861 | /// What ended the checker, when jit ended it rather than the checker | keep | excluded | — |
| 862 | /// exiting on its own. A run jit ended is an &#96;error&#96; run whatever its exit | keep | excluded | — |
| 863 | /// code. | keep | excluded | — |
| 866 | /// Standard output | keep | excluded | — |
| 868 | /// Standard error | keep | excluded | — |
| 870 | /// Command that was executed | keep | excluded | — |
| 872 | /// Who triggered this execution | keep | excluded | — |
| 874 | /// Optional message | keep | excluded | — |
| 876 | /// Structured findings parsed from the checker's machine-readable block, if | keep | excluded | — |
| 877 | /// one was emitted. &#96;None&#96; for plain-text checkers; the raw [&#96;stdout&#96;](Self::st | keep | excluded | — |
| 878 | /// kept alongside. See [&#96;parse_gate_findings&#96;](crate::domain::gate_findings::pa | keep | excluded | — |
| 881 | /// Digest of the repository files the gate declares its checker reads, taken | keep | excluded | — |
| 882 | /// before the verdict was obtained. | keep | excluded | — |
| 883 | /// | keep | excluded | — |
| 884 | /// &#96;None&#96; when the gate declares no inputs, or when the repository the run | keep | excluded | — |
| 885 | /// was recorded against offers no worktree to read. Two runs of one gate | keep | excluded | — |
| 886 | /// carrying the same digest read byte-identical content at byte-identical | keep | excluded | — |
| 887 | /// paths, which is what makes [&#96;origin&#96;](Self::origin) able to carry a | keep | excluded | — |
| 888 | /// verdict from one to the other. | keep | excluded | — |
| 891 | /// Where this record's verdict came from: this run's own checker execution, | keep | excluded | — |
| 892 | /// an earlier run over the same declared inputs, or a manual attestation. | keep | excluded | — |
| 894 | /// Whether the evaluation inputs this verdict was derived over still | keep | excluded | — |
| 895 | /// matched the repository when the run was recorded. | keep | excluded | — |
| 899 | /// The reuse source for one gate over one inputs digest, as persisted to | keep | excluded | — |
| 900 | /// &#96;.jit/gate-runs/verdicts/&lt;gate-key&gt;/&lt;inputs-digest&gt;.json&#96;: the latest | keep | excluded | — |
| 901 | /// recorded run that [&#96;GateRunResult::is_reusable_for&#96;] that key. | keep | excluded | — |
| 904 | /// Issue the named run was recorded against | keep | excluded | — |
| 906 | /// The run whose verdict an evaluation over this key may carry | keep | excluded | — |
| 911 | /// Whether an evaluation of &#96;gate_key&#96; over inputs digesting to &#96;digest&#96; | delete | duplicate | domain/types.rs:825 |
| 912 | /// may carry this run's verdict. | delete | duplicate | domain/types.rs:825 |
| 913 | /// | delete | restates | restates |
| 914 | /// Three things must hold together. The digests must match, which is what | delete | duplicate | domain/types.rs:810 |
| 915 | /// makes the two evaluations questions about identical content. The run | keep | rationale | — |
| 916 | /// must have executed its own checker, so the record a reuse names is | keep | rationale | — |
| 917 | /// always the execution behind the verdict rather than another reference | keep | rationale | — |
| 918 | /// to it. And the run must have reached a verdict, passing or failing; an | keep | rationale | — |
| 919 | /// errored run reports the checker never getting there (a timeout, a | keep | rationale | — |
| 920 | /// missing command), which says nothing about the inputs. | keep | rationale | — |
| 932 | /// The inputs digest under which this run is a reuse source | delete | restates | restates |
| 933 | /// ([&#96;is_reusable_for&#96;](Self::is_reusable_for) its own gate), or &#96;None&#96;. | delete | restates | restates |
| 940 | /// The draft record of a manual gate's attestation of &#96;status&#96; by &#96;by&#96;. | delete | restates | restates |
| 941 | /// | delete | restates | restates |
| 942 | /// No checker ran, so the record carries no command, exit code, report | keep | contract | — |
| 943 | /// text, or inputs digest, and its [&#96;GateVerdictOrigin::Attested&#96;] origin | keep | contract | — |
| 944 | /// keeps it out of verdict reuse. | keep | contract | — |
| 955 | // Repository mutation finalization stamps the attestation time. | keep | invariant | — |
| 985 | /// Where a recorded gate verdict came from. | keep | excluded | — |
| 986 | /// | keep | excluded | — |
| 987 | /// A reused verdict is evidence of one checker execution read a second time, | keep | excluded | — |
| 988 | /// not of a second verification. Keeping the distinction in the record is what | keep | excluded | — |
| 989 | /// stops a container whose issues all report a passed gate from being read as | keep | excluded | — |
| 990 | /// that many independent verifications, and the named run is where the report | keep | excluded | — |
| 991 | /// text and findings that produced the verdict live. | keep | excluded | — |
| 995 | /// This run executed the checker and the verdict is its own. | keep | excluded | — |
| 997 | /// The verdict was taken from the addressed run, whose declared inputs | keep | excluded | — |
| 998 | /// digested to the same value. That run executed the checker. | keep | excluded | — |
| 1003 | /// The verdict is a manual gate's attestation: &#96;by&#96; names the attestor and | keep | excluded | — |
| 1004 | /// &#96;started_at&#96; the time. No checker ran. | keep | excluded | — |
| 1008 | /// Whether the evaluation inputs a verdict was derived over still matched the | keep | excluded | — |
| 1009 | /// repository when the run was recorded. | keep | excluded | — |
| 1010 | /// | keep | excluded | — |
| 1011 | /// A checker is launched against one captured repository image. &#96;InputsMoved&#96; | keep | excluded | — |
| 1012 | /// says the repository changed under a checker that had already started, so the | keep | excluded | — |
| 1013 | /// verdict is the checker's own, taken over the state captured before it ran, | keep | excluded | — |
| 1014 | /// rather than over the state the record was published against. | keep | excluded | — |
| 1018 | /// The evaluation inputs held still from capture through recording. | keep | excluded | — |
| 1020 | /// The evaluation inputs moved while the checker ran. | keep | excluded | — |
| 1024 | /// Why jit ended a checker run before the checker exited on its own. | keep | excluded | — |
| 1028 | /// The checker was still running at its declared timeout. | keep | excluded | — |
| 1030 | /// The checker's declared timeout. | keep | excluded | — |
| 1046 | /// The earlier run this verdict was taken from, or &#96;None&#96; when the verdict | delete | duplicate | domain/types.rs:915 |
| 1047 | /// is this run's own. | delete | duplicate | domain/types.rs:915 |
| 1055 | /// Whether this run executed the checker that produced its verdict. | delete | restates | restates |
| 1062 | /// Gate run status | keep | excluded | — |
| 1065 | /// Check succeeded | keep | excluded | — |
| 1067 | /// Check failed (expected failure, e.g., tests failed) | keep | excluded | — |
| 1069 | /// Unexpected error (timeout, command not found, crash) | keep | excluded | — |
| 1071 | /// Not yet run (for manual gates) | keep | excluded | — |
| 1076 | /// The lifecycle operation requested by a profile mutation. | keep | excluded | — |
| 1080 | /// Create a repository and install its selected profiles. | keep | excluded | — |
| 1082 | /// Apply a selected package closure. | keep | excluded | — |
| 1086 | /// The action observed for one profile in a lifecycle mutation. | keep | excluded | — |
| 1090 | /// The operation published the profile's content. | keep | excluded | — |
| 1092 | /// The profile and all of its materializations were already current. | keep | excluded | — |
| 1096 | /// One profile's lifecycle result within an aggregate mutation. | keep | excluded | — |
| 1100 | /// Stable profile identifier. | keep | excluded | — |
| 1102 | /// The package version applied. | keep | excluded | — |
| 1105 | /// The action observed for this profile. | keep | excluded | — |
| 1107 | /// The variable values applied, by name. | keep | excluded | — |
| 1111 | /// The stance on state-mutating commands inside a linked non-primary checkout. | keep | excluded | — |
| 1112 | /// | keep | excluded | — |
| 1113 | /// One vocabulary carries both the repository's declared stance and the | keep | excluded | — |
| 1114 | /// per-invocation override that can outrank it, so an audit record names the | keep | excluded | — |
| 1115 | /// two with one type instead of two parallel ones. | keep | excluded | — |
| 1116 | /// | keep | excluded | — |
| 1117 | /// This type is also the parser for both sources of that vocabulary: the | keep | excluded | — |
| 1118 | /// &#96;[worktree] write_policy&#96; TOML key deserializes through | keep | excluded | — |
| 1119 | /// [&#96;FromStr&#96;] (case-insensitively), and so does the | keep | excluded | — |
| 1120 | /// per-invocation override read from the environment, so neither source can | keep | excluded | — |
| 1121 | /// drift from the other's accepted tokens. | keep | excluded | — |
| 1125 | /// State-mutating commands are refused inside a linked checkout. | keep | excluded | — |
| 1127 | /// State-mutating commands may run inside a linked checkout. | keep | excluded | — |
| 1131 | /// Failure to parse a linked-checkout write stance token. | delete | restates | restates |
| 1134 | /// The value is not one of &#96;"refuse"&#96; or &#96;"allow"&#96;. | delete | restates | restates |
| 1137 | /// The unrecognised value. | delete | restates | restates |
| 1168 | /// Default stance when a repository declares none — whether because | keep | contract | — |
| 1169 | /// &#96;[worktree]&#96; omits &#96;write_policy&#96; or the &#96;[worktree]&#96; section is | keep | contract | — |
| 1170 | /// absent altogether. Refusing is the safe default: the adopter who | keep | contract | — |
| 1171 | /// never considered the question is the one the divergent-store hazard | keep | rationale | — |
| 1172 | /// hurts. | keep | rationale | — |
| 1175 | /// Resolve the effective stance for one invocation. | delete | restates | restates |
| 1176 | /// | delete | restates | restates |
| 1177 | /// &#96;invocation_override&#96;, when present, always takes precedence over | keep | contract | — |
| 1178 | /// &#96;declared&#96; — an explicit per-invocation choice overrides whatever the | keep | contract | — |
| 1179 | /// repository declares. This is the ONE place this precedence is | keep | invariant | — |
| 1180 | /// stated; callers must not re-decide it themselves. | keep | invariant | — |
| 1188 | /// The token naming this stance: the inverse of | keep | contract | — |
| 1189 | /// [&#96;FromStr&#96;], and the same text the type serializes to, | keep | contract | — |
| 1190 | /// so prose naming a stance and a machine-readable field carrying one agree. | keep | contract | — |
| 1205 | /// The tagged body of an [&#96;Event&#96;]: its variant and payload fields. | keep | excluded | — |
| 1206 | /// | keep | excluded | — |
| 1207 | /// &#96;JsonSchema&#96; is derived so the event catalog's freshness guard can read the | keep | excluded | — |
| 1208 | /// serde &#96;type&#96; tag of every variant off the derived schema | keep | excluded | — |
| 1209 | /// (&#96;event_catalog::tests::test_event_variant_tags_are_all_cataloged&#96;): a new | keep | excluded | — |
| 1210 | /// variant appears there whether or not it was given a distinct [&#96;crate::domain | keep | excluded | — |
| 1214 | /// A new issue was created | keep | excluded | — |
| 1216 | /// Issue that was created | keep | excluded | — |
| 1218 | /// Issue title | keep | excluded | — |
| 1220 | /// Issue priority | keep | excluded | — |
| 1223 | /// An issue was claimed by an agent | keep | excluded | — |
| 1225 | /// Issue that was claimed | keep | excluded | — |
| 1227 | /// Who claimed it (format: "type:identifier") | keep | excluded | — |
| 1230 | /// Issue state transitioned | keep | excluded | — |
| 1232 | /// Issue that changed | keep | excluded | — |
| 1234 | /// Previous state | keep | excluded | — |
| 1236 | /// New state | keep | excluded | — |
| 1239 | /// A quality gate passed | keep | excluded | — |
| 1241 | /// Issue with the gate | keep | excluded | — |
| 1243 | /// Gate that passed | keep | excluded | — |
| 1245 | /// Who marked it as passed (format: "type:identifier") | keep | excluded | — |
| 1248 | /// A quality gate failed | keep | excluded | — |
| 1250 | /// Issue with the gate | keep | excluded | — |
| 1252 | /// Gate that failed | keep | excluded | — |
| 1254 | /// Who marked it as failed (format: "type:identifier") | keep | excluded | — |
| 1257 | /// A quality gate was added to an issue | keep | excluded | — |
| 1259 | /// Issue to which gate was added | keep | excluded | — |
| 1261 | /// Gate that was added | keep | excluded | — |
| 1264 | /// A quality gate was removed from an issue | keep | excluded | — |
| 1266 | /// Issue from which gate was removed | keep | excluded | — |
| 1268 | /// Gate that was removed | keep | excluded | — |
| 1271 | /// Issue was completed | keep | excluded | — |
| 1273 | /// Issue that completed | keep | excluded | — |
| 1276 | /// Issue was permanently deleted | keep | excluded | — |
| 1278 | /// Issue that was deleted | keep | excluded | — |
| 1281 | /// Issue was updated (labels, priority, assignee, etc.) | keep | excluded | — |
| 1283 | /// Issue that was updated | keep | excluded | — |
| 1285 | /// Who updated it (e.g., "issue-update", "issue-unassign") | keep | excluded | — |
| 1287 | /// Fields that changed | keep | excluded | — |
| 1290 | /// Redundant dependencies were removed by transitive reduction during validate  | keep | excluded | — |
| 1292 | /// Issue whose dependencies were reduced | keep | excluded | — |
| 1294 | /// Number of dependencies before reduction | keep | excluded | — |
| 1296 | /// Number of dependencies after reduction | keep | excluded | — |
| 1298 | /// IDs of the removed (redundant) dependencies | keep | excluded | — |
| 1301 | /// A blocking validation rule was bypassed via &#96;--force&#96; on a write. | keep | excluded | — |
| 1302 | /// | keep | excluded | — |
| 1303 | /// Emitted once per enforce-rule whose &#96;error&#96; finding was overridden by | keep | excluded | — |
| 1304 | /// &#96;--force&#96; during an issue create/update/bulk write. This is the | keep | excluded | — |
| 1305 | /// audit-sensitive override (DR §7.6): ordinary rule rejections and | keep | excluded | — |
| 1306 | /// read-only &#96;jit validate&#96; runs are NOT logged, only the deliberate bypass. | keep | excluded | — |
| 1308 | /// Issue whose write bypassed the rule | keep | excluded | — |
| 1310 | /// Name of the enforce rule that was bypassed | keep | excluded | — |
| 1313 | /// A state transition was blocked by an enforcing graph rule (CC-2). | keep | excluded | — |
| 1314 | /// | keep | excluded | — |
| 1315 | /// Emitted once per blocking rule, BEFORE the transition error is returned — | keep | excluded | — |
| 1316 | /// the attempted transition is the auditable act. Distinct from a gate or | keep | excluded | — |
| 1317 | /// dependency block: this records that a &#96;Scope::Graph&#96; rule with &#96;enforce = | keep | excluded | — |
| 1318 | /// true&#96; produced an &#96;error&#96; finding attributed to the issue in its target | keep | excluded | — |
| 1319 | /// state, so the transition into &#96;target&#96; was refused. | keep | excluded | — |
| 1321 | /// Issue whose transition was blocked | keep | excluded | — |
| 1323 | /// State the issue was attempting to enter | keep | excluded | — |
| 1325 | /// Name of the enforcing graph rule that blocked the transition | keep | excluded | — |
| 1328 | /// An enforcing graph rule was bypassed via &#96;--force&#96; at a state transition | keep | excluded | — |
| 1329 | /// (CC-2). | keep | excluded | — |
| 1330 | /// | keep | excluded | — |
| 1331 | /// The transition-path counterpart of [&#96;EventBody::LocalRuleBypassed&#96;]: emitted | keep | excluded | — |
| 1332 | /// once per enforce graph rule whose &#96;error&#96; finding was overridden by | keep | excluded | — |
| 1333 | /// &#96;--force&#96; during a &#96;--state&#96; transition. Unlike &#96;LocalRuleBypassed&#96; (which | keep | excluded | — |
| 1334 | /// the write path emits AFTER its save commits), this event is appended inside | keep | excluded | — |
| 1335 | /// &#96;enforce_transition_graph_rules&#96;, i.e. just BEFORE the caller persists the | keep | excluded | — |
| 1336 | /// issue save — the enforcement and its audit entry are produced together, | keep | excluded | — |
| 1337 | /// then the caller commits the transition. Kept distinct from the write-path | keep | excluded | — |
| 1338 | /// bypass so the audit log can tell apart a forced write from a forced | keep | excluded | — |
| 1339 | /// transition. | keep | excluded | — |
| 1341 | /// Issue whose transition bypassed the rule | keep | excluded | — |
| 1343 | /// State the issue transitioned into | keep | excluded | — |
| 1345 | /// Name of the enforce graph rule that was bypassed | keep | excluded | — |
| 1348 | /// A complete profile lifecycle mutation reached its durable commit point. | keep | excluded | — |
| 1349 | /// | keep | excluded | — |
| 1350 | /// One record summarizes the requested operation and every profile in the | keep | excluded | — |
| 1351 | /// dependency-first aggregate, with each package's id, version and applied | keep | excluded | — |
| 1352 | /// variable values. | keep | excluded | — |
| 1354 | /// Requested lifecycle operation. | keep | excluded | — |
| 1356 | /// Per-profile outcomes in stable aggregate order. | keep | excluded | — |
| 1359 | /// An explicit per-invocation override permitted a state-mutating command | keep | excluded | — |
| 1360 | /// inside a linked non-primary checkout. | keep | excluded | — |
| 1361 | /// | keep | excluded | — |
| 1362 | /// Repository-scoped, like [&#96;EventBody::ProfileLifecycle&#96;]: the override is | keep | excluded | — |
| 1363 | /// decided for the whole invocation before any issue is known, so the record | keep | excluded | — |
| 1364 | /// carries no issue id. It exists because an ordinary mutation record cannot | keep | excluded | — |
| 1365 | /// show that the invocation was permitted by an override rather than by a | keep | excluded | — |
| 1366 | /// permissive declared stance: the pair of stances is the audit fact. | keep | excluded | — |
| 1367 | /// | keep | excluded | — |
| 1368 | /// The finalizer's event pass composes the record into the same | keep | excluded | — |
| 1369 | /// materialization plan as the mutation the override permitted, from the | keep | excluded | — |
| 1370 | /// invocation-scoped annotation the dispatch site installs, so the record and | keep | excluded | — |
| 1371 | /// the mutation it explains become durable together or not at all. | keep | excluded | — |
| 1373 | /// Root of the linked checkout whose store the invocation mutated. | keep | excluded | — |
| 1375 | /// The stance declared for the repository, which would have refused the | keep | excluded | — |
| 1376 | /// invocation. | keep | excluded | — |
| 1378 | /// The per-invocation stance that outranked the declaration and | keep | excluded | — |
| 1379 | /// permitted the invocation. | keep | excluded | — |
| 1382 | /// A write that records no domain event reached its commit point. | keep | excluded | — |
| 1383 | /// | keep | excluded | — |
| 1384 | /// Repository-scoped: it stands in for the domain event such a write lacks, | keep | excluded | — |
| 1385 | /// so every redo record grows the log by at least one record. | keep | excluded | — |
| 1387 | /// Sorted repository-relative paths the write wrote, made or deleted. | keep | excluded | — |
| 1392 | /// One event-log record: an id and a timestamp around a tagged [&#96;EventBody&#96;]. | keep | excluded | — |
| 1393 | /// | keep | excluded | — |
| 1394 | /// The body is flattened, so a record is the body's tagged object plus &#96;id&#96; | keep | excluded | — |
| 1395 | /// and &#96;timestamp&#96;; flattening rules out &#96;deny_unknown_fields&#96;. Only the | keep | excluded | — |
| 1396 | /// mutation finalizer, event decoding and | keep | excluded | — |
| 1397 | /// &#96;EventTag::sample&#96; build | keep | excluded | — |
| 1398 | /// one; everything else drafts an [&#96;EventBody&#96;]. | keep | excluded | — |
| 1401 | /// Finalizer-assigned event id. | keep | excluded | — |
| 1403 | /// The single timestamp of the mutation that recorded this event. | keep | excluded | — |
| 1405 | /// What this event records. | keep | excluded | — |
| 1411 | /// Stamp &#96;body&#96; with the identity the mutation finalizer assigns. | delete | duplicate | domain/types.rs:1311 |
| 1432 | /// The issue this event names; see [&#96;EventBody::issue_id&#96;]. | delete | duplicate | domain/event_catalog.rs:36 |
| 1437 | /// This event's &#96;type&#96; tag; see [&#96;EventBody::get_type&#96;]. | delete | duplicate | domain/event_catalog.rs:51 |
| 1452 | /// Takes a typed [&#96;Assignee&#96;] so a malformed actor can never be logged; the | delete | duplicate | domain/types.rs:145 |
| 1453 | /// caller parses (and thereby validates) the actor before constructing the | delete | duplicate | domain/types.rs:145 |
| 1454 | /// event. | delete | duplicate | domain/types.rs:145 |
| 1463 | /// &#96;updated_by&#96; is a typed [&#96;Assignee&#96;] (the actor who passed the gate), so | delete | duplicate | domain/types.rs:145 |
| 1464 | /// no malformed actor can be logged. | delete | duplicate | domain/types.rs:145 |
| 1477 | /// &#96;updated_by&#96; is a typed [&#96;Assignee&#96;] (the actor who failed the gate), so | delete | duplicate | domain/types.rs:145 |
| 1478 | /// no malformed actor can be logged. | delete | duplicate | domain/types.rs:145 |
| 1525 | /// Records that an issue was permanently deleted, preserving an audit trail | keep | rationale | — |
| 1526 | /// of the removal in the event log (the issue file itself is gone). | keep | rationale | — |
| 1531 | /// Records that a &#96;--force&#96; write deliberately bypassed an &#96;enforce&#96; rule | delete | duplicate | domain/types.rs:1213 |
| 1532 | /// whose &#96;error&#96; finding would otherwise have blocked the write (DR §7.6). | delete | duplicate | domain/types.rs:1213 |
| 1537 | /// Records that an enforcing graph rule blocked the issue's transition into | delete | duplicate | domain/types.rs:1225 |
| 1538 | /// &#96;target&#96; (CC-2). Appended before the blocking error is returned, one per | delete | duplicate | domain/types.rs:1225 |
| 1539 | /// blocking rule. | delete | duplicate | domain/types.rs:1225 |
| 1548 | /// Records that a &#96;--force&#96; transition deliberately bypassed an enforcing | delete | duplicate | domain/types.rs:1241 |
| 1549 | /// graph rule whose &#96;error&#96; finding would otherwise have blocked the | delete | duplicate | domain/types.rs:1241 |
| 1550 | /// transition into &#96;target&#96; (CC-2). | delete | duplicate | domain/types.rs:1241 |
| 1559 | /// Create the aggregate profile lifecycle audit event. | delete | duplicate | domain/types.rs:1258 |
| 1570 | /// &#96;checkout&#96; is the linked checkout's root as reported by the selected-root | delete | duplicate | repository_state/mutation.rs:202 |
| 1571 | /// worktree authority; &#96;declared_stance&#96; is the repository's declaration and | delete | duplicate | repository_state/mutation.rs:202 |
| 1572 | /// &#96;invocation_override&#96; the per-invocation stance that outranked it under | delete | duplicate | domain/types.rs:1087 |
| 1573 | /// [&#96;LinkedCheckoutWriteStance::resolve&#96;]. | delete | duplicate | domain/types.rs:1087 |
| 1586 | /// Draft the record of an event-less write naming the sorted | delete | duplicate | domain/types.rs:1292 |
| 1587 | /// repository-relative &#96;paths&#96; it wrote, made or deleted. | delete | duplicate | domain/types.rs:1297 |
| 1592 | /// The issue this event names; &#96;None&#96; for repository-scoped events. | delete | duplicate | domain/event_catalog.rs:36 |
| 1615 | /// The string is the value serde writes into the record's &#96;type&#96; field, and | delete | duplicate | domain/event_catalog.rs:51 |
| 1616 | /// the value of the &#96;type&#96; field of each &#96;.jit/events.jsonl&#96; line. It is suppli | delete | duplicate | domain/event_catalog.rs:51 |
| 1617 | /// by [&#96;EventTag::as_str&#96;](crate::domain::event_catalog::EventTag::as_str), the | delete | duplicate | domain/event_catalog.rs:51 |
| 1618 | /// definition of the tag vocabulary, via [&#96;EventBody::tag&#96;]. | delete | duplicate | domain/event_catalog.rs:51 |
| 1950 | // The TOML key and the per-invocation override share one parser, so a | delete | restates | restates |
| 1951 | // token either source accepts is accepted by the other. | delete | restates | restates |
| 2565 | // chrono's default serde emits RFC 3339, parseable back to the same instant. | delete | restates | restates |
| 2607 | // The constructors only accept an already-parsed &#96;Assignee&#96;, so a | delete | restates | restates |
| 2608 | // malformed actor is rejected at parse time and can never reach an | delete | restates | restates |
| 2609 | // event. (&#96;"issue-update"&#96; is the kind of non-assignee actor that the | delete | duplicate | domain/types.rs:1195 |
| 2610 | // string-typed &#96;IssueUpdated.updated_by&#96; still carries.) | delete | duplicate | domain/types.rs:1195 |
| 2628 | /// A role a namespace declaration assigns its namespace; an engine operation | keep | excluded | — |
| 2629 | /// that records a label for the role writes it under the declaring namespace. | keep | excluded | — |
| 2632 | /// Records why &#96;issue reject --reason&#96; rejected an issue. | keep | excluded | — |
| 2637 | /// A role that does not resolve to exactly one declaring namespace. | delete | duplicate | domain/types.rs:2634 |
| 2652 | /// Every declaring namespace, sorted. | keep | contract | — |
| 2660 | /// Whether only one label from this namespace can be applied per issue | keep | contract | — |
| 2662 | /// The role this namespace declares, if any | delete | restates | restates |
| 2668 | /// Create a new namespace with given properties and no role | delete | restates | restates |
| 2680 | /// Schema version for future migrations | delete | restates | restates |
| 2683 | /// Type hierarchy the repository declared, absent when it declared none | delete | duplicate | domain/types.rs:2617 |
| 2686 | /// Label associations for membership namespaces (type_name -&gt; namespace) | delete | duplicate | domain/type_taxonomy.rs:60 |
| 2687 | /// e.g., "epic" -&gt; "epic", "release" -&gt; "milestone" | delete | duplicate | domain/type_taxonomy.rs:60 |
| 2690 | /// List of type names that are considered strategic (optional) | delete | restates | restates |
| 2691 | /// e.g., ["milestone", "epic"] | delete | restates | restates |
| 2697 | /// A registry declaring nothing: no namespace, no type hierarchy, no | delete | restates | restates |
| 2698 | /// membership association and no strategic type. | delete | restates | restates |
| 2699 | /// | delete | restates | restates |
| 2700 | /// Equivalent to what | keep | contract | — |
| 2701 | /// [&#96;namespaces_from_config&#96;](crate::config_manager::namespaces_from_config) | keep | contract | — |
| 2702 | /// builds for a &#96;config.toml&#96; that declares neither &#96;[namespaces]&#96; nor | keep | contract | — |
| 2703 | /// &#96;[type_hierarchy]&#96;, so the rules derived from it are exactly the ones | keep | contract | — |
| 2704 | /// that need no declaration. | keep | contract | — |
| 2715 | /// Ensure namespaces exist for all membership labels in label_associations. | keep | contract | — |
| 2716 | /// Dynamically creates namespace entries for custom type names. | delete | restates | restates |
| 2733 | /// &#96;self&#96; with the type hierarchy and membership associations of the | keep | contract | — |
| 2734 | /// declared test vocabulary ([&#96;test_taxonomy&#96;](crate::test_taxonomy::test_taxon | keep | contract | — |
| 2735 | /// added, for the suites whose subject is a rule keyed on a declared | keep | contract | — |
| 2736 | /// hierarchy. | keep | contract | — |
| 2737 | /// | delete | restates | restates |
| 2738 | /// Derived from that one declaration rather than restating it, and reachable | delete | duplicate | domain/types.rs:2593 |
| 2739 | /// only under &#96;cfg(test)&#96; or &#96;feature = "test-support"&#96;, so no adopter build | delete | duplicate | domain/types.rs:2593 |
| 2740 | /// compiles the vocabulary and no repository can receive it. | delete | duplicate | domain/types.rs:2593 |
| 2761 | /// The type hierarchy this registry declares, as a type-name to level map. | delete | restates | restates |
| 2762 | /// | delete | restates | restates |
| 2763 | /// Empty when the repository declared no &#96;[type_hierarchy]&#96;, which is what | keep | contract | — |
| 2764 | /// keeps the rules keyed on it — the &#96;type:&#96; value enumeration and the two | keep | contract | — |
| 2765 | /// hierarchy graph warnings — out of such a repository's rule set. | keep | contract | — |
| 2778 | /// The one namespace declaring &#96;role&#96;. | delete | restates | restates |
| 2779 | /// | delete | restates | restates |
| 2780 | /// # Errors | keep | contract | — |
| 2781 | /// | keep | contract | — |
| 2782 | /// [&#96;NamespaceRoleError&#96;] when no namespace, or more than one, declares it. | keep | contract | — |

## Part B

Line numbers from `c99fc88ee`, including the removed sides of the four sentence-only edits.

| old line | text (first 80 chars) | verdict |
| --- | --- | --- |
| 2 | //! | restates |
| 3 | //! This module defines the fundamental data structures used throughout the syst | restates |
| 4 | //! issues, gates, events, and their associated states and priorities. | restates |
| 17 | /// Length of short issue ID (git-style short hash) | restates |
| 48 | /// Check if this state is terminal (Done or Rejected) | restates |
| 49 | /// | restates |
| 50 | /// Terminal states represent closure - either successful completion (Done) | home domain/types.rs:49 |
| 51 | /// or decision not to implement (Rejected). Both unblock dependent issues. | home domain/types.rs:49 |
| 80 | /// Whether an issue in &#96;state&#96; (archived from &#96;archived_from&#96;) is terminal for | home domain/types.rs:49 |
| 81 | /// dependency and readiness purposes. | home domain/types.rs:49 |
| 82 | /// | home domain/types.rs:49 |
| 83 | /// The single archived-aware terminality predicate: true exactly when | home domain/types.rs:49 |
| 84 | /// [&#96;effective_terminal_state&#96;] resolves to a terminal state. Prefer the | home domain/types.rs:49 |
| 85 | /// convenience methods [&#96;Issue::is_effectively_terminal&#96;] / | home domain/types.rs:49 |
| 86 | /// [&#96;MinimalIssue::is_effectively_terminal&#96;] when a whole record is in hand. | home domain/types.rs:49 |
| 91 | /// Whether a dependency whose target sits in &#96;state&#96; (archived from | restates |
| 92 | /// &#96;archived_from&#96;) is met. | restates |
| 93 | /// | restates |
| 94 | /// This is the single definition of dependency satisfaction: a dependency is me | home domain/types.rs:76 |
| 95 | /// exactly when its target reached an *effective* terminal state | home domain/types.rs:49 |
| 96 | /// ([&#96;is_effectively_terminal&#96;] — &#96;Done&#96;, &#96;Rejected&#96;, or &#96;Archived&#96; from one of | home domain/types.rs:49 |
| 97 | /// those). Every surface that asks whether a dependency still holds work back | home domain/types.rs:55 |
| 143 | /// Format applied when neither the issue nor &#96;[validation]&#96; declares one. | home domain/types.rs:106 |
| 168 | /// | restates |
| 169 | /// Issues and gate states identify the responsible agent or person with a | home domain/types.rs:303 |
| 170 | /// &#96;kind:identifier&#96; string (e.g. &#96;agent:copilot&#96;, &#96;human:alice&#96;, | home domain/types.rs:303 |
| 171 | /// &#96;ci:github-actions&#96;). This newtype is the single place that format is parsed | home domain/types.rs:166 |
| 172 | /// and validated: every value stored in [&#96;Issue::assignee&#96;] or | home domain/types.rs:166 |
| 173 | /// [&#96;GateState::updated_by&#96;] is built through [&#96;Assignee::from_str&#96;] (directly  | home domain/types.rs:166 |
| 174 | /// via deserialization), so a raw, unvalidated string can never reach storage. | home domain/types.rs:166 |
| 175 | /// | restates |
| 176 | /// The fields are private; construct an &#96;Assignee&#96; by parsing (&#96;str::parse&#96; / | restates |
| 177 | /// [&#96;FromStr&#96;]) or take an engine-owned actor from its associated constant, and | restates |
| 178 | /// read the parts via [&#96;Assignee::kind&#96;] / [&#96;Assignee::identifier&#96;]. It | restates |
| 179 | /// serializes transparently as the &#96;kind:identifier&#96; string (through | home domain/types.rs:245 |
| 180 | /// [&#96;std::fmt::Display&#96;] / [&#96;FromStr&#96;]), so on-disk issue JSON is unchanged. | home domain/types.rs:245 |
| 198 | /// executor (as opposed to a human or agent attestation). A recorded pass | home domain/types.rs:163 |
| 199 | /// whose &#96;updated_by&#96; equals this value is an auto-era pass with no human | history |
| 200 | /// attestation behind it, which matters when a gate is later redefined to | history |
| 201 | /// manual mode. | history |
| 214 | /// The kind segment before the first colon (e.g. &#96;agent&#96; in &#96;agent:copilot&#96;). | home domain/types.rs:209 |
| 219 | /// The identifier segment after the first colon (e.g. &#96;copilot&#96;). | home domain/types.rs:209 |
| 225 | /// Error returned when a string cannot be parsed as an [&#96;Assignee&#96;]. | restates |
| 226 | /// | restates |
| 232 | /// The input was empty. | restates |
| 235 | /// The input had no &#96;:&#96; separating kind from identifier. | home domain/types.rs:209 |
| 240 | /// The kind segment (before the colon) was empty. | restates |
| 245 | /// The identifier segment (after the colon) was empty. | restates |
| 277 | /// Render as the canonical &#96;kind:identifier&#96; string. | home domain/types.rs:245 |
| 415 | /// Decode-boundary mirror of [&#96;Issue&#96;]; [&#96;TryFrom&#96;] enforces that an &#96;Archived&#96; | home domain/types.rs:359 |
| 416 | /// record carries &#96;archived_from&#96;. | home domain/types.rs:359 |
| 447 | /// An archived issue record that does not say which state it was archived from. | home domain/types.rs:359 |
| 484 | /// The readiness change the dependency graph demands for a stored issue. | restates |
| 485 | /// | restates |
| 486 | /// Readiness is stored on the issue and is also derivable from the graph, so th | home validation/repository.rs:754 |
| 487 | /// two views must agree. [&#96;Issue::derive_readiness_correction&#96;] names the chang | home validation/repository.rs:754 |
| 488 | /// that restores agreement for one issue; | home domain/types.rs:520 |
| 489 | /// [&#96;derive_readiness_corrections&#96;](crate::domain::queries::derive_readiness_co | home domain/queries.rs:655 |
| 490 | /// collects them for the issues a mutation can affect. | home domain/queries.rs:655 |
| 501 | /// Draft issue &#96;id&#96; carrying no authoritative lifecycle timestamps. | home domain/types.rs:444 |
| 502 | /// | restates |
| 533 | /// Get short ID (first 8 characters of UUID) | home domain/identity.rs:40 |
| 534 | /// | restates |
| 535 | /// Returns a git-style short hash for human-readable output. | home domain/identity.rs:40 |
| 541 | /// The terminal state this issue counts as for dependency, readiness, and | home domain/types.rs:49 |
| 542 | /// delivery accounting — its effective terminal state | home domain/types.rs:49 |
| 543 | /// ([&#96;effective_terminal_state&#96;]). &#96;Some(Done)&#96;/&#96;Some(Rejected)&#96; when | home domain/types.rs:49 |
| 544 | /// literally terminal or archived from one of those; &#96;None&#96; otherwise. | home domain/types.rs:49 |
| 549 | /// Whether this issue is terminal for dependency and readiness purposes, | home domain/types.rs:49 |
| 550 | /// accounting for terminality-preserving &#96;Archived&#96; | home domain/types.rs:49 |
| 551 | /// ([&#96;is_effectively_terminal&#96;]). | home domain/types.rs:49 |
| 556 | /// Check if this issue is blocked by unmet dependencies | restates |
| 557 | /// | restates |
| 560 | /// Note: Gates do not block work from starting, only from completing. | home domain/types.rs:28 |
| 567 | /// Check if this issue has unpassed gates | restates |
| 568 | /// | restates |
| 569 | /// Returns true if any required gate hasn't passed. | restates |
| 570 | /// Used to determine if issue can transition to Done. | home domain/types.rs:541 |
| 577 | /// Get list of unpassed gates | restates |
| 578 | /// | restates |
| 579 | /// Returns a vector of gate keys that have not yet passed. | restates |
| 603 | /// paths can drift (&#96;@/invariant/derived-state-coherence&#96;). The | home domain/types.rs:524 |
| 604 | /// whole-repository check reports any correction as a violation. | home validation/repository.rs:785 |
| 627 | /// Stamp [&#96;first_ready_at&#96;](Self::first_ready_at) at the FIRST Ready | home domain/types.rs:330 |
| 628 | /// transition; a later cycle back through Ready is a no-op. | home domain/types.rs:330 |
| 629 | /// | home domain/types.rs:330 |
| 630 | /// Uses [&#96;Option::get_or_insert&#96;], so it records &#96;at&#96; only when the field is | home domain/types.rs:330 |
| 631 | /// still absent — the "first occurrence" semantics the lifecycle timestamps | home domain/types.rs:330 |
| 632 | /// require. Call at every path that lands [&#96;State::Ready&#96;]. | home domain/types.rs:330 |
| 637 | /// Stamp [&#96;claimed_at&#96;](Self::claimed_at) at the FIRST claim/assignment; a | home domain/types.rs:339 |
| 638 | /// later re-assignment is a no-op. | home domain/types.rs:339 |
| 643 | /// Stamp [&#96;done_at&#96;](Self::done_at) at the FIRST Done transition; re-opening | home domain/types.rs:348 |
| 644 | /// and re-completing does NOT overwrite it. | home domain/types.rs:348 |
| 674 | // Custom serialization to add computed short_id | restates |
| 717 | /// Get short ID (first 8 characters of UUID) | home domain/identity.rs:40 |
| 722 | /// Whether this issue is terminal for dependency and readiness purposes, | home domain/types.rs:49 |
| 723 | /// accounting for terminality-preserving &#96;Archived&#96; | home domain/types.rs:49 |
| 724 | /// ([&#96;is_effectively_terminal&#96;]). | home domain/types.rs:49 |
| 743 | // Custom serialization to add computed short_id (mirrors MinimalIssue) | restates |
| 789 | /// Implement GraphNode for Issue to enable dependency graph operations | restates |
| 823 | /// Structured context passed to gate checker processes | home domain/types.rs:726 |
| 824 | /// | restates |
| 829 | /// Schema version for forward compatibility | restates |
| 836 | /// Gate definition as JSON value | restates |
| 938 | /// Whether an evaluation of &#96;gate_key&#96; over inputs digesting to &#96;digest&#96; | home domain/types.rs:825 |
| 939 | /// may carry this run's verdict. | home domain/types.rs:825 |
| 940 | /// | restates |
| 941 | /// Three things must hold together. The digests must match, which is what | home domain/types.rs:810 |
| 942 | /// makes the two evaluations questions about identical content. The run | home domain/types.rs:810 |
| 959 | /// The inputs digest under which this run is a reuse source | restates |
| 960 | /// ([&#96;is_reusable_for&#96;](Self::is_reusable_for) its own gate), or &#96;None&#96;. | restates |
| 967 | /// The draft record of a manual gate's attestation of &#96;status&#96; by &#96;by&#96;. | restates |
| 968 | /// | restates |
| 1073 | /// The earlier run this verdict was taken from, or &#96;None&#96; when the verdict | home domain/types.rs:915 |
| 1074 | /// is this run's own. | home domain/types.rs:915 |
| 1082 | /// Whether this run executed the checker that produced its verdict. | restates |
| 1158 | /// Failure to parse a linked-checkout write stance token. | restates |
| 1161 | /// The value is not one of &#96;"refuse"&#96; or &#96;"allow"&#96;. | restates |
| 1164 | /// The unrecognised value. | restates |
| 1202 | /// Resolve the effective stance for one invocation. | restates |
| 1203 | /// | restates |
| 1438 | /// Stamp &#96;body&#96; with the identity the mutation finalizer assigns. | home domain/types.rs:1311 |
| 1447 | /// The tagged body this event records. | restates |
| 1452 | /// This event's id. | restates |
| 1457 | /// When this event occurred. | restates |
| 1462 | /// The issue this event names; see [&#96;EventBody::issue_id&#96;]. | home domain/event_catalog.rs:36 |
| 1467 | /// This event's &#96;type&#96; tag; see [&#96;EventBody::get_type&#96;]. | home domain/event_catalog.rs:51 |
| 1474 | /// Create an issue created event | restates |
| 1483 | /// Create an issue claimed event. | restates |
| 1484 | /// | restates |
| 1485 | /// Takes a typed [&#96;Assignee&#96;] so a malformed actor can never be logged; the | home domain/types.rs:145 |
| 1486 | /// caller parses (and thereby validates) the actor before constructing the | home domain/types.rs:145 |
| 1487 | /// event. | home domain/types.rs:145 |
| 1492 | /// Create an issue state changed event | restates |
| 1497 | /// Create a gate passed event. | restates |
| 1498 | /// | restates |
| 1499 | /// &#96;updated_by&#96; is a typed [&#96;Assignee&#96;] (the actor who passed the gate), so | home domain/types.rs:145 |
| 1500 | /// no malformed actor can be logged. | home domain/types.rs:145 |
| 1513 | /// Create a gate failed event. | restates |
| 1514 | /// | restates |
| 1515 | /// &#96;updated_by&#96; is a typed [&#96;Assignee&#96;] (the actor who failed the gate), so | home domain/types.rs:145 |
| 1516 | /// no malformed actor can be logged. | home domain/types.rs:145 |
| 1529 | /// Create a gate added event | restates |
| 1534 | /// Create a gate removed event | restates |
| 1539 | /// Create an issue completed event | restates |
| 1544 | /// Create a dependency reduced event | restates |
| 1559 | /// Create an issue updated event | restates |
| 1568 | /// Create an issue deleted event. | restates |
| 1569 | /// | restates |
| 1576 | /// Create a local-rule-bypassed event. | restates |
| 1577 | /// | restates |
| 1578 | /// Records that a &#96;--force&#96; write deliberately bypassed an &#96;enforce&#96; rule | home domain/types.rs:1213 |
| 1579 | /// whose &#96;error&#96; finding would otherwise have blocked the write (DR §7.6). | home domain/types.rs:1213 |
| 1584 | /// Create a transition-blocked event. | restates |
| 1585 | /// | restates |
| 1586 | /// Records that an enforcing graph rule blocked the issue's transition into | home domain/types.rs:1225 |
| 1587 | /// &#96;target&#96; (CC-2). Appended before the blocking error is returned, one per | home domain/types.rs:1225 |
| 1588 | /// blocking rule. | home domain/types.rs:1225 |
| 1597 | /// Create a graph-rule-bypassed event. | restates |
| 1598 | /// | restates |
| 1599 | /// Records that a &#96;--force&#96; transition deliberately bypassed an enforcing | home domain/types.rs:1241 |
| 1600 | /// graph rule whose &#96;error&#96; finding would otherwise have blocked the | home domain/types.rs:1241 |
| 1601 | /// transition into &#96;target&#96; (CC-2). | home domain/types.rs:1241 |
| 1610 | /// Create the aggregate profile lifecycle audit event. | home domain/types.rs:1258 |
| 1621 | /// Draft the record of an override that permitted a mutation inside a linked | restates |
| 1622 | /// checkout. | restates |
| 1623 | /// | restates |
| 1624 | /// &#96;checkout&#96; is the linked checkout's root as reported by the selected-root | home repository_state/mutation.rs:202 |
| 1625 | /// worktree authority; &#96;declared_stance&#96; is the repository's declaration and | home repository_state/mutation.rs:202 |
| 1626 | /// &#96;invocation_override&#96; the per-invocation stance that outranked it under | home domain/types.rs:1087 |
| 1627 | /// [&#96;LinkedCheckoutWriteStance::resolve&#96;]. | home domain/types.rs:1087 |
| 1640 | /// Draft the record of an event-less write naming the sorted | home domain/types.rs:1292 |
| 1641 | /// repository-relative &#96;paths&#96; it wrote, made or deleted. | home domain/types.rs:1297 |
| 1646 | /// The issue this event names; &#96;None&#96; for repository-scoped events. | home domain/event_catalog.rs:36 |
| 1669 | /// Get the event type as a string. | restates |
| 1670 | /// | restates |
| 1671 | /// The string is the value serde writes into the record's &#96;type&#96; field, and | home domain/event_catalog.rs:51 |
| 1672 | /// the value of the &#96;type&#96; field of each &#96;.jit/events.jsonl&#96; line. It is suppli | home domain/event_catalog.rs:51 |
| 1673 | /// by [&#96;EventTag::as_str&#96;](crate::domain::event_catalog::EventTag::as_str), the | home domain/event_catalog.rs:51 |
| 1674 | /// definition of the tag vocabulary, via [&#96;EventBody::tag&#96;]. | home domain/event_catalog.rs:51 |
| 2006 | // The TOML key and the per-invocation override share one parser, so a | restates |
| 2007 | // token either source accepts is accepted by the other. | restates |
| 2162 | // Gates don't block work from starting | restates |
| 2164 | // But gates do prevent completion | restates |
| 2184 | // Gates don't block work from starting | restates |
| 2186 | // But gates do prevent completion | restates |
| 2206 | // Gates don't block work from starting | restates |
| 2208 | // But gates do prevent completion | restates |
| 2270 | // State model tests for Backlog and Gated states | restates |
| 2402 | // Tests for Rejected state | restates |
| 2450 | // Archived is terminality-preserving: a dependency archived from a | home domain/types.rs:56 |
| 2451 | // terminal state stays met; one archived from a non-terminal state does | home domain/types.rs:56 |
| 2452 | // not. | home domain/types.rs:56 |
| 2469 | // A non-archived state ignores any archived_from value. | home domain/types.rs:61 |
| 2491 | // Rejected dependencies should unblock, like Done | home domain/types.rs:55 |
| 2634 | // chrono's default serde emits RFC 3339, parseable back to the same instant. | restates |
| 2676 | // The constructors only accept an already-parsed &#96;Assignee&#96;, so a | restates |
| 2677 | // malformed actor is rejected at parse time and can never reach an | restates |
| 2678 | // event. (&#96;"issue-update"&#96; is the kind of non-assignee actor that the | home domain/types.rs:1195 |
| 2679 | // string-typed &#96;IssueUpdated.updated_by&#96; still carries.) | home domain/types.rs:1195 |
| 2706 | /// A role that does not resolve to exactly one declaring namespace. | home domain/types.rs:2634 |
| 2709 | /// No namespace declares the role. | restates |
| 2714 | /// The undeclared role. | restates |
| 2717 | /// Several namespaces declare the role. | restates |
| 2723 | /// The role declared more than once. | restates |
| 2730 | /// Label namespace configuration | restates |
| 2733 | /// Human-readable description | restates |
| 2737 | /// The role this namespace declares, if any | restates |
| 2743 | /// Create a new namespace with given properties and no role | restates |
| 2753 | /// Container for all label namespaces | restates |
| 2756 | /// Schema version for future migrations | restates |
| 2758 | /// Map of namespace name to configuration | restates |
| 2760 | /// Type hierarchy the repository declared, absent when it declared none | home domain/types.rs:2617 |
| 2763 | /// Label associations for membership namespaces (type_name -&gt; namespace) | home domain/type_taxonomy.rs:60 |
| 2764 | /// e.g., "epic" -&gt; "epic", "release" -&gt; "milestone" | home domain/type_taxonomy.rs:60 |
| 2767 | /// List of type names that are considered strategic (optional) | restates |
| 2768 | /// e.g., ["milestone", "epic"] | restates |
| 2774 | /// A registry declaring nothing: no namespace, no type hierarchy, no | restates |
| 2775 | /// membership association and no strategic type. | restates |
| 2776 | /// | restates |
| 2793 | /// Dynamically creates namespace entries for custom type names. | restates |
| 2797 | // Only create namespace if it doesn't already exist | restates |
| 2815 | /// | restates |
| 2816 | /// Derived from that one declaration rather than restating it, and reachable | home domain/types.rs:2593 |
| 2817 | /// only under &#96;cfg(test)&#96; or &#96;feature = "test-support"&#96;, so no adopter build | home domain/types.rs:2593 |
| 2818 | /// compiles the vocabulary and no repository can receive it. | home domain/types.rs:2593 |
| 2839 | /// The type hierarchy this registry declares, as a type-name to level map. | restates |
| 2840 | /// | restates |
| 2848 | /// Add or update a namespace | restates |
| 2853 | /// Get a namespace by name | restates |
| 2858 | /// The one namespace declaring &#96;role&#96;. | restates |
| 2859 | /// | restates |

## Edits

Edits use pre-edit line numbers.

- deleted L2
- deleted L3
- deleted L16
- deleted L47
- deleted L48
- deleted L49
- deleted L50
- deleted L79
- deleted L80
- deleted L81
- deleted L82
- deleted L83
- deleted L84
- deleted L85
- deleted L90
- deleted L91
- deleted L92
- deleted L93
- deleted L94
- deleted L95
- deleted L96 (sentence only)
- deleted L142
- deleted L167
- deleted L168
- deleted L169
- deleted L170
- deleted L171
- deleted L172
- deleted L173
- deleted L174
- deleted L175
- deleted L176
- deleted L177
- deleted L178
- deleted L179
- deleted L197 (sentence only)
- deleted L198
- deleted L199
- deleted L200
- deleted L213
- deleted L218
- deleted L224
- deleted L225
- deleted L272
- deleted L410
- deleted L411
- deleted L478
- deleted L479
- deleted L480
- deleted L481
- deleted L482
- deleted L483
- deleted L484
- deleted L495
- deleted L496
- deleted L527
- deleted L528
- deleted L529
- deleted L545
- deleted L552
- deleted L553
- deleted L583 (sentence only)
- deleted L584
- deleted L607
- deleted L608
- deleted L609
- deleted L610
- deleted L611
- deleted L612
- deleted L617
- deleted L618
- deleted L623
- deleted L624
- deleted L796
- deleted L797
- deleted L802
- deleted L809
- deleted L911
- deleted L912
- deleted L913
- deleted L914
- deleted L915 (sentence only)
- deleted L932
- deleted L933
- deleted L940
- deleted L941
- deleted L1046
- deleted L1047
- deleted L1055
- deleted L1131
- deleted L1134
- deleted L1137
- deleted L1175
- deleted L1176
- deleted L1411
- deleted L1432
- deleted L1437
- deleted L1452
- deleted L1453
- deleted L1454
- deleted L1463
- deleted L1464
- deleted L1477
- deleted L1478
- deleted L1531
- deleted L1532
- deleted L1537
- deleted L1538
- deleted L1539
- deleted L1548
- deleted L1549
- deleted L1550
- deleted L1559
- deleted L1570
- deleted L1571
- deleted L1572
- deleted L1573
- deleted L1586
- deleted L1587
- deleted L1592
- deleted L1615
- deleted L1616
- deleted L1617
- deleted L1618
- deleted L1950
- deleted L1951
- deleted L2565
- deleted L2607
- deleted L2608
- deleted L2609
- deleted L2610
- deleted L2637
- deleted L2662
- deleted L2668
- deleted L2680
- deleted L2683
- deleted L2686
- deleted L2687
- deleted L2690
- deleted L2691
- deleted L2697
- deleted L2698
- deleted L2699
- deleted L2716
- deleted L2737
- deleted L2738
- deleted L2739
- deleted L2740
- deleted L2761
- deleted L2762
- deleted L2778
- deleted L2779

kept: 453, deleted: 148, restored: 0


## Contract-loss screen (adversarial check e, read-only)

LOST: 0
