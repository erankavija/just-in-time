# crates/jit/src/storage/memory.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

I audited memory.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-storage-memory/crates/jit/src/storage/memory.rs`) before editing it. The `line` column uses those pre-edit numbers. Homes in `memory.rs` use final line numbers. Bare filenames resolve under `crates/jit/src/storage/`, directory-prefixed source paths resolve under `crates/jit/src/`, and `Cargo.toml` refers to `crates/jit/Cargo.toml`.

No protected derives, doctests, or string-literal matches appeared in the file. The comment-only diff passed `git diff --check`. Code, attributes, and non-comment whitespace are byte-identical to HEAD and `c99fc88ee`. Both original evidence citations remain. Build and test validation is with the lead.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---|---|---|---|---|
| 1 | //! In-memory storage implementation for testing. | keep | orientation | — |
| 22 | /// All data is stored in memory and lost when the instance is dropped. | delete | overbroad lifetime | memory.rs:72 |
| 23 | /// Uses `Arc<Mutex<>>` for thread-safe shared interior mutability. | delete | type restatement | restates |
| 24 | /// | delete | orphaned separator | restates |
| 25 | /// Every repository-owned typed record — issues, the gate registry, the audit | keep | invariant | — |
| 26 | /// log, and gate-run results — is held solely as its canonical bytes in the | keep | invariant | — |
| 27 | /// aggregate `MemoryRepositoryState` image, the single store a | keep | invariant | — |
| 28 | /// mutation session captures and applies. There is no parallel typed cache: a | keep | invariant | — |
| 29 | /// record read through [`IssueStore`] and one published by a session share one | keep | invariant | — |
| 30 | /// source of truth and round-trip through the identical canonical serializers. | keep | invariant | — |
| 33 | /// Unique root path for parallel test isolation. | keep | rationale | — |
| 35 | /// Removes a root [`new`](Self::new) minted once the last clone drops, so | keep | contract | — |
| 36 | /// host files a test mirrors under it do not outlive the store. | keep | contract | — |
| 40 | /// Interruption seam for the session's own moments: its open, its | delete | shared interruption vocabulary | mutation_interruption.rs:3 |
| 41 | /// pre-commit check, and the steps of its redo-record application. | delete | shared interruption vocabulary | mutation_interruption.rs:3 |
| 43 | /// Canonical layout of the live mutation session, shared by every clone so | delete | shared layout rule | repository_state_store.rs:148 |
| 44 | /// reentry is admitted only for the same selected roots. | delete | shared layout rule | repository_state_store.rs:148 |
| 47 | /// The memo of the command this store serves, shared by every image it | delete | shared memo contract | repository_state_store.rs:406 |
| 48 | /// captures. | delete | shared memo contract | repository_state_store.rs:406 |
| 67 | /// The redo record a committed mutation left beside the entries, and the | delete | commit residue | memory.rs:421 |
| 68 | /// whole of what its application replays: the backend holds no snapshot of | delete | shared forward replay | redo_record.rs:1 |
| 69 | /// the state the record moves away from, because the record is applied | delete | shared forward replay | redo_record.rs:1 |
| 70 | /// forward. | delete | shared forward replay | redo_record.rs:1 |
| 72 | /// The entries [`InMemoryStorage::record_commit`] recorded, by commit id. | delete | pinned entries | memory.rs:322 |
| 86 | /// An in-memory store whose synthetic layout is rooted at `root_path`. | delete | signature restatement | restates |
| 87 | /// | delete | orphaned separator | restates |
| 88 | /// The aggregate stays in memory; the root only names the layout. A | keep | rationale | — |
| 89 | /// worktree-relative package location needs that name to reach a real | keep | rationale | — |
| 90 | /// directory, because a package is read from the location it names. | keep | rationale | — |
| 91 | /// [`new`](Self::new) mints a root that does not exist, which is what every | keep | contract | — |
| 92 | /// other case wants. | keep | contract | — |
| 107 | /// Canonical synthetic layout for command executors backed by this in-memory | delete | signature restatement | restates |
| 108 | /// store. The paths are identities only—the backend performs no filesystem | delete | repeated root semantics | memory.rs:72 |
| 109 | /// I/O through them—but each instance receives a distinct nested layout so it | delete | repeated root semantics and overbroad uniqueness claim | memory.rs:72 |
| 110 | /// exercises the same typed session boundary as file-backed storage. | delete | shared session boundary | repository_state_store.rs:390 |
| 138 | /// Mirrors opening a fresh `JsonFileStorage` | keep | rationale | — |
| 139 | /// over the same on-disk root for recovery: same state, no injected faults. | keep | rationale | — |
| 148 | /// Reachable under `feature = "test-support"` in addition to `cfg(test)`: | delete | feature and caller narration | commands/mod.rs:30 |
| 149 | /// `commands::test_helpers::with_open_race` calls it, and `test_helpers` | delete | caller narration | commands/mod.rs:30 |
| 150 | /// itself is reachable independent of `cfg(test)` when the feature is | delete | shared feature rationale | commands/mod.rs:30 |
| 151 | /// enabled without a test build (e.g. `cargo clippy --features | delete | shared feature rationale | commands/mod.rs:30 |
| 152 | /// test-support`). `with_mutation_interruptions` and | delete | incorrect feature claim | memory.rs:108 |
| 153 | /// `without_mutation_interruptions` stay `cfg(test)`-only: every other | delete | incorrect feature claim | memory.rs:108 |
| 154 | /// caller lives inside `#[cfg(test)]` test modules, which always compile | delete | test caller narration | commands/mod.rs:30 |
| 155 | /// with `test-support` active via the crate's own dev-dependency. Unused | delete | shared dev-dependency rationale | Cargo.toml:92 |
| 156 | /// in the `feature`-on/`cfg(test)`-off configuration itself, since its | delete | shared feature rationale | commands/mod.rs:30 |
| 157 | /// only non-`cfg(test)` caller (`with_open_race`) is unreached there too. | delete | caller narration | commands/mod.rs:30 |
| 170 | /// Setter half of the conflict-injection pair below `consume_...`, called | keep | rationale | — |
| 171 | /// only from `#[cfg(test)]` test modules (e.g. `bulk_update`'s), so it is | keep | rationale | — |
| 172 | /// unused in a `feature`-on/`cfg(test)`-off build such as `jit` linked | keep | rationale | — |
| 173 | /// into `crates/server`'s test binary. | keep | rationale | — |
| 241 | /// Parse and classify an `IssueStore` repository-relative descendant. | delete | adjacent operations | restates |
| 258 | /// Mark the aggregate repository image as an EXISTING data root. | delete | name and assignment | restates |
| 259 | /// | delete | orphaned separator | restates |
| 260 | /// Backend API semantics, NOT a test convenience: seeding any repository-owned | delete | overbroad seeding claim | memory.rs:907 |
| 261 | /// record or file establishes that the data root exists, so a mutation session | delete | overbroad seeding claim | memory.rs:907 |
| 262 | /// opened on a seeded memory store models EXISTING-root publication — matching | delete | publication path | repository_state_store.rs:1604 |
| 263 | /// [`JsonFileStorage`](crate::storage::JsonFileStorage) over an initialized | delete | publication path | repository_state_store.rs:1604 |
| 264 | /// `.jit/`, which gets the same semantics from the filesystem. An UNSEEDED stor | keep, cut sentence | contract | memory.rs:868 |
| 265 | /// leaves `data_root_exists` false and models absent-root / fresh-init | keep | contract | — |
| 266 | /// publication, so a session on it exercises the fresh-init path. | keep | contract | — |
| 292 | /// Store the entry `entry` builds from `content`'s captured bytes at `vpath`, | delete | arguments and insertion | restates |
| 293 | /// modelling the data root and every ancestor directory. | delete | adjacent helper calls | restates |
| 321 | /// Seed an object of a kind no repository path holds (a FIFO, a socket) at | delete | fixture name and entry type | restates |
| 322 | /// `path`. | delete | argument restatement | restates |
| 344 | /// Mirrors the issue/gate seeding pattern: a test setter so command and domain | delete | fixture usage | issue_store_conformance.rs:1089 |
| 345 | /// tests can stage a config-declared file (e.g. a project-scope item source) | delete | fixture usage | issue_store_conformance.rs:1089 |
| 346 | /// and have [`IssueStore::read_path_bytes`] | delete | fixture usage | issue_store_conformance.rs:1089 |
| 347 | /// return it, without touching disk. | delete | fixture usage | issue_store_conformance.rs:1089 |
| 367 | /// Record the current entries as a commit and return its id, the id a | keep | contract | — |
| 368 | /// commit-pinned read names to see them. | keep | contract | — |
| 377 | /// Model a `Directory` entry for every ancestor of `vpath` up to (but not | keep | contract | — |
| 378 | /// including) the data root, so the aggregate image reflects the directory | keep | contract | — |
| 379 | /// tree a real repository carries. A mutation session verifies that | keep, cut sentence | contract | repository_state_store.rs:2206 |
| 380 | /// each written file's parent directory exists — exactly as the file backend | delete | shared parent requirement | repository_state_store.rs:2206 |
| 381 | /// does against the on-disk tree — so an issue/gate-run write under a nested | delete | shared parent requirement | repository_state_store.rs:2206 |
| 382 | /// `Data(...)` path must find its parent modeled here. | delete | shared parent requirement | repository_state_store.rs:2206 |
| 409 | /// Enumerate the captured `Data(...)` file entries whose relative path lies | keep | contract | — |
| 410 | /// directly under `dir` (one segment deep) and ends with `suffix`, returning | keep | contract | — |
| 411 | /// `(leaf, bytes)` for each. Backs the issue scan without a parallel typed | keep, cut sentence | contract | memory.rs:22 |
| 412 | /// index. | delete | same canonical store | memory.rs:22 |
| 461 | /// Deserialize the captured audit log, oldest event first. | delete | parser behavior and overbroad ordering claim | domain/event_log.rs:52 |
| 471 | /// Install `record` as the residue this backend applies forward, changing no | keep | contract | — |
| 472 | /// state entry. | keep | contract | — |
| 473 | /// | keep | contract | — |
| 474 | /// The in-memory commit point, mirroring [`commit_redo_record`](super::commit_r | delete | shared commit point | redo_apply.rs:34 |
| 475 | /// installed record is refused rather than replaced, because what occupies | delete | shared occupied-record rationale | redo_apply.rs:41 |
| 476 | /// the slot is a mutation no application consumed. | delete | shared occupied-record rationale | redo_apply.rs:41 |
| 477 | /// | delete | orphaned separator | restates |
| 478 | /// # Errors | keep | contract | — |
| 479 | /// | keep | contract | — |
| 480 | /// Returns [`RedoApplyError::OccupiedRecord`] when a record is already | keep | contract | — |
| 481 | /// installed. | keep | contract | — |
| 494 | /// The counterpart of [`RedoApplier`](crate::storage::RedoApplier) over the | delete | shared redo-point contract | redo_apply.rs:99 |
| 495 | /// entry map: the same [`RedoPoint`] values in the same order, so an injected | delete | shared redo-point contract | redo_apply.rs:99 |
| 496 | /// interruption means the same thing on either backend. | delete | shared redo-point contract | redo_apply.rs:99 |
| 506 | /// Apply `record` to `storage`'s entries and remove it, checking every | delete | shared application contract | redo_apply.rs:197 |
| 507 | /// [`RedoPoint`]. | delete | shared application contract | redo_apply.rs:197 |
| 508 | /// | delete | orphaned separator | restates |
| 509 | /// # Errors | delete | orphaned heading | restates |
| 510 | /// | delete | orphaned separator | restates |
| 511 | /// Returns [`RedoApplyError`] when a path is unaddressable or an injected | delete | shared error conditions | redo_apply.rs:204 |
| 512 | /// point interrupts the pass. | delete | shared error conditions | redo_apply.rs:204 |
| 582 | /// Make one directory entry, with every ancestor it needs. | delete | shared directory creation | redo_apply.rs:342 |
| 583 | /// | delete | orphaned separator | restates |
| 584 | /// The counterpart of the file backend's [`make_directory`](crate::storage::red | delete | shared reapplication rule | redo_apply.rs:344 |
| 585 | /// refusing the same occupants: a directory already there is the re-application | delete | shared reapplication rule | redo_apply.rs:344 |
| 586 | /// case, and anything else is the refusal a record that can never apply raises. | delete | shared reapplication rule | redo_apply.rs:344 |
| 616 | /// Refuse a path this backend's tree cannot address. | delete | direct error check | restates |
| 617 | /// | delete | orphaned separator | restates |
| 618 | /// The counterpart of the file backend's path resolution, which runs over the | delete | shared preflight | redo_apply.rs:199 |
| 619 | /// whole record before the first live write: a data path while the data root is | delete | shared preflight and absent root | redo_apply.rs:147 |
| 620 | /// absent has no root to land in, and an ancestor that is not a directory is th | delete | shared ancestor refusal | capability_fs.rs:265 |
| 621 | /// no-follow parent walk's refusal, reported by the same component the walk sto | delete | repeated error-component rationale | memory.rs:557 |
| 622 | /// ancestor is admitted, because an operation creates the directories its path | delete | implied ancestors | redo_record.rs:7 |
| 623 | /// needs. | delete | implied ancestors | redo_record.rs:7 |
| 634 | // Outermost first, so the component this refuses is the one the file | keep | rationale | — |
| 635 | // backend's walk reaches first. | keep | rationale | — |
| 655 | /// Refuse what the filesystem refuses at the moment one operation runs, rather | delete | direct per-operation check | restates |
| 656 | /// than only over the state the record's application began in: an earlier put | delete | example contradicts disjoint paths | redo_record.rs:79 |
| 657 | /// can occupy an ancestor, and the target can be a directory a put would have | delete | example contradicts disjoint paths | redo_record.rs:79 |
| 658 | /// to rename over and a delete to unlink. | delete | shared directory refusal | memory.rs:642 |
| 659 | /// | delete | orphaned separator | restates |
| 660 | /// Every refusal leaves the operations before it applied and the record | delete | repeated forward replay | memory.rs:1433 |
| 661 | /// installed, as the file backend does, so the next application meets the same | delete | shared retained-redo rule | repository_state_store.rs:755 |
| 662 | /// refusal rather than a repository the record no longer describes. | delete | shared retained-redo rule | repository_state_store.rs:755 |
| 687 | /// Write the appended bytes at their offset. | delete | shared append offset | redo_record.rs:38 |
| 688 | /// | delete | orphaned separator | restates |
| 689 | /// The log is truncated to the offset plus their length, so a log a previous | delete | shared truncation contract | redo_apply.rs:404 |
| 690 | /// application already extended converges rather than carrying its residue | delete | shared truncation contract | redo_apply.rs:404 |
| 691 | /// behind the appended bytes. | delete | shared truncation contract | redo_apply.rs:404 |
| 718 | /// The capture identity of an in-memory file entry: a function of its path and | keep | rationale | — |
| 719 | /// its bytes alone, so two applications of one record leave the same entry. | keep | rationale | — |
| 730 | /// The refusal a directory occupying an operation's target raises, carrying the | keep | rationale | — |
| 731 | /// kind the filesystem raises for the same occupant, so a caller driving both | keep | rationale | — |
| 732 | /// backends reads one outcome. | keep | rationale | — |
| 782 | /// The entry at `path`, reached the way a no-follow walk reaches it: an absent | delete | shared no-follow results | gate_run_reader.rs:12 |
| 783 | /// ancestor hides it, and an ancestor other than a directory is another kind. | delete | shared no-follow results | gate_run_reader.rs:12 |
| 852 | // In-memory: a missing issue is always NotFound (no I/O involved); a | delete | shared issue-read errors | storage/mod.rs:251 |
| 853 | // present-but-corrupt record surfaces as a genuine parse failure. | delete | shared issue-read errors | storage/mod.rs:251 |
| 902 | // A non-file entry is refused as the file backend's confined read | delete | overbroad parity claim | issue_store_conformance.rs:1109 |
| 903 | // refuses one. | delete | overbroad parity claim | issue_store_conformance.rs:1109 |
| 1047 | /// This backend's own record fixtures, beside the file backend's in | keep | evidence | — |
| 1048 | /// [`test_fixtures`](crate::storage::redo_apply::test_fixtures), so the | keep | evidence | — |
| 1049 | /// `redo_conformance` matrix and this module's tests seed and read one backend | keep | evidence | — |
| 1050 | /// the same way (`@/inv/shared-test-contracts`). | keep | evidence | — |
| 1056 | /// A backend whose data root exists, holding every path in `occupied` as a | delete | shared fixture setup | redo_apply.rs:488 |
| 1057 | /// captured file and an event log the record's append offset refers to. | delete | shared fixture shape | redo_apply.rs:517 |
| 1058 | /// `residue` extends that log past the offset, standing for a log an | delete | shared fixture shape | redo_apply.rs:517 |
| 1059 | /// interrupted application already wrote into. | delete | shared fixture shape | redo_apply.rs:517 |
| 1080 | /// Everything this backend holds of a mutation: the entries, whether the | delete | returned tuple | restates |
| 1081 | /// data root exists, and the record still waiting to be applied. | delete | returned tuple | restates |
| 1322 | // A log an interrupted application already extended: a pass that never | delete | shared fixture and truncation | redo_apply.rs:518 |
| 1323 | // truncates would leave its residue behind the appended bytes. | delete | shared fixture and truncation | redo_apply.rs:518 |
| 1422 | /// The counterpart of the file backend's absent data capability: a record | delete | test name and assertions | restates |
| 1423 | /// addressing the data root before it exists changes nothing at all. | delete | test name and assertions | restates |
| 1493 | /// The file backend renames a put's bytes over its target, which fails on a | delete | test name and assertions | restates |
| 1494 | /// directory: a directory the repository already held refuses the put and | delete | test name and assertions | restates |
| 1495 | /// the record stays installed for the next application to meet the same | delete | test assertions | restates |
| 1496 | /// refusal. Two of a record's own operations cannot create this | keep, cut sentence | rationale | restates |
| 1497 | /// conflict between themselves — one naming the other's path is rejected | keep | rationale | — |
| 1498 | /// at construction — so the occupying directory is seeded independently | keep | rationale | — |
| 1499 | /// of the record under test. | keep | rationale | — |
| 1540 | /// A refusal partway through a record's operations leaves the | keep | evidence | — |
| 1541 | /// operations that already landed in place: redo-only convergence replays a rec | keep | evidence | — |
| 1542 | /// forward or not at all, never partially undoes it (`@/charter/D-17`). | keep | evidence | — |

## Part B

This table covers all 163 removed comment lines in the final diff from `c99fc88ee`, including lines with only a sentence removed. It also records the two previously deleted lines restored during this audit.

| old line | text (first 80 chars) | verdict |
|---|---|---|
| 2 | //! | restates |
| 3 | //! This backend stores all data in RAM using HashMaps, providing 10-100x faster | history |
| 4 | //! test execution compared to JSON file I/O. Thread-safe for concurrent access. | home repo_lock.rs:194 |
| 25 | /// In-memory storage backend using HashMaps. | restates |
| 26 | /// | restates |
| 27 | /// All data is stored in memory and lost when the instance is dropped. | home memory.rs:72 |
| 28 | /// Uses `Arc<Mutex<>>` for thread-safe shared interior mutability. | restates |
| 29 | /// | restates |
| 43 | /// Outermost lock of every mutating path, shared by every clone. Process-local: | home repo_lock.rs:194 |
| 44 | /// this backend has no files, so there is no other process to exclude. | home repo_lock.rs:194 |
| 46 | /// Canonical aggregate repository image used by mutation sessions. | home memory.rs:22 |
| 48 | /// Interruption seam for the session's own moments: its open, its | home mutation_interruption.rs:3 |
| 49 | /// pre-commit check, and the steps of its redo-record application. | home mutation_interruption.rs:3 |
| 51 | /// Canonical layout of the live mutation session, shared by every clone so | home repository_state_store.rs:148 |
| 52 | /// reentry is admitted only for the same selected roots. | home repository_state_store.rs:148 |
| 55 | /// The memo of the command this store serves, shared by every image it | home repository_state_store.rs:406 |
| 56 | /// captures. | home repository_state_store.rs:406 |
| 75 | /// The redo record a committed mutation left beside the entries, and the | home memory.rs:421 |
| 76 | /// whole of what its application replays: the backend holds no snapshot of | home redo_record.rs:1 |
| 77 | /// the state the record moves away from, because the record is applied | home redo_record.rs:1 |
| 78 | /// forward. | home redo_record.rs:1 |
| 80 | /// The entries [`InMemoryStorage::record_commit`] recorded, by commit id. | home memory.rs:322 |
| 85 | /// Create a new in-memory storage instance. | restates |
| 87 | // Generate unique root path for parallel test isolation | home memory.rs:30 |
| 96 | /// An in-memory store whose synthetic layout is rooted at `root_path`. | restates |
| 97 | /// | restates |
| 117 | /// Canonical synthetic layout for command executors backed by this in-memory | restates |
| 118 | /// store. The paths are identities only—the backend performs no filesystem | home memory.rs:72 |
| 119 | /// I/O through them—but each instance receives a distinct nested layout so it | home memory.rs:72 |
| 120 | /// exercises the same typed session boundary as file-backed storage. | home repository_state_store.rs:390 |
| 138 | /// An in-memory store whose mutation sessions are interrupted at the | restates |
| 139 | /// moments `interruptions` selects. | restates |
| 150 | /// A view sharing this backend's aggregate state, lock, and layout tracker but | home memory.rs:119 |
| 151 | /// with a clean injector. Mirrors opening a fresh `JsonFileStorage` | home memory.rs:119 |
| 161 | /// A view sharing this backend's state whose sessions are interrupted at | home memory.rs:135 |
| 162 | /// the moments `interruptions` selects. | restates |
| 163 | /// | restates |
| 164 | /// Reachable under `feature = "test-support"` in addition to `cfg(test)`: | home commands/mod.rs:30 |
| 165 | /// `commands::test_helpers::with_open_race` calls it, and `test_helpers` | home commands/mod.rs:30 |
| 166 | /// itself is reachable independent of `cfg(test)` when the feature is | home commands/mod.rs:30 |
| 167 | /// enabled without a test build (e.g. `cargo clippy --features | home commands/mod.rs:30 |
| 168 | /// test-support`). `with_mutation_interruptions` and | home memory.rs:108 |
| 169 | /// `without_mutation_interruptions` stay `cfg(test)`-only: every other | home memory.rs:108 |
| 170 | /// caller lives inside `#[cfg(test)]` test modules, which always compile | home commands/mod.rs:30 |
| 171 | /// with `test-support` active via the crate's own dev-dependency. Unused | home Cargo.toml:92 |
| 172 | /// in the `feature`-on/`cfg(test)`-off configuration itself, since its | home commands/mod.rs:30 |
| 173 | /// only non-`cfg(test)` caller (`with_open_race`) is unreached there too. | home commands/mod.rs:30 |
| 257 | /// Parse and classify an `IssueStore` repository-relative descendant. | restates |
| 274 | /// Mark the aggregate repository image as an EXISTING data root. | restates |
| 275 | /// | restates |
| 276 | /// Backend API semantics, NOT a test convenience: seeding any repository-owned | home memory.rs:907 |
| 277 | /// record or file establishes that the data root exists, so a mutation session | home memory.rs:907 |
| 278 | /// opened on a seeded memory store models EXISTING-root publication — matching | home repository_state_store.rs:1604 |
| 279 | /// [`JsonFileStorage`](crate::storage::JsonFileStorage) over an initialized | home repository_state_store.rs:1604 |
| 280 | /// `.jit/`, which gets the same semantics from the filesystem. An UNSEEDED stor | home memory.rs:868 |
| 297 | /// Store `content` as the captured `File` entry for `rel_path` in the aggregate | restates |
| 298 | /// repository image (the single store a mutation session captures and applies). | home memory.rs:22 |
| 310 | /// Store the entry `entry` builds from `content`'s captured bytes at `vpath`, | restates |
| 311 | /// modelling the data root and every ancestor directory. | restates |
| 339 | /// Seed an object of a kind no repository path holds (a FIFO, a socket) at | restates |
| 340 | /// `path`. | restates |
| 351 | /// Seed a symlink at `path` whose link text names `target`. | restates |
| 363 | /// Seed an in-memory data-root file at `relative` with `content`. | restates |
| 364 | /// | restates |
| 365 | /// Mirrors the issue/gate seeding pattern: a test setter so command and domain | home issue_store_conformance.rs:1089 |
| 366 | /// tests can stage a config-declared file (e.g. a project-scope item source) | home issue_store_conformance.rs:1089 |
| 367 | /// and have [`IssueStore::read_path_bytes`] | home issue_store_conformance.rs:1089 |
| 368 | /// return it, without touching disk. The file lands in the same aggregate image | home memory.rs:22 |
| 369 | /// a mutation session captures, so seeded state and session-published state | home memory.rs:22 |
| 370 | /// share one store. | home memory.rs:22 |
| 378 | /// Seed an in-memory worktree file at `relative` with `content`. | restates |
| 386 | /// Seed `path` with exact `bytes`, which need not be UTF-8. | restates |
| 404 | /// tree a real repository carries. A mutation session verifies that | home repository_state_store.rs:2206 |
| 405 | /// each written file's parent directory exists — exactly as the file backend | home repository_state_store.rs:2206 |
| 406 | /// does against the on-disk tree — so an issue/gate-run write under a nested | home repository_state_store.rs:2206 |
| 407 | /// `Data(...)` path must find its parent modeled here. | home repository_state_store.rs:2206 |
| 427 | /// Read the exact captured bytes for `vpath` from the aggregate image. | restates |
| 437 | /// `(leaf, bytes)` for each. Backs the issue scan without a parallel typed | home memory.rs:22 |
| 438 | /// index. | home memory.rs:22 |
| 461 | /// Deserialize every captured issue record in the aggregate image. | restates |
| 474 | /// Deserialize one captured issue record, if present. | restates |
| 489 | /// Deserialize the captured audit log, oldest event first. | home domain/event_log.rs:52 |
| 502 | /// The in-memory commit point, mirroring [`commit_redo_record`](super::commit_r | home redo_apply.rs:34 |
| 503 | /// installed record is refused rather than replaced, because what occupies | home redo_apply.rs:41 |
| 504 | /// the slot is a mutation no application consumed. | home redo_apply.rs:41 |
| 505 | /// | restates |
| 522 | /// The in-memory backend's record application, holding the injector every | restates |
| 523 | /// application it runs checks its points through. | restates |
| 524 | /// | restates |
| 525 | /// The counterpart of [`RedoApplier`](crate::storage::RedoApplier) over the | home redo_apply.rs:99 |
| 526 | /// entry map: the same [`RedoPoint`] values in the same order, so an injected | home redo_apply.rs:99 |
| 527 | /// interruption means the same thing on either backend. | home redo_apply.rs:99 |
| 537 | /// Apply `record` to `storage`'s entries and remove it, checking every | home redo_apply.rs:197 |
| 538 | /// [`RedoPoint`]. | home redo_apply.rs:197 |
| 539 | /// | restates |
| 540 | /// # Errors | restates |
| 541 | /// | restates |
| 542 | /// Returns [`RedoApplyError`] when a path is unaddressable or an injected | home redo_apply.rs:204 |
| 543 | /// point interrupts the pass. | home redo_apply.rs:204 |
| 613 | /// Make one directory entry, with every ancestor it needs. | home redo_apply.rs:342 |
| 614 | /// | restates |
| 615 | /// The counterpart of the file backend's [`make_directory`](crate::storage::red | home redo_apply.rs:344 |
| 616 | /// refusing the same occupants: a directory already there is the re-application | home redo_apply.rs:344 |
| 617 | /// case, and anything else is the refusal a record that can never apply raises. | home redo_apply.rs:344 |
| 647 | /// Refuse a path this backend's tree cannot address. | restates |
| 648 | /// | restates |
| 649 | /// The counterpart of the file backend's path resolution, which runs over the | home redo_apply.rs:199 |
| 650 | /// whole record before the first live write: a data path while the data root is | home redo_apply.rs:147 |
| 651 | /// absent has no root to land in, and an ancestor that is not a directory is th | home capability_fs.rs:265 |
| 652 | /// no-follow parent walk's refusal, reported by the same component the walk sto | home memory.rs:557 |
| 653 | /// ancestor is admitted, because an operation creates the directories its path | home redo_record.rs:7 |
| 654 | /// needs. | home redo_record.rs:7 |
| 686 | /// Refuse what the filesystem refuses at the moment one operation runs, rather | restates |
| 687 | /// than only over the state the record's application began in: an earlier put | home redo_record.rs:79 |
| 688 | /// can occupy an ancestor, and the target can be a directory a put would have | home redo_record.rs:79 |
| 689 | /// to rename over and a delete to unlink. | home memory.rs:642 |
| 690 | /// | restates |
| 691 | /// Every refusal leaves the operations before it applied and the record | home memory.rs:1433 |
| 692 | /// installed, as the file backend does, so the next application meets the same | home repository_state_store.rs:755 |
| 693 | /// refusal rather than a repository the record no longer describes. | home repository_state_store.rs:755 |
| 705 | /// Replace a put's path with its bytes, modeling the directories it creates. | home redo_record.rs:7 |
| 719 | /// Write the appended bytes at their offset. | home redo_record.rs:38 |
| 720 | /// | restates |
| 721 | /// The log is truncated to the offset plus their length, so a log a previous | home redo_apply.rs:404 |
| 722 | /// application already extended converges rather than carrying its residue | home redo_apply.rs:404 |
| 723 | /// behind the appended bytes. | home redo_apply.rs:404 |
| 737 | // One resize covers both directions: it drops a longer log's tail, and it | restore at memory.rs:615 |
| 738 | // fills the hole a positioned write past the end of a shorter one leaves. | restore at memory.rs:616 |
| 816 | /// The entry at `path`, reached the way a no-follow walk reaches it: an absent | home gate_run_reader.rs:12 |
| 817 | /// ancestor hides it, and an ancestor other than a directory is another kind. | home gate_run_reader.rs:12 |
| 886 | // In-memory: a missing issue is always NotFound (no I/O involved); a | home storage/mod.rs:251 |
| 887 | // present-but-corrupt record surfaces as a genuine parse failure. | home storage/mod.rs:251 |
| 912 | // Return unique root path for parallel test isolation. | home memory.rs:30 |
| 937 | // A non-file entry is refused as the file backend's confined read | home issue_store_conformance.rs:1109 |
| 938 | // refuses one. | home issue_store_conformance.rs:1109 |
| 999 | // Guardrail: a fresh, unseeded store models an ABSENT data root, so a | home memory.rs:227 |
| 1000 | // mutation session on it exercises the fresh-init path — the implicit | home memory.rs:227 |
| 1001 | // seeded-means-existing flag must never silently flip this. | home memory.rs:868 |
| 1012 | // Seeding any repository-owned file marks the data root as existing and | home memory.rs:884 |
| 1013 | // publishes the Data("") directory entry. | restates |
| 1096 | /// A backend whose data root exists, holding every path in `occupied` as a | home redo_apply.rs:488 |
| 1097 | /// captured file and an event log the record's append offset refers to. | home redo_apply.rs:517 |
| 1098 | /// `residue` extends that log past the offset, standing for a log an | home redo_apply.rs:517 |
| 1099 | /// interrupted application already wrote into. | home redo_apply.rs:517 |
| 1120 | /// Everything this backend holds of a mutation: the entries, whether the | restates |
| 1121 | /// data root exists, and the record still waiting to be applied. | restates |
| 1154 | /// An applier whose held injector lets every point proceed. | restates |
| 1159 | /// An applier over a recorder the caller keeps, so the points its | restates |
| 1160 | /// applications checked stay readable. | restates |
| 1365 | // A log an interrupted application already extended: a pass that never | home redo_apply.rs:518 |
| 1366 | // truncates would leave its residue behind the appended bytes. | home redo_apply.rs:518 |
| 1425 | /// The injector belongs to the applier rather than to a call, so a second | restates |
| 1426 | /// application reaches the same one without being handed it. | restates |
| 1467 | /// The counterpart of the file backend's absent data capability: a record | restates |
| 1468 | /// addressing the data root before it exists changes nothing at all. | restates |
| 1538 | /// The file backend renames a put's bytes over its target, which fails on a | restates |
| 1539 | /// directory: a directory the repository already held refuses the put and | restates |
| 1540 | /// the record stays installed for the next application to meet the same | restates |
| 1541 | /// refusal. Two of a record's own operations cannot create this | restates |
| 1588 | /// The earlier put and the refusing put must not overlap — one naming the | home memory.rs:1389 |
| 1589 | /// other's path is rejected at construction — so the occupying directory | home memory.rs:1389 |
| 1590 | /// is seeded independently of the record, as in the test above. | home memory.rs:1389 |
| 1627 | /// A delete names a file to unlink, which fails on a directory: the record | restates |
| 1628 | /// survives rather than the backend silently orphaning the directory's | restates |
| 1629 | /// children. | restates |

## Edits:

Deletion entries use pre-edit line numbers. Restoration entries use final line numbers.

```text
deleted L22
deleted L23
deleted L24
deleted L40
deleted L41
deleted L43
deleted L44
deleted L47
deleted L48
deleted L67
deleted L68
deleted L69
deleted L70
deleted L72
deleted L86
deleted L87
deleted L107
deleted L108
deleted L109
deleted L110
deleted L148
deleted L149
deleted L150
deleted L151
deleted L152
deleted L153
deleted L154
deleted L155
deleted L156
deleted L157
deleted L241
deleted L258
deleted L259
deleted L260
deleted L261
deleted L262
deleted L263
deleted L264 (sentence portion)
deleted L292
deleted L293
deleted L321
deleted L322
deleted L344
deleted L345
deleted L346
deleted L347
deleted L379 (sentence portion)
deleted L380
deleted L381
deleted L382
deleted L411 (sentence portion)
deleted L412
deleted L461
deleted L474
deleted L475
deleted L476
deleted L477
deleted L494
deleted L495
deleted L496
deleted L506
deleted L507
deleted L508
deleted L509
deleted L510
deleted L511
deleted L512
deleted L582
deleted L583
deleted L584
deleted L585
deleted L586
deleted L616
deleted L617
deleted L618
deleted L619
deleted L620
deleted L621
deleted L622
deleted L623
deleted L655
deleted L656
deleted L657
deleted L658
deleted L659
deleted L660
deleted L661
deleted L662
deleted L687
deleted L688
deleted L689
deleted L690
deleted L691
restored // One resize covers both directions: it drops a longer log's tail, and it at L615
restored // fills the hole a positioned write past the end of a shorter one leaves. at L616
deleted L782
deleted L783
deleted L852
deleted L853
deleted L902
deleted L903
deleted L1056
deleted L1057
deleted L1058
deleted L1059
deleted L1080
deleted L1081
deleted L1322
deleted L1323
deleted L1422
deleted L1423
deleted L1493
deleted L1494
deleted L1495
deleted L1496 (sentence portion)
```

kept: 57, deleted: 109, restored: 2. The kept count includes 4 lines with sentence cuts.

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 3 | This backend stores all data in RAM using HashMaps, providing 10-100x faster test execution compared to JSON file I/O. | The quantitative speed claim is the stated rationale for using this backend in tests; that comparison is no longer stated. | `InMemoryStorage` |
| 27 | All data is stored in memory and lost when the instance is dropped. | This states the backend’s data-retention boundary; the remaining comments say data is in memory but do not state that it is lost on drop. | `InMemoryStorage` |
| 276 | Backend API semantics, NOT a test convenience: seeding any repository-owned record or file establishes that the data root exists, so a mutation session opened on a seeded memory store models EXISTING-root publication — matching a [`JsonFileStorage`](crate::storage::JsonFileStorage) over an initialized `.jit/`, which gets the same semantics from the filesystem. | This states the seeded-root publication rule and its parity with initialized file storage. | `mark_data_root_existing` |
| 365 | Mirrors the issue/gate seeding pattern: a test setter so command and domain tests can stage a config-declared file (e.g. a project-scope item source) and have [`IssueStore::read_path_bytes`] return it, without touching disk. | This states the test backend’s capability to stage config files for `read_path_bytes` without host filesystem I/O. | `InMemoryStorage::add_data_file` |
| 489 | Deserialize the captured audit log, oldest event first. | This specifies the event ordering returned to readers; no remaining comment states that order. | `load_events` |

LOST: 5

## Verbatim restorations applied

restored at L227
restored at L308
restored at L421
restored: 3

## Screen items rejected by the lead

- old 3 ("10-100x faster"): an unmeasured performance claim, not a contract; old 27 ("lost when the instance is dropped"): restates an in-memory backend (cf. the named restates example memory.rs:25). Both stay deleted.
