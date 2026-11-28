# crates/jit/src/storage/repo_lock.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

I audited all 127 incoming comment lines in repo_lock.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-storage-repo-lock/crates/jit/src/storage/repo_lock.rs`). The file has no clap or `JsonSchema` derives. The named startup reentry contract is documented at `mod.rs:199`, and the same-thread acquisition behavior is documented at `repo_lock.rs:179`.

Part A uses incoming line numbers. Homes use final line numbers relative to `crates/jit/src/storage/`. The non-comment bytes match both `HEAD` and `c99fc88ee`. `git diff --check` passed. No build or tests ran.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! The repository-wide write lock, acquired behind the bootstrap lock on every | keep | orientation | — |
| 2 | //! file-backed repository-state mutation session. | keep | orientation | — |
| 3 | //! | delete | trailing spacer | restates |
| 23 | /// Lexically normalize a lock path to a stable registry key, so the same physic | delete | overstates lexical identity | repo_lock.rs:143 |
| 24 | /// directory resolves to one entry regardless of `.`/`..` or relative spelling. | delete | overstates lexical identity | repo_lock.rs:143 |
| 37 | /// A lock file, created on first acquisition inside its existing directory. | delete | duplicate | repo_lock.rs:102 |
| 39 | /// An existing directory, locked in place. | delete | variant restatement | restates |
| 50 | /// The directory that must already exist for acquisition. | delete | duplicate | repo_lock.rs:189 |
| 68 | /// The thread inside the outermost acquisition, if any. | delete | field restatement | restates |
| 70 | /// Nesting depth of `owner`'s acquisitions; `0` exactly when `owner` is `None`. | keep | invariant | — |
| 72 | /// The cross-process file lock, held for the whole outermost acquisition. | delete | duplicate | repo_lock.rs:295 |
| 73 | /// `None` for a process-local lock (a storage backend with no files). | delete | duplicate | repo_lock.rs:164 |
| 78 | /// Whether the held file lock is on the file now at its lock path; `true` | delete | duplicate | repo_lock.rs:304 |
| 79 | /// with no file lock, which has no file to be replaced. | delete | duplicate | repo_lock.rs:304 |
| 87 | /// A reentrant, repository-wide write lock shared by every mutating path of one | delete | duplicate | repo_lock.rs:179 |
| 88 | /// storage backend. | delete | duplicate | mod.rs:193 |
| 89 | /// | delete | spacer for deleted paragraph | restates |
| 90 | /// Always held behind an [`Arc`]: cloning a storage backend must share the lock | keep | invariant | — |
| 91 | /// otherwise two clones in one thread would deadlock against each other's file | keep | invariant | — |
| 92 | /// lock. Construct with [`RepoWriteLock::for_storage_root`] (file-backed, | keep | invariant, constructor sentence trimmed | — |
| 93 | /// cross-process) or [`RepoWriteLock::in_process`] (thread-only, for backends | delete | duplicate | repo_lock.rs:99 |
| 94 | /// with no on-disk state). | delete | duplicate | repo_lock.rs:164 |
| 95 | /// Neither requires git (`@/charter/D-4`). | delete | original cited sentence restored | repo_lock.rs:3 |
| 99 | /// Lock that must be acquired before this one. File-backed repository locks | delete | duplicate | mod.rs:202 |
| 100 | /// use the bootstrap lock as their predecessor, fixing the cross-process | delete | duplicate | mod.rs:202 |
| 101 | /// order at bootstrap → repository → finer storage locks. | delete | duplicate | guard_order.rs:3 |
| 102 | /// | delete | spacer for deleted paragraph | restates |
| 103 | /// Typed readers may independently take shared index, issue, gate, or event | keep | invariant | — |
| 104 | /// locks; no reader acquires the outer mutation chain, so no cycle exists. | keep | invariant | — |
| 106 | /// Bound on the in-process wait for another thread to release, matching the | keep | invariant | — |
| 107 | /// file lock's cross-process timeout. Set exactly when `backing` is, so an | keep | invariant | — |
| 108 | /// expired in-process wait names the same lock file the cross-process wait | keep | invariant | — |
| 109 | /// would have. `None` for a process-local lock, whose single-lock exclusion | keep | invariant | — |
| 110 | /// cannot form the crossed-order in-process cycle that makes a bounded wait | keep | invariant | — |
| 111 | /// necessary. See [`RepoWriteLock::acquire`]. | keep | invariant, lookup sentence trimmed | — |
| 114 | /// Signalled when the outermost guard drops and `owner` becomes `None`. | delete | release logic restatement | restates |
| 119 | /// A file-backed lock at `<storage_root>/.repo-write.lock`, serializing | keep | contract | — |
| 120 | /// writers across processes as well as threads. | keep | contract | — |
| 121 | /// | keep | contract paragraph break | — |
| 122 | /// `timeout` bounds how long an acquisition waits for the file lock. The lock | keep | contract, argument restatement trimmed | — |
| 123 | /// file is created on first acquisition, not here; the storage root never is. | keep | contract | — |
| 128 | /// A file-backed lock acquired after `predecessor`. | delete | constructor restatement | restates |
| 129 | /// | delete | spacer for deleted paragraph | restates |
| 130 | /// The returned guard retains the predecessor guard for its whole lifetime, | delete | moved to acquisition contract | repo_lock.rs:183 |
| 131 | /// so callers cannot accidentally release the outer lock while the | delete | moved to acquisition contract | repo_lock.rs:184 |
| 132 | /// repository lock remains held. | delete | moved to acquisition contract | repo_lock.rs:185 |
| 150 | /// A lock on the existing directory at `path`, opened read-only. | keep | contract | — |
| 151 | /// | keep | rationale paragraph break | — |
| 152 | /// Used for the bootstrap lock on a data root's parent, which remains | keep | rationale | — |
| 153 | /// available even when recovery restores the absence of `.jit/`, and which | keep | rationale | — |
| 154 | /// creates nothing there. | keep | rationale | — |
| 168 | /// A [`Self::for_directory`] lock on the absolute directory `dir`, shared | keep | contract | — |
| 169 | /// process-wide by canonical path. | keep | contract | — |
| 170 | /// | keep | rationale paragraph break | — |
| 171 | /// All callers naming the same directory reuse one reentrant instance, so a | delete | duplicate | repo_lock.rs:143 |
| 172 | /// retained holder reenters it and independent backends serialize in-process | delete | duplicate | repo_lock.rs:143 |
| 173 | /// instead of contending on — and deadlocking against — the same OS lock | delete | duplicate | repo_lock.rs:146 |
| 174 | /// through separate instances. | delete | duplicate | repo_lock.rs:146 |
| 175 | /// | delete | surplus spacer | restates |
| 176 | /// `flock(2)` is per-open-file-description, so a second exclusive acquisition | keep | rationale | — |
| 177 | /// from the same process on a fresh descriptor would block forever. | keep | rationale | — |
| 194 | /// A process-local lock, serializing only the threads sharing this instance. | keep | contract | — |
| 195 | /// | delete | spacer for deleted paragraph | restates |
| 196 | /// For backends whose state lives in memory: there is no file to guard and no | delete | duplicate | repo_lock.rs:164 |
| 197 | /// other process to guard it against, but apply-style sequences must still | delete | duplicate | repo_lock.rs:164 |
| 198 | /// exclude concurrent writers within the process. | delete | duplicate | mod.rs:196 |
| 213 | /// Acquire the lock, blocking until it is free, and hold it until the returned | delete | duplicate | repo_lock.rs:189 |
| 214 | /// guard drops. | delete | duplicate | repo_lock.rs:295 |
| 215 | /// | delete | spacer for deleted paragraph | restates |
| 216 | /// Reentrant: a thread already inside an acquisition takes the lock again | keep | contract | — |
| 217 | /// without retaking the file lock, so retained session control paths can | keep | contract | — |
| 218 | /// reenter without self-deadlocking. A reentry first checks that the held | keep | contract, duplicate identity sentence trimmed | — |
| 219 | /// file lock is still on the file at the lock path. | delete | duplicate | repo_lock.rs:192 |
| 220 | /// | keep | contract paragraph break | — |
| 221 | /// A [`RepositoryStateStore`](crate::storage::RepositoryStateStore) session | delete | duplicate | mod.rs:196 |
| 222 | /// holds this chain across recovery, capture, its pre-commit check, and the | delete | duplicate | mod.rs:196 |
| 223 | /// application of its redo record. A concurrent publisher therefore observes | delete | duplicate | mod.rs:196 |
| 224 | /// the session's start or its end, never a midpoint. | delete | duplicate | mod.rs:196 |
| 225 | /// | keep | contract section break | — |
| 226 | /// # Errors | keep | contract heading | — |
| 227 | /// | keep | contract section break | — |
| 228 | /// Returns a [`RepositoryNotFoundError`] when the lock file's directory, or | keep | contract | — |
| 229 | /// the locked directory, is absent, and a [`LockTimeout`] when the configured w | keep | contract | — |
| 230 | /// held — by another thread of this process or by another process alike. | keep | contract | — |
| 231 | /// That is the caller reporting itself still queued rather than the lock | delete | duplicate | lock.rs:37 |
| 232 | /// refusing it, so callers that must tell the two apart match it with | delete | duplicate | lock.rs:37 |
| 233 | /// [`is_lock_timeout`](super::lock::is_lock_timeout) and may wait again. | delete | duplicate | lock.rs:37 |
| 234 | /// The OS lock is held on the file or directory at the lock path when | keep | contract | — |
| 235 | /// acquisition returns, or acquisition, outermost or reentrant, fails with | keep | contract | — |
| 236 | /// [`LockFileReplaced`]. | keep | contract | — |
| 262 | // Another thread of this process owns the lock: wait for it to release | delete | wait-loop restatement | restates |
| 263 | // rather than contending on the file lock, so ownership stays single. The | delete | wait-loop restatement | restates |
| 264 | // wait is bounded by the same timeout the file lock uses, so a crossed | delete | duplicate | repo_lock.rs:87 |
| 265 | // acquisition order between two in-process sessions (e.g. the embedded | delete | example of documented cycle | repo_lock.rs:91 |
| 266 | // server holding two layouts whose worktree and data-parent locks invert) | delete | example of documented cycle | repo_lock.rs:91 |
| 267 | // fails with a timeout instead of hanging on an untimed condvar. | delete | duplicate | repo_lock.rs:87 |
| 268 | // `owner_wait_timeout` and `backing` are set together, so the expired | delete | duplicate | repo_lock.rs:87 |
| 269 | // wait reports the lock file a caller queued on either side would name. | delete | duplicate | repo_lock.rs:87 |
| 300 | // Nobody owns the lock, so nobody will call `release` while we hold the | keep | rationale | — |
| 301 | // state mutex across the (possibly blocking) file-lock acquisition. | keep | rationale | — |
| 303 | // The lock never creates its directory: an absent data root is | delete | duplicate | repo_lock.rs:102 |
| 304 | // created only by initialization's publisher. | delete | duplicate | repository_state_store.rs:5 |
| 337 | /// The state mutex, recovering from a panic in a lock holder: the guard is | keep | rationale | — |
| 338 | /// released on unwind either way, and refusing to lock afterwards would wedge | keep | rationale | — |
| 339 | /// every writer in the process. | keep | rationale | — |
| 347 | /// The lock is released when the outermost guard drops, including on unwind. | keep | contract | — |
| 356 | /// Whether this guard's file lock, and each predecessor's, is on the file | keep | contract | — |
| 357 | /// now at its lock path (see [`LockGuard::is_current`]); a process-local | keep | contract | — |
| 358 | /// lock holds no file and counts as current. | keep | contract | — |
| 359 | /// | delete | spacer for deleted section | restates |
| 360 | /// # Errors | delete | heading for duplicate error text | lock.rs:230 |
| 361 | /// | delete | spacer for deleted section | restates |
| 362 | /// Fails when a lock path cannot be reopened for a reason other than | delete | duplicate | lock.rs:232 |
| 363 | /// being absent. | delete | duplicate | lock.rs:233 |
| 376 | // The predecessor guard is a field, so Rust drops it after this method | keep | rationale | — |
| 377 | // returns: repository first, bootstrap second. | keep | rationale | — |
| 429 | // Shorter than the holder's critical section, so a contender that meets | keep | rationale | — |
| 430 | // the lock held is refused it and says so, rather than queueing silently. | keep | rationale | — |
| 443 | // An expired wait says this thread was still queued, so it asks | delete | duplicate | contention_probe.rs:199 |
| 444 | // again; the entry it eventually makes is the lock's answer. | delete | duplicate | contention_probe.rs:199 |
| 459 | // The contender has met the lock held, so the entry it makes next is one | delete | duplicate | contention_probe.rs:81 |
| 460 | // the lock granted after the release below rather than one it raced. | delete | duplicate | contention_probe.rs:81 |
| 468 | /// The waiter's contention is established, not timed: it sleeps only in | keep | rationale | — |
| 469 | /// the owner wait, so the holder releases once `/proc` reports it asleep. | keep | rationale | — |
| 576 | // Two shared directory locks; the same instances are reused per path, so | delete | fixture restatement | restates |
| 577 | // two threads acquiring them in opposite order form an in-process AB-BA | delete | fixture restatement | restates |
| 578 | // cycle that an untimed owner-wait would hang on forever. | delete | assertion restatement | restates |

## Part B

This table covers every comment deletion or shortening in the final diff against `c99fc88ee`.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 3 | //! | restates |
| 4 | //! The repository lock lives next to the data it guards at | home repo_lock.rs:99 |
| 5 | //! `.jit/.repo-write.lock`. Its bootstrap predecessor locks the data root's | home repo_lock.rs:99 and mod.rs:202 |
| 6 | //! parent directory itself, so it is available when `.jit/` does not yet exist | home repo_lock.rs:127 |
| 7 | //! and leaves no file outside the data root. Neither requires git | restore → repo_lock.rs:3. File creation rationale at repo_lock.rs:127 |
| 8 | //! (`@/charter/D-4`). A | restore → repo_lock.rs:4 |
| 9 | //! [`RepositoryStateStore`](crate::storage::RepositoryStateStore) session holds | home mod.rs:196 |
| 10 | //! this chain across recovery, capture, its pre-commit check, and the | home mod.rs:196 |
| 11 | //! application of its redo record. A concurrent publisher therefore observes th | home mod.rs:196 |
| 12 | //! session's start or its end, never a midpoint. | home mod.rs:196 |
| 13 | //! | restates |
| 14 | //! # Reentrancy | restates |
| 15 | //! | restates |
| 16 | //! A retained startup session can reenter the same storage boundary. `flock(2)` | home mod.rs:199 and repo_lock.rs:146 |
| 17 | //! is per-open-file-description, so a second | home repo_lock.rs:146 |
| 18 | //! exclusive acquisition from the same process on a fresh descriptor would bloc | home repo_lock.rs:146 |
| 19 | //! forever. The lock therefore tracks its owning thread and nests: the outermos | home repo_lock.rs:146 and repo_lock.rs:179 |
| 20 | //! acquisition takes the file lock, inner ones bump a depth counter, and the fi | home repo_lock.rs:179 and repo_lock.rs:65 |
| 21 | //! lock drops when the outermost guard drops. Threads of the same process | home repo_lock.rs:295 |
| 22 | //! serialize on the in-process state before ever reaching the file lock; separa | home repo_lock.rs:87 |
| 23 | //! processes (and separate [`RepoWriteLock`] instances over one root) serialize | home repo_lock.rs:99 and repo_lock.rs:146 |
| 24 | //! the file lock itself. | home repo_lock.rs:99 |
| 25 | //! | restates |
| 26 | //! # Lock order | restates |
| 27 | //! | restates |
| 28 | //! `bootstrap` → `repo-write` → `.events.lock`. Typed readers may independently | home guard_order.rs:3 and repo_lock.rs:84 |
| 29 | //! take shared index, issue, gate, or event locks; no reader acquires the outer | home repo_lock.rs:84 |
| 30 | //! mutation chain, so no cycle exists. | home repo_lock.rs:84 |
| 45 | /// Process-wide registry of directory locks keyed by canonical path. | home repo_lock.rs:143 |
| 46 | /// | restates |
| 47 | /// Two distinct [`RepoWriteLock`] instances over one directory serialize on the | home repo_lock.rs:146 |
| 48 | /// OS lock and never nest, so a retained holder cannot reenter through a second | home repo_lock.rs:146 |
| 49 | /// instance. Sharing one reentrant instance per path lets independent storage | home repo_lock.rs:143 |
| 50 | /// backends that name the same directory — for example sessions with different | home repo_lock.rs:143 and repository_state_store.rs:1148 |
| 51 | /// data roots under one worktree, all guarding that worktree's bootstrap | home repository_state_store.rs:1148 |
| 52 | /// namespace — reenter and serialize in-process rather than deadlock. | home repo_lock.rs:143 and repo_lock.rs:179 |
| 58 | /// Lexically normalize a lock path to a stable registry key, so the same physic | restates |
| 59 | /// directory resolves to one entry regardless of `.`/`..` or relative spelling. | restates |
| 70 | /// What a file-backed [`RepoWriteLock`] holds its OS lock on. | restates |
| 73 | /// A lock file, created on first acquisition inside its existing directory. | home repo_lock.rs:102 |
| 75 | /// An existing directory, locked in place. | restates |
| 86 | /// The directory that must already exist for acquisition. | home repo_lock.rs:189 |
| 102 | /// Who currently holds the lock, how deep, and the file lock they hold. | restates |
| 105 | /// The thread inside the outermost acquisition, if any. | restates |
| 109 | /// The cross-process file lock, held for the whole outermost acquisition. | home repo_lock.rs:295 |
| 110 | /// `None` for a process-local lock (a storage backend with no files). | home repo_lock.rs:164 |
| 115 | /// Whether the held file lock is on the file now at its lock path; `true` | home repo_lock.rs:304 |
| 116 | /// with no file lock, which has no file to be replaced. | home repo_lock.rs:304 |
| 124 | /// A reentrant, repository-wide write lock shared by every mutating path of one | home mod.rs:193 and repo_lock.rs:179 |
| 125 | /// storage backend. | home mod.rs:193 |
| 126 | /// | restates |
| 129 | /// lock. Construct with [`RepoWriteLock::for_storage_root`] (file-backed, | home repo_lock.rs:80 and repo_lock.rs:99 |
| 130 | /// cross-process) or [`RepoWriteLock::in_process`] (thread-only, for backends | home repo_lock.rs:99 and repo_lock.rs:164 |
| 131 | /// with no on-disk state). | home repo_lock.rs:164 |
| 134 | /// Lock target and its acquisition timeout; `None` for a process-local lock. | home repo_lock.rs:87 |
| 136 | /// Lock that must be acquired before this one. File-backed repository locks | home mod.rs:202 |
| 137 | /// use the bootstrap lock as their predecessor, fixing the cross-process | home mod.rs:202 |
| 138 | /// order at bootstrap → repository → finer storage locks. | home guard_order.rs:3 |
| 145 | /// necessary. See [`RepoWriteLock::acquire`]. | home repo_lock.rs:92. Lookup sentence restates where the code lives |
| 148 | /// Signalled when the outermost guard drops and `owner` becomes `None`. | restates |
| 156 | /// `timeout` bounds how long an acquisition waits for the file lock. The lock | restates. Creation sentence continues at repo_lock.rs:102 |
| 162 | /// A file-backed lock acquired after `predecessor`. | restates |
| 163 | /// | restates |
| 164 | /// The returned guard retains the predecessor guard for its whole lifetime, | restore → repo_lock.rs:183 |
| 165 | /// so callers cannot accidentally release the outer lock while the | restore → repo_lock.rs:184 |
| 166 | /// repository lock remains held. | restore → repo_lock.rs:185 |
| 205 | /// All callers naming the same directory reuse one reentrant instance, so a | home repo_lock.rs:143 |
| 206 | /// retained holder reenters it and independent backends serialize in-process | home repo_lock.rs:143 and repo_lock.rs:179 |
| 207 | /// instead of contending on — and deadlocking against — the same OS lock | home repo_lock.rs:146 |
| 208 | /// through separate instances. | home repo_lock.rs:146 |
| 226 | /// | restates |
| 227 | /// For backends whose state lives in memory: there is no file to guard and no | home repo_lock.rs:164 |
| 228 | /// other process to guard it against, but apply-style sequences must still | home repo_lock.rs:164 |
| 229 | /// exclude concurrent writers within the process. | home mod.rs:196 |
| 240 | /// Path of the lock file or directory, or `None` for a process-local lock. | restates |
| 245 | /// Acquire the lock, blocking until it is free, and hold it until the returned | home repo_lock.rs:189 and repo_lock.rs:295 |
| 246 | /// guard drops. | home repo_lock.rs:295 |
| 247 | /// | restates |
| 250 | /// reenter without self-deadlocking. A reentry first checks that the held | home repo_lock.rs:181 and repo_lock.rs:192 |
| 251 | /// file lock is still on the file at the lock path. | home repo_lock.rs:192 |
| 258 | /// That is the caller reporting itself still queued rather than the lock | home lock.rs:37 |
| 259 | /// refusing it, so callers that must tell the two apart match it with | home lock.rs:37 |
| 260 | /// [`is_lock_timeout`](super::lock::is_lock_timeout) and may wait again. | home lock.rs:37 |
| 289 | // Another thread of this process owns the lock: wait for it to release | restates |
| 290 | // rather than contending on the file lock, so ownership stays single. The | restates |
| 291 | // wait is bounded by the same timeout the file lock uses, so a crossed | home repo_lock.rs:87 |
| 292 | // acquisition order between two in-process sessions (e.g. the embedded | home repo_lock.rs:91 |
| 293 | // server holding two layouts whose worktree and data-parent locks invert) | home repo_lock.rs:91 |
| 294 | // fails with a timeout instead of hanging on an untimed condvar. | home repo_lock.rs:87 |
| 295 | // `owner_wait_timeout` and `backing` are set together, so the expired | home repo_lock.rs:87 |
| 296 | // wait reports the lock file a caller queued on either side would name. | home repo_lock.rs:87 |
| 330 | // The lock never creates its directory: an absent data root is | home repo_lock.rs:102 |
| 331 | // created only by initialization's publisher. | home repository_state_store.rs:5 |
| 347 | /// Drop one nesting level, releasing the file lock at depth zero. | restates |
| 353 | state.file_guard = None; // drops the flock | restates |
| 359 | /// Wait, without a deadline, for the next release signal. | restates |
| 376 | /// RAII guard for one acquisition of a [`RepoWriteLock`]. | restates |
| 377 | /// | restates |
| 390 | /// | restates |
| 391 | /// # Errors | home lock.rs:230 |
| 392 | /// | restates |
| 393 | /// Fails when a lock path cannot be reopened for a reason other than | home lock.rs:232 |
| 394 | /// being absent. | home lock.rs:233 |
| 434 | // Fully released: a fresh instance over the same root can take it. | restates |
| 449 | // Inner release must NOT free the file lock for a separate instance. | restates |
| 476 | // An expired wait says this thread was still queued, so it asks | home contention_probe.rs:199 |
| 477 | // again; the entry it eventually makes is the lock's answer. | home contention_probe.rs:199 |
| 492 | // The contender has met the lock held, so the entry it makes next is one | home contention_probe.rs:81 |
| 493 | // the lock granted after the release below rather than one it raced. | home contention_probe.rs:81 |
| 609 | // Two shared directory locks; the same instances are reused per path, so | restates |
| 610 | // two threads acquiring them in opposite order form an in-process AB-BA | restates |
| 611 | // cycle that an untimed owner-wait would hang on forever. | restates |
| 656 | // Unwinding dropped the guard; the lock is usable again. | restates |
| 660 | /// The repository lock acquires through [`FileLocker`]'s identity check: | restates |
| 661 | /// a lock-file entry replaced before locking leaves the guard on the file | restates |
| 662 | /// now at the path. | restates |
| 691 | /// Replace `lock`'s file with a new one at the same path, keeping the old. | restates |

## Edits:

Deletion numbers refer to the incoming file. Restoration numbers refer to the final file.

```text
deleted L3
deleted L23
deleted L24
deleted L37
deleted L39
deleted L50
deleted L68
deleted L72
deleted L73
deleted L78
deleted L79
deleted L87
deleted L88
deleted L89
deleted L92 (constructor sentence only)
deleted L93
deleted L94
deleted L95
deleted L99
deleted L100
deleted L101
deleted L102
deleted L111 (lookup sentence only)
deleted L114
deleted L122 (timeout sentence only)
deleted L128
deleted L129
deleted L130
deleted L131
deleted L132
deleted L171
deleted L172
deleted L173
deleted L174
deleted L175
deleted L195
deleted L196
deleted L197
deleted L198
deleted L213
deleted L214
deleted L215
deleted L218 (identity sentence only)
deleted L219
deleted L221
deleted L222
deleted L223
deleted L224
deleted L231
deleted L232
deleted L233
deleted L262
deleted L263
deleted L264
deleted L265
deleted L266
deleted L267
deleted L268
deleted L269
deleted L303
deleted L304
deleted L359
deleted L360
deleted L361
deleted L362
deleted L363
deleted L443
deleted L444
deleted L459
deleted L460
deleted L576
deleted L577
deleted L578
restored //! Neither requires git at L3
restored //! (`@/charter/D-4`). at L4
restored     /// The returned guard retains the predecessor guard for its whole lifetime, at L183
restored     /// so callers cannot accidentally release the outer lock while the at L184
restored     /// repository lock remains held. at L185
```

Four shortened lines count as kept. The final file has 63 comment lines.

`kept: 58, deleted: 69, restored: 5`

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
