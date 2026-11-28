# crates/jit/src/storage/contention_probe.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Line numbers in Part A refer to the file at audit start. Home locations refer to the edited file. The original `await_refusals` paragraph now documents that both admissions and new refusals reset its stall timer. The shared timeout panic is documented at `ProgressWatch::observe`.

| Line | Text (first 80 chars) | Decision | Category or delete reason | Home |
|---:|---|---|---|---|
| 1 | //! Shared test mechanism for deciding lock-contention properties on what the | keep | orientation | |
| 2 | //! lock did. | keep | orientation | |
| 3 | //! | delete | Empty separator | restates |
| 4 | //! | delete | Empty separator | restates |
| 5 | //! | delete | Empty separator | restates |
| 6 | //! | delete | Empty separator | restates |
| 7 | //! | delete | Empty separator | restates |
| 15 | /// How long a contended lock may go without any progress at all before a test | delete | Repeats the stall condition | contention_probe.rs:40 |
| 16 | /// waiting on it reports it stuck. | delete | Repeats the panic contract | contention_probe.rs:40 |
| 17 | /// | delete | Separator for removed text | restates |
| 18 | /// Generous on purpose: progress of any kind resets the watch, so a run in whic | delete | Repeats the reset rule | contention_probe.rs:120 |
| 19 | /// the lock keeps changing hands never spends this however slowly the host | delete | Repeats the reset rule | contention_probe.rs:122 |
| 20 | /// schedules it. Where one contender waits alone there is no other progress to | keep | rationale, with preceding sentence removed | contention_probe.rs:120 |
| 21 | /// observe, and the bound then runs against whatever must release the lock | keep | rationale | |
| 22 | /// reaching its release — a run stopped for the whole limit rather than one | keep | rationale | |
| 23 | /// merely slowed. The alternative to a bound is an unbounded wait, which turns | keep | rationale, with hypothetical sentence removed | contention_probe.rs:40 |
| 24 | /// stuck lock into a continuous-integration job that runs to its execution | delete | Hypothetical consequence of an unbounded wait | contention_probe.rs:40 |
| 25 | /// ceiling instead of failing. | delete | Hypothetical consequence of an unbounded wait | contention_probe.rs:40 |
| 28 | /// Interval between observations of a subject a test is waiting on. | delete | Paraphrases the constant name | restates |
| 29 | /// | delete | Separator for removed text | restates |
| 30 | /// Short enough that the wait ends promptly once the subject moves, long enough | keep | rationale | |
| 31 | /// to leave the contenders the CPU while the waiting thread polls them. | keep | rationale | |
| 34 | /// A bound a test's wait spends only while nothing it is waiting on progresses. | keep | invariant | |
| 35 | /// | delete | Trailing separator | restates |
| 42 | /// Start watching, treating the moment of construction as progress. | keep | contract | |
| 49 | /// Record one observation and panic once the subject has been still for | delete | Repeats the panic contract | contention_probe.rs:40 |
| 50 | /// [`CONTENTION_STALL_LIMIT`]. | delete | Repeats the panic threshold | contention_probe.rs:41 |
| 51 | /// | delete | Separator for removed text | restates |
| 52 | /// `progressed` is whether this observation found the subject moved since | keep | contract | |
| 53 | /// the last one. `describe_stall` renders the failure from how long the | keep | contract | |
| 54 | /// subject has been still, and is called only when the bound is reached. | keep | contract | |
| 55 | /// | keep | contract paragraph separator | |
| 56 | /// # Panics | keep | contract heading | |
| 57 | /// | keep | contract heading separator | |
| 58 | /// Panics with `describe_stall`'s message when no observation has found | keep | contract | |
| 59 | /// progress for [`CONTENTION_STALL_LIMIT`]. | keep | contract | |
| 78 | /// The threads contending for one lock, and what they have achieved against it. | delete | Repeats the type and the record described below | contention_probe.rs:60 |
| 79 | /// | delete | Separator for removed text | restates |
| 80 | /// Shared between the threads of one test so each can see the others make | keep | invariant | |
| 81 | /// progress. A contender records a refusal when its wait for the lock expires, | keep | invariant | |
| 82 | /// which is the observable proof that it met the lock held — a test that needs | keep | rationale | |
| 83 | /// contention establishes it here rather than assuming a schedule produced it. | keep | rationale | |
| 84 | /// A contender records an admission when it gets through, so the set's progress | keep | invariant | |
| 85 | /// is legible to the contenders still queued behind it. | keep | invariant | |
| 98 | /// Record that the calling thread's wait for the lock expired. | delete | Repeats what a refusal records | contention_probe.rs:61 |
| 99 | /// | delete | Separator for removed text | restates |
| 100 | /// Returns whether this is the first refusal this contender has recorded. | keep | contract | |
| 105 | /// How many distinct contenders have had a wait for the lock expire. | keep | contract | |
| 110 | /// Record that the calling thread got through the lock, whatever the | delete | Repeats what an admission records | contention_probe.rs:64 |
| 111 | /// operation behind it then decided: the critical section was entered and | delete | Repeats the outcome distinction and overstates when the section ends | contention_probe.rs:167 |
| 112 | /// left, so the lock is changing hands. | delete | A returned guard can still hold the lock | contention_probe.rs:122 |
| 113 | /// | delete | Trailing separator | restates |
| 128 | /// How many contenders the lock let through having never refused them. | delete | Paraphrases the method name | restates |
| 129 | /// | delete | Separator for removed text | restates |
| 130 | /// A contender records its refusal before it retries, so one that reaches | keep | invariant | |
| 131 | /// the critical section without a refusal to its name never met the lock | keep | invariant | |
| 132 | /// held. While a test holds the lock, that can only mean the lock admitted | keep | rationale | |
| 133 | /// someone it had to refuse — and that contender is now past the lock, so | keep | rationale | |
| 134 | /// the refusal a waiter is waiting for from it will never arrive. This is | keep | rationale, with repeated summary removed | contention_probe.rs:104 |
| 135 | /// what tells an unreachable wait apart from a slow one. | delete | Repeats why the refusal cannot arrive | contention_probe.rs:104 |
| 140 | /// What the set has achieved so far, as one comparable observation. | delete | Paraphrases `achieved` and its tuple | restates |
| 141 | /// | delete | Separator for removed text | restates |
| 142 | /// A change in either term is progress by the set, whichever contender made | delete | Repeats the shared progress rule | contention_probe.rs:120 |
| 143 | /// it, which is what a waiter's [`ProgressWatch`] is looking for. | delete | Repeats what restarts the wait's timer | contention_probe.rs:122 |
| 148 | /// Wait until `contender_count` distinct contenders have each been refused | delete | Repeats the return condition | contention_probe.rs:115 |
| 149 | /// the lock. | delete | Repeats the return condition | contention_probe.rs:117 |
| 150 | /// | delete | Separator for removed text | restates |
| 151 | /// `contender_count` is the whole contended set, every member of which the | keep | contract | |
| 152 | /// caller expects to meet the lock held. Returns on the contenders' own | keep | contract | |
| 153 | /// recorded progress rather than on a clock: as soon as they have all been | keep | contract | |
| 154 | /// refused, however long the host took to schedule them. | keep | contract | |
| 155 | /// | keep | contract paragraph separator | |
| 156 | /// | keep | contract paragraph separator | |
| 157 | /// # Panics | keep | contract heading | |
| 158 | /// | keep | contract heading separator | |
| 159 | /// Panics at once when the lock has let a contender through without ever | keep | contract | |
| 160 | /// refusing it. | keep | contract | |
| 161 | /// | delete | Separator for removed text | restates |
| 162 | /// Panics when no further contender is refused for | delete | Incomplete stall trigger | contention_probe.rs:120 |
| 163 | /// [`CONTENTION_STALL_LIMIT`], which means the missing ones are not asking | delete | Duplicates the threshold and infers too much from a stall | contention_probe.rs:40 |
| 164 | /// for the lock — a condition that will not arrive, reported rather than | delete | Repeats the stall failure with an unsupported inference | contention_probe.rs:40 |
| 165 | /// waited out. | delete | Repeats the stall failure | contention_probe.rs:40 |
| 199 | /// Repeat `attempt` until the lock decides, treating a refused wait as "this | keep | contract | |
| 200 | /// contender has not reached the critical section yet". | keep | contract | |
| 201 | /// | keep | contract paragraph separator | |
| 202 | /// An expired wait reports only that the caller was still queued when its wait | delete | Repeats what refusal means | contention_probe.rs:162 |
| 203 | /// ran out, which is a fact about the host's scheduler rather than about the | delete | Repeats the scheduler-load rationale | contention_probe.rs:165 |
| 204 | /// lock. Asking again is what puts the question back to the lock, so load | keep | rationale, with preceding sentence removed | contention_probe.rs:162 |
| 205 | /// changes how many attempts a contender makes and nothing else about the | keep | rationale | |
| 206 | /// answer it reads. `is_refusal` is what tells an expired wait apart from an | keep | contract | |
| 207 | /// outcome the locked operation decided. | keep | contract | |
| 208 | /// | keep | contract paragraph separator | |
| 209 | /// | delete | Duplicate separator | restates |
| 210 | /// # Panics | keep | contract heading | |
| 211 | /// | keep | contract heading separator | |
| 212 | /// Panics when no contender is admitted or newly refused for | keep | contract | |
| 213 | /// [`CONTENTION_STALL_LIMIT`]: nothing is releasing the lock, and the last | keep | contract | |
| 214 | /// refusal is reported rather than retried forever. | keep | contract | |
| 293 | // Read from inside the contender so both records belong to one thread: | delete | Narrates the single-thread fixture | restates |
| 294 | // a contender refused and then let through, with no further contender | delete | Narrates the two record calls | restates |
| 295 | // refused in between. A wait counting refusals alone sees nothing move | delete | Narrates the fixture and repeats the progress rule | contention_probe.rs:121 |
| 296 | // across that interval; the term the wait actually watches must. | delete | Repeats the assertion | restates |

## Part B

Old line numbers refer to `c99fc88ee`. The table includes lines removed by earlier passes and restored in this audit.

| Old line | Text (first 80 chars) | Verdict |
|---:|---|---|
| 3 | //! | restates |
| 4 | //! A test about a lock is a test about ordering: who was admitted, who was | home contention_probe.rs:1 |
| 5 | //! refused, and in what order. Elapsed time is how such a test usually reaches | home contention_probe.rs:117 |
| 6 | //! that question, and it is the wrong thing to decide it on — a contender given | home contention_probe.rs:165 |
| 7 | //! a fixed wait fails a loaded host rather than a broken lock, and a holder tha | home contention_probe.rs:117 |
| 8 | //! sleeps a fixed span hopes the contender arrived rather than establishing it. | home contention_probe.rs:62 |
| 9 | //! | restates |
| 10 | //! This module supplies the two pieces those tests need instead. | restates |
| 11 | //! | restates |
| 12 | //! [`Contenders`] is what the threads of one test record against: each writes | home contention_probe.rs:60 |
| 13 | //! down that its wait for the lock expired and that it got through, so a test | home contention_probe.rs:61 |
| 14 | //! can establish that contention happened and every waiter can see the set | home contention_probe.rs:62 |
| 15 | //! moving. [`Contenders::await_refusals`] then waits for the contenders' own | home contention_probe.rs:116 |
| 16 | //! recorded progress rather than for a clock, and [`admitted_when_reached`] | home contention_probe.rs:117 |
| 17 | //! puts a refused contender's question back to the lock, so the answer the test | home contention_probe.rs:165 |
| 18 | //! reads is the lock's rather than the scheduler's. | home contention_probe.rs:165 |
| 19 | //! | restates |
| 20 | //! A wait that can no longer be satisfied ends there rather than in the bound | home contention_probe.rs:127 |
| 21 | //! below. A contender the lock let through without ever refusing it is past the | home contention_probe.rs:104 |
| 22 | //! lock and will never record the refusal a waiter is counting, so the waiter | home contention_probe.rs:106 |
| 23 | //! reports the lock admitting someone it had to refuse and stops, at the moment | home contention_probe.rs:127 |
| 24 | //! that becomes true. | home contention_probe.rs:127 |
| 25 | //! | restates |
| 26 | //! [`ProgressWatch`] carries the bound every one of those waits needs. It is | home contention_probe.rs:20 |
| 27 | //! spent only while its subject is entirely still: any observed progress resets | home contention_probe.rs:20 |
| 28 | //! it, so a run that keeps moving never reaches it however slowly the host runs | home contention_probe.rs:120 |
| 29 | //! it, and a run that has stopped fails with what it last saw instead of | home contention_probe.rs:35 |
| 30 | //! hanging. | home contention_probe.rs:40 |
| 38 | /// How long a contended lock may go without any progress at all before a test | home contention_probe.rs:40 |
| 39 | /// waiting on it reports it stuck. | home contention_probe.rs:40 |
| 40 | /// | restates |
| 41 | /// Generous on purpose: progress of any kind resets the watch, so a run in whic | home contention_probe.rs:120 |
| 42 | /// the lock keeps changing hands never spends this however slowly the host | home contention_probe.rs:122 |
| 43 | /// schedules it. Where one contender waits alone there is no other progress to | home contention_probe.rs:10 |
| 46 | /// merely slowed. The alternative to a bound is an unbounded wait, which turns | home contention_probe.rs:13 |
| 47 | /// stuck lock into a continuous-integration job that runs to its execution | home contention_probe.rs:40 |
| 48 | /// ceiling instead of failing. | home contention_probe.rs:40 |
| 51 | /// Interval between observations of a subject a test is waiting on. | restates |
| 52 | /// | restates |
| 58 | /// | restates |
| 59 | /// Each observation reports whether the subject moved. Movement restarts the | home contention_probe.rs:34 |
| 60 | /// bound, so the watch measures the subject going quiet rather than this | home contention_probe.rs:20 |
| 61 | /// thread's patience. | home contention_probe.rs:20 |
| 75 | /// Record one observation and panic once the subject has been still for | home contention_probe.rs:40 |
| 76 | /// [`CONTENTION_STALL_LIMIT`]. | home contention_probe.rs:41 |
| 77 | /// | restates |
| 104 | /// The threads contending for one lock, and what they have achieved against it. | restates |
| 105 | /// | restates |
| 120 | /// A record shared by the threads of one test. | home contention_probe.rs:60 |
| 125 | /// Record that the calling thread's wait for the lock expired. | home contention_probe.rs:61 |
| 126 | /// | restates |
| 137 | /// Record that the calling thread got through the lock, whatever the | home contention_probe.rs:64 |
| 138 | /// operation behind it then decided: the critical section was entered and | home contention_probe.rs:167 |
| 139 | /// left, so the lock is changing hands. | home contention_probe.rs:122 |
| 140 | /// | restates |
| 141 | /// A caller that got through without ever having been refused is counted | home contention_probe.rs:102 |
| 142 | /// separately, because it is the one thing a waiter cannot wait out — see | home contention_probe.rs:104 |
| 143 | /// [`Contenders::admitted_unrefused_count`]. | home contention_probe.rs:107 |
| 154 | /// How many contenders the lock has let through. | restates |
| 159 | /// How many contenders the lock let through having never refused them. | restates |
| 160 | /// | restates |
| 165 | /// the refusal a waiter is waiting for from it will never arrive. This is | home contention_probe.rs:106 |
| 166 | /// what tells an unreachable wait apart from a slow one. | home contention_probe.rs:104 |
| 171 | /// What the set has achieved so far, as one comparable observation. | restates |
| 172 | /// | restates |
| 173 | /// A change in either term is progress by the set, whichever contender made | home contention_probe.rs:120 |
| 174 | /// it, which is what a waiter's [`ProgressWatch`] is looking for. | home contention_probe.rs:122 |
| 179 | /// Wait until `contender_count` distinct contenders have each been refused | home contention_probe.rs:115 |
| 180 | /// the lock. | home contention_probe.rs:117 |
| 181 | /// | restates |
| 187 | /// The bound behind it is spent on the whole set going still, the same term | restore |
| 188 | /// [`admitted_when_reached`] watches: a contender newly refused and a | restore |
| 189 | /// contender the lock lets through are both the set moving, and either | restore |
| 190 | /// restarts it. | restore |
| 195 | /// refusing it. That contender is past the lock and will never record the | home contention_probe.rs:105 |
| 196 | /// refusal this wait is counting, so the target is unreachable and the | home contention_probe.rs:106 |
| 197 | /// broken exclusion is reported directly rather than waited out as a stall. | home contention_probe.rs:127 |
| 198 | /// | restates |
| 199 | /// Panics when no further contender is refused for | home contention_probe.rs:120 |
| 200 | /// [`CONTENTION_STALL_LIMIT`], which means the missing ones are not asking | home contention_probe.rs:41 |
| 201 | /// for the lock — a condition that will not arrive, reported rather than | home contention_probe.rs:40 |
| 202 | /// waited out. | home contention_probe.rs:40 |
| 239 | /// An expired wait reports only that the caller was still queued when its wait | home contention_probe.rs:162 |
| 240 | /// ran out, which is a fact about the host's scheduler rather than about the | home contention_probe.rs:165 |
| 241 | /// lock. Asking again is what puts the question back to the lock, so load | home contention_probe.rs:165 |
| 246 | /// The bound is spent on the whole set going still rather than on this | home contention_probe.rs:120 |
| 247 | /// contender's own patience: any contender newly refused, and any contender the | home contention_probe.rs:121 |
| 248 | /// lock lets through, is progress that restarts it. However many contenders | home contention_probe.rs:122 |
| 249 | /// share `contenders`, a lock still changing hands is one none of them reports | home contention_probe.rs:122 |
| 250 | /// stuck. | home contention_probe.rs:120 |
| 251 | /// | restates |
| 296 | // Far more observations than the bound allows in stalled succession; | restates |
| 297 | // each reports progress, so none of them spends it. | restates |
| 326 | // A contender that reaches the critical section having never met the | restates |
| 327 | // lock held: what a lock that has stopped excluding produces. It can | home contention_probe.rs:104 |
| 328 | // no longer contribute the refusal the wait below is counting. | home contention_probe.rs:106 |
| 334 | // The expected message is the one this condition renders. The stall | restates |
| 335 | // bound renders a different one, so reaching that message instead is | restates |
| 336 | // what "waited the bound out" would look like here. | restates |
| 343 | // Read from inside the contender so both records belong to one thread: | restates |
| 344 | // a contender refused and then let through, with no further contender | restates |
| 345 | // refused in between. A wait counting refusals alone sees nothing move | home contention_probe.rs:121 |
| 346 | // across that interval; the term the wait actually watches must. | restates |

## Edits:

Deletion lines refer to audit start. Restoration lines refer to the edited file. `git diff --check` passed, and a byte comparison verified that every non-comment line matches both the audit input and `c99fc88ee`. The file contains no protected derives, doctests, or JIT evidence IDs. Builds and tests were left to the lead.

```text
deleted L3
deleted L4
deleted L5
deleted L6
deleted L7
deleted L15
deleted L16
deleted L17
deleted L18
deleted L19
deleted L20 (preceding sentence continuation)
deleted L23 (following sentence start)
deleted L24
deleted L25
deleted L28
deleted L29
deleted L35
deleted L49
deleted L50
deleted L51
deleted L78
deleted L79
deleted L98
deleted L99
deleted L110
deleted L111
deleted L112
deleted L113
deleted L128
deleted L129
deleted L134 (following sentence start)
deleted L135
deleted L140
deleted L141
deleted L142
deleted L143
deleted L148
deleted L149
deleted L150
restored /// The bound behind it is spent on the whole set going still, the same term at L120
restored /// [`admitted_when_reached`] watches: a contender newly refused and a at L121
restored /// contender the lock lets through are both the set moving, and either at L122
restored /// restarts it. at L123
deleted L161
deleted L162
deleted L163
deleted L164
deleted L165
deleted L202
deleted L203
deleted L204 (preceding sentence continuation)
deleted L209
deleted L293
deleted L294
deleted L295
deleted L296
```

kept: 54, deleted: 48, restored: 4

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
