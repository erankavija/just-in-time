# crates/jit/src/storage/claim_coordinator.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

I changed only `crates/jit/src/storage/claim_coordinator.rs`. Source lines outside comments match `c99fc88ee`, all ten `JsonSchema` doc lines are byte-identical, and `git diff --check` passed. Builds and tests were left to the lead.

Part A uses line numbers from the start of this audit. The three lines trimmed by whole sentences are marked `keep` for the text that remains. Home references use final line numbers.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! This module implements atomic, race-free claim acquisition using file locks | keep | orientation | — |
| 2 | //! to ensure only one agent can hold a lease on an issue at a time. | keep | orientation | — |
| 23 | /// A lease granting exclusive write access to an issue | keep | excluded | — |
| 26 | /// Unique lease identifier (UUID) | keep | excluded | — |
| 28 | /// Issue being claimed | keep | excluded | — |
| 30 | /// Agent holding the lease | keep | excluded | — |
| 34 | /// Worktree where lease was acquired | keep | excluded | — |
| 36 | /// Git branch (informational) | keep | excluded | — |
| 38 | /// Time-to-live in seconds (0 = indefinite) | keep | excluded | — |
| 40 | /// When the lease was acquired | keep | excluded | — |
| 42 | /// When the lease expires (None if TTL=0) | keep | excluded | — |
| 44 | /// Last heartbeat timestamp (for indefinite leases) | keep | excluded | — |
| 58 | /// Finite leases expire strictly after `expires_at`; indefinite leases and | keep | contract | — |
| 59 | /// leases without an expiry never expire. | keep | contract | — |
| 69 | /// Return whether this lease is stale at `now`: an indefinite lease whose | keep | contract | — |
| 70 | /// last heartbeat is older than | keep | contract | — |
| 71 | /// [`CLAIM_STALE_THRESHOLD_SECS`](crate::runtime_defaults::CLAIM_STALE_THRESHOL | keep | contract | — |
| 72 | /// Finite leases use expiry instead and are never stale. | delete | duplicates staleness contract | claim_coordinator.rs:69 |
| 96 | /// Heartbeat for indefinite leases (updates last_beat only) | delete | stale restriction | history |
| 105 | /// Automatically evict expired lease | keep | contract | — |
| 111 | /// Force evict a lease (admin operation) | delete | duplicates eviction contract | claim_coordinator.rs:806 |
| 117 | /// Recovery reclaims an indefinite lease whose heartbeat lapsed | delete | duplicates recovery contract | claim_coordinator.rs:766 |
| 127 | /// Schema version for future compatibility | delete | speculative rationale | history |
| 129 | /// Sequence number for total ordering | keep | invariant | — |
| 136 | /// Leases [`ClaimCoordinator::evict_lapsed`] removed, by cause. | delete | paraphrases return type | restates |
| 139 | /// Finite leases evicted past their expiry. | delete | duplicates recovery contract | claim_coordinator.rs:766 |
| 141 | /// Indefinite leases reclaimed for a stale heartbeat. | delete | duplicates recovery contract | claim_coordinator.rs:766 |
| 145 | /// Policy limits applied when acquiring an indefinite claim lease. | delete | paraphrases fields | restates |
| 161 | /// Read every stored lease without locking or evicting, including inactive | keep | contract | — |
| 162 | /// leases, ordered by issue. | keep | contract | — |
| 167 | /// Read an issue's active lease without locking or evicting. | keep | contract | — |
| 195 | /// Every lease record, ordered by issue. A record removed while the directory | keep | contract, trimmed | claim_coordinator.rs:153 |
| 196 | /// is read is skipped. | keep | contract | — |
| 204 | /// The issues named by lease record file names, sorted, without reading any | delete | duplicates lookup and ordering | claim_coordinator.rs:272 |
| 205 | /// record. Names other than a lease record's, such as an interrupted | delete | duplicates filename filter | worktree_paths.rs:350 |
| 206 | /// operation's stage file, are skipped. | delete | duplicates filename filter | worktree_paths.rs:350 |
| 218 | /// One step of [`LeaseLock::apply`]'s publication, named so an interruption | keep | rationale | — |
| 219 | /// matrix can stop the operation at it. A point names the state before its step | keep | rationale, trimmed | restates |
| 222 | /// The change is resolved, before the stage file of a stored lease is written. | keep | contract | — |
| 224 | /// Before the rename or unlink that commits the lease record. | delete | duplicates commit point | claim_coordinator.rs:714 |
| 226 | /// The record is committed, before `claims.seq` advances. | delete | duplicates publication order | claim_coordinator.rs:336 |
| 228 | /// Before the history lines are appended. | delete | paraphrases variant | restates |
| 230 | /// The history lines are appended: the operation is complete. | delete | paraphrases variant | restates |
| 234 | /// Test seam for interrupting one named step of a lease operation. | delete | duplicates interruption rationale | claim_coordinator.rs:206 |
| 253 | /// How lease records, `claims.seq` and the history log reach the device: | keep | rationale | — |
| 254 | /// fully durable in production. Tests that exercise pure lease logic (not | keep | rationale | — |
| 255 | /// crash recovery) skip every sync via [`ClaimCoordinator::with_fsync`]: | keep | rationale | — |
| 256 | /// an fsync costs milliseconds and property tests do thousands. | keep | rationale | — |
| 258 | /// Source of "now" for lease expiry and eviction. Defaults to | delete | duplicates clock contract | clock.rs:14 |
| 259 | /// [`SystemClock`] (the real system clock) in production; tests inject a | delete | duplicates clock contract | clock.rs:14 |
| 260 | /// deterministic clock so TTL boundaries are exercised without real delays. | delete | duplicates clock rationale | clock.rs:14 |
| 265 | /// What a [`LeaseLock::apply`] operation does to its issue's lease. | delete | paraphrases enum | restates |
| 269 | /// Store this lease: a new lease when none is current, otherwise the current | delete | duplicates change contract | claim_coordinator.rs:299 |
| 270 | /// lease with a new expiry or heartbeat. | delete | duplicates change contract | claim_coordinator.rs:299 |
| 272 | /// Remove the current lease, recording the reason in the claims log. | keep | contract | — |
| 274 | /// Remove the current lease as reclaimed for a stale heartbeat, recording | delete | duplicates recovery contract | claim_coordinator.rs:766 |
| 275 | /// the reason in the claims log. | delete | duplicates logged reason | claim_coordinator.rs:395 |
| 279 | /// The held claims lock: the one sequence through which every lease changes. | delete | duplicates writer invariant | claim_coordinator.rs:256 |
| 280 | /// | delete | orphaned spacer | restates |
| 281 | /// It holds the coordination-order marker and `claims.lock` until dropped. | keep | invariant | — |
| 282 | /// [`load`](Self::load) and [`list`](Self::list) read lease records, expired | keep | contract | — |
| 283 | /// and stale leases included; [`apply`](Self::apply) is the only writer. | keep | invariant | — |
| 299 | /// The issue among the stored lease records that `prefix` names, read | keep | contract | — |
| 300 | /// from record names only, so a lease whose issue was deleted resolves. | keep | contract | — |
| 301 | /// | keep | contract | — |
| 302 | /// # Errors | keep | contract | — |
| 303 | /// | keep | contract | — |
| 304 | /// [`LeaseNotFoundError`](errors::LeaseNotFoundError) when no record | keep | contract | — |
| 305 | /// matches, or [`AmbiguousIdError`](crate::storage::AmbiguousIdError) when | keep | contract | — |
| 306 | /// several do. | keep | contract | — |
| 318 | /// Change the issue's lease through `op(current, now)`. | delete | paraphrases signature | restates |
| 319 | /// | delete | orphaned spacer | restates |
| 320 | /// An expired lease is evicted first, so `op` sees it as absent. The | keep | contract | — |
| 321 | /// eviction and the change are published to the issue's lease record and | keep | contract | — |
| 322 | /// appended to the claims log in one write before this returns, even when | keep | contract | — |
| 323 | /// `op` fails; `op`'s error is then returned. Returns the issue's lease | keep | contract | — |
| 324 | /// after the change. | keep | contract | — |
| 325 | /// | keep | contract | — |
| 326 | /// # Errors | keep | contract | — |
| 327 | /// | keep | contract | — |
| 328 | /// `op`'s error; a `Put` for another issue or one that replaces a different | keep | contract | — |
| 329 | /// current lease or changes more than its expiry and heartbeat; or an I/O | keep | contract | — |
| 330 | /// failure persisting the change. | keep | contract | — |
| 365 | /// Publish the issue's resulting lease record, which commits the change, | keep | contract | — |
| 366 | /// then take `records`' sequence numbers from `claims.seq`, then append | keep | contract | — |
| 367 | /// them to the claims log in one write. An interruption after the commit | keep | contract | — |
| 368 | /// loses only history lines. | keep | contract | — |
| 478 | /// The lease check a repository mutation reads through a [`LeaseLock`] held | keep | contract | — |
| 479 | /// across its session; it writes nothing. | keep | contract | — |
| 486 | /// Hold `lock` for the mutation, judging activity at the coordinator's now. | keep | contract | — |
| 492 | /// The issue's active lease when held by anyone but `current_agent`; a | keep | contract | — |
| 493 | /// writer with no identity holds none, so every active lease conflicts. | keep | contract | — |
| 523 | /// Check every [`LeasePoint`] of this coordinator's lease operations | delete | paraphrases test seam | restates |
| 524 | /// against `injector`. | delete | paraphrases test seam | restates |
| 580 | /// # Errors | keep | contract | — |
| 581 | /// | keep | contract | — |
| 582 | /// Fails while a repository mutation session is held on this thread or | keep | contract | — |
| 583 | /// when the lock wait expires. | keep | contract | — |
| 593 | /// Acquire a claim and run `repository_sync` with the resulting lease under | delete | duplicates lock scope | claim_coordinator.rs:664 |
| 594 | /// the held [`LeaseLock`], in the mandatory order coordinator → (repository | delete | duplicates guard order | guard_order.rs:3 |
| 595 | /// session: bootstrap → repository → events). | delete | duplicates guard order | guard_order.rs:3 |
| 596 | /// | delete | orphaned spacer | restates |
| 597 | /// This is the sole claim path that mutates repository-owned issue/event | keep | contract | — |
| 598 | /// state. The caller's own lease on the issue (same agent and worktree) is a | keep | contract | — |
| 599 | /// convergent retry: it is returned unchanged, even when stale, and no second | keep | contract | — |
| 600 | /// acquire is logged. The indefinite-lease limits count active leases only. | keep | contract | — |
| 699 | // The claims lock spans the sync, so the publish needs no lease check; splittin | keep | rationale | — |
| 704 | /// Refresh `last_beat` on the caller's lease on `issue_id` without | keep | contract | — |
| 705 | /// changing its expiry. | keep | contract | — |
| 706 | /// | delete | orphaned spacer | restates |
| 707 | /// # Errors | delete | moved to shared implementation | claim_coordinator.rs:678 |
| 708 | /// | delete | moved to shared implementation | claim_coordinator.rs:679 |
| 709 | /// The issue has no unexpired lease, or another agent owns it. An expired | delete | moved shared errors and removed duplicate expiry behavior | claim_coordinator.rs:680, claim_coordinator.rs:291 |
| 710 | /// lease's eviction is persisted before the error. | delete | duplicates apply contract | claim_coordinator.rs:291 |
| 750 | /// Publish `lease` as the issue's lease record, or remove the record for | keep | contract | — |
| 751 | /// `None`; the rename or unlink is the commit point. | keep | contract | — |
| 803 | /// Under one [`LeaseLock`], evict expired leases and reclaim stale | keep | contract | — |
| 804 | /// indefinite ones ([`Lease::is_stale`], the rule lease listings report), | keep | contract | — |
| 805 | /// each through [`LeaseLock::apply`], which logs one record per lease. | keep | contract | — |
| 828 | /// Renew the caller's lease on `issue_id`: a finite lease expires | keep | contract | — |
| 829 | /// `extension_secs` from now, an indefinite one gets a heartbeat. | keep | contract | — |
| 830 | /// | delete | orphaned spacer | restates |
| 831 | /// # Errors | delete | duplicates shared errors | claim_coordinator.rs:678 |
| 832 | /// | delete | duplicates shared errors | claim_coordinator.rs:679 |
| 833 | /// The issue has no unexpired lease, or another agent owns it. An expired | delete | duplicates shared errors and expiry behavior | claim_coordinator.rs:680, claim_coordinator.rs:291 |
| 834 | /// lease's eviction is persisted before the error. | delete | duplicates apply contract | claim_coordinator.rs:291 |
| 848 | /// Remove, whoever owns it, the lease on the issue among the stored lease | keep | contract | — |
| 849 | /// records that `issue` names (admin operation), and return it. The issue | keep | contract, trimmed | claim_coordinator.rs:273 |
| 850 | /// store is not consulted, so a lease on a deleted issue stays evictable. | delete | duplicates deleted-issue lookup | claim_coordinator.rs:273 |
| 851 | /// | keep | contract | — |
| 852 | /// # Errors | keep | contract | — |
| 853 | /// | keep | contract | — |
| 854 | /// No lease record matches `issue`, several do, or the matched lease has | keep | contract | — |
| 855 | /// expired; an expired lease's eviction is persisted before the error. | keep | contract | — |
| 912 | /// The claimants contending for one coordinator's claims lock, and what they | delete | duplicates shared fixture | contention_probe.rs:78 |
| 913 | /// have achieved against it. | delete | duplicates shared fixture | contention_probe.rs:78 |
| 914 | /// | delete | orphaned spacer | restates |
| 915 | /// Shared between the threads of one test so each can see the others making | delete | duplicates shared fixture | contention_probe.rs:80 |
| 916 | /// progress. The [`Contenders`](super::contention_probe::Contenders) record | delete | duplicates shared fixture | contention_probe.rs:80 |
| 917 | /// beneath it holds both halves: which claimants have had a wait for the lock | delete | duplicates shared fixture | contention_probe.rs:81 |
| 918 | /// expire, so a test can establish that contention happened rather than assume | delete | duplicates proof of contention | contention_probe.rs:82 |
| 919 | /// a schedule produced it, and how many the coordinator has decided about. A | delete | duplicates admission meaning | contention_probe.rs:110 |
| 920 | /// claimant that dies without an answer stops contributing progress — which is | delete | duplicates stall rationale | claim_coordinator.rs:853 |
| 921 | /// what it should look like to everyone waiting behind it. | delete | duplicates stall rationale | claim_coordinator.rs:853 |
| 934 | /// How many callers the coordinator has decided about, granted and refused | delete | duplicates admission meaning | contention_probe.rs:110 |
| 935 | /// alike: each entered the critical section and left it. | delete | duplicates admission meaning | contention_probe.rs:110 |
| 1130 | /// Shorter than any critical section, so a caller that meets the claims lock | delete | unsupported timing claim | history |
| 1131 | /// held is refused it. | delete | duplicates held-lock fixture | claim_coordinator.rs:1334 |
| 1134 | /// Takes the coordinator's claims lock, so every claimant that asks for it | delete | duplicates held-lock fixture | claim_coordinator.rs:1334 |
| 1135 | /// while the returned guard lives is refused it. | delete | duplicates held-lock fixture | claim_coordinator.rs:1334 |
| 1136 | /// | delete | orphaned spacer | restates |
| 1137 | /// Nothing else holds the lock when a test calls this, so the take needs no | delete | repeats fixture assertion | claim_coordinator.rs:1085 |
| 1138 | /// wait at all and an occupied lock is a defect in the test rather than | delete | repeats fixture assertion | claim_coordinator.rs:1085 |
| 1139 | /// contention to sit out. | delete | repeats fixture assertion | claim_coordinator.rs:1085 |
| 1653 | /// A coordinator for another agent over the same control plane and clock. | delete | paraphrases fixture setup | restates |
| 2257 | /// A coordinator on a fixed clock with a finite lease on issue 60 that has | keep | contract | — |
| 2258 | /// expired and an indefinite lease on issue 61 that has gone stale. | keep | contract | — |
| 2285 | // The log does not decode, so reading it fails the operation. | delete | paraphrases malformed fixture | restates |

## Part B

Old line numbers refer to `c99fc88ee`. Home references use final line numbers. Old L11 described immunity to wall-clock corrections, but `SystemClock` reads `Utc::now()` at `clock.rs:32`. The heartbeat API accepts finite leases and preserves their expiry, as documented at `claim_coordinator.rs:669`.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 1 | //! Claim coordination for multi-agent parallel work | home claim_coordinator.rs:1 |
| 2 | //! | restates |
| 5 | //! | restates |
| 6 | //! # Design | restates |
| 7 | //! | restates |
| 8 | //! - Uses exclusive file locks (`fs4` crate) for atomicity | home claim_coordinator.rs:1, lock.rs:10 |
| 9 | //! - Each issue's lease is one record under `leases/`, changed only under the l | home worktree_paths.rs:345, claim_coordinator.rs:256 |
| 10 | //! - Claim operations append their history to `claims.jsonl`, which no command  | home storage-format.md:661, storage-format.md:493 |
| 11 | //! - Monotonic time semantics for expiration (immune to NTP) | history |
| 81 | /// Finite leases use expiry instead and are never stale. | home claim_coordinator.rs:69 |
| 88 | /// Active leases are neither expired nor stale at `now`. | restates |
| 94 | /// Claim operation types for audit log | home storage-format.md:661 |
| 98 | /// Acquire a new lease | restates |
| 103 | /// Renew an existing lease | restates |
| 109 | /// Heartbeat for indefinite leases (updates last_beat only) | history |
| 114 | /// Release a lease explicitly | restates |
| 125 | /// Force evict a lease (admin operation) | home claim_coordinator.rs:806 |
| 131 | /// Recovery reclaims an indefinite lease whose heartbeat lapsed | home claim_coordinator.rs:766 |
| 139 | /// Claim operation with metadata | restates |
| 142 | /// Schema version for future compatibility | history |
| 146 | /// Timestamp of operation | restates |
| 148 | /// The operation | restates |
| 153 | /// Leases [`ClaimCoordinator::evict_lapsed`] removed, by cause. | restates |
| 156 | /// Finite leases evicted past their expiry. | home claim_coordinator.rs:766 |
| 158 | /// Indefinite leases reclaimed for a stale heartbeat. | home claim_coordinator.rs:766 |
| 162 | /// Policy limits applied when acquiring an indefinite claim lease. | restates |
| 170 | /// Build acquisition limits for one agent and for the repository overall. | restates |
| 194 | /// The issue's lease record, or `None` when it has none. | restates |
| 214 | /// Every lease record, ordered by issue. A record removed while the directory | home claim_coordinator.rs:153, claim_coordinator.rs:186 |
| 223 | /// The issues named by lease record file names, sorted, without reading any | home claim_coordinator.rs:272, claim_coordinator.rs:202 |
| 224 | /// record. Names other than a lease record's, such as an interrupted | home claim_coordinator.rs:273, worktree_paths.rs:350 |
| 225 | /// operation's stage file, are skipped. | home storage-format.md:655 |
| 238 | /// matrix can stop the operation at it. A point names the state before its step | home claim_coordinator.rs:207 |
| 243 | /// Before the rename or unlink that commits the lease record. | home claim_coordinator.rs:714 |
| 245 | /// The record is committed, before `claims.seq` advances. | home claim_coordinator.rs:336 |
| 247 | /// Before the history lines are appended. | restates |
| 249 | /// The history lines are appended: the operation is complete. | restates |
| 253 | /// Test seam for interrupting one named step of a lease operation. | home claim_coordinator.rs:206 |
| 255 | /// Interrupt the operation at one point, or let it proceed. | restates |
| 259 | /// Production injector: every point proceeds. | restates |
| 268 | /// Claim coordinator for atomic lease operations | home claim_coordinator.rs:1 |
| 280 | /// Source of "now" for lease expiry and eviction. Defaults to | home clock.rs:14 |
| 281 | /// [`SystemClock`] (the real system clock) in production; tests inject a | home clock.rs:17 |
| 282 | /// deterministic clock so TTL boundaries are exercised without real delays. | home clock.rs:18 |
| 287 | /// What a [`LeaseLock::apply`] operation does to its issue's lease. | restates |
| 290 | /// Leave the lease as it is. | restates |
| 292 | /// Store this lease: a new lease when none is current, otherwise the current | home claim_coordinator.rs:299 |
| 293 | /// lease with a new expiry or heartbeat. | home claim_coordinator.rs:300 |
| 297 | /// Remove the current lease as reclaimed for a stale heartbeat, recording | home claim_coordinator.rs:766 |
| 298 | /// the reason in the claims log. | home claim_coordinator.rs:395 |
| 302 | /// The held claims lock: the one sequence through which every lease changes. | home claim_coordinator.rs:256 |
| 303 | /// | restates |
| 314 | /// The issue's stored lease, expired or stale included. | home claim_coordinator.rs:255 |
| 319 | /// Every stored lease, expired and stale included, ordered by issue. | home claim_coordinator.rs:255, claim_coordinator.rs:153 |
| 343 | /// Change the issue's lease through `op(current, now)`. | restates |
| 344 | /// | restates |
| 429 | /// The claims-log record and resulting lease for `change` over `current`. | restates |
| 500 | /// The lease-not-found failure naming `issue`. | restates |
| 533 | /// Create a new claim coordinator | restates |
| 534 | /// | restates |
| 535 | /// # Arguments | restates |
| 536 | /// | restates |
| 537 | /// * `paths` - Worktree paths (for control plane location) | restates |
| 538 | /// * `locker` - File locker for atomic operations | restates |
| 539 | /// * `worktree_id` - Current worktree ID | restates |
| 540 | /// * `agent_id` - Current agent ID | restates |
| 558 | /// Check every [`LeasePoint`] of this coordinator's lease operations | restates |
| 559 | /// against `injector`. | restates |
| 569 | /// Put one point to the injector, naming it in the interruption it reports. | restates |
| 576 | /// Override the clock used for lease expiry and eviction (see the `clock` | home clock.rs:14 |
| 577 | /// field). Test-only: production always uses [`SystemClock`]. | home clock.rs:17 |
| 584 | /// Skip every sync for `false` (see the `durability` field). | home claim_coordinator.rs:238 |
| 595 | /// Initialize control plane directories | restates |
| 602 | /// Enter coordination, then take `claims.lock`. | restates |
| 621 | /// Take the [`LeaseLock`]. | restates |
| 622 | /// | restates |
| 636 | /// Acquire a claim and run `repository_sync` with the resulting lease under | home claim_coordinator.rs:664 |
| 637 | /// the held [`LeaseLock`], in the mandatory order coordinator → (repository | home guard_order.rs:3 |
| 638 | /// session: bootstrap → repository → events). | home guard_order.rs:4 |
| 639 | /// | restates |
| 668 | // Only an indefinite lease has limits, so only it reads other leases. | home claim_coordinator.rs:1690 |
| 750 | /// | restates |
| 751 | /// # Errors | home claim_coordinator.rs:678 |
| 752 | /// | home claim_coordinator.rs:679 |
| 753 | /// The issue has no unexpired lease, or another agent owns it. An expired | home claim_coordinator.rs:680, claim_coordinator.rs:291 |
| 754 | /// lease's eviction is persisted before the error. | home claim_coordinator.rs:291 |
| 762 | /// Put `change(current, now)` as the issue's lease when the caller owns it. | restates |
| 784 | /// Append `lines` to the claims log in one write. | home claim_coordinator.rs:338 |
| 828 | /// Advance `claims.seq` by `count` and return the first number taken. | restates |
| 860 | // `apply` evicted the listed lease as expired. | home claim_coordinator.rs:291 |
| 878 | /// | restates |
| 879 | /// # Errors | home claim_coordinator.rs:678 |
| 880 | /// | home claim_coordinator.rs:679 |
| 881 | /// The issue has no unexpired lease, or another agent owns it. An expired | home claim_coordinator.rs:680, claim_coordinator.rs:291 |
| 882 | /// lease's eviction is persisted before the error. | home claim_coordinator.rs:291 |
| 897 | /// records that `issue` names (admin operation), and return it. The issue | home claim_coordinator.rs:807, claim_coordinator.rs:273 |
| 898 | /// store is not consulted, so a lease on a deleted issue stays evictable. | home claim_coordinator.rs:273 |
| 919 | /// Acquires a claim, treating an expired lock wait as "this caller has not | home contention_probe.rs:199 |
| 920 | /// reached the critical section yet" rather than as the coordinator's answer. | home contention_probe.rs:200 |
| 921 | /// | restates |
| 922 | /// The concurrency tests below are about what the coordinator decides once | home claim_coordinator.rs:1315 |
| 923 | /// callers contend: that distinct issues are every one of them grantable, and | home claim_coordinator.rs:1315 |
| 924 | /// that a single issue is granted once. Neither is a statement about elapsed | home claim_coordinator.rs:1355 |
| 925 | /// time. A [`LockTimeout`](super::lock::LockTimeout) reports only that this | home lock.rs:35 |
| 926 | /// caller was still queued when its wait ran out — a fact about the host's | home lock.rs:37 |
| 927 | /// scheduler, not about coordination — so waiting again is what puts the | home contention_probe.rs:204 |
| 928 | /// question back to the coordinator. Load on the machine therefore changes how | home contention_probe.rs:204 |
| 929 | /// many attempts a caller makes and nothing else about the result. | home contention_probe.rs:205 |
| 930 | /// | restates |
| 931 | /// The retry ends when nothing at all is happening. `claimants` counts the | home claim_coordinator.rs:853 |
| 932 | /// callers this coordinator has answered, and any answer — a claim granted or a | home contention_probe.rs:110 |
| 933 | /// claim refused — is a critical section entered and left, so a rising count is | home contention_probe.rs:111 |
| 934 | /// proof the lock is still changing hands. That count is the progress the | home claim_coordinator.rs:851 |
| 935 | /// [`ProgressWatch`] measures: while it moves this caller waits, however long | home contention_probe.rs:49 |
| 936 | /// the machine takes about it, and a stall of | home contention_probe.rs:58 |
| 937 | /// [`CONTENTION_STALL_LIMIT`](super::contention_probe::CONTENTION_STALL_LIMIT) | home contention_probe.rs:59 |
| 938 | /// means the lock is held by something that is not going to release it, which | home claim_coordinator.rs:856 |
| 939 | /// this caller says and fails on. | home contention_probe.rs:58 |
| 940 | /// | restates |
| 941 | /// That bound measures the whole set of claimants for progress rather than | home claim_coordinator.rs:850 |
| 942 | /// racing this caller against a clock. Load slows claimants down without | home contention_probe.rs:18 |
| 943 | /// stopping them, so a stall of that length with claimants still queued is a | home contention_probe.rs:19 |
| 944 | /// stuck lock — the one shape of defect this loop could otherwise wait out | home claim_coordinator.rs:856 |
| 945 | /// forever. | home contention_probe.rs:58 |
| 987 | /// The claimants contending for one coordinator's claims lock, and what they | home contention_probe.rs:78 |
| 988 | /// have achieved against it. | home contention_probe.rs:78 |
| 989 | /// | restates |
| 990 | /// Shared between the threads of one test so each can see the others making | home contention_probe.rs:80 |
| 991 | /// progress. The [`Contenders`](super::contention_probe::Contenders) record | home contention_probe.rs:80 |
| 992 | /// beneath it holds both halves: which claimants have had a wait for the lock | home contention_probe.rs:81 |
| 993 | /// expire, so a test can establish that contention happened rather than assume | home contention_probe.rs:82 |
| 994 | /// a schedule produced it, and how many the coordinator has decided about. A | home contention_probe.rs:110 |
| 995 | /// claimant that dies without an answer stops contributing progress — which is | home claim_coordinator.rs:853 |
| 996 | /// what it should look like to everyone waiting behind it. | home claim_coordinator.rs:853 |
| 1009 | /// How many callers the coordinator has decided about, granted and refused | home contention_probe.rs:110 |
| 1010 | /// alike: each entered the critical section and left it. | home contention_probe.rs:111 |
| 1193 | /// A coordinator whose contended lock waits expire after `lock_wait`. | restates |
| 1208 | /// Shorter than any critical section, so a caller that meets the claims lock | history |
| 1209 | /// held is refused it. | home claim_coordinator.rs:1334 |
| 1212 | /// Takes the coordinator's claims lock, so every claimant that asks for it | home claim_coordinator.rs:1334 |
| 1213 | /// while the returned guard lives is refused it. | home claim_coordinator.rs:1334 |
| 1214 | /// | restates |
| 1215 | /// Nothing else holds the lock when a test calls this, so the take needs no | home claim_coordinator.rs:1085 |
| 1216 | /// wait at all and an occupied lock is a defect in the test rather than | home claim_coordinator.rs:1085 |
| 1217 | /// contention to sit out. | home claim_coordinator.rs:1085 |
| 1263 | // A different agent cannot acquire the same issue. | restates |
| 1337 | // The append-only claim log lives in the shared control plane. | home storage-format.md:637 |
| 1366 | // Increased from 5 to 20 | history |
| 1370 | // Increased from 5 to 20 | history |
| 1390 | // Synchronize start | restates |
| 1393 | // All try to claim same issue | restates |
| 1410 | // Exactly one should succeed | restates |
| 1419 | /// An expired wait is the caller's report that it never reached the | home lock.rs:37 |
| 1420 | /// coordinator, and the coordinator answers the same question once the lock | home claim_coordinator.rs:1309 |
| 1421 | /// is free. This is the condition the two tests below hold their claimants | home claim_coordinator.rs:1309, claim_coordinator.rs:1334 |
| 1422 | /// in, and the one an arbitrarily busy host produces on its own. | home contention_probe.rs:202 |
| 1462 | /// Coordination decides who gets a claim; the lock wait only decides how | home lock.rs:37 |
| 1463 | /// long a caller queues for the chance to be decided about. These two tests | home lock.rs:37 |
| 1464 | /// pin that separation by holding the claims lock until every claimant's | home claim_coordinator.rs:1334, claim_coordinator.rs:1383 |
| 1465 | /// wait for it has expired, so each one meets the condition an arbitrarily | home claim_coordinator.rs:1334, contention_probe.rs:202 |
| 1466 | /// busy host produces and no realistic timeout can rule out. Both once | history |
| 1467 | /// failed here for want of time rather than for want of coordination; | history |
| 1468 | /// whoever puts a bound back into the deciding path will see them fail | history |
| 1469 | /// again. | history |
| 1616 | /// One acquire entry of the claims log, encoded as a JSON object. | restates |
| 1736 | /// `lease` is gone from the store, and the claims log evicted it exactly once. | restates |
| 1751 | /// A coordinator for another agent over the same control plane and clock. | restates |
| 1932 | // Acquire a finite lease | restates |
| 1944 | // Wait a bit | restates |
| 1947 | // Renew the lease | restates |
| 1950 | // Expiry should be extended | restates |
| 1961 | // Acquire an indefinite lease | restates |
| 1973 | // Wait a bit | restates |
| 1976 | // Renew (heartbeat) the lease | restates |
| 1979 | // Heartbeat should be updated | restates |
| 2031 | // Agent 1 acquires lease | restates |
| 2042 | // Create admin coordinator | restates |
| 2053 | // Admin force evicts (no ownership check) | home claim_coordinator.rs:806 |
| 2059 | // Verify lease is gone | restates |
| 2062 | // Should be able to claim again | restates |
| 2121 | // Perform various operations | restates |
| 2136 | // Check audit log | restates |
| 2153 | // Default limit is 2 indefinite leases per agent | restates |
| 2154 | // First two should succeed | restates |
| 2174 | // Third should fail - exceeds per-agent limit | restates |
| 2192 | // But finite TTL should still work | restates |
| 2209 | // TTL=0 without reason should fail | restates |
| 2227 | // TTL=0 with reason should succeed | restates |
| 2244 | // Acquire indefinite lease | restates |
| 2256 | // Wait a bit | restates |
| 2259 | // Send heartbeat | restates |
| 2262 | // last_beat should be updated | restates |
| 2267 | // expires_at should remain None | restates |
| 2291 | // Check audit log contains heartbeat operation | restates |
| 2410 | // The log does not decode, so reading it fails the operation. | restates |
| 2641 | // Include property-based tests | restates |

## Edits:

Deletions use audit-start line numbers. Restorations use final line numbers.

- deleted L72
- deleted L96
- deleted L111
- deleted L117
- deleted L127
- deleted L136
- deleted L139
- deleted L141
- deleted L145
- deleted L195 (sentence only)
- deleted L204
- deleted L205
- deleted L206
- deleted L219 (sentence only)
- deleted L224
- deleted L226
- deleted L228
- deleted L230
- deleted L234
- deleted L258
- deleted L259
- deleted L260
- deleted L265
- deleted L269
- deleted L270
- deleted L274
- deleted L275
- deleted L279
- deleted L280
- deleted L318
- deleted L319
- deleted L523
- deleted L524
- deleted L593
- deleted L594
- deleted L595
- deleted L596
- deleted L706
- deleted L707
- deleted L708
- deleted L709
- deleted L710
- deleted L830
- deleted L831
- deleted L832
- deleted L833
- deleted L834
- deleted L849 (sentence only)
- deleted L850
- deleted L912
- deleted L913
- deleted L914
- deleted L915
- deleted L916
- deleted L917
- deleted L918
- deleted L919
- deleted L920
- deleted L921
- deleted L934
- deleted L935
- deleted L1130
- deleted L1131
- deleted L1134
- deleted L1135
- deleted L1136
- deleted L1137
- deleted L1138
- deleted L1139
- deleted L1653
- deleted L2285
- restored `/// # Errors` at L678
- restored `///` at L679
- restored `/// The issue has no unexpired lease, or another agent owns it.` at L680
- restored ``/// Every file under the control plane outside `locks/`, by path, with its`` at L960
- restored `/// bytes.` at L961
- restored `// Evicting the expired lease and acquiring anew log two records.` at L1535

kept: 90, deleted: 68, restored: 6

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 11 | Monotonic time semantics for expiration (immune to NTP) | It promises NTP-immune monotonic time for expiry; the working tree does not state that guarantee. | `Lease::is_expired` |

LOST: 1

## Screen items rejected by the lead

- old 11 ("Monotonic time semantics for expiration (immune to NTP)"): stale; lease expiry compares `chrono::Utc` wall-clock times (`Utc::now`), so the line misstates the code. Stays deleted.
