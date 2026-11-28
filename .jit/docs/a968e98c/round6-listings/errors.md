# crates/jit/src/errors.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

Edited only crates/jit/src/errors.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-src-errors/crates/jit/src/errors.rs`). `git diff --check` passed, all non-comment lines match the dispatch version byte for byte, and every distinct evidence pointer from `9aee8fecb` remains. The file has no protected derives, doctests, or string literals matched by the comment scan.

One wording issue remains in the dependency-batch comment (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-src-errors/crates/jit/src/errors.rs:406`). It attributes ambiguous-ID resolution to `add_dependencies`, while `add_requested_dependencies` performs that step. I retained the original passage because the sentence carrying `jit:c8518f2a` refers back to the two checks named there.

### Part A

Line numbers refer to the dispatch snapshot. Homes use final line numbers relative to `crates/jit/src/`.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! Actionable error formatting for improved user experience.` | keep | orientation | — |
| 36 | `/// Renders the error text verbatim, with no "Error: " prefix: the single` | keep | contract | — |
| 37 | `/// prefix is added exactly once, by the top-level CLI printer` | keep | contract | — |
| 38 | ``/// (`main::main`), so wrapping this in another error type (as`` | keep | contract | — |
| 39 | ``/// [`RequiresGitError`] and [`LeaseNotFoundError`] do) never produces`` | keep | contract | — |
| 40 | `/// a doubled "Error: Error: " line.` | keep | contract | — |
| 70 | `/// A user-supplied argument or configuration value that failed to parse or` | keep | contract | — |
| 71 | `/// validate.` | keep | contract | — |
| 72 | `///` | delete | spacer | restates |
| 73 | ``/// This is the shared typed carrier for "invalid argument" conditions. `Display`` | delete | classifier and display | output/failure.rs:597 / errors.rs:1047 |
| 74 | `/// renders the human-readable message verbatim; the CLI downcasts to this type` | delete | classifier and display | output/failure.rs:597 / errors.rs:1047 |
| 75 | ``/// to classify the failure as an invalid-argument condition (exit code `2`)`` | delete | classifier | output/failure.rs:597 |
| 76 | `/// without scanning the message text.` | delete | classifier | output/failure.rs:291 |
| 77 | `///` | delete | spacer | restates |
| 78 | ``/// Use [`InvalidArgumentError::new`] at every origin whose error message the CL`` | delete | typed classification | output/failure.rs:597 |
| 79 | ``/// maps to exit code `2` (enum `FromStr` parse failures, config parse failures,`` | delete | typed classification | output/failure.rs:597 |
| 80 | `/// malformed CLI values), so the classification is driven by type rather than b` | delete | typed classification | output/failure.rs:597 |
| 81 | `/// substring matching.` | delete | typed classification | output/failure.rs:291 |
| 100 | `/// A server request whose HTTP method its route does not serve; classified as` | delete | HTTP error description | output.rs:717 |
| 101 | ``/// `METHOD_NOT_ALLOWED`.`` | delete | registered code | output.rs:611 |
| 118 | `/// A malformed label filter supplied to a query command.` | delete | query error condition | output/failure.rs:587 |
| 119 | `///` | delete | spacer | restates |
| 120 | ``/// This dedicated type carries the `INVALID_LABEL_PATTERN` machine-readable`` | delete | registered code | output/failure.rs:587 |
| 121 | `/// code, which the top-level CLI classifier selects structurally. Its display` | keep in part | contract | output/failure.rs:587 |
| 122 | `/// text is the exact validation message produced by` | keep | contract | — |
| 123 | ``/// [`crate::labels::validate_label_pattern`].`` | keep | contract | — |
| 142 | `/// This is the shared typed carrier for the long tail of lookup failures that d` | delete | generic lookup carrier | commands/serve.rs:235 |
| 143 | `/// not warrant a bespoke type (document references, gate keys, git paths,` | delete | generic lookup examples | commands/serve.rs:235 / commands/document.rs:1299 |
| 144 | ``/// the `jit-server` binary, …). The structured storage resources keep`` | delete | generic and dedicated errors | commands/serve.rs:235 / output/failure.rs:544 |
| 145 | ``/// their dedicated errors (e.g. [`crate::storage::IssueNotFoundError`]); this`` | delete | typed storage errors | output/failure.rs:544 |
| 146 | ``/// covers the rest. `Display` renders its message verbatim, and the CLI`` | delete | display and classifier | errors.rs:1059 / output/failure.rs:544 |
| 147 | `/// downcasts to it to classify the failure as a not-found condition` | delete | not-found classification | output/failure.rs:544 |
| 148 | ``/// (exit code `3`) without scanning the message text.`` | delete | not-found classification | output/failure.rs:544 |
| 167 | `/// An addressed item that no scope declares.` | delete | lookup condition | output/failure.rs:436 |
| 168 | `///` | delete | spacer | restates |
| 169 | `/// The CLI downcasts to this type to classify the failure as` | delete | item error classification | output/failure.rs:436 |
| 170 | ``/// [`ErrorCode::ItemNotFound`](crate::output::ErrorCode::ItemNotFound) without`` | delete | item error classification | output/failure.rs:436 |
| 171 | `/// scanning the message text.` | delete | typed classification | output/failure.rs:291 |
| 186 | `/// Shared typed carrier for already-exists conditions, e.g. a snapshot output` | delete | already-exists carrier | output/failure.rs:578 |
| 187 | `/// path that is already occupied. Carries the message verbatim; the CLI downcas` | delete | carrier and display | output/failure.rs:578 / errors.rs:1070 |
| 188 | ``/// to it to classify the failure as an already-exists condition (exit code `6`)`` | delete | exit mapping | output.rs:661 |
| 207 | ``/// Error returned when `jit issue delete` is refused for missing operator`` | delete | confirmation contract | errors.rs:177 |
| 208 | `/// confirmation.` | delete | confirmation contract | errors.rs:177 |
| 209 | `///` | delete | spacer | restates |
| 210 | `/// Deletion is a destructive, discouraged operation: the` | keep | contract | — |
| 211 | ``/// caller's process environment must set `JIT_ALLOW_DELETION=1` or the delete`` | keep | contract | — |
| 212 | `/// is refused before anything is written (jit:0daba57d). This typed wrapper is` | keep in part | evidence | output/failure.rs:651 |
| 213 | ``/// downcastable in `output::failure::classify` (→ `ExitCode::InvalidArgument`,`` | delete | classifier and exit mapping | output/failure.rs:651 |
| 214 | ``/// exit `2`) and renders as `DELETION_NOT_CONFIRMED` under `--json`, so both`` | delete | exit mapping and JSON code | output/failure.rs:651 / output.rs:606 |
| 215 | `/// output modes let a script distinguish "refused" from "deleted" reliably.` | delete | distinct refusal classification | output/failure.rs:651 / output.rs:606 |
| 249 | `/// A state-mutating invocation refused because it runs inside a linked` | delete | policy condition | commands/bootstrap.rs:345 |
| 250 | `/// non-primary checkout whose effective write stance is` | delete | policy condition | commands/bootstrap.rs:345 |
| 251 | ``/// [`LinkedCheckoutWriteStance::Refuse`](crate::domain::LinkedCheckoutWriteStan`` | delete | refusal condition | commands/bootstrap.rs:375 |
| 252 | `///` | delete | spacer | restates |
| 253 | `/// The refusal is raised at dispatch, before the repository mutation session` | keep | contract | — |
| 254 | `/// opens, so it is not a state change: nothing is written, locked, leased, or` | keep | contract | — |
| 255 | ``/// appended, and there is no residue for recovery to converge (`@/inv/event-log`` | keep | evidence | — |
| 256 | `/// is preserved rather than excepted).` | keep | invariant | — |
| 257 | `///` | delete | spacer | restates |
| 258 | `/// It carries the three facts a caller needs to act — the checkout it refused` | delete | envelope fields | output/failure.rs:173 |
| 259 | `/// in, the stance that refused it, and how to permit the operation — and the CL` | delete | envelope fields | output/failure.rs:173 |
| 260 | ``/// renders those same three into the `--json` envelope's `details` and`` | delete | envelope fields | output/failure.rs:173 |
| 261 | ``/// `suggestions`, so the two output modes cannot drift.`` | delete | shared guidance | errors.rs:226 |
| 271 | `/// Both ways to permit the refused operation, in the order they are offered` | delete | restates returned guidance | restates |
| 272 | `/// declare the allowing stance for every linked checkout of the repository,` | delete | restates returned guidance | restates |
| 273 | `/// or supply it for one invocation.` | delete | restates returned guidance | restates |
| 274 | `///` | delete | spacer | restates |
| 275 | `/// This is the single source both output modes render — the rendered` | keep | invariant | — |
| 276 | ``/// message's remediation list and the `--json` envelope's `suggestions` — s`` | keep | invariant | — |
| 277 | `/// neither can name a surface the other does not.` | keep | invariant | — |
| 278 | `///` | keep | invariant | — |
| 279 | `/// The per-invocation override is offered second because it is the narrower` | keep | rationale | — |
| 280 | `/// of the two, and because it is the one that works in the case the first` | keep | rationale | — |
| 281 | `/// does not cover: an invocation whose own stance is the one that refused` | keep | rationale | — |
| 282 | `/// cannot be permitted by editing the declaration it already outranks.` | keep | rationale | — |
| 330 | `/// A validation failure that rejects an operation: a repository-integrity` | keep | contract | — |
| 331 | ``/// violation found by `jit validate`'s silent pass (broken dependency, undefine`` | keep | contract | — |
| 332 | `/// required gate, dangling document reference, cyclic/isolated DAG, …) or a` | keep | contract | — |
| 333 | ``/// write-time rule rejection (an `enforce` rule blocking a create/update).`` | keep | contract | — |
| 334 | `///` | delete | spacer | restates |
| 335 | ``/// These are validation failures by design (exit code `4`): this typed wrapper`` | delete | exit mapping | output/failure.rs:373 / output.rs:649 |
| 336 | ``/// carries the underlying message, which `Display` renders verbatim, while the`` | delete | verbatim display | errors.rs:1098 |
| 337 | `/// CLI downcasts to it to classify the failure without scanning the message tex` | delete | typed classification | output/failure.rs:291 |
| 338 | `/// Structured validation failures keep their dedicated types (e.g.` | keep | contract | — |
| 339 | ``/// [`TransitionBlockedError`], [`crate::graph::GraphError`]); this covers the`` | keep | contract | — |
| 340 | `/// message-only cases.` | keep | contract | — |
| 359 | ``/// A lease-not-found failure, downcastable to exit code `3`, whose `Display` `` | keep | contract | — |
| 360 | ``/// is the rendered [`ActionableError`] verbatim.`` | keep | contract | — |
| 368 | ``/// Build a [`LeaseNotFoundError`] capturing the full rendered message of an`` | delete | verbatim render contract | errors.rs:306 |
| 369 | ``/// [`ActionableError`] (e.g. from [`no_active_lease`]).`` | delete | render contract and caller | errors.rs:306 / storage/claim_coordinator.rs:475 |
| 381 | `/// An active lease another agent holds on an issue a write targets.` | keep | contract | — |
| 389 | ``/// A `strict`-mode refusal of a write to issues other agents lease.`` | keep | contract | — |
| 421 | `/// The missing Git precondition, determining the appropriate remediation.` | delete | restates variant selection | restates |
| 424 | `/// The current directory is not inside a git repository at all.` | delete | restates variant | restates |
| 426 | `/// The directory is a git repository, but it has no commits yet, so` | delete | committed HEAD requirement | commands/claim.rs:19 / errors.rs:387 |
| 427 | ``/// `HEAD` does not resolve to a branch.`` | delete | committed HEAD requirement | commands/claim.rs:19 / errors.rs:387 |
| 431 | `/// A command requires a usable Git repository (external dependency failure, exi` | delete | Git requirement and exit status | commands/claim.rs:19 / output/failure.rs:974 |
| 466 | ``/// A `jit dep add` batch where at least one requested edge failed validation.`` | delete | restates type | restates |
| 467 | `///` | delete | spacer | restates |
| 468 | ``/// [`add_dependencies`](crate::commands::GraphOps::add_dependencies)`` | keep | evidence | — |
| 469 | `/// validates every requested edge against the would-be-final graph BEFORE` | keep | evidence | — |
| 470 | `/// writing anything: id resolution (ambiguous or not found) and cycle` | keep | evidence | — |
| 471 | `/// detection both run for every edge first. If any edge` | keep | evidence | — |
| 472 | `/// fails either check, this error is returned and NONE of the batch's edges` | keep | contract | — |
| 473 | `/// are applied and no event is logged for any of them (jit:c8518f2a, REQ-01).` | keep | evidence | — |
| 474 | `/// Every rejected edge is named, not only the first (REQ-02). The CLI raises` | keep in part | evidence | history |
| 475 | `/// it too, naming every target it cannot resolve before calling the executor.` | delete | obsolete CLI call path | history |
| 476 | `///` | delete | spacer | restates |
| 477 | `/// Each rejected edge keeps its own originating typed error so a caller (the` | delete | typed errors per edge | errors.rs:443 / output/failure.rs:743 |
| 478 | `/// CLI) can still classify it individually — by downcast, never by message` | delete | typed classification per edge | output/failure.rs:743 |
| 479 | ``/// text — for a per-edge JSON `code`, while `output::failure::classify` `` | delete | per-edge JSON code | output/failure.rs:763 |
| 480 | `/// can downcast this wrapper directly and pick a single dominant exit code` | delete | batch exit classification | output/failure.rs:737 |
| 481 | `/// across the whole batch.` | delete | batch exit classification | output/failure.rs:737 |
| 491 | `/// Pair each rejected target's as-supplied request text with its typed` | delete | ordered typed pairs | errors.rs:443 |
| 492 | `/// error, in request order.` | delete | ordered typed pairs | errors.rs:443 |
| 514 | `/// Every rejected edge: the as-supplied target request text paired with the` | keep | contract | — |
| 515 | `/// typed error that rejected it, in request order.` | keep | contract | — |
| 521 | `/// Command logic uses this error to report why an issue cannot move to the` | delete | output boundary | output.rs:819 |
| 522 | `/// requested lifecycle state without embedding CLI or JSON rendering in the` | delete | output boundary | output.rs:821 |
| 523 | ``/// command layer. Human-readable formatting is provided through `Display`, whil`` | delete | output boundary | errors.rs:744 / output.rs:821 |
| 524 | ``/// JSON serialization is handled by `crate::output`.`` | delete | output boundary | output.rs:821 |
| 531 | `/// Non-blocking findings (warn-severity or non-enforcing rules) observed` | keep | contract | — |
| 532 | `/// while evaluating the blocked transition. Carried on the error so paths` | keep | contract | — |
| 533 | `/// that must return an error (e.g. the gate diversion) still surface them` | keep | rationale | — |
| 534 | `/// in both the rendered message and the JSON details.` | keep | rationale | — |
| 551 | `/// The gate's registry mode, so the remediation hint can name the` | keep | rationale | — |
| 552 | ``/// required `--by <attestor>` form for a manual gate (jit:1d59070d REQ-`` | keep | evidence | — |
| 555 | ``/// An enforcing graph rule (`enforce = true`, severity error) produced a`` | keep | contract | — |
| 556 | `/// finding attributed to this issue in its target state, blocking the` | keep | contract | — |
| 557 | `/// transition (CC-2).` | keep | contract | — |
| 562 | ``/// A revive out of [`State::Archived`] targeted a state other than the`` | keep | contract | — |
| 563 | ``/// recorded pre-archive origin. `Archived` is terminality-preserving`` | keep | invariant | — |
| 564 | ``/// (`jit:45a140ae`): reviving restores the pre-archive state exactly, so`` | keep | evidence | — |
| 565 | `/// the round-trip cannot resurrect a completed issue into the active` | keep | invariant | — |
| 566 | `/// lifecycle. Carries the only legal revive target.` | keep in part | invariant | errors.rs:487 |
| 610 | `/// A transition blocked by one or more enforcing graph rules (CC-2).` | delete | graph-rule blocker condition | errors.rs:480 |
| 611 | `///` | delete | spacer | restates |
| 612 | ``/// Each `(rule, message)` pair becomes a [`TransitionBlocker::GraphRule`].`` | delete | restates tuple mapping | restates |
| 613 | ``/// The error maps to exit 4 via [`TransitionBlockedError::error_code`] and`` | delete | transition exit mapping | errors.rs:592 / output.rs:648 |
| 614 | ``/// the existing downcast in `main.rs`.`` | delete | obsolete classifier location | history |
| 633 | ``/// A revive out of [`State::Archived`] refused because it targeted a state`` | delete | revive refusal | errors.rs:487 |
| 634 | ``/// other than the recorded pre-archive origin (`jit:45a140ae`).`` | delete | revive refusal and citation | errors.rs:487 |
| 635 | `///` | delete | spacer | restates |
| 636 | ``/// `requested_state` is the attempted target, `origin` the only legal reviv`` | delete | revive target contract | errors.rs:487 |
| 637 | `/// target. Maps to exit 4 like the other transition refusals.` | delete | revive target and exit mapping | errors.rs:487 / errors.rs:592 / output.rs:648 |
| 750 | ``// This is the actionable answer to a failed `jit issue claim`.`` | delete | restates remediation branch | restates |
| 770 | `// (jit:1d59070d REQ-03).` | keep | evidence | — |
| 806 | `/// Used to gate the "assign without starting work" remediation so it only` | delete | repeats conditional and coverage | errors.rs:665 / errors.rs:956 |
| 807 | `/// appears for the dependency-blocked (claim-blocked) case, not for gate or` | delete | repeats conditional and coverage | errors.rs:720 / errors.rs:978 |
| 808 | `/// graph-rule failures.` | delete | repeats conditional | errors.rs:720 |
| 897 | ``/// Used by `jit claim release <issue-id>` when neither a configured agent id`` | delete | release identity requirement | commands/claim.rs:243 |
| 898 | ``/// (`JIT_AGENT_ID` / `~/.config/jit/agent.toml`) nor a git `user.name` is`` | delete | release identity sources | commands/claim.rs:245 |
| 899 | `/// available. A release must be attributable in the audit trail, so the command` | delete | release attribution | commands/claim.rs:252 |
| 900 | `/// errors rather than fabricating a placeholder identity.` | delete | release attribution | commands/claim.rs:252 |
| 909 | ``/// Used by the lease commands addressed by issue (`jit claim release`, `renew`,`` | keep | contract | — |
| 910 | ``/// `heartbeat` and `force-evict`) when the issue has no unexpired lease.`` | keep | contract | — |
| 964 | ``/// A leftover redo record could not be applied, or `jit recover` could not run`` | keep | contract | — |
| 965 | `/// its repairs; the source is that failure.` | keep | contract | — |
| 1106 | ``/// The auto-gate counterpart: no `--by` in the remediation, since the`` | delete | test restatement and gate rule | errors.rs:1014 / cli.rs:1094 |
| 1107 | `/// checker supplies the verdict.` | delete | gate verdict source | cli.rs:1096 |
| 1220 | `/// The explicit input that selected a code root.` | keep | contract | — |

### Part B

Old line numbers refer to `9aee8fecb`. Homes are relative to `crates/jit/src/`.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | `//!` | restates |
| 3 | `//! This module provides utilities for creating error messages with:` | restates |
| 4 | `//! - Clear error description` | restates |
| 5 | `//! - Possible causes (diagnostics)` | restates |
| 6 | `//! - Remediation steps (actionable fixes)` | restates |
| 7 | `//!` | restates |
| 8 | `//! Designed to help users understand what went wrong and how to fix it.` | restates |
| 17 | `/// An error with diagnostic context and remediation steps.` | restates |
| 18 | `///` | restates |
| 19 | `/// This struct wraps an error message with additional context to help users` | restates |
| 20 | `/// diagnose and fix the problem.` | restates |
| 23 | `/// The main error message` | restates |
| 25 | `/// Possible causes (diagnostic hints)` | restates |
| 27 | `/// Remediation steps (how to fix)` | restates |
| 32 | `/// Create a new actionable error with the given message.` | restates |
| 41 | `/// Add a possible cause (diagnostic hint).` | restates |
| 42 | `///` | restates |
| 43 | `/// This helps users understand why the error might have occurred.` | restates |
| 49 | `/// Add a remediation step (actionable fix).` | restates |
| 50 | `///` | restates |
| 51 | `/// This tells users what they can do to fix the problem.` | restates |
| 57 | `/// Convert to a formatted error message suitable for display.` | restates |
| 58 | `///` | restates |
| 95 | `///` | restates |
| 96 | ``/// This is the shared typed carrier for "invalid argument" conditions. `Display`` | home output/failure.rs:597 / errors.rs:1047 |
| 97 | `/// renders the human-readable message verbatim; the CLI downcasts to this type` | home errors.rs:1047 / output/failure.rs:597 |
| 98 | ``/// to classify the failure as an invalid-argument condition (exit code `2`)`` | home output/failure.rs:597 |
| 99 | `/// without scanning the message text.` | home output/failure.rs:291 |
| 100 | `///` | restates |
| 101 | ``/// Use [`InvalidArgumentError::new`] at every origin whose error message the CL`` | home output/failure.rs:597 |
| 102 | ``/// maps to exit code `2` (enum `FromStr` parse failures, config parse failures,`` | home output/failure.rs:597 |
| 103 | `/// malformed CLI values), so the classification is driven by type rather than b` | home output/failure.rs:597 |
| 104 | `/// substring matching.` | home output/failure.rs:291 |
| 112 | ``/// Build an [`InvalidArgumentError`] carrying the user-facing message.`` | restates |
| 113 | `///` | restates |
| 114 | ``/// The message is reproduced verbatim by `Display`.`` | home errors.rs:1047 |
| 121 | `/// The user-facing message describing what was invalid.` | restates |
| 127 | `/// A server request whose HTTP method its route does not serve; classified as` | home output.rs:717 |
| 128 | ``/// `METHOD_NOT_ALLOWED`.`` | home output.rs:611 |
| 137 | ``/// The refusal of `method` at the request path `path`.`` | restates |
| 146 | `/// A malformed label filter supplied to a query command.` | home output/failure.rs:587 |
| 147 | `///` | restates |
| 148 | ``/// This dedicated type carries the `INVALID_LABEL_PATTERN` machine-readable`` | home output/failure.rs:587 |
| 149 | `/// code, which the top-level CLI classifier selects structurally. Its display` | home output/failure.rs:587 / errors.rs:106 |
| 159 | ``/// Build an [`InvalidLabelPatternError`] carrying the user-facing message.`` | restates |
| 166 | `/// The user-facing explanation of the malformed label filter.` | restates |
| 172 | `/// A generic "resource not found" failure carrying its user-facing message.` | restates |
| 173 | `///` | restates |
| 174 | `/// This is the shared typed carrier for the long tail of lookup failures that d` | home commands/serve.rs:235 |
| 175 | `/// not warrant a bespoke type (document references, gate keys, git paths,` | home commands/serve.rs:235 / commands/document.rs:1299 |
| 176 | ``/// the `jit-server` binary, …). The structured storage resources keep`` | home commands/serve.rs:235 / output/failure.rs:544 |
| 177 | ``/// their dedicated errors (e.g. [`crate::storage::IssueNotFoundError`]); this`` | home output/failure.rs:544 |
| 178 | ``/// covers the rest. `Display` renders its message verbatim, and the CLI`` | home errors.rs:1059 / output/failure.rs:544 |
| 179 | `/// downcasts to it to classify the failure as a not-found condition` | home output/failure.rs:544 |
| 180 | ``/// (exit code `3`) without scanning the message text.`` | home output/failure.rs:544 |
| 188 | ``/// Build a [`NotFoundError`] carrying the user-facing message verbatim.`` | home errors.rs:1059 |
| 195 | `/// The user-facing not-found message.` | restates |
| 201 | `/// An addressed item that no scope declares.` | home output/failure.rs:436 |
| 202 | `///` | restates |
| 203 | `/// The CLI downcasts to this type to classify the failure as` | home output/failure.rs:436 |
| 204 | ``/// [`ErrorCode::ItemNotFound`](crate::output::ErrorCode::ItemNotFound) without`` | home output/failure.rs:436 |
| 205 | `/// scanning the message text.` | home output/failure.rs:291 |
| 213 | ``/// Build an [`ItemNotFoundError`] carrying the user-facing message verbatim`` | home errors.rs:146 |
| 221 | `/// A generic "resource already exists" failure carrying its user-facing message` | restates |
| 222 | `///` | restates |
| 223 | `/// Shared typed carrier for already-exists conditions, e.g. a snapshot output` | home output/failure.rs:578 |
| 224 | `/// path that is already occupied. Carries the message verbatim; the CLI downcas` | home output/failure.rs:578 / errors.rs:1070 |
| 225 | ``/// to it to classify the failure as an already-exists condition (exit code `6`)`` | home output.rs:661 |
| 233 | ``/// Build an [`AlreadyExistsError`] carrying the user-facing message verbati`` | home errors.rs:1070 |
| 240 | `/// The user-facing already-exists message.` | restates |
| 246 | ``/// Error returned when `jit issue delete` is refused for missing operator`` | home errors.rs:177 |
| 247 | `/// confirmation.` | home errors.rs:177 |
| 248 | `///` | restates |
| 251 | `/// is refused before anything is written (jit:0daba57d). This typed wrapper is` | home errors.rs:179 / output/failure.rs:651 |
| 252 | ``/// downcastable in `output::failure::classify` (→ `ExitCode::InvalidArgument`,`` | home output/failure.rs:651 |
| 253 | ``/// exit `2`) and renders as `DELETION_NOT_CONFIRMED` under `--json`, so both`` | home output/failure.rs:651 / output.rs:606 |
| 254 | `/// output modes let a script distinguish "refused" from "deleted" reliably.` | home output/failure.rs:651 / output.rs:606 |
| 263 | ``/// Build the refusal for `issue_id`, naming it in the example remediation`` | home errors.rs:195 |
| 264 | `/// command.` | home errors.rs:195 |
| 281 | `/// The issue whose deletion was refused.` | restates |
| 286 | `/// The fully-rendered, user-facing refusal message.` | restates |
| 292 | `/// A state-mutating invocation refused because it runs inside a linked` | home commands/bootstrap.rs:345 |
| 293 | `/// non-primary checkout whose effective write stance is` | home commands/bootstrap.rs:345 |
| 294 | ``/// [`LinkedCheckoutWriteStance::Refuse`](crate::domain::LinkedCheckoutWriteStan`` | home commands/bootstrap.rs:375 |
| 295 | `///` | restates |
| 300 | `///` | restates |
| 301 | `/// It carries the three facts a caller needs to act — the checkout it refused` | home output/failure.rs:173 |
| 302 | `/// in, the stance that refused it, and how to permit the operation — and the CL` | home output/failure.rs:173 |
| 303 | ``/// renders those same three into the `--json` envelope's `details` and`` | home output/failure.rs:173 |
| 304 | ``/// `suggestions`, so the two output modes cannot drift.`` | home errors.rs:226 |
| 314 | `/// Both ways to permit the refused operation, in the order they are offered` | restates |
| 315 | `/// declare the allowing stance for every linked checkout of the repository,` | restates |
| 316 | `/// or supply it for one invocation.` | restates |
| 317 | `///` | restates |
| 338 | ``/// Build the refusal for a state-mutating invocation in `checkout`, whose`` | restates |
| 339 | ``/// effective write stance resolved to `stance`.`` | restates |
| 366 | `/// The linked checkout the invocation was refused in.` | restates |
| 371 | `/// The write stance that refused the invocation.` | restates |
| 381 | `///` | restates |
| 382 | ``/// These are validation failures by design (exit code `4`): this typed wrapper`` | home output/failure.rs:373 / output.rs:649 |
| 383 | ``/// carries the underlying message, which `Display` renders verbatim, while the`` | home errors.rs:1098 |
| 384 | `/// CLI downcasts to it to classify the failure without scanning the message tex` | home output/failure.rs:291 / output/failure.rs:373 |
| 395 | ``/// Build a [`ValidationFailedError`] carrying the violation message verbati`` | home errors.rs:1098 |
| 402 | `/// The user-facing validation-failure message.` | restates |
| 417 | ``/// Build a [`LeaseNotFoundError`] capturing the full rendered message of an`` | home errors.rs:306 |
| 418 | ``/// [`ActionableError`] (e.g. from [`no_active_lease`]).`` | home errors.rs:306 / storage/claim_coordinator.rs:475 |
| 425 | `/// The fully-rendered, user-facing lease-not-found message.` | restates |
| 450 | `/// Each refused issue with its holder.` | restates |
| 472 | `/// The missing Git precondition, determining the appropriate remediation.` | restates |
| 475 | `/// The current directory is not inside a git repository at all.` | restates |
| 477 | `/// The directory is a git repository, but it has no commits yet, so` | home commands/claim.rs:19 / errors.rs:387 |
| 478 | ``/// `HEAD` does not resolve to a branch.`` | home errors.rs:389 |
| 482 | `/// A command requires a usable Git repository (external dependency failure, exi` | home commands/claim.rs:19 / output/failure.rs:974 |
| 490 | `/// Tailor remediation to a missing repository or an unborn branch.` | restates |
| 513 | `/// The fully-rendered, user-facing message.` | restates |
| 519 | ``/// A `jit dep add` batch where at least one requested edge failed validation.`` | restates |
| 520 | `///` | restates |
| 527 | `/// Every rejected edge is named, not only the first (REQ-02). The CLI raises` | home errors.rs:412 |
| 528 | `/// it too, naming every target it cannot resolve before calling the executor.` | history |
| 529 | `///` | restates |
| 530 | `/// Each rejected edge keeps its own originating typed error so a caller (the` | home errors.rs:443 / output/failure.rs:743 |
| 531 | `/// CLI) can still classify it individually — by downcast, never by message` | home output/failure.rs:743 |
| 532 | ``/// text — for a per-edge JSON `code`, while `output::failure::classify` `` | home output/failure.rs:763 |
| 533 | `/// can downcast this wrapper directly and pick a single dominant exit code` | home output/failure.rs:737 |
| 534 | `/// across the whole batch.` | home output/failure.rs:737 |
| 544 | `/// Pair each rejected target's as-supplied request text with its typed` | home errors.rs:443 |
| 545 | `/// error, in request order.` | home errors.rs:443 |
| 563 | ``/// The issue the batch targeted (the `<from>` of `jit dep add`).`` | home commands/dependency.rs:40 |
| 575 | `/// A state-transition failure with structured blocker details.` | restates |
| 576 | `///` | restates |
| 577 | `/// Command logic uses this error to report why an issue cannot move to the` | home output.rs:819 |
| 578 | `/// requested lifecycle state without embedding CLI or JSON rendering in the` | home output.rs:821 |
| 579 | ``/// command layer. Human-readable formatting is provided through `Display`, whil`` | home errors.rs:744 / output.rs:821 |
| 580 | ``/// JSON serialization is handled by `crate::output`.`` | home output.rs:821 |
| 613 | `/// transition (CC-2). Carries the rule name and the rule's finding message.` | home errors.rs:482 |
| 622 | `/// lifecycle. Carries the only legal revive target.` | home errors.rs:487 |
| 624 | `/// The recorded pre-archive origin, the sole permitted revive target.` | home errors.rs:487 |
| 667 | `/// A transition blocked by one or more enforcing graph rules (CC-2).` | home errors.rs:480 |
| 668 | `///` | restates |
| 669 | ``/// Each `(rule, message)` pair becomes a [`TransitionBlocker::GraphRule`].`` | restates |
| 670 | ``/// The error maps to exit 4 via [`TransitionBlockedError::error_code`] and`` | home errors.rs:592 / output.rs:648 |
| 671 | ``/// the existing downcast in `main.rs`.`` | history |
| 690 | ``/// A revive out of [`State::Archived`] refused because it targeted a state`` | home errors.rs:487 |
| 691 | ``/// other than the recorded pre-archive origin (`jit:45a140ae`).`` | home errors.rs:487 |
| 692 | `///` | restates |
| 693 | ``/// `requested_state` is the attempted target, `origin` the only legal reviv`` | home errors.rs:487 |
| 694 | `/// target. Maps to exit 4 like the other transition refusals.` | home errors.rs:487 / errors.rs:592 / output.rs:648 |
| 709 | `/// Attach non-blocking findings observed during the blocked transition.` | home errors.rs:456 |
| 808 | `// When the transition is blocked by an unmet (or missing)` | home errors.rs:665 / errors.rs:720 |
| 809 | `// dependency, surface how to assign the issue without starting work.` | home errors.rs:665 / errors.rs:956 |
| 810 | ``// This is the actionable answer to a failed `jit issue claim`.`` | restates |
| 830 | `// Name the required attested form for manual gates` | home errors.rs:477 |
| 867 | `/// True when any blocker is an unmet or missing dependency.` | restates |
| 868 | `///` | restates |
| 869 | `/// Used to gate the "assign without starting work" remediation so it only` | home errors.rs:665 / errors.rs:956 |
| 870 | `/// appears for the dependency-blocked (claim-blocked) case, not for gate or` | home errors.rs:720 / errors.rs:978 |
| 871 | `/// graph-rule failures.` | home errors.rs:720 |
| 960 | `/// Helper to create "no acting identity" errors with standard remediation.` | restates |
| 961 | `///` | restates |
| 962 | ``/// Used by `jit claim release <issue-id>` when neither a configured agent id`` | home commands/claim.rs:243 |
| 963 | ``/// (`JIT_AGENT_ID` / `~/.config/jit/agent.toml`) nor a git `user.name` is`` | home commands/claim.rs:245 |
| 964 | `/// available. A release must be attributable in the audit trail, so the command` | home commands/claim.rs:252 |
| 965 | `/// errors rather than fabricating a placeholder identity.` | home commands/claim.rs:252 |
| 974 | `/// Helper to create "issue has no active lease" errors with standard remediatio` | restates |
| 975 | `///` | restates |
| 988 | `/// Helper to create already claimed errors with standard remediation.` | restates |
| 1010 | `/// Helper to create git command failure errors with standard remediation.` | restates |
| 1021 | `/// Helper to create ownership errors with standard remediation.` | restates |
| 1054 | ``// `to_error_message` renders the text verbatim; the top-level CLI`` | home errors.rs:36 |
| 1055 | `// printer is the sole place that adds the "Error: " prefix (REQ-01),` | home errors.rs:36 |
| 1056 | `// so no prefix should appear here.` | home errors.rs:36 |
| 1106 | `// A graph-rule block is a validation failure (exit 4 via error_code).` | restates |
| 1116 | `// The remediation suggests explaining the rule and a forced override.` | restates |
| 1119 | `// It is NOT misreported as a gate or dependency block.` | restates |
| 1140 | `// The same hint is present in the remediation list (the JSON path).` | home output.rs:831 |
| 1163 | `/// REQ-03 (jit:1d59070d): manual-gate remediation names the attested` | home errors.rs:477 |
| 1164 | ``/// `--by` form.`` | home errors.rs:477 |
| 1185 | ``/// The auto-gate counterpart: no `--by` in the remediation, since the`` | home errors.rs:1014 / cli.rs:1094 |
| 1186 | `/// checker supplies the verdict.` | home cli.rs:1096 |
| 1220 | `// The generic message-carrier errors exist so the top-level exit-code` | home output/failure.rs:291 |
| 1221 | `// classifier can downcast (rather than scan the message text) while` | home output/failure.rs:291 |
| 1222 | ``// `Display` renders the user-facing message verbatim. These tests pin both `` | home errors.rs:1047 / errors.rs:1059 / errors.rs:1070 / errors.rs:1098 |
| 1223 | ``// message verbatim, and the type survives an `anyhow::Error` round trip.`` | home errors.rs:1047 / errors.rs:1059 / errors.rs:1070 / errors.rs:1098 |
| 1269 | `// ActionableError's rendering, not a bespoke format: no doubled prefix.` | home errors.rs:36 |
| 1291 | `// LeaseNotFoundError captures the full rendered ActionableError text so` | home errors.rs:306 / errors.rs:1110 |
| 1292 | `// the rich remediation block is preserved while remaining downcastable.` | home errors.rs:306 / errors.rs:1110 |

### Edits:

Line numbers refer to the dispatch snapshot. The entries for L121, L212, L474, and L566 record sentence deletions on retained lines.

```text
deleted L72
deleted L73
deleted L74
deleted L75
deleted L76
deleted L77
deleted L78
deleted L79
deleted L80
deleted L81
deleted L100
deleted L101
deleted L118
deleted L119
deleted L120
deleted L121
deleted L142
deleted L143
deleted L144
deleted L145
deleted L146
deleted L147
deleted L148
deleted L167
deleted L168
deleted L169
deleted L170
deleted L171
deleted L186
deleted L187
deleted L188
deleted L207
deleted L208
deleted L209
deleted L212
deleted L213
deleted L214
deleted L215
deleted L249
deleted L250
deleted L251
deleted L252
deleted L257
deleted L258
deleted L259
deleted L260
deleted L261
deleted L271
deleted L272
deleted L273
deleted L274
deleted L334
deleted L335
deleted L336
deleted L337
deleted L368
deleted L369
deleted L421
deleted L424
deleted L426
deleted L427
deleted L431
deleted L466
deleted L467
deleted L474
deleted L475
deleted L476
deleted L477
deleted L478
deleted L479
deleted L480
deleted L481
deleted L491
deleted L492
deleted L521
deleted L522
deleted L523
deleted L524
deleted L566
deleted L610
deleted L611
deleted L612
deleted L613
deleted L614
deleted L633
deleted L634
deleted L635
deleted L636
deleted L637
deleted L750
deleted L806
deleted L807
deleted L808
deleted L897
deleted L898
deleted L899
deleted L900
deleted L1106
deleted L1107
```

kept: 66, deleted: 95, restored: 0

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 174 | This is the shared typed carrier for the long tail of lookup failures that do not warrant a bespoke type (document references, gate keys, git paths, the `jit-server` binary, …). | Defines the fallback role of `NotFoundError`; no current comment states that general scope. | `NotFoundError` |
| 1054 | `to_error_message` renders the text verbatim; the top-level CLI printer is the sole place that adds the "Error: " prefix (REQ-01), so no prefix should appear here. | The prefix behavior remains documented and asserted, but the `(REQ-01)` evidence pointer to issue `30a3b5c1`’s requirement is gone. | `test_actionable_error_formatting` |

LOST: 2

## Verbatim restorations applied

restored at L127  
restored at L894  
restored: 2
