# crates/jit/src/commands/serve.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Only serve.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-serve/crates/jit/src/commands/serve.rs`) changed. `git diff --check` passed. Removing standalone comment lines from each revision showed that the remaining bytes match both the incoming file and `c99fc88ee`. The bounded-wait rationale and its citation remain byte-identical. The file has no protected schema or clap rustdoc. Builds and tests are with the lead.

The numbered rows use incoming line numbers. `+` marks a restored line and gives its final number. All home references use final line numbers. The PID-write fixture retains a sentence that mentions the storage rename constraint because the same sentence explains why the test must install the blocker after startup reads the record.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! `jit serve` — Start the JIT API and web UI server as a background daemon pro | keep | orientation | — |
| 2 | //! Manages a `jit-server` process per repository through its data-root PID | keep | orientation | — |
| 3 | //! record for lifecycle tracking and collision detection. | keep | orientation | — |
| 4 | //! Auto-selects an available port in the range 3000–3099 when the preferred | delete | stale range | serve.rs:132 |
| 5 | //! port is already bound. | delete | stale range | serve.rs:132 |
| 22 | /// Runtime state persisted at [`VirtualPath::SERVER_PID`]. | delete | shared location | repository_state/path.rs:256 |
| 37 | /// The effective log file path (resolved default or user-supplied). | delete | default log path | serve.rs:367 |
| 40 | /// A live server was already running — caller should print its info. | delete | running outcome | serve.rs:397 |
| 46 | /// Selected repository roots used to resolve the data directory and PID record. | delete | layout role | repository_state/path.rs:562 |
| 48 | /// Preferred starting port (auto-selects if unavailable). | delete | port selection | serve.rs:130 |
| 50 | /// Explicit web UI directory; `None` auto-detects with [`find_web_dir`]. | keep | contract | — |
| 52 | /// Override the server binary path (testing only; normally resolved by | keep | contract | — |
| 53 | /// [`find_server_binary`] automatically). | keep | contract | — |
| 57 | /// What a foreground server is about to serve, handed to the caller once the | delete | callback timing | serve.rs:515 |
| 58 | /// port is bound and the binary and web dir are resolved, before the child is | delete | callback timing | serve.rs:515 |
| 59 | /// spawned. | delete | callback timing | serve.rs:515 |
| 63 | /// The web UI directory the child serves, or `None` for embedded assets. | keep | contract | — |
| 69 | /// A live server was already running; nothing was spawned. | delete | foreground outcome | serve.rs:516 |
| 77 | /// The foreground server exited with a failure status. | keep | contract | — |
| 101 | /// No server was running (no PID file or stale PID). | keep | contract | — |
| 106 | /// Resolve the PID record through the selected repository layout. | delete | restatement | restates |
| 111 | /// Reads and deserialises the PID file, returning `None` if it does not exist. | keep | contract | — |
| 122 | /// Publishes the PID file in the data root, durable once this returns. | delete | durability | storage/atomic_write.rs:107 |
| 129 | /// Removes the PID file, ignoring "not found" errors. | keep | contract | — |
| 140 | /// Selects an available TCP port and returns it as an owned, already-bound | keep | contract | — |
| 141 | /// listener on `0.0.0.0` (all interfaces — the address the server serves on). | keep | contract | — |
| 142 | /// | keep | contract | — |
| 143 | /// When `start` is `0`, binds directly to an OS-assigned ephemeral port — | keep | contract | — |
| 144 | /// there is no preferred port to range-walk from, so any free port will do. | keep | contract | — |
| 145 | /// Otherwise probes `start..=start+99` in order and returns the first port | keep | contract | — |
| 146 | /// that binds. | keep | contract | — |
| 147 | /// | delete | unused separator | restates |
| 148 | /// The returned listener is already bound, so nothing else can claim the | delete | socket lifetime | serve.rs:158 |
| 149 | /// port between selection and use. The caller must hand this exact socket to | delete | socket lifetime | serve.rs:158 |
| 150 | /// the server child rather than closing it and letting the child re-bind: | delete | socket handoff | serve.rs:148 |
| 151 | /// [`spawn_with_listener`] does so via file-descriptor inheritance, which is | delete | socket handoff | serve.rs:148 |
| 152 | /// what closes the probe-then-bind race across the process boundary. Read the | delete | socket lifetime | serve.rs:158 |
| 153 | /// chosen port with `listener.local_addr()?.port()`. | delete | restatement | restates |
| 168 | /// Configures `cmd` so the spawned `jit-server` child inherits `listener` as | keep | contract | — |
| 169 | /// its serving socket instead of binding a port itself. | keep | contract | — |
| 170 | /// | keep | rationale | — |
| 171 | /// Establishes the complete listenfd environment contract for the child: | delete | socket handoff | serve.rs:148 |
| 172 | /// clears close-on-exec on the listener's descriptor so it survives the | delete | close-on-exec | serve.rs:166 |
| 173 | /// child's `execve`, publishes `LISTEN_FDS=1` and `LISTEN_FDS_FIRST_FD=<fd>` | delete | descriptor wiring | restates |
| 174 | /// so `jit-server` adopts that exact descriptor, and removes any `LISTEN_PID` | delete | PID override | restates |
| 175 | /// the parent's own process environment carries. `Command` inherits the | delete | PID handling | serve.rs:151 |
| 176 | /// parent's environment by default, so a `LISTEN_PID` left over from e.g. a | delete | PID handling | serve.rs:151 |
| 177 | /// socket-activation manager or a stale exported shell variable would | delete | PID handling | serve.rs:151 |
| 178 | /// otherwise reach the child unchanged. The listenfd protocol treats an | keep (trimmed) | rationale | — |
| 179 | /// *absent* `LISTEN_PID` as "addressed to this process" (what we want, since | keep | rationale | — |
| 180 | /// the child's PID is unknown before the spawn) but treats a *present*, | keep | rationale | — |
| 181 | /// mismatched `LISTEN_PID` as a rejection — `jit-server`'s `resolve_listener` | keep | rationale | — |
| 182 | /// then silently falls back to binding a fresh port, exactly the re-bind | keep | rationale | — |
| 183 | /// this handoff exists to prevent. `LISTEN_FDS` and `LISTEN_FDS_FIRST_FD` are | keep (trimmed) | rationale | — |
| 184 | /// the only other variables the listenfd protocol reads; both are set above, | delete | environment wiring | restates |
| 185 | /// so no other `LISTEN_*` name needs scrubbing. | delete | environment wiring | restates |
| 186 | /// | keep | contract | — |
| 187 | /// The caller must keep `listener` alive until after the child is spawned; | keep | contract | — |
| 188 | /// the child receives its own dup of the socket at fork time, so the port is | keep | contract | — |
| 189 | /// never unbound. See [`spawn_with_listener`], which sequences this correctly. | keep (trimmed) | contract | — |
| +166 | // Empty flags = FD_CLOEXEC cleared, so the descriptor is inherited across | keep | rationale | — |
| +167 | // the child's execve rather than closed by it. | keep | rationale | — |
| 203 | /// Spawns `cmd` as the `jit-server` child, handing it `listener` as its | delete | socket handoff | serve.rs:148 |
| 204 | /// pre-bound serving socket, and returns the running child. | delete | socket handoff | serve.rs:148 |
| 205 | /// | delete | unused separator | restates |
| 206 | /// The child inherits the exact socket via [`inherit_listener`] — it | delete | socket handoff | serve.rs:148 |
| 207 | /// performs no bind of its own, so the port `find_available_port` probed is | delete | socket handoff | serve.rs:148 |
| 208 | /// held continuously across the process boundary and cannot be stolen in a | delete | socket lifetime | serve.rs:158 |
| 209 | /// probe-then-bind window. The parent's handle is dropped only after the | delete | socket lifetime | serve.rs:158 |
| 210 | /// fork, once the child holds its own dup. | delete | socket lifetime | serve.rs:158 |
| 211 | /// | delete | unused separator | restates |
| 212 | /// # Errors | keep | contract | — |
| 213 | /// Returns an error if the descriptor cannot be made inheritable or the child | keep | contract | — |
| 214 | /// process fails to spawn. | keep | contract | — |
| +190 | /// Search order: | keep | contract | — |
| +191 | /// 1. Sibling of the current executable (covers `cargo install` and release bui | keep | rationale | — |
| +192 | /// 2. `which jit-server` (covers PATH-based installs) | keep | rationale | — |
| 235 | // Generic NotFoundError: a missing executable has no dedicated domain type. | delete | error owner | errors.rs:142 |
| 236 | // Still downcastable -> exit 3; message preserved verbatim. | delete | exit mapping and message | errors.rs:146 |
| 246 | /// Ceiling on each of connecting, sending, and reading within one liveness | keep | contract | — |
| 247 | /// probe, so a probe against a socket nobody is serving answers rather than | keep | contract | — |
| 248 | /// blocking on a read. | keep | contract | — |
| 253 | /// Time a starting server is given to answer beyond the longest wait its own | keep | contract | — |
| 254 | /// bootstrap recovery can spend on the repository lock. | keep | contract | — |
| 255 | /// | keep | rationale | — |
| 256 | /// Generous against the work it covers, which is a process that already holds | keep | rationale | — |
| 257 | /// the lock reading a repository and binding nothing (the socket it serves on | keep | rationale | — |
| 258 | /// is bound before it is spawned). | keep | rationale | — |
| 261 | /// Longest [`start_server`] follows a spawned server that has neither answered | keep | contract | — |
| 262 | /// on its port nor exited. | keep | contract | — |
| 263 | /// | keep | rationale | — |
| 264 | /// Derived from the repository's own configuration rather than fixed: the | delete | lock allowance | serve.rs:218 |
| 265 | /// slowest step a starting server takes is its bootstrap recovery, which gives | delete | lock allowance | serve.rs:218 |
| 266 | /// up on the repository lock at the configured storage-lock timeout | delete | lock timeout | storage/lock.rs:74 |
| 267 | /// (`JIT_LOCK_TIMEOUT`, or | delete | lock timeout | storage/lock.rs:74 |
| 268 | /// [`LOCK_TIMEOUT_SECS`](crate::runtime_defaults::LOCK_TIMEOUT_SECS)) and then | delete | lock timeout | storage/lock.rs:74 |
| 269 | /// either serves or exits. The bound is that timeout plus | delete | lock allowance | serve.rs:218 |
| 270 | /// [`STARTUP_SERVE_ALLOWANCE`], so a repository that raises the timeout raises | delete | lock allowance | serve.rs:218 |
| 271 | /// what a start will follow, and a server waiting out a lock its repository | delete | lock allowance | serve.rs:218 |
| 272 | /// entitles it to wait for is never terminated mid-recovery. | delete | lock allowance | serve.rs:218 |
| 273 | /// | delete | unused separator | restates |
| 274 | /// Reaching the bound means the child is running and unreachable, which | delete | startup failure and cleanup | serve.rs:402 |
| 275 | /// [`start_server`] reports as a startup failure after terminating the child. | delete | startup failure and cleanup | serve.rs:402 |
| 276 | /// The alternative to a bound is an unbounded wait, the failure mode | keep | rationale | — |
| 277 | /// `@/issue/f3f7de97/requirement/REQ-08` closed after one held four | keep | evidence | — |
| 278 | /// continuous-integration jobs to their execution ceiling. | keep | rationale | — |
| 288 | /// Answers whether a `jit-server` is serving on `port` of the loopback | keep | contract | — |
| 289 | /// interface. | keep | contract | — |
| 290 | /// | keep | rationale | — |
| 291 | /// A completed HTTP exchange is what decides it. The parent binds the listening | keep (trimmed) | rationale | — |
| 292 | /// socket and hands it to the child ([`spawn_with_listener`]), so the kernel | keep | rationale | — |
| 293 | /// accepts a connection into the listen backlog throughout the child's startup: | keep | rationale | — |
| 294 | /// a successful connect reports that the socket exists, which was already true | keep | rationale | — |
| 295 | /// before the child was spawned. A status line comes back from the serving | keep | rationale | — |
| 296 | /// process alone. | keep | rationale | — |
| 297 | /// | delete | unused separator | restates |
| 298 | /// Every step is bounded by [`PROBE_TIMEOUT`], so one observation of a server | delete | per-step timeout | serve.rs:211 |
| 299 | /// that is still starting costs at most that and then answers. | delete | per-step timeout | serve.rs:211 |
| 314 | /// The monotonic time a [`StartupWatch`] reads and waits on. | delete | restatement | restates |
| 315 | /// | delete | unused separator | restates |
| 316 | /// A seam of its own rather than [`crate::storage::clock::Clock`], which | keep | rationale | — |
| 317 | /// answers a calendar date and cannot wait: the watch measures elapsed time and | keep | rationale | — |
| 318 | /// pauses between observations, so a test that drives both expires the bound | keep | rationale | — |
| 319 | /// with no real time passing. | keep | rationale | — |
| 338 | /// How [`start_server`] observes a server it has spawned. | delete | restatement | restates |
| 339 | /// | delete | unused separator | restates |
| 340 | /// The whole schedule arrives from the caller — what serving means, how often | delete | restatement | restates |
| 341 | /// that is observed, how long the observation runs, and the clock that time is | delete | restatement | restates |
| 342 | /// read on — so a test supplies the observation that decides its case and | delete | controllable clock | serve.rs:264 |
| 343 | /// orders its events by what it saw. | delete | fixture-controlled ordering | serve.rs:1134 |
| 344 | /// [`StartupWatch::for_live_server`] is the schedule a live `jit serve` runs. | delete | restatement | restates |
| 346 | /// Answers whether the server is serving on the port it was handed. | keep | contract | — |
| 349 | /// Longest the watch runs while the child neither serves nor exits. | delete | watch outcomes | serve.rs:320 |
| 351 | /// Time the bound is measured on and the interval is waited on. | delete | restatement | restates |
| 356 | /// The schedule a live `jit serve` runs: [`is_serving_on_port`] every | delete | restatement | restates |
| 357 | /// [`STARTUP_POLL_INTERVAL`], bounded at [`startup_bound`] on | delete | restatement | restates |
| 358 | /// [`SystemWatchClock`]. | delete | restatement | restates |
| 361 | // A value with a stable address, so the watch borrows the production | keep | rationale | — |
| 362 | // observation for the whole program. | keep | rationale | — |
| 375 | /// The server answered on its port. | delete | restatement | restates |
| 377 | /// The child exited before it answered. | delete | exit priority | serve.rs:323 |
| 379 | /// The bound expired with the child running and its port unanswered. | delete | watch outcomes | serve.rs:320 |
| 387 | /// Follows `child` until it serves on `port`, exits, or `watch` runs out, and | keep | contract | — |
| 388 | /// returns on the first of the three. | keep | contract | — |
| 389 | /// | keep | contract | — |
| 390 | /// Each round asks the two questions whose answers end the startup, so a caller | delete | fixed-delay comparison | history |
| 391 | /// reports what the child did rather than what it had yet to do at a fixed | delete | fixed-delay comparison | history |
| 392 | /// moment. Exit is read first on every round and once more at the bound, so a | keep (trimmed) | contract | — |
| 393 | /// child that dies is reported as a child that died whenever it dies, including | keep | contract | — |
| 394 | /// during the observation that reached the bound. | keep | contract | — |
| 395 | /// | keep | contract | — |
| 396 | /// # Errors | keep | contract | — |
| 397 | /// Returns an error when the child's exit state cannot be read. | keep | contract | — |
| 405 | // Asked again after the answer, because answering and exiting are | keep | rationale | — |
| 406 | // not exclusive: a child can serve the probe and die before the | keep | rationale | — |
| 407 | // read completes. Publishing on the probe alone would record a PID | keep | rationale | — |
| 408 | // for a process that is already gone, which is the stale record | keep | rationale | — |
| 409 | // this whole path exists to prevent. | keep | rationale | — |
| 424 | /// Terminates `child` and reaps it, so a server this process gave up on leaves | keep | rationale | — |
| 425 | /// no survivor nothing is tracking. | keep | rationale | — |
| 436 | /// Log file path. Defaults to [`VirtualPath::SERVER_LOG`]. | keep (trimmed) | contract | — |
| 438 | /// Directory containing built web UI static files. | delete | restatement | restates |
| +375 | // target/{profile}/jit -> exe.parent() = target/{profile}/ | keep | rationale | — |
| +376 | // go up two more: target/ -> repo root | keep | rationale | — |
| 465 | /// Checks for a running server; if alive returns `AlreadyRunning`, otherwise | keep | contract | — |
| 466 | /// starts a new daemonized `jit-server` process, follows it until it serves, | keep | contract | — |
| 467 | /// and returns `Started`. | keep | contract | — |
| 468 | /// | keep | contract | — |
| 469 | /// `watch` supplies what serving means and how long the start is followed; | delete | restatement | restates |
| 470 | /// [`StartupWatch::for_live_server`] is what the CLI passes. The start ends on | delete | restatement | restates |
| 471 | /// the first thing the child does — answering on its port, or exiting — so the | delete | watch outcomes | serve.rs:320 |
| 472 | /// outcome reports the child's own state rather than its state at one chosen | delete | fixed-delay comparison | history |
| 473 | /// moment. | delete | fixed-delay comparison | history |
| 474 | /// | delete | unused separator | restates |
| 475 | /// # Errors | keep | contract | — |
| 476 | /// Returns an error when the port cannot be bound, the server binary cannot be | keep | contract | — |
| 477 | /// found or spawned, the child exits during startup, `watch`'s bound expires | keep | contract | — |
| 478 | /// with the child running and its port unanswered, or the PID file cannot be | keep | contract | — |
| 479 | /// written. The child is terminated on the last two, and the PID file is | keep | contract | — |
| 480 | /// written only once the server has answered, so no record names a process that | keep | contract | — |
| 481 | /// is not serving. | keep | contract | — |
| 539 | // Detach from parent's process group so the child survives terminal closure. | keep | rationale | — |
| 576 | // PID file write failed but the child is already detached and running. | delete | PID write failure | serve.rs:405 |
| 577 | // Kill it now so we do not leave an orphaned, untrackable process. | delete | kill and reap | serve.rs:355 |
| 591 | /// `on_bound` runs once the port is bound and the binary and web dir are | keep | contract | — |
| 592 | /// resolved; the child is then spawned and awaited. A live server recorded in | keep | contract | — |
| 593 | /// the PID file short-circuits to [`ForegroundOutcome::AlreadyRunning`]. | keep | contract | — |
| 594 | /// | keep | contract | — |
| 595 | /// # Errors | keep | contract | — |
| 596 | /// Returns an error if the PID file is unreadable, no port or server binary is | keep | contract | — |
| 597 | /// available, the child cannot be spawned, or waiting on it fails. | keep | contract | — |
| 645 | /// Sends `SIGTERM` to the server process and removes the PID file. | keep | contract | — |
| 683 | /// Returns `Some(ServerPidFile)` when a live server is found, `None` when | keep | contract | — |
| 684 | /// no server is running or the PID file is stale (stale files are cleaned up). | keep | contract | — |
| 811 | /// Spawns a short-lived child process and returns its PID after it exits. | delete | restatement | restates |
| 812 | /// The returned PID is guaranteed to be a valid positive i32 but dead. | keep | contract | — |
| 825 | // start=0 requests an OS-assigned port with no fixed range to walk, | delete | ephemeral port | serve.rs:130 |
| 826 | // so this test never contends with a sibling over shared port | delete | parallel isolation | serve.rs:1027 |
| 827 | // numbers under parallel execution. | delete | parallel isolation | serve.rs:1027 |
| 838 | // Starting from a | keep | rationale | — |
| 839 | // freshly OS-assigned port (rather than a fixed low range like | keep | rationale | — |
| 840 | // 3000-3099) means this test never shares a hardcoded range with a | keep | rationale | — |
| 841 | // sibling test running concurrently. | keep | rationale | — |
| 892 | // The command carries it explicitly, so the test never changes the | keep | rationale | — |
| 893 | // process environment other tests' children inherit. | keep | rationale | — |
| 901 | // `Command::get_envs` reports explicit overrides only: a `None` | keep | rationale | — |
| 902 | // value means an explicit `env_remove`, which unconditionally wins | keep | rationale | — |
| 903 | // over whatever the parent process's real environment carries at | keep | rationale | — |
| 904 | // spawn time, regardless of an inherited LISTEN_PID. | keep | rationale | — |
| 1079 | /// A readiness observation that never reports the server serving, so the | delete | restatement | restates |
| 1080 | /// only outcomes left to a case using it are the child's exit and the bound. | delete | watch outcomes | serve.rs:320 |
| 1085 | /// Blocks until `pid` has left the running states, so a caller that | delete | restatement | restates |
| 1086 | /// returns afterwards knows the process is gone rather than merely likely | delete | restatement | restates |
| 1087 | /// to be. | delete | restatement | restates |
| 1088 | /// | delete | unused separator | restates |
| 1089 | /// An exited child this process has not reaped is a zombie, so it still | keep | rationale | — |
| 1090 | /// answers a liveness signal and cannot be detected by signalling it. Its | keep | rationale | — |
| 1091 | /// state letter can be read instead: `Z` is exactly "ran to completion, | keep | rationale | — |
| 1092 | /// not yet reaped", which is the condition worth waiting for here. | keep | rationale | — |
| 1096 | return; // reaped or never visible: gone either way | keep | rationale | — |
| 1098 | // The state letter follows the parenthesised command name, which | keep | rationale | — |
| 1099 | // may itself contain spaces. | keep | rationale | — |
| 1113 | /// Port 0 leaves the choice to the kernel: no case here cares which port is | keep | rationale | — |
| 1114 | /// chosen, and it means no case shares a fixed range with a sibling running | keep | rationale | — |
| 1115 | /// in parallel. | keep | rationale | — |
| 1126 | /// The bound belongs to the case: one that ends on the child's exit or on a | delete | restatement | restates |
| 1127 | /// readiness answer never reaches it, and one about the bound itself states | delete | watch outcomes | serve.rs:320 |
| 1128 | /// its own. | delete | restatement | restates |
| 1138 | /// Opens the write end of `fifo` without blocking, answering `None` while no | keep | contract | — |
| 1139 | /// reader holds it open. | keep | contract | — |
| 1216 | /// The ordering is established rather than timed. The fake server blocks | delete | FIFO ordering | serve.rs:1134 |
| 1217 | /// reading a FIFO, and the readiness observation the watch makes on every | delete | FIFO ordering | serve.rs:1134 |
| 1218 | /// round is what opens the write end and releases that read, so the child's | delete | FIFO ordering | serve.rs:1134 |
| 1219 | /// exit strictly follows at least one observation of it running — later than | delete | FIFO ordering | serve.rs:1134 |
| 1220 | /// a pause of any fixed length would have concluded the server was up. A | delete | fixed-delay comparison | history |
| 1221 | /// slow host adds observations before the release and changes nothing about | delete | nonblocking FIFO | serve.rs:1049 |
| 1222 | /// the outcome. | delete | FIFO ordering | serve.rs:1134 |
| +1134 | // `cat` returns once the write end below closes; the script then exits | keep | rationale | — |
| +1135 | // non-zero, the way a server failing after its first moments does. | keep | rationale | — |
| 1234 | // An open before the child reaches its read finds no reader and answers | delete | nonblocking FIFO | serve.rs:1049 |
| 1235 | // `None`, so the next observation asks again. | delete | nonblocking FIFO | serve.rs:1049 |
| 1262 | /// Answering and exiting are not exclusive, so a start that concluded on | delete | exit-after-answer race | serve.rs:336 |
| 1263 | /// the probe alone would publish a PID for a process already gone. The | keep (trimmed) | rationale | — |
| 1264 | /// probe here returns only once the child has reached its post-run state, | keep | rationale | — |
| 1265 | /// so the answer it gives is true and stale together — the interleaving | keep | rationale | — |
| 1266 | /// that is otherwise a race, made the only one this case can take. | keep | rationale | — |
| 1273 | // `exec` keeps the announced PID: the shell is replaced, so the process | keep | rationale | — |
| 1274 | // that exits is the one whose id was written. | keep | rationale | — |
| 1313 | /// A [`WatchClock`] on which time passes only by waiting: each wait moves | keep | contract | — |
| 1314 | /// "now" forward by exactly what was asked and returns at once. | keep | contract | — |
| 1337 | /// Nothing here is timed. The child sleeps rather than serving or exiting, | keep (trimmed) | rationale | — |
| 1338 | /// the first observation reads the child's PID announcement from a FIFO, | keep | rationale | — |
| 1339 | /// and the watch runs on a [`SteppedWatchClock`] whose one wait between | keep | rationale | — |
| 1340 | /// rounds spans the whole bound. The bound is therefore reached after one | keep (trimmed) | rationale | — |
| 1341 | /// observation of the announced child, with no real time elapsing. | delete | FIFO observation order | serve.rs:1240 |
| 1349 | // The first observation blocks reading the announcement, so the watch | delete | FIFO observation order | serve.rs:1240 |
| 1350 | // reaches its bound only after the child has named itself. | delete | FIFO observation order | serve.rs:1240 |
| 1409 | // A readiness answer of "serving" is what ends this start. A bound the | delete | readiness contract | serve.rs:397 |
| 1410 | // start never reaches is the point: were readiness ignored, the outcome | delete | hypothetical regression | history |
| 1411 | // would be the bounded failure the sibling case asserts rather than a | delete | hypothetical regression | history |
| 1412 | // slower success. | delete | hypothetical regression | history |
| 1418 | // Read the record and stop the server before asserting, so a failing | keep | rationale | — |
| 1419 | // assertion leaves nothing running. | keep | rationale | — |
| 1464 | // Readiness answers "serving" once the child has announced its PID, so | keep | rationale | — |
| 1465 | // the start reaches the PID write with the child established and the | keep | rationale | — |
| 1466 | // announcement already readable — no interval separates the two. It | keep | rationale | — |
| 1467 | // first puts a non-empty directory in the record's place, which the | keep | rationale | — |
| 1468 | // publication's rename cannot replace; before the spawn, `start_server` | keep | rationale | — |
| 1469 | // reads the record, so the blocker cannot exist any earlier. | keep | rationale | — |
| 1502 | // The kill is followed by a reap inside `start_server`, so the process | delete | kill and reap | serve.rs:355 |
| 1503 | // is already gone by the time it returns. | delete | kill and reap | serve.rs:355 |

## Part B

Old line numbers refer to `c99fc88ee`. The table includes incoming deletions that were restored during this audit.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | //! | restates |
| 5 | //! Auto-selects an available port in the range 3000–3099 when the preferred | home serve.rs:132 |
| 6 | //! port is already bound. | home serve.rs:132 |
| 22 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 23 | // Types | restates |
| 24 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 26 | /// Runtime state persisted at [`VirtualPath::SERVER_PID`]. | home repository_state/path.rs:256 |
| 29 | /// OS process ID of the running `jit-server` process. | restates |
| 31 | /// TCP port the server is listening on. | restates |
| 33 | /// When the server was started (UTC). | restates |
| 35 | /// Absolute path to the `.jit` data directory being served. | home repository_state/path.rs:488 |
| 37 | /// Absolute path to the log file where server output is written. | home docs/reference/cli-commands.md:2473 |
| 41 | /// Outcome of a `jit serve` (start) invocation. | restates |
| 44 | /// Server was successfully started as a background daemon. | home serve.rs:397 |
| 48 | /// The effective log file path (resolved default or user-supplied). | home serve.rs:367 |
| 51 | /// A live server was already running — caller should print its info. | home serve.rs:397 |
| 55 | /// Inputs to [`run_foreground`]. | restates |
| 58 | /// Selected repository roots used to resolve the data directory and PID record. | home repository_state/path.rs:562 |
| 60 | /// Preferred starting port (auto-selects if unavailable). | home serve.rs:132 |
| 69 | /// What a foreground server is about to serve, handed to the caller once the | home serve.rs:515 |
| 70 | /// port is bound and the binary and web dir are resolved, before the child is | home serve.rs:515 |
| 71 | /// spawned. | home serve.rs:515 |
| 79 | /// Outcome of `jit serve --fg`. | restates |
| 82 | /// A live server was already running; nothing was spawned. | home serve.rs:515 |
| 84 | /// The foreground server ran and exited. | restates |
| 99 | /// A stop, status or daemon-start failure, naming the action in its message. | restates |
| 113 | /// Outcome of `jit serve --stop`. | restates |
| 116 | /// Server was killed successfully. | home serve.rs:569 |
| 122 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 123 | // PID file helpers | restates |
| 124 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 126 | /// Resolve the PID record through the selected repository layout. | restates |
| 142 | /// Publishes the PID file in the data root, durable once this returns. | home storage/atomic_write.rs:107 |
| 159 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 160 | // Port selection | restates |
| 161 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 170 | /// | restates |
| 171 | /// The returned listener is already bound, so nothing else can claim the | home serve.rs:158 |
| 172 | /// port between selection and use. The caller must hand this exact socket to | home serve.rs:158 |
| 173 | /// the server child rather than closing it and letting the child re-bind: | home serve.rs:148 |
| 174 | /// [`spawn_with_listener`] does so via file-descriptor inheritance, which is | home serve.rs:148 |
| 175 | /// what closes the probe-then-bind race across the process boundary. Read the | home serve.rs:158 |
| 176 | /// chosen port with `listener.local_addr()?.port()`. | restates |
| 194 | /// Establishes the complete listenfd environment contract for the child: | home serve.rs:148 |
| 195 | /// clears close-on-exec on the listener's descriptor so it survives the | home serve.rs:166 |
| 196 | /// child's `execve`, publishes `LISTEN_FDS=1` and `LISTEN_FDS_FIRST_FD=<fd>` | home serve.rs:166 |
| 197 | /// so `jit-server` adopts that exact descriptor, and removes any `LISTEN_PID` | restates |
| 198 | /// the parent's own process environment carries. `Command` inherits the | home serve.rs:151 |
| 199 | /// parent's environment by default, so a `LISTEN_PID` left over from e.g. a | home serve.rs:151 |
| 200 | /// socket-activation manager or a stale exported shell variable would | home serve.rs:151 |
| 201 | /// otherwise reach the child unchanged. The listenfd protocol treats an | home serve.rs:151 |
| 206 | /// this handoff exists to prevent. `LISTEN_FDS` and `LISTEN_FDS_FIRST_FD` are | restates |
| 207 | /// the only other variables the listenfd protocol reads; both are set above, | restates |
| 208 | /// so no other `LISTEN_*` name needs scrubbing. | restates |
| 212 | /// never unbound. See [`spawn_with_listener`], which sequences this correctly. | restates |
| 218 | // Empty flags = FD_CLOEXEC cleared, so the descriptor is inherited across | restore |
| 219 | // the child's execve rather than closed by it. | restore |
| 224 | // See doc comment: an inherited LISTEN_PID would otherwise pass | home serve.rs:151 |
| 225 | // through to the child and cause listenfd to reject our LISTEN_FDS, | home serve.rs:151 |
| 226 | // forcing a re-bind. | home serve.rs:151 |
| 231 | /// Spawns `cmd` as the `jit-server` child, handing it `listener` as its | home serve.rs:148 |
| 232 | /// pre-bound serving socket, and returns the running child. | home serve.rs:148 |
| 233 | /// | restates |
| 234 | /// The child inherits the exact socket via [`inherit_listener`] — it | home serve.rs:148 |
| 235 | /// performs no bind of its own, so the port `find_available_port` probed is | home serve.rs:148 |
| 236 | /// held continuously across the process boundary and cannot be stolen in a | home serve.rs:158 |
| 237 | /// probe-then-bind window. The parent's handle is dropped only after the | home serve.rs:158 |
| 238 | /// fork, once the child holds its own dup. | home serve.rs:158 |
| 239 | /// | restates |
| 249 | // The child now holds its own dup from the fork; release ours. | home serve.rs:158 |
| 254 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 255 | // Server binary discovery | restates |
| 256 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 258 | /// Finds the `jit-server` binary. | restates |
| 259 | /// | restates |
| 260 | /// Search order: | restore |
| 261 | /// 1. Sibling of the current executable (covers `cargo install` and release bui | restore |
| 262 | /// 2. `which jit-server` (covers PATH-based installs) | restore |
| 264 | // 1. Sibling of current executable | restates |
| 272 | // 2. PATH | restates |
| 274 | // Generic NotFoundError: a missing executable has no dedicated domain type. | home errors.rs:142 |
| 275 | // Still downcastable -> exit 3; message preserved verbatim. | home errors.rs:146 |
| 284 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 285 | // Startup observation | restates |
| 286 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 293 | /// Wait between two observations of a server that is still starting. | restates |
| 307 | /// Derived from the repository's own configuration rather than fixed: the | home serve.rs:218 |
| 308 | /// slowest step a starting server takes is its bootstrap recovery, which gives | home serve.rs:218 |
| 309 | /// up on the repository lock at the configured storage-lock timeout | home storage/lock.rs:74 |
| 310 | /// (`JIT_LOCK_TIMEOUT`, or | home storage/lock.rs:74 |
| 311 | /// [`LOCK_TIMEOUT_SECS`](crate::runtime_defaults::LOCK_TIMEOUT_SECS)) and then | home storage/lock.rs:74 |
| 312 | /// either serves or exits. The bound is that timeout plus | home serve.rs:218 |
| 313 | /// [`STARTUP_SERVE_ALLOWANCE`], so a repository that raises the timeout raises | home serve.rs:218 |
| 314 | /// what a start will follow, and a server waiting out a lock its repository | home serve.rs:218 |
| 315 | /// entitles it to wait for is never terminated mid-recovery. | home serve.rs:218 |
| 316 | /// | restates |
| 317 | /// Reaching the bound means the child is running and unreachable, which | home serve.rs:402 |
| 318 | /// [`start_server`] reports as a startup failure after terminating the child. | home serve.rs:402 |
| 327 | /// The request one liveness probe sends. | restates |
| 330 | /// The prefix of the status line a serving process answers it with. | restates |
| 336 | /// A completed HTTP exchange is what decides it. The parent binds the listening | home serve.rs:244 |
| 342 | /// | restates |
| 343 | /// Every step is bounded by [`PROBE_TIMEOUT`], so one observation of a server | home serve.rs:211 |
| 344 | /// that is still starting costs at most that and then answers. | home serve.rs:211 |
| 359 | /// The monotonic time a [`StartupWatch`] reads and waits on. | restates |
| 360 | /// | restates |
| 366 | /// The current instant. | restates |
| 368 | /// Waits `duration` before the next observation. | restates |
| 372 | /// The [`WatchClock`] a live `jit serve` runs on: [`Instant::now`] and | restates |
| 373 | /// [`std::thread::sleep`]. | restates |
| 387 | /// How [`start_server`] observes a server it has spawned. | restates |
| 388 | /// | restates |
| 389 | /// The whole schedule arrives from the caller — what serving means, how often | restates |
| 390 | /// that is observed, how long the observation runs, and the clock that time is | restates |
| 391 | /// read on — so a test supplies the observation that decides its case and | home serve.rs:264 |
| 392 | /// orders its events by what it saw. | home serve.rs:1134 |
| 393 | /// [`StartupWatch::for_live_server`] is the schedule a live `jit serve` runs. | restates |
| 397 | /// Wait between two observations. | restates |
| 399 | /// Longest the watch runs while the child neither serves nor exits. | home serve.rs:320 |
| 401 | /// Time the bound is measured on and the interval is waited on. | restates |
| 406 | /// The schedule a live `jit serve` runs: [`is_serving_on_port`] every | restates |
| 407 | /// [`STARTUP_POLL_INTERVAL`], bounded at [`startup_bound`] on | restates |
| 408 | /// [`SystemWatchClock`]. | restates |
| 423 | /// What a [`StartupWatch`] saw. | restates |
| 426 | /// The server answered on its port. | restates |
| 428 | /// The child exited before it answered. | home serve.rs:323 |
| 430 | /// The bound expired with the child running and its port unanswered. | home serve.rs:320 |
| 434 | /// Reads whether `child` has exited, naming the startup check in any error. | restates |
| 442 | /// Each round asks the two questions whose answers end the startup, so a caller | history |
| 443 | /// reports what the child did rather than what it had yet to do at a fixed | history |
| 444 | /// moment. Exit is read first on every round and once more at the bound, so a | history |
| 483 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 484 | // Start / stop logic | restates |
| 485 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 487 | /// Options for starting the server as a background daemon. | restates |
| 490 | /// Selected repository roots used to resolve the data directory and server file | home repository_state/path.rs:562 |
| 492 | /// Preferred starting port (auto-selects if unavailable). | home serve.rs:132 |
| 494 | /// Log file path. Defaults to [`VirtualPath::SERVER_LOG`]. | restates |
| 496 | /// Directory containing built web UI static files. | restates |
| 497 | /// `None` means auto-detect; use [`find_web_dir`] before calling `start_server` | home dispatch/serve.rs:85 |
| 499 | /// Override the server binary path (testing only; normally resolved by | home serve.rs:45 |
| 500 | /// [`find_server_binary`] automatically). | home serve.rs:45 |
| 504 | /// Tries to locate the built web UI `dist/` directory. | restates |
| 505 | /// | restates |
| 506 | /// Search order: | restates |
| 507 | /// 1. Sibling `web/dist/` next to the current executable | restates |
| 508 | /// 2. `web/dist/` relative to the current working directory | restates |
| 510 | // 1. Next to the jit binary (installed layout or cargo target/debug/) | home serve.rs:375 |
| 512 | // target/{profile}/jit -> exe.parent() = target/{profile}/ | restore |
| 513 | // go up two more: target/ -> repo root | restore |
| 525 | // 2. Current working directory | restates |
| 539 | /// `watch` supplies what serving means and how long the start is followed; | home serve.rs:287 |
| 540 | /// [`StartupWatch::for_live_server`] is what the CLI passes. The start ends on | restates |
| 541 | /// the first thing the child does — answering on its port, or exiting — so the | home serve.rs:320 |
| 542 | /// outcome reports the child's own state rather than its state at one chosen | history |
| 543 | /// moment. | history |
| 544 | /// | restates |
| 545 | /// Foreground mode is [`run_foreground`]. | restates |
| 546 | /// | restates |
| 558 | // Check existing PID file | restates |
| 566 | // Stale PID — clean up | restates |
| 570 | // Bind the serving socket here and hand this exact socket to the child | home serve.rs:158 |
| 571 | // (spawn_with_listener). The child adopts it rather than re-binding, so | home serve.rs:158 |
| 572 | // the port stays bound continuously across the process boundary — there | home serve.rs:158 |
| 573 | // is no probe-then-bind window for another process to slip into (REQ-2). | home serve.rs:158 |
| 611 | // Daemonize: redirect stdin to /dev/null, stdout/stderr to log file. | restates |
| 624 | // Hand the bound socket to the child (inherited fd); it adopts | home serve.rs:148 |
| 625 | // this exact socket instead of re-binding the port. | home serve.rs:148 |
| 630 | // Nothing below this point runs until the server has answered on its port, | home serve.rs:405 |
| 631 | // so a startup failure — a child that could not adopt the inherited socket, | home serve.rs:405 |
| 632 | // or hit a data-dir error, however long it took to get there — writes no | home serve.rs:405 |
| 633 | // PID file and leaves no record falsely reporting a running server. | home serve.rs:405 |
| 661 | // PID file write failed but the child is already detached and running. | home serve.rs:405 |
| 662 | // Kill it now so we do not leave an orphaned, untrackable process. | home serve.rs:355 |
| 676 | /// Runs the server in the foreground until it exits. | home serve.rs:515 |
| 677 | /// | restates |
| 727 | // Hand the bound socket to the child (inherited fd); it adopts | home serve.rs:148 |
| 728 | // this exact socket instead of re-binding. | home serve.rs:148 |
| 734 | /// Stops the running server for the given data directory. | home serve.rs:569 |
| 735 | /// | restates |
| 737 | /// Returns [`StopOutcome::NotRunning`] if no server was running or the PID | home serve.rs:90 |
| 738 | /// file is stale. | home serve.rs:90 |
| 776 | /// Returns the current server status for the given data directory. | restates |
| 777 | /// | restates |
| 784 | // Stale — clean up | home serve.rs:607 |
| 792 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 793 | // Unit tests | restates |
| 794 | // ──────────────────────────────────────────────────────────────────────────── | restates |
| 836 | // ── PID file round-trip ────────────────────────────────────────────────── | restates |
| 888 | // Should not error even when file does not exist. | restates |
| 911 | // ── Process liveness ──────────────────────────────────────────────────── | restates |
| 913 | /// Spawns a short-lived child process and returns its PID after it exits. | restates |
| 924 | // ── Port selection ─────────────────────────────────────────────────────── | restates |
| 928 | // start=0 requests an OS-assigned port with no fixed range to walk, | home serve.rs:130 |
| 929 | // so this test never contends with a sibling over shared port | home serve.rs:1027 |
| 930 | // numbers under parallel execution. | home serve.rs:1027 |
| 935 | // The listener returned is already bound and live — a peer can | home serve.rs:127 |
| 936 | // connect to it without any further bind call on our part. This is | home serve.rs:127 |
| 937 | // the type-level guarantee: the caller never has to (and must not) | home serve.rs:148 |
| 938 | // re-bind to learn whether the port is usable. | home serve.rs:148 |
| 945 | // Hold an OS-assigned ephemeral port open, then scan starting from | restates |
| 946 | // it. Since we still own the listener, find_available_port must | restates |
| 947 | // skip it and return a different, still-free port. Starting from a | restates |
| 964 | // ── listener handoff (parent side) ──────────────────────────────────────── | restates |
| 977 | // Close-on-exec must be cleared so the descriptor survives the child's | home serve.rs:166 |
| 978 | // execve — this is what lets the child adopt the bound socket instead | home serve.rs:166 |
| 979 | // of re-binding the port. | home serve.rs:148 |
| 987 | // The child is pointed at this exact descriptor via the listenfd env. | restates |
| 998 | // LISTEN_PID stays unset: listenfd reads an absent value as addressed | home serve.rs:151 |
| 999 | // to the receiving process, which sidesteps not knowing the child PID. | home serve.rs:151 |
| 1008 | // A foreign LISTEN_PID reaching the child — e.g. jit itself was | home serve.rs:151 |
| 1009 | // launched under a socket-activation manager, or a stale exported | home serve.rs:151 |
| 1010 | // shell variable lingers — makes listenfd reject our LISTEN_FDS on a | home serve.rs:151 |
| 1011 | // PID mismatch, falling back to a re-bind (the race REQ-2 forbids). | home serve.rs:151 |
| 1053 | // End-to-end version of the assertion above: actually spawn a child | history |
| 1054 | // and inspect the environment it received, so the test fails if | history |
| 1055 | // `Command`'s override semantics ever change out from under the | history |
| 1056 | // `get_envs`-only assertion in the sibling test. | history |
| 1080 | // ── server_status with stale PID ───────────────────────────────────────── | restates |
| 1087 | // Write a PID file with a known-dead process. | restates |
| 1112 | // ── stop_server with no running server ────────────────────────────────── | restates |
| 1164 | // ── liveness probe ─────────────────────────────────────────────────────── | restates |
| 1166 | /// Serves one HTTP status line on an OS-assigned loopback port and returns | restates |
| 1167 | /// that port. The thread accepts exactly one connection and ends. | restates |
| 1189 | // The shape `start_server` faces while its child is starting: the socket | home serve.rs:244 |
| 1190 | // is bound, so the kernel completes the connect into the listen backlog, | home serve.rs:244 |
| 1191 | // and nothing has accepted it. A connect is therefore not evidence, and | home serve.rs:244 |
| 1192 | // the probe must decide on the answer that never comes. | home serve.rs:244 |
| 1204 | // Bind and release, so the port is one nothing is listening on. | restates |
| 1213 | // ── startup observation ────────────────────────────────────────────────── | restates |
| 1215 | /// A readiness observation that never reports the server serving, so the | restates |
| 1216 | /// only outcomes left to a case using it are the child's exit and the bound. | home serve.rs:320 |
| 1221 | /// Blocks until `pid` has left the running states, so a caller that | restates |
| 1222 | /// returns afterwards knows the process is gone rather than merely likely | restates |
| 1223 | /// to be. | restates |
| 1224 | /// | restates |
| 1249 | /// Options that start `server_binary` in `data_dir` on an OS-assigned port. | restates |
| 1250 | /// | restates |
| 1264 | /// A watch that observes `is_serving` as often as the loop allows. | restates |
| 1265 | /// | restates |
| 1266 | /// The bound belongs to the case: one that ends on the child's exit or on a | restates |
| 1267 | /// readiness answer never reaches it, and one about the bound itself states | home serve.rs:320 |
| 1268 | /// its own. | restates |
| 1289 | // ── startup failure: the child exits ────────────────────────────────────── | restates |
| 1324 | // `/bin/false` exits with code 1 as soon as it is scheduled — a | restates |
| 1325 | // jit-server that fails at the first thing it tries. Readiness never | restates |
| 1326 | // answers, so the exit is the only outcome available and the case | restates |
| 1327 | // decides on it whenever the host gets round to running the child. | restates |
| 1361 | /// A child that exits after the watch has already observed it running is | restates |
| 1362 | /// reported as a startup failure too. | restates |
| 1363 | /// | restates |
| 1364 | /// The ordering is established rather than timed. The fake server blocks | home serve.rs:1134 |
| 1365 | /// reading a FIFO, and the readiness observation the watch makes on every | home serve.rs:1134 |
| 1366 | /// round is what opens the write end and releases that read, so the child's | home serve.rs:1134 |
| 1367 | /// exit strictly follows at least one observation of it running — later than | home serve.rs:1134 |
| 1368 | /// a pause of any fixed length would have concluded the server was up. A | history |
| 1369 | /// slow host adds observations before the release and changes nothing about | home serve.rs:1049 |
| 1370 | /// the outcome. | home serve.rs:1134 |
| 1378 | // `cat` returns once the write end below closes; the script then exits | restore |
| 1379 | // non-zero, the way a server failing after its first moments does. | restore |
| 1384 | // An open before the child reaches its read finds no reader and answers | home serve.rs:1049 |
| 1385 | // `None`, so the next observation asks again. | home serve.rs:1049 |
| 1412 | /// A child that answers the readiness probe and then dies is a child that | restates |
| 1413 | /// exited during startup, not a running server. | restates |
| 1414 | /// | restates |
| 1415 | /// Answering and exiting are not exclusive, so a start that concluded on | home serve.rs:336 |
| 1416 | /// the probe alone would publish a PID for a process already gone. The | home serve.rs:336 |
| 1465 | // ── startup failure: the child is unreachable ───────────────────────────── | restates |
| 1491 | /// A child that neither serves nor exits ends the start at the watch's | restates |
| 1492 | /// bound, terminated rather than left running untracked. | restates |
| 1493 | /// | restates |
| 1494 | /// Nothing here is timed. The child sleeps rather than serving or exiting, | restates |
| 1497 | /// rounds spans the whole bound. The bound is therefore reached after one | home serve.rs:1240 |
| 1498 | /// observation of the announced child, with no real time elapsing. | home serve.rs:1240 |
| 1506 | // The first observation blocks reading the announcement, so the watch | home serve.rs:1240 |
| 1507 | // reaches its bound only after the child has named itself. | home serve.rs:1240 |
| 1520 | // `exec` keeps the announced PID: the shell is replaced by the sleep, so | home serve.rs:1176 |
| 1521 | // the process the start must terminate is the one named in the file. | home serve.rs:1176 |
| 1558 | // ── startup success: the server answers ────────────────────────────────── | restates |
| 1560 | /// A start that observes the server serving records that server's PID, and | restates |
| 1561 | /// the record is what stops it again. | restates |
| 1571 | // A readiness answer of "serving" is what ends this start. A bound the | home serve.rs:397 |
| 1572 | // start never reaches is the point: were readiness ignored, the outcome | history |
| 1573 | // would be the bounded failure the sibling case asserts rather than a | history |
| 1574 | // slower success. | history |
| 1612 | // ── orphan cleanup: pid-file write fails after successful spawn ────────── | restates |
| 1620 | // `exec` keeps the announced PID, so the file names the process the | home serve.rs:1176 |
| 1621 | // failed start has to clean up. | home serve.rs:1176 |
| 1667 | // The kill is followed by a reap inside `start_server`, so the process | home serve.rs:355 |
| 1668 | // is already gone by the time it returns. | home serve.rs:355 |

## Edits:

Deletion entries use incoming line numbers and include the nine sentence trims marked in Part A. Restorations use final line numbers. The totals count whole lines, with trimmed lines counted as kept.

```text
deleted L4
deleted L5
deleted L22
deleted L37
deleted L40
deleted L46
deleted L48
deleted L57
deleted L58
deleted L59
deleted L69
deleted L106
deleted L122
deleted L147
deleted L148
deleted L149
deleted L150
deleted L151
deleted L152
deleted L153
deleted L171
deleted L172
deleted L173
deleted L174
deleted L175
deleted L176
deleted L177
deleted L178
deleted L183
deleted L184
deleted L185
deleted L189
deleted L203
deleted L204
deleted L205
deleted L206
deleted L207
deleted L208
deleted L209
deleted L210
deleted L211
deleted L235
deleted L236
deleted L264
deleted L265
deleted L266
deleted L267
deleted L268
deleted L269
deleted L270
deleted L271
deleted L272
deleted L273
deleted L274
deleted L275
deleted L291
deleted L297
deleted L298
deleted L299
deleted L314
deleted L315
deleted L338
deleted L339
deleted L340
deleted L341
deleted L342
deleted L343
deleted L344
deleted L349
deleted L351
deleted L356
deleted L357
deleted L358
deleted L375
deleted L377
deleted L379
deleted L390
deleted L391
deleted L392
deleted L436
deleted L438
deleted L469
deleted L470
deleted L471
deleted L472
deleted L473
deleted L474
deleted L576
deleted L577
deleted L811
deleted L825
deleted L826
deleted L827
deleted L1079
deleted L1080
deleted L1085
deleted L1086
deleted L1087
deleted L1088
deleted L1126
deleted L1127
deleted L1128
deleted L1216
deleted L1217
deleted L1218
deleted L1219
deleted L1220
deleted L1221
deleted L1222
deleted L1234
deleted L1235
deleted L1262
deleted L1263
deleted L1337
deleted L1340
deleted L1341
deleted L1349
deleted L1350
deleted L1409
deleted L1410
deleted L1411
deleted L1412
deleted L1502
deleted L1503
restored // Empty flags = FD_CLOEXEC cleared, so the descriptor is inherited across at L166
restored // the child's execve rather than closed by it. at L167
restored /// Search order: at L190
restored /// 1. Sibling of the current executable (covers `cargo install` and release builds) at L191
restored /// 2. `which jit-server` (covers PATH-based installs) at L192
restored // target/{profile}/jit -> exe.parent() = target/{profile}/ at L375
restored // go up two more: target/ -> repo root at L376
restored // `cat` returns once the write end below closes; the script then exits at L1134
restored // non-zero, the way a server failing after its first moments does. at L1135
kept: 147, deleted: 115, restored: 9
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 206 | `LISTEN_FDS` and `LISTEN_FDS_FIRST_FD` are the only other variables the listenfd protocol reads; both are set above, so no other `LISTEN_*` name needs scrubbing. | States which inherited environment variables must be handled for the listener handoff to remain complete. | `inherit_listener` |
| 497 | `None` means auto-detect; use [`find_web_dir`] before calling `start_server`. | Documents how callers must resolve the web directory for daemon startup; `start_server` does not auto-detect it itself. | `ServeOptions::web_dir` |
| 1364 | The ordering is established rather than timed. | States the test’s deterministic ordering guarantee; that rationale is no longer stated. | `test_start_server_errors_when_child_exits_after_being_observed_running` |
| 1364 | The fake server blocks reading a FIFO, and the readiness observation the watch makes on every round is what opens the write end and releases that read, so the child's exit strictly follows at least one observation of it running — later than a pause of any fixed length would have concluded the server was up. | Explains the FIFO ordering that makes the observed-running-then-exited case deterministic. | `test_start_server_errors_when_child_exits_after_being_observed_running` |
| 1368 | A slow host adds observations before the release and changes nothing about the outcome. | States scheduler-delay independence for this test’s ordering. | `test_start_server_errors_when_child_exits_after_being_observed_running` |

LOST: 5

## Verbatim restorations applied

restored at L156
restored at L371
restored at L1130
restored at L1130
restored at L1135
restored: 5
