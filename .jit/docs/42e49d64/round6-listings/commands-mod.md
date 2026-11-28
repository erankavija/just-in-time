# crates/jit/src/commands/mod.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited the incoming `grep` output for `crates/jit/src/commands/mod.rs`. Line numbers in the first column refer to the dispatch baseline. Home lines refer to the final file or to the named source under `crates/jit/src/`, unless the path starts with `profiles/`. A sentence cut preserves the other text on that line.

`git diff --check` passed. The static comparison verified byte-identical non-comment lines against the dispatch baseline and byte-identical documentation on all three `JsonSchema` declarations against `c99fc88ee`. The retry plan reference, JIT short ID, and all qualified item citations are present. The removed `@/inv` fragment had no item ID. The same-layout reentry rule is documented in `storage/repository_state_store.rs:1138`. Build, test, and runtime schema verification remain with the lead.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
|1|//! Command execution logic for all CLI operations.|keep|orientation||
|30|// Every item inside is called only from #[cfg(test)] code within this crate.|delete|stale|history|
|31|// When `jit` is compiled as a plain `test-support` dependency without|delete|stale|history|
|32|// `cfg(test)` (e.g. crates/server's own test build, which links this crate's|delete|stale|history|
|33|// MutationInterruptionInjector surface but never calls into this module), the|delete|stale|history|
|34|// module stays reachable but every item in it goes genuinely uncalled in that|delete|stale|history|
|35|// one configuration.|delete|stale|history|
|108|/// CLI dispatch is synchronous, while the thread-local boundary prevents parall|keep|invariant||
|109|/// in-process invocations from sharing annotations. Scoped replacement below re|delete|duplicate sentence|commands/mod.rs:164|
|110|/// the previous value for nested calls and during unwinding.|delete|duplicate|commands/mod.rs:164|
|115|/// Every command and integration helper uses this factory boundary. The context|delete|duplicate|repository_state/mutation.rs:212|
|116|/// whichever annotation dispatch installed, and an invocation whose dispatch fo|delete|duplicate|repository_state/mutation.rs:212|
|117|/// worth annotating builds an unannotated context.|delete|duplicate|repository_state/mutation.rs:212|
|122|/// Bounds for the captures that mutate one named issue: a claim, a captured|delete|restates|restates|
|123|/// issue mutation, and a document reference edit.|delete|restates|restates|
|124|///|delete|orphaned separator|restates|
|125|/// Each declares every path it reads — one issue record, the event log's end, a|delete|restates|restates|
|126|/// a gate transition the gate registry — and requests no listing, so no path ca|delete|restates|restates|
|127|/// enter the capture that the caller did not name. Shape is what bounds it, and|delete|restates|restates|
|128|/// the depth is the deepest of those constructions: an issue record one name|delete|restates|restates|
|129|/// below the `issues` directory. A caller reaching deeper overrides `max_depth`|delete|restatement sentence|restates|
|130|/// alone, since that is the only dimension its shape decides.|keep|invariant||
|131|///|keep|rationale||
|132|/// `max_bytes` is unbounded: issue records and the log's final line have no|keep|rationale||
|133|/// declared size limit. The capture never reads earlier log lines.|delete|duplicate sentence|repository_state/image.rs:163|
|144|/// The `gate-runs` directory, `issue`'s directory in it, and the paths the|keep|contract||
|145|/// gate-run records `context` derives ids for at `runs` are published at: what|keep|contract||
|146|/// a mutation publishing those records of `issue` must capture.|keep|contract||
|147|///|delete|orphaned separator|repository_state/mutation.rs:300|
|148|/// Gate-run records take the first identifiers a mutation derives, so a|delete|duplicate|repository_state/mutation.rs:300|
|149|/// mutation that also creates issues cannot use this.|delete|duplicate|repository_state/mutation.rs:300|
|166|/// The verdict record a mutation recording `run` publishes, with the|keep|contract||
|167|/// directories above it that decide its creates: what that mutation must|keep|contract||
|168|/// capture. Empty when `run` holds no reusable verdict.|keep|contract||
|184|/// An annotation installed for as long as this guard lives.|delete|restates|restates|
|185|///|delete|orphaned separator|restates|
|186|/// This is the mechanism behind the dispatch-scoped annotation: dropping the gu|keep|contract||
|187|/// restores the previously installed annotation, whether the scope ended by ret|keep|contract||
|188|/// or by unwinding, so nested and repeated in-process invocations cannot leak f|keep|contract||
|189|/// into one another. Top-level CLI dispatch holds the guard, because its comman|delete|narration sentence|history|
|190|/// spans the remainder of the dispatch scope rather than a closure;|delete|narration|history|
|191|/// [`with_dispatch_mutation_annotation`] is the closure form over this same gua|delete|narration|history|
|220|//|delete|orphaned separator|commands/mod.rs:196|
|221|// One owner of the command-layer capture/plan/apply/retry protocol: the retry|delete|duplicate|commands/mod.rs:196|
|222|// bound, the apply-conflict classification, and the terminal "did not converge"|delete|duplicate|commands/mod.rs:196|
|223|// error each live here exactly once. Every command site drives its retry|delete|duplicate|commands/mod.rs:196|
|224|// through these combinators rather than a hand-copied|delete|narration|history|
|225|// `for _ in 0..MUTATION_SESSION_RETRY_LIMIT` loop or a per-site|delete|narration|history|
|226|// `RetryableConflict => continue` arm.|delete|narration|history|
|227|//|delete|orphaned separator|commands/mod.rs:196|
|232|/// Terminal error for a mutation session that keeps losing its capture/apply|delete|duplicate|commands/mod.rs:406|
|233|/// race.|delete|duplicate|commands/mod.rs:406|
|234|///|delete|orphaned separator|commands/mod.rs:406|
|235|/// It names the operation and the number of attempts made, and maps to the|delete|duplicate classification|output/failure.rs:694|
|236|/// generic exit code through a single arm in `output::failure::classify`.|delete|duplicate classification|output/failure.rs:694|
|249|/// Fold one `apply` result into an [`AttemptOutcome`] — the single place a|keep|invariant||
|250|/// [`RepositoryStateStoreError::RetryableConflict`] raised on apply is|keep|invariant||
|251|/// interpreted.|keep|invariant||
|252|///|keep|contract||
|253|/// A retryable conflict becomes [`AttemptOutcome::Retry`]; any other storage|keep|contract||
|254|/// error propagates; a successful apply carries `value` as|keep|contract||
|255|/// [`AttemptOutcome::Done`].|keep|contract||
|256|///|keep|invariant||
|257|/// [`RepositoryStateStoreError::RetryableConflict`]: crate::storage::Repository|keep|invariant||
|271|/// Fold one `capture` result into a retry signal for sites that classify|delete|restates|restates|
|272|/// capture conflicts inline.|delete|restates|restates|
|273|///|delete|orphaned separator|restates|
|274|/// A retryable conflict on capture becomes `Ok(None)` (retry); any other|keep|contract||
|275|/// storage error propagates; a successful capture yields `Ok(Some(image))`.|keep|contract||
|276|/// This mirrors the fold the `capture_*` helpers already apply, so an inline|delete|narration|history|
|277|/// capture site can share the same interpretation instead of writing its own|delete|narration|history|
|278|/// `RetryableConflict => continue` arm.|delete|narration|history|
|292|/// Capture `spec` and, in the same round, every request `discover` adds from|keep|contract||
|293|/// the image read so far, until it adds none.|keep|contract||
|294|///|delete|orphaned separator|restates|
|295|/// Each request is read once: the session grows the image rather than|delete|duplicate|storage/repository_state_store.rs:259|
|296|/// recapturing it, so no read is compared with an earlier one. `Ok(None)` is a|delete|duplicate sentence|storage/repository_state_store.rs:259|
|297|/// retryable conflict.|keep|contract||
|332|/// The configuration of the images one discovery grows, from the declaration|keep|contract||
|333|/// memo the images share, kept for the consumer of the returned image.|keep|contract||
|334|///|delete|orphaned separator|declarations/memo.rs:12|
|335|/// Every round with the sources of an earlier one reuses that round's parse,|delete|duplicate|declarations/memo.rs:12|
|336|/// its failure included.|delete|duplicate|declarations/memo.rs:12|
|339|/// The last round's parse, which the returned configuration borrows.|delete|duplicate|commands/mod.rs:288|
|385|/// The configuration of `image` and the schema files its default rules|keep|contract||
|386|/// derive, or the default configuration's for a discovery that plans past|keep|contract||
|387|/// a failure, which [`Self::into_config`] reports.|keep|contract||
|422|/// Report an occupied repository export target as the caller-facing|keep|contract||
|423|/// already-exists failure naming the output path the invocation asked for.|keep|contract||
|424|///|keep|rationale||
|425|/// The typed export error names the canonical repository path it refused; an|delete|duplicate|commands/mod.rs:375|
|426|/// adopter asked for the path they typed. Every command publishing a file at a|delete|duplicate sentence|commands/mod.rs:375|
|427|/// caller-chosen output path reports that refusal in the same words, so the|keep|rationale||
|428|/// translation lives here rather than once per command|keep|rationale||
|429|/// (`@/inv/convention-convergence`).|keep|evidence||
|451|/// Each call returns [`AttemptOutcome::Done`] to stop with a value,|keep|contract||
|452|/// [`AttemptOutcome::Retry`] to try again, or an error to abort immediately.|keep|contract||
|453|/// The driver holds no session, so the closure may open and release sessions,|keep|rationale||
|454|/// take a claims guard, and run subprocesses between attempts. When the bound i|keep|contract||
|455|/// exhausted `operation` is reported as non-convergent via|keep|contract||
|456|/// [`MutationSessionExhausted`].|keep|contract||
|474|/// The plan carried by `Apply` is the dominant field, but this enum is a|keep|rationale||
|475|/// transient control value returned once per attempt and immediately consumed b|keep|rationale||
|476|/// the driver — never stored in a collection — so the inline|keep|rationale||
|477|/// [`MaterializationPlan`](crate::repository_state::MaterializationPlan) is|keep|rationale||
|478|/// carried by value rather than boxed onto the retry hot path.|keep|rationale||
|481|/// Apply this plan through [`classify_apply`]; on success the attempt|delete|duplicate|commands/mod.rs:438|
|482|/// converges with the carried value.|delete|duplicate|commands/mod.rs:438|
|484|/// The attempt converged without applying a plan (e.g. a read-only path).|delete|restates|restates|
|486|/// The captured base is stale; open a fresh session and retry.|delete|duplicate|commands/mod.rs:438|
|490|/// Retry driver for the pure single-session sites: open one fresh mutation|keep|contract||
|491|/// session per attempt, hand it to `attempt`, and apply the returned plan|keep|contract||
|492|/// through [`classify_apply`].|keep|contract||
|511|/// Capture `intent`'s target and finalize its export plan; `None` is a|keep|contract||
|512|/// retryable conflict.|keep|contract||
|527|/// Budget of [`CommandExecutor::captured_declarations`]: named files only.|delete|restates|restates|
|535|/// The schema files the captured `rules.toml` names, or the decode or|keep|contract||
|536|/// derivation failure the declaration parse reports. The failure is the|keep|contract||
|537|/// memoized outcome of `image`'s rules bytes, so a discovery that plans past it|keep|rationale||
|538|/// leaves the declaration parse to read it, not to decode again.|keep|rationale||
|564|/// Read an admitted snapshot without taking a repository write lock (@/charter/|keep|evidence||
|607|/// Closed issue-local operations whose final record is derived from the issue|delete|restates|restates|
|608|/// captured by the mutation session: a field update's gate and assignee steps,|delete|restates|restates|
|609|/// and manual gate status.|delete|restates|restates|
|647|/// Pure result of deriving one lifecycle transition from a closed repository|keep|contract||
|648|/// image. Graph-rule refusals carry their audit append so the coordinator can|keep|contract||
|649|/// commit the attempted transition before returning the typed error.|keep|contract||
|663|/// Declarations captured from one mutation image, over which the mutation|delete|duplicate|repository_state/mutation.rs:675|
|664|/// evaluates graph rules at its timestamp.|delete|duplicate|repository_state/mutation.rs:675|
|709|/// One precheck execution retained across publication retries. A transition|keep|contract||
|710|/// reuses it whenever the bound target is unchanged, even when its captured|keep|contract||
|711|/// inputs moved; that drift is recorded on the reused run instead of launching|keep|contract||
|712|/// the checker again.|keep|contract||
|729|/// Whether `gate` is an automatic built-in checker that judges the whole|keep|contract||
|730|/// captured repository rather than one issue's slice of it.|keep|contract||
|774|/// The precheck-stage gates `issue` requires that `registry` declares; a|delete|restates|restates|
|775|/// filter over the resolved registry, resolving nothing.|delete|restates|restates|
|838|/// Enforce leases for user-requested writes to existing issue targets:|keep|contract||
|839|/// `strict` refuses with a [`ForeignLeaseError`](crate::errors::ForeignLeaseErr|keep|contract||
|840|/// `warn` returns findings, and `off` returns none.|keep|contract||
|892|/// Refuse claiming `target` for `assignee` when anyone else leases it, whatever|keep|contract||
|893|/// the enforcement mode.|keep|contract||
|948|/// The state a change requesting `requested` moves `issue` to. `Done` with|delete|restatement sentence|restates|
|949|/// unpassed gates diverts to `Gated`, returning the gate refusal to report|keep|contract||
|950|/// after publishing (`@/inv/gate-semantics`).|keep|evidence||
|981|/// The full base a precheck-running state change reads before taking the|keep|rationale||
|982|/// claims guard, because its precheck gates run outside the lock.|keep|rationale||
|987|/// The active issues of `image`, parsed and indexed once for every|keep|contract||
|988|/// preflight over it.|keep|contract||
|990|/// The validation report of `image` its built-in prechecks share.|delete|duplicate|commands/gate_check.rs:97|
|1002|/// The preflight's precheck runs as recorded under the lock, with their audit|delete|restates|restates|
|1003|/// events and whether a precheck refused the change.|delete|restates|restates|
|1022|/// The intents recording these runs on `issue`, a captured record the|keep|contract||
|1023|/// change publishes no update of; none when no precheck ran.|keep|contract||
|1055|/// Record `cached`'s precheck runs for `planned`, the captured issue as the|keep|contract||
|1056|/// change leaves it, marking each run moved when its inputs changed in|keep|contract||
|1057|/// `comparison`'s image, whose configuration is `config`, since the preflight.|keep|contract||
|1058|///|keep|invariant||
|1059|/// The evidence is recomputed only over inputs that image holds unchanged, the|keep|invariant||
|1060|/// issue record among them, so `planned` is the issue the preflight planned and|keep|invariant||
|1061|/// the image holds what its prechecks read.|keep|invariant||
|1144|/// Rejection reason, recorded under the namespace declaring the role.|delete|duplicate|commands/issue.rs:814|
|1146|/// A label appended unchecked: the rejection reason's label, resolved|keep|contract||
|1147|/// against the declarations the attempt captured.|keep|contract||
|1155|/// Removing a label the issue lacks is an error rather than a no-op.|delete|restates|restates|
|1159|/// Rejection: skips rule enforcement.|delete|duplicate|commands/issue.rs:818|
|1180|/// The standalone gate and assignee operations the update composes, in|keep|contract||
|1181|/// the order its CLI flags apply.|keep|contract||
|1262|/// One outcome per [`CapturedFieldUpdate::issue_local_mutations`] entry, in ord|keep|contract||
|1481|/// Each corrected record, then its events.|delete|restates|restates|
|1483|/// The first promotion a graph rule refused, reported after apply.|keep|contract||
|1485|/// The ids whose corrected record is among the intents.|delete|duplicate|commands/mod.rs:1422|
|1490|/// Whether `id`'s corrected record is among the intents, so the caller|keep|contract||
|1491|/// publishes no record of its own for it.|keep|contract||
|1509|/// Map `corrections` of `projected` to intents. Promotions pass graph rules;|delete|restatement sentence|restates|
|1510|/// refusals record `transition_blocked` and keep the record, while demotions|keep|contract||
|1511|/// apply directly.|keep|contract||
|1612|/// Newly created drafts promoted directly, without a transition event.|keep|contract||
|1627|/// The issue after the staged standalone operations.|keep|contract||
|1629|/// The issue after every field edit.|delete|restates|restates|
|1636|/// Apply `request`'s field, gate, and assignee edits to `original`; the state|delete|duplicate projection contract|commands/mod.rs:2736|
|1637|/// change and its prechecks read the result.|delete|duplicate projection contract|commands/mod.rs:2736|
|1700|/// `reason` as a label under the one namespace declaring|delete|duplicate|commands/issue.rs:814|
|1701|/// [`NamespaceRole::RejectionReason`](crate::domain::NamespaceRole).|delete|duplicate|commands/issue.rs:814|
|1702|///|delete|orphaned separator|commands/issue.rs:814|
|1703|/// # Errors|keep|contract||
|1704|///|keep|contract||
|1705|/// [`ValidationFailedError`](crate::errors::ValidationFailedError) when no|keep|contract||
|1706|/// namespace, or more than one, declares the role, or when the declaring|keep|contract||
|1707|/// namespace cannot form a valid label.|keep|contract||
|1716|// Rejection bypasses rule enforcement, so the label format is checked here.|keep|rationale||
|1906|/// [`derive_field_update`] of `projected`, the edits `request` makes to|delete|restates|restates|
|1907|/// `issue`, its captured record, recording the precheck runs `recorded` holds.|delete|restates|restates|
|1908|/// A change that publishes no record of its own still records the gate states|keep|contract||
|1909|/// its prechecks set.|keep|contract||
|1944|/// Derive the full-record low-level intent and its audit events from one captur|delete|restates|restates|
|1945|/// issue. Keeping this pure makes the retry contract directly testable: every|delete|restatement sentence|restates|
|1946|/// attempt receives the new image's record and cannot retain an ambient preimag|keep|rationale||
|2176|/// The unpassed gates of `issue` paired with their current status and registry|keep|contract||
|2177|/// mode, in the order [`Issue::get_unpassed_gates`] reports them.|keep|contract||
|2178|///|delete|orphaned separator|history|
|2179|/// A required gate with no recorded run counts as [`GateStatus::Pending`]. A|delete|stale|history|
|2180|/// gate key missing from `registry` (should not normally happen) defaults to|delete|stale|history|
|2181|/// [`GateMode::Manual`], matching [`GateOps::pass_gate`]'s own|delete|stale|history|
|2182|/// fallback: an unregistered gate never matches the `Auto` branch there|delete|stale|history|
|2183|/// either, so it is treated as requiring `--by` just the same. Shared by the|delete|stale sentence|history|
|2184|/// transition guard and the gate-diversion path so both describe a|keep|rationale||
|2185|/// gate-blocked completion with the same blockers, and so the remediation|keep|rationale||
|2186|/// hint can name the `--by <attestor>` form for a manual gate (jit:1d59070d|keep|evidence||
|2187|/// REQ-03).|keep|evidence||
|2231|/// Collection key of [`DocumentListResult`].|delete|restates|restates|
|2239|/// An issue's document listing: owned files and external references.|delete|restates|restates|
|2243|/// The issue a [`DocumentListResult`] lists documents of.|keep|excluded||
|2255|/// Result of adding a document reference|keep|excluded||
|2260|/// `true` when `path` was already linked to the issue and this call|keep|excluded||
|2261|/// refreshed that entry in place; `false` when it appended a new one.|keep|excluded||
|2265|/// Result of removing a document reference|keep|excluded||
|2272|/// Outcome of the unified write-time validation pass.|delete|restates|restates|
|2273|///|delete|orphaned separator|restates|
|2274|/// Derived from the captured declaration bundle before an issue is persisted. I|delete|restates|restates|
|2275|/// carries the non-blocking warnings and the `enforce` rules bypassed by a forc|delete|duplicate|commands/mod.rs:2193|
|2276|/// write. Bypass events are emitted only by the same captured mutation, so a|delete|duplicate sentence|commands/mod.rs:2193|
|2277|/// failed save never leaves a false audit entry.|keep|rationale||
|2280|/// Local-rule findings that do not block the write, to surface to the caller.|delete|restates|restates|
|2282|/// Names of `enforce` rules whose blocking findings were overridden by|keep|contract||
|2283|/// `--force`. One [`EventBody::LocalRuleBypassed`] must be logged per entry,|delete|stale timing sentence|history|
|2284|/// AFTER the write commits.|delete|stale timing|history|
|2290|/// Convert repo-relative planned changes into a canonical overlay-override map.|delete|restates|restates|
|2291|///|delete|orphaned separator|restates|
|2292|/// Each `(repo-relative path, Some(bytes) \| None)` becomes a|delete|restates|restates|
|2293|/// `(VirtualPath, Some\|None)` entry (`.jit/...` is `Data`, everything else|delete|duplicate path classification|repository_state/path.rs:392|
|2294|/// `Worktree`) suitable for|delete|duplicate path classification|repository_state/path.rs:392|
|2295|/// [`apply_overlay`](crate::repository_state::apply_overlay) and the overlaid|delete|test-helper narration|restates|
|2296|/// validation capture. Test helper for validation and gate-check suites that|delete|test-helper narration|restates|
|2297|/// express proposed changes with repository-relative paths.|delete|test-helper narration|restates|
|2330|/// Parse the captured records of `ids`, in the order given, reporting a|delete|duplicate order|repository_state/issue_record.rs:187|
|2331|/// missing record as issue-not-found.|delete|duplicate error mapping|commands/mod.rs:2250|
|2359|/// Each required gate of `issue` paired with the record path of the run its|keep|contract||
|2360|/// state names, the only runs a history-consuming checker reads.|keep|contract||
|2380|/// Add the gate-run root and its complete listing to `spec`, then each issue|delete|restates|restates|
|2381|/// directory it names with its listing, then each record those listings name.|delete|restates|restates|
|2382|/// Names that are not issue ids, `verdicts` among them, and names not of the|keep|contract||
|2383|/// form `<run-id>.json` are evidence only through their listing, matching the|keep|contract||
|2384|/// typed reader. The verdict records are discovered the same way: the|delete|restatement sentence|restates|
|2385|/// `verdicts` directory and its listing, each gate-key directory it names and|delete|restates|restates|
|2386|/// its listing, then each record named there.|delete|restates|restates|
|2439|/// `id` when `issues` holds it, by one pass over `issues`: the lookup of a|delete|restates|restates|
|2440|/// command resolving a single target. Resolution per target, as a batch does,|delete|duplicate keyed lookup|domain/queries.rs:113|
|2441|/// goes through [`crate::domain::queries::IdIndex`].|delete|duplicate|domain/queries.rs:113|
|2460|/// The canonical repository layout every session this executor opens mutates|delete|duplicate|commands/mod.rs:2486|
|2461|/// through.|delete|duplicate|commands/mod.rs:2486|
|2462|///|delete|orphaned separator|restates|
|2463|/// This is the PERMANENT construction seam of the executor boundary, not an|delete|history|history|
|2464|/// interim shim: the executor is constructed with its canonical layout at|delete|history|history|
|2465|/// startup (from the CLI's Git-optional worktree root and selected data root,|delete|duplicate initialization|commands/bootstrap.rs:65|
|2466|/// or a fixture layout in tests), and every session-opening command opens|delete|duplicate|commands/mod.rs:2486|
|2467|/// `open_mutation_session` for exactly this layout. The layout always arrives|delete|duplicate|commands/mod.rs:2486|
|2468|/// from the construction boundary and is never inferred from the storage|delete|duplicate|commands/mod.rs:2486|
|2469|/// parent (the layout authority forbids that). Deepening this seam to a fully|delete|duplicate plus speculation|commands/mod.rs:2486|
|2470|/// retained mutation session — reentrant only for this same canonical layout|delete|duplicate reentry rule|storage/repository_state_store.rs:1138|
|2471|/// (`@/inv` layout coherence) — changes what the executor holds internally, not|delete|speculation|history|
|2472|/// these call sites. `None` only when no layout was supplied; a session-opening|delete|duplicate missing-layout contract|commands/mod.rs:2486|
|2473|/// command then reports a wiring error rather than proceeding.|delete|duplicate|commands/mod.rs:2486|
|2475|/// Dispatch-owned worktree classification used by lifecycle lease checks.|delete|duplicate|commands/mod.rs:2411|
|2476|///|delete|orphaned separator|commands/mod.rs:2411|
|2477|/// This is the same selected-data-root authority used by claim commands.|delete|duplicate|commands/mod.rs:2411|
|2478|/// The CLI injects its dispatch-time value; non-dispatch library callers|delete|duplicate|commands/mod.rs:2411|
|2479|/// lazily derive it from their selected repository layout.|delete|duplicate|commands/mod.rs:2411|
|2495|/// Supply the invocation directory captured by the caller, independently of sto|keep|contract||
|2536|/// Return supplied worktree authority, or undiscovered non-Git paths.|keep|contract||
|2557|/// The repository's declaration files, and the rule schemas `rules.toml`|keep|contract||
|2558|/// names, captured in one read-driver snapshot and parsed once.|keep|contract||
|2569|/// [`captured_declarations`](Self::captured_declarations) plus the files|keep|contract||
|2570|/// `sources` names from the parsed declarations, captured in the same|keep|contract||
|2571|/// snapshot; the returned image holds their bytes.|keep|contract||
|2594|// The declarations parse once every named schema is captured.|delete|restates|restates|
|2606|// The final round derived from the returned image; no later round follows it.|delete|duplicate snapshot contract|commands/mod.rs:2444|
|2613|/// The canonical mutation layout, or a typed error when none was supplied.|delete|duplicate with stale error description|commands/mod.rs:2486|
|2614|///|delete|orphaned separator|commands/mod.rs:2486|
|2615|/// A session-opening command needs an explicit worktree/data-root layout; a|keep|contract||
|2616|/// missing one is a construction-wiring error, reported rather than inferred|keep|contract||
|2617|/// from the storage parent.|keep|contract||
|2666|/// Publish a manual gate's `status` attested `by`, rebased on a freshly|delete|restates|restates|
|2667|/// captured issue record, declarations and event log.|delete|restates|restates|
|2668|///|delete|orphaned separator|restates|
|2669|/// A conflict reopens a session and derives again under a fresh context,|keep|contract||
|2670|/// so an attestation's run identity and time are sampled under the write|keep|rationale||
|2671|/// lock that publishes them. The target's lease is checked in that session|delete|duplicate sentence|storage/guard_order.rs:3|
|2672|/// under a claims guard taken before it, by the captured enforcement mode;|delete|duplicate guard order|storage/guard_order.rs:3|
|2673|/// the outcome carries its warnings.|delete|duplicate|commands/gate.rs:231|
|2746|/// Publish `draft`, whose id `context` derived, as a new issue, with its|keep|contract||
|2747|/// advisory local-rule findings, then the graph-rule findings attributed to it.|keep|contract||
|2776|// Local rules see the created state, so readiness precedes validation.|keep|rationale||
|2870|/// Capture a state change's preflight in its own session, growing it to|delete|duplicate|commands/validate.rs:559|
|2871|/// the precheck base when `requires_prechecks` holds for the target,|delete|duplicate|commands/validate.rs:559|
|2872|/// because precheck gates run outside the repository lock. The prechecks|delete|duplicate sentence|commands/mod.rs:921|
|2873|/// are planned for the issue as `project` leaves it.|keep|contract||
|2931|/// Plan the prechecks of each `planned` issue, growing `image`, a mutation|delete|restates|restates|
|2932|/// base read with those issues as precheck targets, to what they read;|delete|restates|restates|
|2933|/// `config` is the configuration assembled from `image`, and `records`|delete|duplicate|commands/gate_check.rs:97|
|2934|/// its issues with their JSON values, which every later reader shares.|delete|duplicate|commands/gate_check.rs:97|
|2947|// A precheck validating the whole repository runs over the validation|keep|rationale||
|2948|// base; the base read the stored issues' prompts, not those of gates|keep|rationale||
|2949|// the change adds.|keep|rationale||
|3067|/// Publish the precheck runs that refused a state change on `issue`, the|keep|contract||
|3068|/// captured record the change leaves unchanged, then return the refusal.|keep|contract||
|3112|// Only a change that could start work reads a preflight: its|delete|restates branch|restates|
|3113|// prechecks run outside the repository lock.|delete|duplicate|commands/mod.rs:921|
|3135|// Refuse before running prechecks; the held guard repeats this.|keep|rationale||
|3162|// The claims guard does not depend on the repository, so it is taken|delete|duplicate|storage/guard_order.rs:3|
|3163|// before the one session whose image decides target and lease policy.|delete|duplicate|storage/guard_order.rs:3|
|4099|"./scripts//prompt",|not-a-comment|string||
|4147|/// Seed a ready issue with one automated and one passed manual precheck gate.|delete|fixture narration|restates|
|4382|// Model an unrelated writer between capture and apply. The stale plan|delete|assertion sentence|restates|
|4383|// conflicts instead of replacing that writer's label.|delete|restates assertion|restates|
|4586|/// The gate registry is evidence a gate addition reads and never writes, so|keep|invariant||
|4587|/// a declaration removed after capture is caught by the next session's own|keep|invariant||
|4588|/// derivation rather than by the first session's publication — the cost|keep|invariant||
|4589|/// `@/charter/D-17` names.|keep|evidence||

## Part B

The table covers the union of removed comment lines in the incoming and final diffs against `c99fc88ee`. For a sentence cut, the verdict applies to the removed text. The location quoted as “breakdown” is L10 at the start commit.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
|2|//!|restates|
|3|//! The `CommandExecutor` handles all business logic for issue management,|home commands/mod.rs:1|
|4|//! dependency manipulation, gate operations, and event logging.|home commands/mod.rs:1|
|5|//!|restates|
|6|//! This module is organized into submodules by functional area:|restates|
|7|//! - `bootstrap`: Repository opening for one CLI invocation|restates|
|8|//! - `issue`: Issue CRUD operations and lifecycle management|restates|
|9|//! - `dependency`: Dependency graph operations  |restates|
|10|//! - `breakdown`: Bracket-aware breakdown operations|history|
|11|//! - `template`: Graph-template apply engine (`jit apply <template> <container>|home commands/template.rs:1|
|12|//!   the plan-before-fan-out scaffold (planning node `P` + breakdown node `B`),|home profiles/jit-dogfood/manifest.toml:241|
|13|//!   validating, snapshotting anchors, and committing the expanded delta|home commands/template.rs:3|
|14|//! - `template_expand`: pure expansion of a graph template into the delta the|home commands/template_expand.rs:1|
|15|//!   apply engine commits (issues to create, edges to add/remove, anchor gates)|home commands/template_expand.rs:1|
|16|//! - `config`: `jit config get`'s generic dotted-path accessor over the whole|home commands/config.rs:3|
|17|//!   configuration surface, and the configuration check `jit validate` runs|home commands/config.rs:32|
|18|//!   before it opens a repository|home commands/config.rs:32|
|19|//! - `gate`: Quality gate operations|restates|
|20|//! - `graph`: Graph visualization and traversal|restates|
|21|//! - `query`: Issue query operations|restates|
|22|//! - `validate`: Validation and status operations|restates|
|23|//! - `labels`: Label operations|history|
|24|//! - `document`: Document reference operations|restates|
|25|//! - `events`: Event log operations|history|
|26|//! - `search`: Issue search operations|restates|
|27|//! - `item`: Addressable-item queries (`jit item list/show/search`) over the pu|home commands/item.rs:1|
|28|//!   item model|home commands/item.rs:1|
|57|// Every item inside is called only from #[cfg(test)] code within this crate.|history|
|58|// When `jit` is compiled as a plain `test-support` dependency without|history|
|59|// `cfg(test)` (e.g. crates/server's own test build, which links this crate's|history|
|60|// MutationInterruptionInjector surface but never calls into this module), the|history|
|61|// module stays reachable but every item in it goes genuinely uncalled in that|history|
|62|// one configuration.|history|
|114|// Re-export WorktreeIdentity for init return type|restates|
|117|// Common imports used across modules|restates|
|130|// Type hierarchy validation (currently only validates type labels)|restates|
|138|/// The one production-context factory for the current dispatch thread.|home commands/mod.rs:102|
|139|///|restates|
|141|/// in-process invocations from sharing annotations. Scoped replacement below re|home commands/mod.rs:164|
|142|/// the previous value for nested calls and during unwinding.|home commands/mod.rs:164|
|147|/// Construct the operation-scoped production mutation context.|home repository_state/mutation.rs:212|
|148|///|restates|
|149|/// Every command and integration helper uses this factory boundary. The context|home repository_state/mutation.rs:212|
|150|/// whichever annotation dispatch installed, and an invocation whose dispatch fo|home repository_state/mutation.rs:212|
|151|/// worth annotating builds an unannotated context.|home repository_state/mutation.rs:212|
|156|/// Bounds for the captures that mutate one named issue: a claim, a captured|restates|
|157|/// issue mutation, and a document reference edit.|restates|
|158|///|restates|
|159|/// Each declares every path it reads — one issue record, the event log's end, a|restates|
|160|/// a gate transition the gate registry — and requests no listing, so no path ca|restates|
|161|/// enter the capture that the caller did not name. Shape is what bounds it, and|restates|
|162|/// the depth is the deepest of those constructions: an issue record one name|restates|
|163|/// below the `issues` directory. A caller reaching deeper overrides `max_depth`|restates|
|167|/// declared size limit. The capture never reads earlier log lines.|home repository_state/image.rs:163|
|181|///|home repository_state/mutation.rs:300|
|182|/// Gate-run records take the first identifiers a mutation derives, so a|home repository_state/mutation.rs:300|
|183|/// mutation that also creates issues cannot use this.|home repository_state/mutation.rs:300|
|218|/// An annotation installed for as long as this guard lives.|restates|
|219|///|restates|
|223|/// into one another. Top-level CLI dispatch holds the guard, because its comman|history|
|224|/// spans the remainder of the dispatch scope rather than a closure;|history|
|225|/// [`with_dispatch_mutation_annotation`] is the closure form over this same gua|history|
|230|/// Install `annotation` for every production mutation context built until the|home commands/mod.rs:164|
|231|/// returned guard is dropped.|home commands/mod.rs:164|
|248|/// Run one dispatch with an annotation stamped into every production mutation c|home repository_state/mutation.rs:212|
|249|/// constructs.|home repository_state/mutation.rs:212|
|250|///|restates|
|251|/// The prior annotation is restored when `dispatch` returns or unwinds, so nest|home commands/mod.rs:164|
|252|/// repeated in-process invocations cannot leak facts into one another.|home commands/mod.rs:164|
|261|// ── Mutation-session retry contract (mutation-session-contract) ──────────────|restore|
|262|//|home commands/mod.rs:196|
|263|// One owner of the command-layer capture/plan/apply/retry protocol: the retry|home commands/mod.rs:196|
|264|// bound, the apply-conflict classification, and the terminal "did not converge"|home commands/mod.rs:196|
|265|// error each live here exactly once. Every command site drives its retry|home commands/mod.rs:196|
|266|// through these combinators rather than a hand-copied|history|
|267|// `for _ in 0..MUTATION_SESSION_RETRY_LIMIT` loop or a per-site|history|
|268|// `RetryableConflict => continue` arm.|history|
|269|//|home commands/mod.rs:196|
|270|// Two entry points share the same bound and terminal error:|home commands/mod.rs:403|
|271|//|restates|
|272|// * [`with_mutation_attempts`] — the retry driver. It holds NO session, so a|home commands/mod.rs:405|
|273|//   caller may open and release a preflight session, take a claims guard, and|home commands/mod.rs:405|
|274|//   run an external subprocess between attempts without inverting lock ordering|home commands/mod.rs:405|
|275|// * [`with_mutation_session`] — the session-passed convenience for pure|home commands/mod.rs:438|
|276|//   single-session sites: it opens one fresh mutation session per attempt and|home commands/mod.rs:438|
|277|//   applies the plan the closure returns through [`classify_apply`].|home commands/mod.rs:438|
|279|/// Maximum capture/apply attempts before a mutation session is reported|home commands/mod.rs:406|
|280|/// non-convergent.|home commands/mod.rs:406|
|283|/// Byte ceiling on the repository image one command captures.|restates|
|286|/// Terminal error for a mutation session that keeps losing its capture/apply|home commands/mod.rs:406|
|287|/// race.|home commands/mod.rs:406|
|288|///|home commands/mod.rs:406|
|289|/// It names the operation and the number of attempts made, and maps to the|home output/failure.rs:694|
|290|/// generic exit code through a single arm in `output::failure::classify`.|home output/failure.rs:694|
|298|/// Outcome of one retry attempt: a converged value, or a signal to retry.|restates|
|300|/// The attempt converged with this value; stop retrying.|restates|
|302|/// The attempt lost a capture/apply race; retry against a fresh capture.|home commands/mod.rs:438|
|328|/// Fold one `capture` result into a retry signal for sites that classify|restates|
|329|/// capture conflicts inline.|restates|
|330|///|restates|
|333|/// This mirrors the fold the `capture_*` helpers already apply, so an inline|history|
|334|/// capture site can share the same interpretation instead of writing its own|history|
|335|/// `RetryableConflict => continue` arm.|history|
|351|///|restates|
|352|/// Each request is read once: the session grows the image rather than|home storage/repository_state_store.rs:259|
|353|/// recapturing it, so no read is compared with an earlier one. `Ok(None)` is a|home storage/repository_state_store.rs:259|
|369|/// [`capture_discovering`] continued from an `image` the round has read.|home commands/mod.rs:250|
|392|///|home declarations/memo.rs:12|
|393|/// Every round with the sources of an earlier one reuses that round's parse,|home declarations/memo.rs:12|
|394|/// its failure included.|home declarations/memo.rs:12|
|397|/// The last round's parse, which the returned configuration borrows.|home commands/mod.rs:288|
|403|/// The parse of a captured image's configuration sources.|home repository_state/materialize.rs:88|
|412|/// Parse the sources [`crate::repository_state::configuration_of`] reads.|home repository_state/materialize.rs:88|
|427|/// Parse the sources `configuration_of` reads.|home repository_state/materialize.rs:88|
|437|/// The configuration of `image`, or its failure for a discovery that|home commands/mod.rs:337|
|438|/// stops on it.|home commands/mod.rs:337|
|477|/// The configuration of `image`, the image the discovery returned, by value.|restore|
|489|/// The typed export error names the canonical repository path it refused; an|home commands/mod.rs:375|
|490|/// adopter asked for the path they typed. Every command publishing a file at a|home commands/mod.rs:375|
|515|/// Drive `attempt` up to `MUTATION_SESSION_RETRY_LIMIT` times, owning the|home commands/mod.rs:406|
|516|/// retry bound and the terminal [`MutationSessionExhausted`] error.|home commands/mod.rs:406|
|517|///|restates|
|541|/// One step of a session-passed mutation attempt driven by|restates|
|542|/// [`with_mutation_session`].|restates|
|543|///|restates|
|551|/// Apply this plan through [`classify_apply`]; on success the attempt|home commands/mod.rs:438|
|552|/// converges with the carried value.|home commands/mod.rs:438|
|554|/// The attempt converged without applying a plan (e.g. a read-only path).|restates|
|556|/// The captured base is stale; open a fresh session and retry.|home commands/mod.rs:438|
|563|///|restates|
|564|/// Built on [`with_mutation_attempts`], so the retry bound and terminal error|home commands/mod.rs:406|
|565|/// stay shared with the self-managed sites. The store generic keeps this a free|home commands/mod.rs:406|
|566|/// function usable from both methods and the free-function command entry points|restates|
|601|/// Budget of [`CommandExecutor::captured_declarations`]: named files only.|restates|
|650|/// One optimistic attempt: `read`'s outcome when the store admits it.|home storage/repository_state_store.rs:379|
|682|/// Closed issue-local operations whose final record is derived from the issue|restates|
|683|/// captured by the mutation session: a field update's gate and assignee steps,|restates|
|684|/// and manual gate status.|restates|
|738|/// Declarations captured from one mutation image, over which the mutation|home repository_state/mutation.rs:675|
|739|/// evaluates graph rules at its timestamp.|home repository_state/mutation.rs:675|
|790|/// The captured inputs are retained so a reused precheck can be recorded as|home commands/mod.rs:651|
|791|/// stable or as having moved while its checker ran.|home commands/mod.rs:651|
|817|/// Whether `issue` requires a gate `registry` runs as a precheck.|restates|
|822|/// Whether one of `issue`'s precheck gates validates the whole repository.|restates|
|829|/// The prompt file each of `issue`'s automatic precheck gates passes its checke|restates|
|854|/// The precheck-stage gates `issue` requires that `registry` declares; a|restates|
|855|/// filter over the resolved registry, resolving nothing.|restates|
|868|/// The evidence `issue`'s precheck gates read from `image`.|home commands/gate_check.rs:874|
|957|/// [`refuse_foreign_leases`] over the leases a held claims guard read.|restates|
|1013|/// The state this transition requests for `issue`.|restates|
|1027|/// Whether moving `issue` to `target` first runs its precheck gates.|restates|
|1032|/// The state a change requesting `requested` moves `issue` to. `Done` with|restates|
|1070|/// The configuration assembled from `image`.|restates|
|1075|/// The validation report of `image` its built-in prechecks share.|home commands/gate_check.rs:97|
|1081|/// What a state change reads before taking the claims guard: its resolved|home commands/validate.rs:559|
|1082|/// target, lease policy, and the precheck base when the change runs prechecks.|home commands/validate.rs:559|
|1089|/// The preflight's precheck runs as recorded under the lock, with their audit|restates|
|1090|/// events and whether a precheck refused the change.|restates|
|1100|/// Set the gate states the prechecks decided on each gate `issue` requires.|restates|
|1211|/// The refusal a failed precheck execution recorded, consuming the execution.|restates|
|1233|/// Rejection reason, recorded under the namespace declaring the role.|home commands/issue.rs:814|
|1244|/// Removing a label the issue lacks is an error rather than a no-op.|restates|
|1248|/// Rejection: skips rule enforcement.|home commands/issue.rs:818|
|1253|/// The request a bulk update makes of one matched issue.|restates|
|1318|/// Gate and assignee changes alone, as `issue update` applies them.|restates|
|1330|/// Reject the issue, recording `reason` when given.|restates|
|1384|/// Derive one state transition without storage access.|home commands/mod.rs:591|
|1573|/// The readiness changes a mutation publishes in its own plan.|restates|
|1575|/// Each corrected record, then its events.|restates|
|1579|/// The ids whose corrected record is among the intents.|home commands/mod.rs:1422|
|1591|/// Map readiness corrections to intents for `scope`.|home commands/mod.rs:1441|
|1604|/// Map `corrections` of `projected` to intents. Promotions pass graph rules;|restates|
|1685|/// The readiness intents that replacing the `updated` records of `base` and|home domain/queries.rs:696|
|1686|/// removing its `removed` ids demand of the issues those changes affect, read|home domain/queries.rs:696|
|1687|/// through `base`'s index.|home domain/queries.rs:696|
|1724|/// A field update's edits applied to one captured issue, before its state chang|restates|
|1728|/// The issue after every field edit.|restates|
|1735|/// Apply `request`'s field, gate, and assignee edits to `original`; the state|home commands/mod.rs:2736|
|1736|/// change and its prechecks read the result.|home commands/mod.rs:2736|
|1743|// Gate and assignee changes apply through the standalone operations, which|home commands/mod.rs:1114|
|1744|// record their events and report their outcomes.|home commands/mod.rs:1196|
|1801|/// `reason` as a label under the one namespace declaring|home commands/issue.rs:814|
|1802|/// [`NamespaceRole::RejectionReason`](crate::domain::NamespaceRole).|home commands/issue.rs:814|
|1803|///|home commands/issue.rs:814|
|2007|/// [`derive_field_update`] of `projected`, the edits `request` makes to|restates|
|2008|/// `issue`, its captured record, recording the precheck runs `recorded` holds.|restates|
|2045|/// Derive the full-record low-level intent and its audit events from one captur|restates|
|2046|/// issue. Keeping this pure makes the retry contract directly testable: every|restates|
|2089|/// One issue-local operation applied to a captured record, with its audit event|restates|
|2090|/// and the gate-run records it publishes.|restates|
|2281|///|history|
|2282|/// A required gate with no recorded run counts as [`GateStatus::Pending`]. A|history|
|2283|/// gate key missing from `registry` (should not normally happen) defaults to|history|
|2284|/// [`GateMode::Manual`], matching [`GateOps::pass_gate`]'s own|history|
|2285|/// fallback: an unregistered gate never matches the `Auto` branch there|history|
|2286|/// either, so it is treated as requiring `--by` just the same. Shared by the|history|
|2314|/// Information about a git commit|restates|
|2323|/// Status summary for all issues|restates|
|2336|/// Collection key of [`DocumentListResult`].|restates|
|2344|/// An issue's document listing: owned files and external references.|restates|
|2354|/// Git history for a document|restates|
|2378|/// Outcome of the unified write-time validation pass.|restates|
|2379|///|restates|
|2380|/// Derived from the captured declaration bundle before an issue is persisted. I|restates|
|2381|/// carries the non-blocking warnings and the `enforce` rules bypassed by a forc|home commands/mod.rs:2193|
|2382|/// write. Bypass events are emitted only by the same captured mutation, so a|home commands/mod.rs:2193|
|2386|/// Local-rule findings that do not block the write, to surface to the caller.|restates|
|2389|/// `--force`. One [`EventBody::LocalRuleBypassed`] must be logged per entry,|history|
|2390|/// AFTER the write commits.|history|
|2396|/// Convert repo-relative planned changes into a canonical overlay-override map.|restates|
|2397|///|restates|
|2398|/// Each `(repo-relative path, Some(bytes) \| None)` becomes a|restates|
|2399|/// `(VirtualPath, Some\|None)` entry (`.jit/...` is `Data`, everything else|home repository_state/path.rs:392|
|2400|/// `Worktree`) suitable for|home repository_state/path.rs:392|
|2401|/// [`apply_overlay`](crate::repository_state::apply_overlay) and the overlaid|restates|
|2402|/// validation capture. Test helper for validation and gate-check suites that|restates|
|2403|/// express proposed changes with repository-relative paths.|restates|
|2419|/// Read a known virtual path from the captured image.|restates|
|2427|/// Parse the issues the captured listing names, in listing order, reporting a|home repository_state/issue_record.rs:187|
|2428|/// missing record as issue-not-found.|home commands/mod.rs:2250|
|2433|/// [`captured_active_issues`] beside the JSON value each record decoded from.|home repository_state/issue_record.rs:187|
|2440|/// Parse the captured records of `ids`, in the order given, reporting a|home repository_state/issue_record.rs:187|
|2441|/// missing record as issue-not-found.|home commands/mod.rs:2250|
|2450|/// [`captured_issues`] beside the JSON value each record decoded from.|home repository_state/issue_record.rs:187|
|2461|/// A captured-record decode failure, reporting a missing record as issue-not-fo|restore|
|2492|/// Add the gate-run root and its complete listing to `spec`, then each issue|restates|
|2493|/// directory it names with its listing, then each record those listings name.|restates|
|2496|/// typed reader. The verdict records are discovered the same way: the|restates|
|2497|/// `verdicts` directory and its listing, each gate-key directory it names and|restates|
|2498|/// its listing, then each record named there.|restates|
|2551|/// `id` when `issues` holds it, by one pass over `issues`: the lookup of a|restates|
|2552|/// command resolving a single target. Resolution per target, as a batch does,|home domain/queries.rs:113|
|2553|/// goes through [`crate::domain::queries::IdIndex`].|home domain/queries.rs:113|
|2569|/// Executes CLI commands with business logic and validation.|restates|
|2570|///|restates|
|2571|/// Generic over storage backend to support different implementations|restates|
|2572|/// (JSON files, SQLite, in-memory, etc.).|history|
|2576|/// The canonical repository layout every session this executor opens mutates|home commands/mod.rs:2486|
|2577|/// through.|home commands/mod.rs:2486|
|2578|///|restates|
|2579|/// This is the PERMANENT construction seam of the executor boundary, not an|history|
|2580|/// interim shim: the executor is constructed with its canonical layout at|history|
|2581|/// startup (from the CLI's Git-optional worktree root and selected data root,|home commands/bootstrap.rs:65|
|2582|/// or a fixture layout in tests), and every session-opening command opens|home commands/mod.rs:2486|
|2583|/// `open_mutation_session` for exactly this layout. The layout always arrives|home commands/mod.rs:2486|
|2584|/// from the construction boundary and is never inferred from the storage|home commands/mod.rs:2486|
|2585|/// parent (the layout authority forbids that). Deepening this seam to a fully|home commands/mod.rs:2486|
|2586|/// retained mutation session — reentrant only for this same canonical layout|home storage/repository_state_store.rs:1138|
|2587|/// (`@/inv` layout coherence) — changes what the executor holds internally, not|history|
|2588|/// these call sites. `None` only when no layout was supplied; a session-opening|home commands/mod.rs:2486|
|2589|/// command then reports a wiring error rather than proceeding.|home commands/mod.rs:2486|
|2591|/// Dispatch-owned worktree classification used by lifecycle lease checks.|home commands/mod.rs:2411|
|2592|///|home commands/mod.rs:2411|
|2593|/// This is the same selected-data-root authority used by claim commands.|home commands/mod.rs:2411|
|2594|/// The CLI injects its dispatch-time value; non-dispatch library callers|home commands/mod.rs:2411|
|2595|/// lazily derive it from their selected repository layout.|home commands/mod.rs:2411|
|2597|/// Leftover redo records the opening of this repository applied.|home commands/bootstrap.rs:61|
|2602|/// Create a new command executor with the given storage|restates|
|2619|/// Construct this executor over its canonical [`crate::repository_state::Reposi|restates|
|2620|///|restates|
|2621|/// The permanent construction surface for the layout every session-opening|history|
|2622|/// command mutates through (see the `layout` field). The CLI|home commands/mod.rs:2486|
|2623|/// supplies it at startup from the Git-optional worktree root plus the selected|home commands/bootstrap.rs:65|
|2624|/// data root; tests supply a fixture layout over a temporary worktree.|home commands/bootstrap.rs:65|
|2634|/// Construct this executor with the selected data root's worktree authority.|restates|
|2640|/// Record the leftover redo records startup recovery applied.|home commands/bootstrap.rs:61|
|2646|/// This executor serving another command, whose declarations parse|home storage/repository_state_store.rs:410|
|2647|/// through `memo`.|home storage/repository_state_store.rs:410|
|2722|// The declarations parse once every named schema is captured.|restates|
|2734|// The final round derived from the returned image; no later round follows it.|home commands/mod.rs:2444|
|2741|/// The canonical mutation layout, or a typed error when none was supplied.|home commands/mod.rs:2486|
|2742|///|home commands/mod.rs:2486|
|2750|/// Explicit repository layout selected when this executor was constructed.|restates|
|2757|/// Capture, finalize, and publish one typed repository export intent.|restates|
|2778|/// Capture and finalize one repository export without publishing it.|restates|
|2797|/// Publish a manual gate's `status` attested `by`, rebased on a freshly|restates|
|2798|/// captured issue record, declarations and event log.|restates|
|2799|///|restates|
|2802|/// lock that publishes them. The target's lease is checked in that session|home storage/guard_order.rs:3|
|2803|/// under a claims guard taken before it, by the captured enforcement mode;|home storage/guard_order.rs:3|
|2804|/// the outcome carries its warnings.|home commands/gate.rs:231|
|2997|/// Get reference to the storage backend|restates|
|3002|/// Capture a state change's preflight in its own session, growing it to|home commands/validate.rs:559|
|3003|/// the precheck base when `requires_prechecks` holds for the target,|home commands/validate.rs:559|
|3004|/// because precheck gates run outside the repository lock. The prechecks|home commands/mod.rs:921|
|3023|// A preflight without prechecks reads only configuration.|history|
|3064|/// Plan the prechecks of each `planned` issue, growing `image`, a mutation|restates|
|3065|/// base read with those issues as precheck targets, to what they read;|restates|
|3066|/// `config` is the configuration assembled from `image`, and `records`|home commands/gate_check.rs:97|
|3067|/// its issues with their JSON values, which every later reader shares.|home commands/gate_check.rs:97|
|3171|/// Run `precheck`'s gates for `target` unless `cached` already holds their|restore|
|3172|/// execution for it, returning how many runs the change will record. The|restore|
|3173|/// runs take the gate-run ids `context` derives from index `first_run`.|home commands/gate_check.rs:2065|
|3248|// Only a change that could start work reads a preflight: its|restates|
|3249|// prechecks run outside the repository lock.|home commands/mod.rs:921|
|3287|// The publishing base reads the stored issue's prompts;|home commands/validate.rs:492|
|3288|// the planned issue may name more.|home commands/validate.rs:492|
|3300|// The claims guard does not depend on the repository, so it is taken|home storage/guard_order.rs:3|
|3301|// before the one session whose image decides target and lease policy.|home storage/guard_order.rs:3|
|3465|// Refuse before running prechecks; the held guard repeats this.|home commands/mod.rs:2995|
|3690|// Helper functions for parsing command-line arguments|restates|
|3721|/// Every capture of an executor reuses the parse of declaration sources|home declarations/memo.rs:12|
|3722|/// (configuration, rules, gates) an earlier capture parsed, failed or not,|home declarations/memo.rs:12|
|3723|/// however many distinct sources it parsed since, and a source no capture|home declarations/memo.rs:12|
|3724|/// parsed yet parses once. Template application and a declaration read|home commands/mod.rs:3597|
|3725|/// resolve each captured image's gate registry once.|home commands/mod.rs:3597|
|3789|// The fix attempt and the report of its result capture one image each.|home commands/validate.rs:117|
|3807|// An edited sibling source reassembles the configuration without|home declarations/memo.rs:28|
|3808|// parsing the unchanged `config.toml` again.|home declarations/memo.rs:28|
|3816|// Five distinct gate documents, each revisited after the others parsed.|restates|
|3828|// A failed assembly is reused like a successful one.|home commands/mod.rs:3586|
|3842|// A rules source naming an unsafe schema reference fails the read with|home commands/mod.rs:3561|
|3843|// the derivation's own error, after deriving its schema requests once.|home commands/mod.rs:3561|
|4075|/// A dispatch-scoped override fact, as the linked-checkout write guard installs|restates|
|4300|/// Seed a ready issue with one automated and one passed manual precheck gate.|restates|
|4443|/// The capture of an issue mutation over `id` whose gate-run records|restates|
|4444|/// `context` derives ids for.|restates|
|4537|// Model an unrelated writer between capture and apply. The stale plan|restates|
|4538|// conflicts instead of replacing that writer's label.|restates|
|4812|// Enforcement tests|restates|

## Edits

Deletion numbers use the dispatch baseline. Restoration numbers use the final file. The kept count includes 16 lines with sentence cuts.

```text
deleted L30
deleted L31
deleted L32
deleted L33
deleted L34
deleted L35
deleted L109 (sentence text)
deleted L110
deleted L115
deleted L116
deleted L117
deleted L122
deleted L123
deleted L124
deleted L125
deleted L126
deleted L127
deleted L128
deleted L129 (sentence text)
deleted L133 (sentence text)
deleted L147
deleted L148
deleted L149
deleted L184
deleted L185
deleted L189 (sentence text)
deleted L190
deleted L191
deleted L220
deleted L221
deleted L222
deleted L223
deleted L224
deleted L225
deleted L226
deleted L227
deleted L232
deleted L233
deleted L234
deleted L235
deleted L236
deleted L271
deleted L272
deleted L273
deleted L276
deleted L277
deleted L278
deleted L294
deleted L295
deleted L296 (sentence text)
deleted L334
deleted L335
deleted L336
deleted L339
deleted L425
deleted L426 (sentence text)
deleted L481
deleted L482
deleted L484
deleted L486
deleted L527
deleted L607
deleted L608
deleted L609
deleted L663
deleted L664
deleted L774
deleted L775
deleted L948 (sentence text)
deleted L990
deleted L1002
deleted L1003
deleted L1144
deleted L1155
deleted L1159
deleted L1481
deleted L1485
deleted L1509 (sentence text)
deleted L1629
deleted L1636
deleted L1637
deleted L1700
deleted L1701
deleted L1702
deleted L1906
deleted L1907
deleted L1944
deleted L1945 (sentence text)
deleted L2178
deleted L2179
deleted L2180
deleted L2181
deleted L2182
deleted L2183 (sentence text)
deleted L2231
deleted L2239
deleted L2272
deleted L2273
deleted L2274
deleted L2275
deleted L2276 (sentence text)
deleted L2280
deleted L2283 (sentence text)
deleted L2284
deleted L2290
deleted L2291
deleted L2292
deleted L2293
deleted L2294
deleted L2295
deleted L2296
deleted L2297
deleted L2330
deleted L2331
deleted L2380
deleted L2381
deleted L2384 (sentence text)
deleted L2385
deleted L2386
deleted L2439
deleted L2440
deleted L2441
deleted L2460
deleted L2461
deleted L2462
deleted L2463
deleted L2464
deleted L2465
deleted L2466
deleted L2467
deleted L2468
deleted L2469
deleted L2470
deleted L2471
deleted L2472
deleted L2473
deleted L2475
deleted L2476
deleted L2477
deleted L2478
deleted L2479
deleted L2594
deleted L2606
deleted L2613
deleted L2614
deleted L2666
deleted L2667
deleted L2668
deleted L2671 (sentence text)
deleted L2672
deleted L2673
deleted L2870
deleted L2871
deleted L2872 (sentence text)
deleted L2931
deleted L2932
deleted L2933
deleted L2934
deleted L3112
deleted L3113
deleted L3162
deleted L3163
deleted L4147
deleted L4382 (sentence text)
deleted L4383
restored // ── Mutation-session retry contract (mutation-session-contract) ────────────── at L196
restored /// The configuration of `image`, the image the discovery returned, by value. at L366
restored /// A captured-record decode failure, reporting a missing record as issue-not-found. at L2250
restored /// Run `precheck`'s gates for `target` unless `cached` already holds their at L2898
restored /// execution for it, returning how many runs the change will record. at L2899
kept: 169, deleted: 149, restored: 5
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 159 | Each declares every path it reads — one issue record, the event log's end, and for a gate transition the gate registry — and requests no listing, so no path can enter the capture that the caller did not name. | Bounds each issue mutation’s capture to its declared inputs and excludes listing-driven growth. | `issue_mutation_capture_budget` |
| 166 | `max_bytes` is unbounded: issue records and the log's final line have no declared size limit. | Promises these inputs are not rejected by an invented size ceiling. | `issue_mutation_capture_budget` |
| 265 | Every command site drives its retry through these combinators rather than a hand-copied `for _ in 0..MUTATION_SESSION_RETRY_LIMIT` loop or a per-site `RetryableConflict => continue` arm. | Requires command retries to use the shared mechanism, preserving one retry policy. | Mutation-session retry contract |
| 738 | Declarations captured from one mutation image, over which the mutation evaluates graph rules at its timestamp. | Binds graph-rule evaluation to the captured declarations and the operation’s timestamp. | `CapturedGraphEvidence` |
| 1089 | The preflight's precheck runs as recorded under the lock, with their audit events and whether a precheck refused the change. | States that precheck results, audit events, and refusal status are recorded under the repository lock. | `RecordedPrechecks` |
| 1735 | Apply `request`'s field, gate, and assignee edits to `original`; the state change and its prechecks read the result. | Requires the state transition to derive from the projected issue after its edits. | `project_field_update` |
| 2722 | The declarations parse once every named schema is captured. | Requires declaration parsing to wait until all referenced schemas are in the captured image. | `CommandExecutor::captured_declarations_with` |
| 2802 | The target's lease is checked in that session under a claims guard taken before it, by the captured enforcement mode; the outcome carries its warnings. | Specifies the lease-check ordering, authority, and warning propagation for manual gate status publication. | `CommandExecutor::publish_captured_issue_mutation` |
| 3271 | Refuse before running prechecks; the held guard repeats this. | Prevents running prechecks after a lease refusal and requires a second check under the publishing guard. | `CommandExecutor::publish_captured_field_update` |
| 3300 | The claims guard does not depend on the repository, so it is taken before the one session whose image decides target and lease policy. | Preserves the lock-order rationale for checking lease policy against the publishing session’s image. | `CommandExecutor::publish_captured_field_update` |
| 3465 | Refuse before running prechecks; the held guard repeats this. | Prevents running lifecycle prechecks after a lease refusal and requires a second check under the held guard. | `CommandExecutor::publish_captured_lifecycle_mutation` |

LOST: 11

## Verbatim restorations applied

restored at L112  
already present at L118  
restored at L201  
restored at L615  
restored at L951  
restored at L1579  
restored at L2483  
restored at L2555  
already present at L3013  
restored at L3040  
restored at L3205  
restored: 9

## Lead adjudication

- Check (b) exception, accepted by the steward: "(`@/inv` layout coherence)" sat inside the removed "PERMANENT … interim shim" narration and names no item.
