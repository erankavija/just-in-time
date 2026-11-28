# crates/jit/src/storage/json.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Only crates/jit/src/storage/json.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-storage-json/crates/jit/src/storage/json.rs`) changed. `git diff --check` passed. A byte comparison with `c99fc88ee` and the incoming worktree confirmed that code and attributes are identical after stripping comments. Both original evidence pointers are intact. The file has no protected derives or doctests.

Unprefixed line numbers refer to the edited file. `pre` identifies a line removed from the incoming worktree. Home paths are relative to `crates/jit/src/`. Text excerpts omit indentation.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | `//! JSON file-based storage implementation.` | keep | orientation | — |
| pre 2 | ``//! Issues, the index, and events are read from a `.jit/` directory.`` | delete | path inventory | repository_state/path.rs:239, repository_state/path.rs:251, repository_state/path.rs:260 |
| pre 32 | `/// Mutation sessions contain thread-scoped lock-order guards and therefore` | delete | thread confinement duplicated | storage/json.rs:171 |
| pre 33 | `/// remain on the thread that opened them. Shared storage clones carry only` | delete | thread confinement duplicated | storage/json.rs:171 |
| pre 34 | `/// the owner thread id used to reject cross-thread release/reentry.` | delete | clone behavior duplicated | storage/json.rs:349 |
| pre 39 | `/// The semantic records physically present in one selected JIT data root.` | delete | scope repeated | storage/json.rs:35 |
| pre 40 | `///` | delete | paragraph separator | restates |
| 35 | ``/// Unlike [`IssueStore`] readers, this snapshot never consults repository`` | keep | contract | — |
| 36 | `/// history, tombstones, or another checkout's data root. Issue order is` | keep | contract | — |
| 37 | `/// stable by physical file name; event order remains append-log order.` | keep | contract | — |
| 40 | ``/// Every ordinary `issues/*.json` record in the selected store.`` | keep | contract | — |
| pre 48 | `/// Every current-vocabulary record in the selected store's event log.` | delete | event vocabulary duplicated | storage/mod.rs:276 |
| 45 | `/// Read exactly one JIT data root without aggregation or mutation.` | keep | contract | — |
| 46 | `///` | keep | contract | — |
| 47 | ``/// `layout` is the sole location authority, and well-known files are resolved`` | keep | contract | — |
| 48 | `/// through it. The read does not construct a storage backend, acquire locks` | keep | contract | — |
| 49 | `/// that could create sidecar files, invoke Git, inspect the process working` | keep | contract | — |
| 50 | `/// directory, or fall back to a primary checkout. An absent data root, issue` | keep | contract | — |
| 51 | `/// directory, or event log contributes no records.` | keep | contract | — |
| 52 | `///` | keep | contract | — |
| 53 | `/// # Errors` | keep | contract | — |
| 54 | `///` | keep | contract | — |
| 55 | `/// Returns an error when the selected root contains an unsafe filesystem entry,` | keep | contract | — |
| 56 | `/// a record cannot be read, or a physical issue/current event cannot be parsed.` | keep | contract | — |
| 61 | `/// Read one data root without inventing a code-root authority.` | keep | contract | — |
| pre 173 | `/// A nested external-process request encountered a suspended startup session.` | delete | error restatement | restates |
| pre 178 | `/// Thread-bound owner of one retained startup mutation session.` | delete | guard role restated | restates |
| pre 179 | `///` | delete | paragraph separator | restates |
| 170 | `/// Dropping the guard releases the session and clears its ownership metadata,` | keep | contract | — |
| 171 | ``/// including on ordinary error unwinds. It is deliberately not `Send` because`` | keep | contract | — |
| 172 | `/// the session's lock-order guard is thread-scoped.` | keep | rationale | — |
| pre 193 | `/// Recovery completed before this retained session became available.` | delete | recovery report contract duplicated | storage/repository_state_store.rs:274 |
| 261 | `/// Pinned-document evidence retained across captures, keyed by request.` | keep | contract | — |
| 265 | ``/// The tombstones of the index at `path`; an absent index holds none.`` | keep | contract | — |
| pre 316 | ``/// Parse and validate one captured `index.json` without consulting ambient stat`` | delete | index codec contract duplicated | repository_state/index.rs:54 |
| 315 | `/// Validate initialized-store facts from the same capture as its consumers.` | keep | invariant | — |
| pre 354 | `/// File-backed repository reader and mutation-session provider.` | delete | backend role duplicated | storage/repository_state_store.rs:1131 |
| pre 355 | `///` | delete | paragraph separator | restates |
| pre 356 | ``/// This implementation stores each issue as a separate JSON file in `.jit/issue`` | delete | issue file layout duplicated | repository_state/path.rs:148 |
| pre 357 | ``/// and events in `.jit/events.jsonl`. Publication is owned by its [`RepositoryS`` | delete | event location and publication duplicated | repository_state/path.rs:251, storage/repository_state_store.rs:1469 |
| pre 358 | `/// applies complete repository deltas through one redo record.` | delete | redo publication duplicated | storage/repository_state_store.rs:1469 |
| pre 359 | `///` | delete | paragraph separator | restates |
| pre 360 | `/// Typed readers retain their narrower shared` | delete | stale reader-lock claim | history |
| pre 361 | `/// locks; event-log publication takes the matching exclusive event lock only` | delete | stale reader-lock claim and duplicate writer lock scope | storage/repository_state_store.rs:1429 |
| pre 362 | `/// around recovery or apply.` | delete | writer lock scope duplicated | storage/repository_state_store.rs:1429 |
| 349 | `/// Clones use this metadata to fail cross-thread` | keep | invariant | — |
| 350 | `/// access instead of silently running outside the retained boundary.` | keep | invariant | — |
| pre 373 | `/// Interruption seam for the session's own moments: its open, its` | delete | interruption points duplicated | storage/mutation_interruption.rs:3 |
| pre 374 | `/// pre-commit check, and the steps of its redo-record application.` | delete | interruption points duplicated | storage/mutation_interruption.rs:3 |
| pre 376 | `/// Canonical layout of the live mutation session, shared by every clone so` | delete | layout reentry rule duplicated | storage/repository_state_store.rs:148 |
| pre 377 | `/// reentry is admitted only for the same selected roots.` | delete | layout reentry rule duplicated | storage/repository_state_store.rs:148 |
| pre 379 | `/// Explicit worktree/data-root authority for repository-relative readers.` | delete | layout authority duplicated | storage/mod.rs:176 |
| pre 385 | `/// Authoritative Git/non-Git classification for the selected data root.` | delete | Git classification duplicated | storage/worktree_paths.rs:175 |
| pre 387 | `/// Shared commit-keyed pinned evidence retained for the most recent capture.` | delete | target cache policy duplicated | storage/git.rs:993 |
| 361 | `/// Evidence is a pure function of the` | keep | invariant | — |
| 362 | `/// request and the Git objects it resolved to, so a later capture reuses it` | keep | invariant | — |
| 363 | `/// while the request resolves to the same commit and object, skipping the` | keep | invariant | — |
| 364 | `/// content hashing that dominates large pinned documents.` | keep | rationale | — |
| pre 394 | `/// The memo of the command this store serves, shared by its configuration` | delete | memo lifetime duplicated | storage/repository_state_store.rs:406 |
| pre 395 | `/// observations and every image it captures.` | delete | memo lifetime duplicated | storage/repository_state_store.rs:406 |
| 383 | `/// Create a new JSON file storage instance at an absolute root path.` | keep | contract | — |
| 384 | ``/// The root should be the `.jit` directory (or custom directory from JIT_DATA_D`` | keep | contract | — |
| 385 | ``/// The storage serves a command of its own; [`Self::for_command`] serves`` | keep | contract | — |
| 386 | `/// a command that already holds its declaration memo.` | keep | contract | — |
| pre 421 | ``/// Storage at `root` serving the command whose declarations parse`` | delete | constructor distinction duplicated | storage/json.rs:385 |
| pre 422 | ``/// through `declarations`.`` | delete | constructor distinction duplicated | storage/json.rs:385 |
| pre 482 | `/// Storage whose mutation sessions publish without syncing, for a test` | delete | test durability rationale duplicated | storage/atomic_write.rs:35 |
| pre 483 | `/// whose subject is what a publication writes rather than crash durability.` | delete | test durability rationale duplicated | storage/atomic_write.rs:35 |
| 469 | ``/// Read each `(revision, path)` request in the Git checkout its document`` | keep | contract | — |
| 470 | ``/// path lies in ([`locate_document`](crate::storage::document_location::locate_`` | keep | contract | — |
| 471 | `/// a path in no checkout answers an error.` | keep | contract | — |
| pre 555 | `/// Exclusive access to the pinned-evidence cache for one capture.` | delete | mutex accessor restatement | restates |
| pre 619 | `/// Bind the invocation's authoritative classification of the selected store.` | delete | dispatch authority duplicated | commands/mod.rs:2475 |
| pre 648 | `/// Open and retain this storage's canonical startup mutation session.` | delete | guard role repeated | restates |
| pre 649 | `///` | delete | paragraph separator | restates |
| pre 650 | ``/// The session is opened from `self` for exactly `layout`; callers cannot`` | delete | exact layout duplicated | storage/repository_state_store.rs:392 |
| pre 651 | `/// inject a foreign session. It remains on the opening thread because its` | delete | thread confinement duplicated | storage/json.rs:171 |
| pre 652 | `/// repository lock-order state is thread-scoped.` | delete | thread confinement duplicated | storage/json.rs:171 |
| pre 709 | `/// Repository-state publication appends to the event log through its redo` | delete | redo append duplicated | repository_state/mutation.rs:1167 |
| pre 710 | `/// record, so typed event readers are excluded while those bytes are` | delete | stale reader-exclusion claim | history |
| pre 711 | `/// applied.` | delete | stale reader-exclusion claim | history |
| 677 | `/// Check if the storage directory exists and is initialized.` | keep | contract | — |
| pre 722 | `/// Returns an error with a helpful message if not.` | delete | error result restated | restates |
| 709 | `/// The active ids of this checkout's store layered over the primary checkout's.` | keep | contract | — |
| 710 | `///` | keep | contract | — |
| 711 | `/// The first source that mentions an id wins, and within a source a file beats` | keep | contract | — |
| 712 | `/// a tombstone, so a local delete hides the primary's file and a local file` | keep | contract | — |
| 713 | `/// survives any tombstone. Only an absent file or directory is skipped; any` | keep | contract | — |
| 714 | `/// other failure aborts rather than exposing a plausible but incomplete set.` | keep | contract | — |
| pre 831 | ``/// Load an issue from the main worktree's `.jit/` directory.`` | delete | primary-root mapping duplicated | storage/worktree_paths.rs:546 |
| pre 832 | `///` | delete | paragraph separator | restates |
| pre 833 | ``/// Returns `Ok(Some(issue))` when found, `Ok(None)` when this store's tombstone`` | delete | tombstone resolution duplicated | storage/json.rs:712 |
| pre 834 | `/// hides it, when the issue is absent, or when this worktree setup does not hav` | delete | absent lookup and primary-root eligibility duplicated | storage/mod.rs:251, storage/worktree_paths.rs:548 |
| pre 835 | `/// an accessible main worktree (not in git, already in main worktree,` | delete | absent lookup and primary-root eligibility duplicated | storage/mod.rs:251, storage/worktree_paths.rs:548 |
| pre 836 | ``/// non-standard layout), and `Err` for genuine I/O or parse failures on a file`` | delete | stale layout handling and duplicate typed error contract | storage/worktree_paths.rs:553, storage/mod.rs:253 |
| pre 837 | `/// that does exist.` | delete | typed error contract duplicated | storage/mod.rs:253 |
| pre 903 | `/// Classify a no-follow read: a missing path or ancestor is absent, and a` | delete | tree result variants duplicated | storage/gate_run_reader.rs:14 |
| pre 904 | `/// target refused as unsafe is an occupant of another kind.` | delete | tree result variants duplicated | storage/gate_run_reader.rs:16 |
| 872 | `// A refreshed layout for the same roots may replace stale` | keep | invariant | — |
| 873 | `// root-presence evidence after this process publishes an absent root;` | keep | invariant | — |
| 874 | `// a clone can never redirect readers to different roots.` | keep | invariant | — |
| 955 | `// External checkers may invoke mutating jit subprocesses.` | keep | rationale | — |
| pre 1010 | `// process-local session guards before spawning them so those subprocesses` | delete | lock release duplicated | storage/mod.rs:215 |
| pre 1011 | `// acquire the ordinary cross-process bootstrap → repository chain.` | delete | lock release duplicated | storage/mod.rs:215 |
| pre 1016 | `// Re-establish the boundary before the caller can persist a verdict.` | delete | boundary restoration duplicated | storage/mod.rs:215 |
| pre 1017 | `// This also applies a record left by a checker-side mutation that` | delete | recovery replay duplicated | storage/mod.rs:215 |
| 960 | `// The external` | keep | rationale | — |
| 961 | `// process has already finished, so a lock wait that expires is retried` | keep | rationale | — |
| 962 | `// rather than discarding its outcome: another jit process holds the` | keep | rationale | — |
| 963 | `// chain, and that holder is itself a bounded operation.` | keep | rationale | — |
| pre 1088 | `// Main-worktree fallback (only meaningful in secondary-worktree setups).` | delete | worktree eligibility duplicated | storage/worktree_paths.rs:546 |
| 1032 | `Ok(None) => {} // absent or not applicable; fall through to NotFound` | keep | rationale (keeps block) | — |
| pre 1092 | `Err(e) => return Err(PathReadError::Other(e)), // genuine I/O failure → 500` | delete | HTTP error handling duplicated | storage/mod.rs:238 |
| 1102 | ``// Lock-free (`@/charter/D-22`): the parser ignores a partly written final line.`` | keep | evidence | — |
| 1434 | `// The bootstrap lock is shared per directory, so the fixture's instance must` | keep | rationale | — |
| 1435 | `// be gone before the short-wait storage registers its own.` | keep | rationale | — |
| pre 1510 | `// Another jit process takes the lock chain while the checker runs` | delete | contention fixture narration | restates |
| pre 1511 | `// and holds it for many lock waits after the checker finishes.` | delete | contention fixture narration | restates |
| 1956 | `// Count over the whole worktree so any per-issue sidecar would be` | keep | rationale | — |
| 1957 | `// caught wherever it is written.` | keep | rationale | — |
| 2258 | `// Create an issue in main worktree (not committed)` | keep | rationale | — |
| 2718 | `for path in ["a//b", "a:b"] {` | not-a-comment | string literal | — |
| 2820 | `/// Repository-format compatibility guard (issue def64ac4).` | keep | evidence | — |

## Part B

Old line numbers refer to `c99fc88ee`. The two `restore` rows record comments that were absent on entry and are present verbatim in the edited file.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | `//!` | restates |
| 3 | ``//! Issues, the index, and events are read from a `.jit/` directory.`` | home repository_state/path.rs:239, repository_state/path.rs:251, repository_state/path.rs:260 |
| 4 | `//! Repository-owned changes are published as redo records through` | home storage/repository_state_store.rs:1469 |
| 5 | ``//! [`RepositoryStateStore`]. The directory location can be overridden with the`` | home storage/repository_state_store.rs:1469, commands/bootstrap.rs:27 |
| 6 | ``//! `JIT_DATA_DIR` environment variable.`` | home commands/bootstrap.rs:27 |
| 36 | `/// Mutation sessions contain thread-scoped lock-order guards and therefore` | home storage/json.rs:171 |
| 37 | `/// remain on the thread that opened them. Shared storage clones carry only` | home storage/json.rs:171 |
| 38 | `/// the owner thread id used to reject cross-thread release/reentry.` | home storage/json.rs:349 |
| 43 | `/// The semantic records physically present in one selected JIT data root.` | home storage/json.rs:35 |
| 44 | `///` | restates |
| 52 | `/// Every current-vocabulary record in the selected store's event log.` | home storage/mod.rs:276 |
| 177 | `/// A nested external-process request encountered a suspended startup session.` | restates |
| 182 | `/// Thread-bound owner of one retained startup mutation session.` | restates |
| 183 | `///` | restates |
| 197 | `/// Recovery completed before this retained session became available.` | home storage/repository_state_store.rs:274 |
| 202 | `/// Explicitly release this session before the end of its dispatch scope.` | restates |
| 292 | ``/// Merge one store's files and tombstones into `membership`, earlier sources wi`` | home storage/json.rs:711 |
| 322 | ``/// Parse and validate one captured `index.json` without consulting ambient stat`` | home repository_state/index.rs:54 |
| 360 | `/// File-backed repository reader and mutation-session provider.` | home storage/repository_state_store.rs:1131 |
| 361 | `///` | restates |
| 362 | ``/// This implementation stores each issue as a separate JSON file in `.jit/issue`` | home repository_state/path.rs:148 |
| 363 | ``/// and events in `.jit/events.jsonl`. Publication is owned by its [`RepositoryS`` | home repository_state/path.rs:251, storage/repository_state_store.rs:1469 |
| 364 | `/// applies complete repository deltas through one redo record.` | home storage/repository_state_store.rs:1469 |
| 365 | `///` | restates |
| 366 | `/// A mutation session retains the bootstrap lock on the data root's parent` | home storage/mod.rs:193 |
| 367 | `/// directory followed by` | home storage/mod.rs:193 |
| 368 | ``/// the repository write lock ([`RepoWriteLock`], `.repo-write.lock`) across`` | home storage/mod.rs:193 |
| 369 | `/// recovery, capture, and apply. Typed readers retain their narrower shared` | home storage/mod.rs:196 |
| 370 | `/// locks; event-log publication takes the matching exclusive event lock only` | home storage/repository_state_store.rs:1429 |
| 371 | `/// around recovery or apply.` | home storage/repository_state_store.rs:1429 |
| 376 | `/// Lock on the data root's parent directory, acquired before` | home storage/mod.rs:202 |
| 377 | ``/// `.jit/.repo-write.lock`.`` | home storage/mod.rs:202 |
| 378 | `///` | restates |
| 379 | ``/// It deliberately lives outside `.jit/`: a session over an absent data`` | home storage/repo_lock.rs:150 |
| 380 | `/// root retains this guard while that root does not exist yet, and a lock` | home storage/repo_lock.rs:152 |
| 381 | `/// inode inside the root would be a different inode once it is published.` | home storage/repo_lock.rs:152 |
| 382 | `/// Locking the directory itself leaves no file beside the data root.` | home storage/repo_lock.rs:152 |
| 384 | `/// Shared by every clone of this instance, so a nested write inside a` | home storage/repo_lock.rs:87 |
| 385 | `/// sequence that already holds the lock reenters it instead of deadlocking.` | home storage/repo_lock.rs:87 |
| 387 | `/// Identity of this storage's thread-local retained-session slot.` | restates |
| 389 | `/// Lifecycle state of the canonical retained mutation session.` | restates |
| 390 | `///` | restates |
| 391 | ``/// The session itself is deliberately not shared or `Send`: its lock-order`` | home storage/json.rs:171 |
| 392 | `/// guard is thread-scoped. Clones use this metadata to fail cross-thread` | home storage/json.rs:171, storage/json.rs:349 |
| 395 | `/// Interruption seam for the session's own moments: its open, its` | home storage/mutation_interruption.rs:3 |
| 396 | `/// pre-commit check, and the steps of its redo-record application.` | home storage/mutation_interruption.rs:3 |
| 398 | `/// Canonical layout of the live mutation session, shared by every clone so` | home storage/repository_state_store.rs:148 |
| 399 | `/// reentry is admitted only for the same selected roots.` | home storage/repository_state_store.rs:148 |
| 401 | `/// Explicit worktree/data-root authority for repository-relative readers.` | home storage/mod.rs:176 |
| 407 | `/// Authoritative Git/non-Git classification for the selected data root.` | home storage/worktree_paths.rs:175 |
| 409 | `/// Shared commit-keyed pinned evidence retained for the most recent capture.` | home storage/git.rs:993 |
| 411 | `/// Pinned-document evidence built by the most recent capture that pinned` | home storage/repository_state_store.rs:2096 |
| 412 | `/// any document, keyed by request. Evidence is a pure function of the` | home storage/repository_state_store.rs:2096, storage/json.rs:261, storage/json.rs:361 |
| 417 | `/// The memo of the command this store serves, shared by its configuration` | home storage/repository_state_store.rs:406 |
| 418 | `/// observations and every image it captures.` | home storage/repository_state_store.rs:406 |
| 421 | `/// How a mutation session's redo record is committed and applied.` | restates |
| 445 | ``/// Storage at `root` serving the command whose declarations parse`` | home storage/json.rs:385 |
| 446 | ``/// through `declarations`.`` | home storage/json.rs:385 |
| 458 | ``/// Create storage whose every lock waits `timeout` instead of the`` | restates |
| 459 | `/// configured wait.` | restates |
| 469 | `// Shared by canonical path so a nested repo's data-root-parent bootstrap` | home storage/repository_state_store.rs:1148 |
| 470 | `// lock is the very same reentrant instance as its worktree-root bootstrap` | home storage/repository_state_store.rs:1148 |
| 471 | `// lock (they name one directory), while a disjoint data root's parent` | home storage/repository_state_store.rs:1148 |
| 472 | `// lock is a distinct instance held beneath the separate worktree` | home storage/repository_state_store.rs:1148 |
| 473 | `// bootstrap lock.` | home storage/repository_state_store.rs:1148 |
| 502 | `/// Construct storage whose mutation sessions are interrupted at the moments` | restates |
| 503 | ``/// `interruptions` selects.`` | restates |
| 515 | `/// Storage whose mutation sessions publish without syncing, for a test` | home storage/atomic_write.rs:35 |
| 516 | `/// whose subject is what a publication writes rather than crash durability.` | home storage/atomic_write.rs:35 |
| 588 | `/// Exclusive access to the pinned-evidence cache for one capture.` | restates |
| 641 | ``/// The root `path` is relative to.`` | restates |
| 653 | `/// Bind the invocation's authoritative classification of the selected store.` | home commands/mod.rs:2475 |
| 682 | `/// Open and retain this storage's canonical startup mutation session.` | restates |
| 683 | `///` | restates |
| 684 | ``/// The session is opened from `self` for exactly `layout`; callers cannot`` | home storage/repository_state_store.rs:392 |
| 685 | `/// inject a foreign session. It remains on the opening thread because its` | home storage/json.rs:171 |
| 686 | `/// repository lock-order state is thread-scoped.` | home storage/json.rs:171 |
| 724 | `/// Acquire only the bootstrap lock on the data root's parent directory.` | home storage/repo_lock.rs:150 |
| 725 | `///` | restates |
| 726 | ``/// A session uses this before touching `.jit/`, because the root itself may`` | home storage/repo_lock.rs:152 |
| 727 | `/// be what the session publishes.` | home storage/repo_lock.rs:152 |
| 732 | `/// Acquire the bootstrap lock on the WORKTREE root directory, serializing the` | home storage/repository_state_store.rs:1148 |
| 733 | `/// worktree-side namespace across every session sharing the worktree` | home storage/repository_state_store.rs:1148 |
| 734 | `/// regardless of its data root. For a nested repo this is the same reentrant` | home storage/repository_state_store.rs:1148 |
| 735 | ``/// instance as `acquire_bootstrap_write_lock`; for a disjoint data root it`` | home storage/repository_state_store.rs:1148 |
| 736 | `/// is a distinct, outer lock that prevents two such sessions from` | home storage/repository_state_store.rs:1148 |
| 737 | `/// concurrently publishing into one worktree.` | home storage/repository_state_store.rs:1148 |
| 749 | `/// Acquire the repository lock after the bootstrap lock.` | home storage/mod.rs:202 |
| 750 | `///` | restates |
| 751 | `/// The lock instance is shared by every storage clone, allowing startup` | home storage/repo_lock.rs:87 |
| 752 | `/// recovery to retain it while command-layer writes re-enter it.` | home storage/repo_lock.rs:87, storage/mod.rs:196 |
| 757 | `/// Acquire the event-log lock after the repository write lock.` | home storage/guard_order.rs:3 |
| 758 | `///` | restates |
| 759 | `/// Repository-state publication appends to the event log through its redo` | home repository_state/mutation.rs:1167 |
| 760 | `/// record, so typed event readers are excluded while those bytes are` | history |
| 761 | `/// applied.` | history |
| 772 | `/// Returns an error with a helpful message if not.` | restates |
| 852 | `/// Load the issues named by the pinned source set.` | restates |
| 882 | ``/// Load an issue from the main worktree's `.jit/` directory.`` | home storage/worktree_paths.rs:546 |
| 883 | `///` | restates |
| 884 | ``/// Returns `Ok(Some(issue))` when found, `Ok(None)` when this store's tombstone`` | home storage/json.rs:712 |
| 885 | `/// hides it, when the issue is absent, or when this worktree setup does not hav` | home storage/mod.rs:251, storage/worktree_paths.rs:548 |
| 886 | `/// an accessible main worktree (not in git, already in main worktree,` | home storage/worktree_paths.rs:548 |
| 887 | ``/// non-standard layout), and `Err` for genuine I/O or parse failures on a file`` | home storage/worktree_paths.rs:553, storage/mod.rs:253 |
| 888 | `/// that does exist.` | home storage/mod.rs:253 |
| 907 | `return Ok(None); // issue absent from main worktree` | restates |
| 910 | `// File exists — read it; any I/O or parse error is a real failure.` | home storage/mod.rs:253 |
| 955 | `/// Classify a no-follow read: a missing path or ancestor is absent, and a` | home storage/gate_run_reader.rs:14 |
| 956 | `/// target refused as unsafe is an occupant of another kind.` | home storage/gate_run_reader.rs:16 |
| 978 | `// Bind once. A refreshed layout for the same roots may replace stale` | restates |
| 1061 | `// External checkers may invoke mutating jit subprocesses. Release the` | home storage/json.rs:955, storage/mod.rs:215 |
| 1062 | `// process-local session guards before spawning them so those subprocesses` | home storage/mod.rs:215 |
| 1063 | `// acquire the ordinary cross-process bootstrap → repository chain.` | home storage/mod.rs:215 |
| 1068 | `// Re-establish the boundary before the caller can persist a verdict.` | home storage/mod.rs:215 |
| 1069 | `// This also applies a record left by a checker-side mutation that` | home storage/mod.rs:215 |
| 1070 | `// crashed after committing it. The external` | home storage/mod.rs:215, storage/json.rs:960 |
| 1137 | `// File exists — delegate to load_issue for source selection and` | restates |
| 1138 | `// deserialization; any remaining error is a genuine I/O/parse` | home storage/mod.rs:253 |
| 1139 | `// failure → PathReadError::Other.` | home storage/mod.rs:253 |
| 1143 | `// Main-worktree fallback (only meaningful in secondary-worktree setups).` | home storage/worktree_paths.rs:546 |
| 1146 | `Ok(None) => {} // absent or not applicable; fall through to NotFound` | restore |
| 1147 | `Err(e) => return Err(PathReadError::Other(e)), // genuine I/O failure → 500` | home storage/mod.rs:238 |
| 1565 | `// Another jit process takes the lock chain while the checker runs` | restates |
| 1566 | `// and holds it for many lock waits after the checker finishes.` | restates |
| 1788 | `// Tests for cross-worktree issue visibility` | restates |
| 2000 | `// Setup: Create a local .jit directory` | restates |
| 2003 | `// Create and save an issue locally` | restates |
| 2011 | `// Should read from local storage` | restates |
| 2016 | ``/// Count `*.lock` files anywhere under a directory tree.`` | restates |
| 2038 | ``// REQ-01: reading an issue must not create a `<id>.lock` sidecar.`` | restates |
| 2064 | `// REQ-02: after a read-all, the number of lock files is O(1) in the` | restates |
| 2065 | `// issue count — the surviving fixed lock set does not grow with N.` | restates |
| 2377 | `// Setup: Create git repo with main worktree` | restates |
| 2383 | `// Create an issue in main worktree (not committed)` | restore |
| 2391 | `// Create secondary worktree with unique name` | restates |
| 2414 | `// Initialize secondary storage` | restates |
| 2418 | `// Should fall back to reading from main worktree` | restates |
| 2426 | `// Setup: Create git repo with main worktree` | restates |
| 2432 | `// Create issue in main worktree (not committed)` | restates |
| 2440 | `// Create secondary worktree` | restates |
| 2574 | ``/// A linked store over a primary store; `linked` removes one store's file`` | restates |
| 2575 | `/// and records nothing else.` | restates |
| 2705 | `// Tests for index deletion tracking` | restates |
| 2913 | `// Target file inside the repo.` | restates |
| 2918 | `// Symlink inside the repo pointing to another file inside the repo.` | restates |
| 2940 | `// File outside the repo we try to reach via the symlink.` | restates |
| 2944 | `// Symlink inside the repo pointing to the outside file.` | restates |
| 3011 | `// REQ-02 (consistency): the aggregated read path (used by list/status) also` | restates |
| 3012 | `// surfaces the format error instead of swallowing it.` | restates |
| 3066 | `// REQ-03: a repository whose version equals the binary's supported` | restates |
| 3067 | `// version operates normally.` | restates |

## Edits:

Deletion numbers use the incoming worktree line numbers. Restoration numbers use the edited file.

- deleted L2
- deleted L32
- deleted L33
- deleted L34
- deleted L39
- deleted L40
- deleted L48
- deleted L173
- deleted L178
- deleted L179
- deleted L193
- deleted L316
- deleted L354
- deleted L355
- deleted L356
- deleted L357
- deleted L358
- deleted L359
- deleted L360
- deleted L361
- deleted L362
- deleted L373
- deleted L374
- deleted L376
- deleted L377
- deleted L379
- deleted L385
- deleted L387
- deleted L394
- deleted L395
- deleted L421
- deleted L422
- deleted L482
- deleted L483
- deleted L555
- deleted L619
- deleted L648
- deleted L649
- deleted L650
- deleted L651
- deleted L652
- deleted L709
- deleted L710
- deleted L711
- deleted L722
- deleted L831
- deleted L832
- deleted L833
- deleted L834
- deleted L835
- deleted L836
- deleted L837
- deleted L903
- deleted L904
- deleted L926 (first sentence)
- deleted L1009 (start of second sentence)
- deleted L1010
- deleted L1011
- deleted L1016
- deleted L1017
- deleted L1018 (end of second sentence)
- deleted L1088
- deleted L1092 (trailing comment)
- deleted L1510
- deleted L1511
- restored `// absent or not applicable; fall through to NotFound` at L1032
- restored `// Create an issue in main worktree (not committed)` at L2258

kept: 60, deleted: 62, restored: 2. The kept count includes the two restorations and three lines with sentence deletions.

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---|---|---|---|
| 379 | It deliberately lives outside `.jit/`: a session over an absent data root retains this guard while that root does not exist yet, and a lock inode inside the root would be a different inode once it is published. | The absent-root availability remains documented, but the inode-continuity reason for keeping the lock outside the root is no longer stated. | `JsonFileStorage::bootstrap_lock` |

LOST: 1

## Verbatim restorations applied

restored at L346
restored: 1
