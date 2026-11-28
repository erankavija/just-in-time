# Charter: Version 1.0 Production Release

> Strategic container: 9db27a3a · milestone:v1.0

## Vision

Just-In-Time ships its first stable production release: a CLI-first,
repository-local issue tracker whose primary user is an AI agent driving work end
to end. Every surface is machine-consumable first and human-pretty second — plain
JSON under `.jit/`, `--json` on every command, dependency DAGs with cycle
detection, quality gates, and multi-agent coordination through file locking and
leases. The engine stays domain-agnostic (`@/inv/domain-agnostic`): type names,
label vocabularies, gate keys, templates, and workflow shapes come from repository
configuration, never from baked-in assumptions. The release is coherent when an
agent or human can operate the tracker end to end from its own documentation
without reading its source. Every epic under this milestone is judged against that
outcome; work that does not move the tracker toward a dependable, self-describing,
agent-drivable v1.0 is out of scope, however useful in isolation. Simplification is
encouraged: a change that removes, unifies, or derives mechanism is preferred over
one that adds it (D-18).

## Decision Log

- D-1: Repository-local git-versioned JSON storage, not an external database
- D-2: Quality gates declared in `.jit/gates.toml`, not baked into the binary
- D-3: Plan-before-fan-out bracket gates a breakable container before implementation
- D-4: git optional for core commands, required only for claims and leases
- D-5: A milestone-tier steward skill sits above the epic-level execution lead
- D-6: Each item kind declares its own source of truth (markdown-first or registry-first)
- D-7: Charter decisions are project-addressable items over the vision charter
- D-8: Apply profile packages once and let git keep their history, with no ownership records to keep in sync
- D-9: Remove redundant release surfaces without removing product capabilities
- D-10: Support one Docker topology that serves the API and web UI from a repository mount
- D-11: Release v1.0 with no known dependency advisories and blocking security audits
- D-12: Keep the v1.0 MSRV on a current stable Rust release and enforce it in CI
- D-13: Give each adopter-facing fact one canonical documentation home
- D-14: Gate the v1.0 tag on every epic under the v1.0 milestone, as the dependency graph states it
- D-16: Ship v1.0 through one tag-triggered release workflow publishing one GitHub release
- D-17: Publish each mutation through one redo record over the files it writes, so its cost never scales with project history
- D-18: Prefer removing, unifying, or deriving mechanism over adding it
- D-19: Reads never scale with project history; the storage layout addresses per-key data directly
- D-20: One computation per capability; previews, scoped views, and checkers are views over it
- D-21: Reach git only through the git CLI, from one storage-owned module
- D-22: Reads never wait on writers; a lock-free capture is admitted only when no commit crossed it
- D-23: Retire the bundled MCP server and its support surfaces; the CLI remains the machine interface
- D-24: Git-hook installation requires a Git checkout; core tracker operations remain Git-optional
- D-25: Reads return a retryable conflict instead of waiting on writers
- D-26: Redo records bind worktree writes to their original root
- D-27: Recovery completes committed work before write policy governs new work
- D-28: A tracker store may live in its own Git repository, shared by every checkout of the code repository
- D-29: A gate verdict is repository data; its run record is evidence a repository may declare machine-local
- D-30: A store kept in its own Git repository holds its claims control plane and every checkout's identity
- D-31: jit ships no Git hook and no branch-drift check; only claims and leases require Git
- D-32: Issue documents live at a stable path in the data root; a state change never moves a document
- D-33: jit supports Linux only; no other platform has a code path or a mention
- D-34: A pass that clears an issue's last unpassed gate completes it from `in_progress` as well as from `gated`
- D-35: Retire the Docker image; `jit-server` from the release archive is the one way to serve the API and web UI

## Decision Details

### D-1: Repository-local git-versioned JSON storage

- **Chosen:** All tracker state is plain JSON under `.jit/` (issues, events,
  claims, config), versioned by the project's own git history.
- **Rejected:** An external database (SQLite or a server-backed store) — it adds
  a runtime dependency, its binary state does not diff or merge in review, and it
  splits the source of truth away from the repository the work lives in.
- **Reasoning:** JSON-in-git is machine-consumable, human- and agent-diffable,
  branches and merges with the code it tracks, and needs no process to run. The
  append-only `events.jsonl` and per-issue files reconcile through ordinary git
  merges.
- **Date:** 2026-07-03

### D-2: Config-declared gates over hardcoded presets

- **Chosen:** Quality gates are declared in `.jit/gates.toml` and referenced by
  key; a project defines its own gate set and checkers there.
- **Rejected:** Baking a fixed set of gate presets into the Rust binary — every
  new or tuned gate would require recompiling and reinstalling `jit`.
- **Reasoning:** Projects set their own quality bar without touching the engine.
  The tracker dogfoods this: its own gates (`cargo-ci`, `jit-validate`,
  `code-review`, and the planning-bracket trio) live in the registry, not in code.
- **Date:** 2026-07-03

### D-3: Plan-before-fan-out bracket for breakable containers

- **Chosen:** A breakable container is bracketed by a planning node and a
  breakdown node, instantiated by the `plan` template via `jit apply plan`, with
  gates that must pass before any implementation child is dispatched.
- **Rejected:** Direct breakdown with no plan or coverage gate — decompose a
  container straight into tasks and start work.
- **Reasoning:** Coverage of the container's `[hard]` success criteria is proven
  at plan time, before code is written. A gap surfaces as a failed coverage gate
  on the breakdown node, not as rework discovered mid-implementation.
- **Date:** 2026-07-03

### D-4: git optional for core, required only for claims and leases

- **Chosen:** Core commands run without git; only the claim and lease commands
  (`jit claim acquire/release/renew/heartbeat/status/list`) require a git
  repository and fail with a typed `RequiresGitError` (exit 10) outside one.
- **Rejected:** Requiring git for every command — a uniform but heavier
  dependency.
- **Reasoning:** The tracker must run in non-git contexts, but multi-agent
  coordination genuinely needs git worktree identity and branch tracking to name
  a claimant. The dependency is scoped to exactly the commands that cannot work
  without it.
- **Date:** 2026-07-03

### D-5: A milestone-tier steward skill above the epic lead

- **Chosen:** A separate `jit-project-lead` skill stewards the milestone-tier
  container and delegates each sub-strategic container to a dispatched
  `jit-execution-lead` (this epic, f2532a2d).
- **Rejected:** Extending `jit-execution-lead` to also cover milestone scope —
  one skill spanning two tiers.
- **Reasoning:** Each lead keeps a single-tier scope and a thin skill file. The
  steward owns vision and cross-container coherence; the execution lead owns the
  interior of one container. Merging them would grow one skill across two
  responsibilities and blur where a decision belongs.
- **Date:** 2026-07-03

### D-6: Per-kind source of truth for addressable items

- **Chosen:** Every addressable item kind declares its source of truth in
  `[item_kinds]`: description-embedded kinds (requirement, decision, risk) are
  markdown-first; registry-backed kinds (invariant, rule, gate) are
  registry-first and projected into markdown by `jit … render`. The item index is
  always a projection of the declared source, never itself the source.
- **Rejected:** One uniform substrate for every kind — all-markdown loses the
  structured TOML registries the engine already reads and machine-edits, while
  all-registry forces prose-embedded requirements and decisions out of the text
  that defines them.
- **Reasoning:** Each kind lives where its author naturally edits it: criteria and
  decisions inside the issue prose, invariants/rules/gates in their TOML
  registries. A per-kind declaration keeps exactly one source of truth per kind
  while a single addressing scheme (`@/<kind>/<self-id>`) spans both substrates.
- **Date:** 2026-06-27

### D-7: Charter decisions as addressable items

- **Chosen:** The vision charter's decisions are a project-scope, markdown-first
  `charter` item kind. Each summary row under `## Decision Log`
  (`- D-N: <one-liner>`) is addressable as `@/charter/D-N`; the full entries sit
  under `## Decision Details`. An issue cites a decision with the reused `per:`
  link namespace (`per:@/charter/D-N`).
- **Rejected:** A new dedicated link namespace for charter references — redundant,
  since resolution is by qualified id and `per` already carries decision links
  unambiguously; and leaving the charter as unaddressable prose — decisions could
  then be neither cited nor machine-validated, so a dangling reference would go
  undetected.
- **Reasoning:** Reusing the proven markdown-first kind machinery (the
  `definition` kind precedent) turns every logged decision into a citable,
  `jit validate`-checked anchor with no new engine surface. The bullet-index /
  details split keeps the addressable rows short and stable while the full
  rationale stays readable below them.
- **Date:** 2026-07-07

### D-8: Profiles apply once and git keeps their history

- **Chosen:** v1.0 ships profile packages that are rendered into a repository
  once. A package is an offline directory or a packed archive; two ship:
  `jit-default` carrying the domain vocabulary a repository needs to be usable,
  and `jit-dogfood` carrying this project's workflow on top of it. Applying
  resolves the package's declared non-secret variables, composes packages in
  declared dependency order with the dependent package winning a key both
  declare, refuses two unrelated packages that declare one key differently, and
  publishes the result through one redo record (D-17). From then on the
  repository owns every value: editing it is always valid, and no ownership
  record, fingerprint, or drift check exists. `jit profile diff` reports where
  a repository differs from a package. Applying a newer version, or other
  variable values, refuses while the files it writes carry uncommitted changes,
  then writes the new rendering, and the adopter keeps local edits through git.
  The profile operation's event records what was applied. Package authors edit
  the manifest directly, and pack and add exchange packages. Remote package
  registries remain deferred.
- **Rejected:** An ownership lifecycle: durable ownership records with base
  fingerprints, three-way publication, conflict and divergence classes with
  remedies, capture back into the owning package, reconfigure, and upgrade. It
  keeps two copies of every value in sync and makes routine acts fail: a newer
  package cannot change a contributed value the adopter never touched, and
  recovering from an in-place edit takes a capture and an apply together. Also
  rejected: layering package defaults under repository overrides, which leaves
  `.jit/` an incomplete description of the configuration agents read;
  generating `.jit/` from packages, which makes editing `.jit/` an error; and
  dropping profiles, which leaves the dogfooded workflow hard to install.
- **Reasoning:** Drift reported on an edited profile-owned file comes from the
  ownership record, not from applying once: without a record an edit is an
  ordinary change, and git already shows and restores it. A newer package
  version then needs no merge engine in jit:
  written over a committed tree, it leaves every difference in git's view, and
  the adopter keeps what they changed. Core commands still work without git
  (D-4); there, `jit profile diff` is the comparison to read before applying.
- **Consequences:** The ownership machinery is deleted rather than repaired:
  applied-profile records, claims and fingerprints, profile validation and its
  checks inside `jit validate`, three-way publication, conflict remedies,
  capture's reconciliation, reconfigure, and upgrade. No released record format
  exists, so a repository holding applied-profile records drops them with no
  migration boundary (`@/inv/canonical-cutover`).
- **Date:** 2026-07-14, revised 2026-10-15

### D-9: Cut redundant release surfaces, not product capabilities

- **Chosen:** Preserve the CLI, server/API, web UI, and MCP server as supported
  capabilities while removing packaging topologies, duplicated instructions,
  and compatibility surfaces that provide no distinct user outcome.
- **Rejected:** Blanket feature cuts to meet a date, which would make v1.0 less
  capable; and retaining every existing delivery shape, which multiplies
  testing, security, and documentation cost without equivalent adopter value.
- **Reasoning:** Production readiness is a coherence exercise. A smaller number
  of supported paths can be tested and documented end to end while the actual
  product surface remains available.
- **Date:** 2026-07-14

### D-10: One supported Docker topology

- **Chosen:** Ship one production Docker image in which the Rust server serves
  both the API and the built web UI. The supported Compose example runs that
  single service against a bind-mounted repository at `/repo`, with `.jit/` and
  linked project documents kept in their repository context.
- **Rejected:** Separate API and web images, a CLI image, and the current
  all-in-one image. They duplicate native CLI distribution, split one product
  deployment into avoidable services, or advertise processes and proxy routes
  that are not actually supervised as one production service.
- **Reasoning:** One image has a clear runtime contract, correct PID 1 and signal
  behavior, one health check, one repository mount, and one smoke-testable user
  path. Native binaries remain the primary CLI distribution and MCP retains its
  own package distribution.
- **Date:** 2026-07-14

### D-11: Zero known dependency advisories at release

- **Chosen:** Resolve every advisory reported by the Rust, web, and MCP
  production-dependency audits before v1.0. Audit jobs fail hard, use no blanket
  allowlists, and are required by the release workflow.
- **Rejected:** Advisory-only CI, `continue-on-error`, install fallbacks that
  hide audit failures, and carrying known advisories into v1.0 with a later-fix
  note.
- **Reasoning:** A stable release cannot claim production readiness while known
  vulnerable or unmaintained dependency paths are accepted by automation.
  Removing or replacing a dependency is part of fixing the gap when an in-place
  upgrade is unavailable.
- **Date:** 2026-07-14

### D-12: Current-stable MSRV for v1.0

- **Chosen:** Rust 1.97 is the v1.0 MSRV because it is the current stable release
  on 2026-07-14. CI builds and tests the workspace with exactly the declared
  MSRV; if stable advances before the v1.0 tag, the declaration is refreshed so
  it is never more than one stable release behind.
- **Rejected:** A stale conservative MSRV maintained without evidence, which
  increases compatibility burden; and an unpinned `stable`-only policy, which
  does not state or test the actual minimum compiler contract.
- **Reasoning:** A recent explicit compiler baseline reduces dependency and CI
  complexity while remaining reproducible for adopters and release builders.
- **Date:** 2026-07-14

### D-13: Canonical documentation homes instead of repeated prose

- **Chosen:** Each adopter-facing workflow or volatile fact has one canonical
  documentation page. README, installation, deployment, and component guides
  provide audience-specific entry points and link to that source instead of
  restating commands, matrices, or guarantees.
- **Rejected:** Keeping near-identical walkthroughs in several files, which
  makes every release change a multi-file synchronization task; and deleting
  useful discoverability, which would make concise documentation harder to find.
- **Reasoning:** Linking preserves navigation while pruning maintenance cost and
  enforces `@/inv/single-source-prose` across the public documentation surface.
- **Date:** 2026-07-14

### D-14: The v1.0 tag consumes every v1.0 epic

- **Chosen:** The task that cuts the `v1.0.0` tag depends on every epic under
  the v1.0 milestone, and each reaches a terminal state before the tag is
  created. The dependency graph is the list; this entry names none. Release work
  consumes the delivered contracts without changing or duplicating them.
- **Rejected:** A hand-kept list of epics here, which goes stale as epics join
  or close (`@/inv/single-source-prose`); intermediate checkpoints created only
  to make a dependency terminal; and copying an upstream epic's work into the
  release container, which creates competing ownership.
- **Reasoning:** The DAG already expresses the ordering. Planning and release
  hardening proceed while upstream epics finish, and the tag waits for all of
  them, so v1.0 ships the simplified, consistent surface rather than the one
  those epics replace.
- **Date:** 2026-07-15, revised 2026-10-20

### D-16: One tag-triggered workflow publishes one GitHub release

- **Chosen:** v1.0 publishes a single GitHub release, produced by one workflow
  that reacts to a maintainer-pushed annotated tag. That workflow runs the normal
  validation suites and the blocking audits on the tagged commit, builds the
  Linux x86_64 musl archive and the MCP tarball, smoke-tests the extracted
  binaries, and publishes the release with checksums, license texts, and release
  notes. Package-registry and container-registry publication stay out of v1.0, so
  the release requires no stored publishing credential and no registry account,
  and the supported container path is an image the operator builds from the
  repository.
- **Rejected:** A multi-workflow candidate-publication protocol built around an
  immutable candidate escrow, versioned transition ledgers, a fixed-ref tag
  authority primitive, and reconstruction from expired evidence. It is bespoke to
  a single version rather than reusable across releases, it manufactures the
  irreversibility it defends against by requiring immutable releases before the
  tag, and its ongoing cost — protected environments, a repository App with
  write authority, and hosted cross-workflow fixtures — outlives the one release
  it serves.
- **Reasoning:** The failure modes that protocol addressed are real but cheap
  here. The project has no downstream consumers and no prior tags, and the
  release has one atomic publication target, so recovery from a botched
  publication is deleting a tag and cutting another one. The supply-chain
  properties worth keeping — blocking audits, full-SHA action pins, and a smoke
  gate ahead of publication — are retained directly; the transaction protocol
  wrapped around them does not amortize across a single release. Distribution
  breadth is a separate decision, taken once the release path itself is proven.
- **Date:** 2026-07-29

### D-17: Mutations commit through a redo record over the files they write

- **Chosen:** An issue mutation's cost scales with the files it writes, never
  with the event log or other project history
  (`@/inv/history-independent-cost`). The repository lock serializes
  writers of repository state; machine-local control files (worktree identity,
  server pid and log, claims) stay outside the lock and the record. A mutation
  reads the registries and the issues its derivation consults, plus the plan
  documents a transition rule reads; issue-linked documents stay with
  validation. Immediately before commit it compares the live bytes of every file
  it writes with the bytes it read, and checks the event log's length and tail,
  returning a retryable conflict on any difference. Its commit point is one
  synced redo record under the data root's gitignored `tmp/`, holding each
  directory it makes that no other operation's path lies beneath, the complete
  new bytes and mode of each written file, each deleted path, and the event
  append as an offset and its bytes. Every record appends an event, so the
  event log's length counts the repository's commits. Paths are relative to the data root or the
  worktree, so projections, profile assets, and archived documents publish
  through the same record. Applying the record makes each directory, replaces
  each file by temp-file and rename, removes each deleted path, writes the
  append at its offset, and deletes the record. Opening a session replays a leftover record
  idempotently. `jit init` creates an absent data root through a small publisher
  of its own (a synced stage directory and a no-replace rename), because no
  `tmp/` exists before it, and writes the data root's `.gitignore` naming
  `tmp/`. The change leaves the storage layer with less code than it has now.
- **Rejected:** Keeping the rollback kernel and making its hashing cheaper, which
  still rewrites the whole event log on every mutation and keeps the code;
  independent atomic writes of the issue file and the event line, which let a
  crash leave an issue changed without its event (`@/inv/event-log`); dropping
  the preimage check, which lets jit and a concurrent `git checkout` or editor
  silently overwrite each other; and revalidating every file a mutation read,
  which costs a full reread to catch staleness in files the mutation does not
  write.
- **Reasoning:** On an 876-issue adopter repository a label update fell from
  1.8 s to 110 ms once mutations stopped capturing documents and repeating
  captures, and the remainder is dominated by the old mechanism: the full
  event-log rewrite and about eight whole-file digests of it per publication,
  plus rereading and hashing every issue at apply. Coupled-state convergence and
  the concurrent-writer check are the guarantees worth keeping; a redo record
  over the written files delivers both. After a crash before the commit point
  the old state stands, and after it the next session completes the new state,
  so no rollback, backup, or staging is needed. The accepted cost is that an
  external edit to a file a mutation read but does not write is not detected
  during that mutation; that makes one result stale, and corrupts nothing.
- **Date:** 2026-09-19, amended 2026-10-01

### D-18: Simplification is encouraged

- **Chosen:** A change that removes, unifies, or derives mechanism is preferred
  over one that adds it (`@/inv/one-computation`). When a defect, a friction report, or a feature request
  can be met by deleting a command, record, flag, or configuration key, by
  folding two mechanisms into one, or by deriving a fact the repository already
  states, that is the solution to choose, and its plan names the code and
  procedure it removes. Reversing or narrowing an earlier decision to reach a
  simpler design is legitimate, and is recorded here as an amendment.
- **Rejected:** Meeting each reported friction with a new feature, which grows
  the surface an agent must learn with every fix; and keeping a mechanism
  because an earlier decision chose it after the reasoning behind it stopped
  holding.
- **Reasoning:** The primary user is an agent operating the tracker from its
  documentation (Vision), and every mechanism adds commands, records, and
  failure modes that agent must learn and recover from. The friction a
  downstream execution lead reported on 2026-10-15 came mostly from mechanisms
  interacting: two gate-verdict reuse paths that disagreed about commits, and
  profile ownership records kept in sync with the registries they described.
  Before v1.0 no released format constrains deletion
  (`@/inv/canonical-cutover`), so simplifying now is cheapest.
- **Date:** 2026-10-15

### D-19: Reads never scale with project history

- **Chosen:** The storage layout addresses per-key data directly: reading one
  issue's state, gate results, or lease touches files sized by that key, never
  the whole history (`@/inv/history-independent-cost`). The event log, the claims log, and gate-run history are
  append-only records, read only by commands that report history. The layout
  changes to make this hold; no migration boundary exists before v1.0.
- **Rejected:** Derived indexes over the current layout, which add files that
  must stay coherent with their sources; and periodic compaction, which only
  bounds cost between compactions.
- **Reasoning:** D-17 made writes independent of history; reads are the
  remaining cost an agent pays as a project ages. Restructuring removes the
  scans instead of maintaining structures that hide them (D-18).
- **Date:** 2026-10-20

### D-20: One computation per capability

- **Chosen:** Each capability is computed one way (`@/inv/one-computation`). Validation computes one
  report over the captured repository and filters it for an issue, a scope, an
  explanation, or a gate checker. A preview runs the same capture and
  derivation as its operation, read-only. A rule, derivation, or parser exists once and every
  caller goes through it.
- **Rejected:** Scoped or preview variants that reimplement part of the full
  computation for speed or convenience. They drift: preview and apply disagree,
  and a per-issue view becomes slower than the whole report it approximates.
- **Reasoning:** Consistency is proven once, against the one computation
  (`@/inv/convention-convergence`), and every view inherits it.
- **Date:** 2026-10-20

### D-21: git through the CLI, from one storage-owned module

- **Chosen:** Every git access goes through one storage-owned module that runs
  the git CLI. The libgit2 binding is removed. Repository layout facts are
  detected once per invocation and passed down. Core commands still work
  without git (D-4).
- **Rejected:** libgit2 everywhere, which keeps a large dependency, its
  certificate loading on every read, and its advisory surface (D-11); and a
  module hiding both backends, which keeps two mechanisms.
- **Reasoning:** jit needs a handful of git facts per invocation. One spawn per
  needed fact through the tool adopters already have is the smaller, uniformly
  testable mechanism (D-18).
- **Date:** 2026-10-20

### D-22: Reads never wait on writers

- **Chosen:** Reads never wait on writers. A read captures without locks and is
  admitted only when no redo record was present and the event log did not grow
  across its capture; it retries a bounded number of times and then reads under
  the repository lock, which also completes a leftover record. Every redo record
  appends at least one event, so the log's length is the repository's commit
  counter.
- **Rejected:** A shared/exclusive repository lock, which still blocks readers
  on writers and lets a stream of readers starve writers; and re-reading the
  read set to validate a capture, which is unsound when a freed inode is reused
  for bytes that return to a prior value.
- **Reasoning:** Many agents read one repository while others write it. A read
  that serializes behind every writer and every other reader makes the slowest
  mutation everyone's latency. The admission check reuses the record and the
  event log that D-17 already maintains, so concurrency adds one check rather
  than a lock mode (D-18).
- **Date:** 2026-10-24

### D-23: Retire the bundled MCP server completely

- **Chosen:** Remove the MCP server package and its exclusive code, dependencies,
  tests, configuration, documentation, CI jobs, security audits and release
  artifacts. The CLI retains its JSON and schema contracts; the server/API and
  web UI remain supported. Active plans, criteria and gate bindings reflect the
  retirement. Historical decisions and completed-work evidence remain history.
  This supersedes D-9's MCP support commitment and the MCP-specific portions of
  D-10, D-11 and D-16.
- **Rejected:** Continuing to maintain and publish the adapter without a concrete
  adopter need, or retaining compatibility stubs and dormant release paths.
  Both preserve a second surface that must track the CLI without adding tracker
  capabilities.
- **Reasoning:** The adapter executes the CLI; its distinct capability is access
  from MCP-only clients. The owner explicitly chose complete retirement.
  Removing that maintenance burden follows D-18. A future demonstrated need can
  justify a new thin adapter over the CLI contract; git preserves the old code.
- **Date:** 2026-11-05

### D-24: State the Git-hook installation prerequisite explicitly

- **Chosen:** Core tracker operations remain usable without Git. In addition to
  the claim and lease requirements in D-4, Git-hook installation requires a Git
  checkout and reports the same typed Git-requirement error outside one. This
  supersedes D-4's claim that only claim and lease commands require Git; it does
  not add a Git prerequisite to other commands or change their behavior.
- **Rejected:** Keeping an exclusive exception list that contradicts hook
  installation, or making hook installation pretend to succeed without a Git
  checkout.
- **Reasoning:** Installing a Git hook is inherently a Git operation. Documenting
  its existing prerequisite aligns the charter, user guarantees and common error
  contract without weakening the Git-optional core.
- **Date:** 2026-11-05


### D-25: Reads return a retryable conflict instead of waiting on writers

- **Chosen:** A read captures and admits without acquiring a repository write lock or performing recovery. After bounded retries it returns a typed retryable conflict; it never falls back to a writer/session lock. Multi-root reads admit the entire capture. Explicit recovery and mutation recovery retain D-17 semantics. This supersedes only D-22’s lock-taking read fallback.
- **Rejected:** Taking a repository lock after contention, including coordinated multi-root locking: it blocks readers and adds recovery/lock-order machinery to reads.
- **Reasoning:** The owner explicitly chose nonblocking reads. Bounded conflicts preserve coherent observations and predictable contention behavior through one shared read mechanism (D-18/D-20).
- **Date:** 2026-11-05

### D-26: Redo records bind worktree writes to their original root

- **Chosen:** A redo record with worktree operations carries one typed binding
  to the committing session's absolute, no-follow root path and filesystem
  identity. Data-only records need no worktree binding. Recovery validates the
  original root before any replay write and completes the record there before
  selecting a new configured or environment-supplied root. A missing, moved,
  replaced or symlinked original root produces a typed failure and leaves the
  record intact. Recovery selects locks from a tentative record observation,
  then revalidates under the existing lock order before replay. Reads retain
  D-25 admission and never recover or take writer locks. The revised design
  must prove configuration-to-layout admission before implementation.
- **Rejected:** Rebinding through current configuration or environment, which
  can replay into the wrong repository; storing absolute authority per operation,
  which repeats one root across the record; and a sidecar or guessed relocation,
  which introduces another authority or cannot prove the original target.
- **Reasoning:** D-17 commits particular file changes, not paths whose meaning
  changes on restart. One binding in the existing durable record preserves that
  authority with no second recovery mechanism (D-18/D-20). The record is local
  recovery state; repository configuration remains portable.
- **Date:** 2026-11-05

### D-27: Recovery completes committed work before write policy governs new work

- **Chosen:** Mutation and explicit-recovery startup complete an already committed
  redo record under D-26 before evaluating linked-checkout write policy for new
  work. Recovery preserves the original event and override-audit bytes; it does
  not authorize a new mutation or create another override event. After recovery,
  the shared policy evaluates coherent recovered configuration and the invocation
  override before opening the new mutation session. With no pending record,
  refusal still precedes mutation locks and writes. With a pending record, only
  completion of that older commit may precede refusal. Reads retain D-25 and
  never perform recovery. This explicitly narrows the former unconditional
  refusal-before-recovery guarantee.
- **Rejected:** Reconstructing a declaration postimage solely to authorize replay,
  which adds a second bootstrap view; blocking recovery on current write policy,
  which can strand an already committed change; and reading partially applied
  configuration for policy, which makes the result depend on the crash point.
- **Reasoning:** D-17's durable commit already authorizes its recorded writes.
  Policy governs the next mutation, not whether that commit finishes. Separating
  these boundaries preserves one replay mechanism and one policy computation
  (D-18/D-20), with D-26 retaining original-target validation.
- **Date:** 2026-11-05

### D-28: A separate-store layout beside the in-repository store

- **Chosen:** Tracker state may be versioned in its own Git repository, mounted
  at `.jit/` of the code repository's primary checkout, ignored by the code
  repository, and shared by every checkout. Store history is one commit per
  landing, made by the landing script under the repository write lock. The
  in-repository layout of D-1 stays supported and unchanged. jit discovers the
  store and its code checkout through the git CLI (D-21) and reads no store
  history; core commands stay Git-optional (D-4).
- **Rejected:** An engine commit after every mutation, or a configured
  post-mutation hook: the commit costs time proportional to the store's record
  count (`@/inv/history-independent-cost`) and adds a second, interruptible
  step after the atomic publication. A store per checkout (issue aeafc378),
  which splits one project's state across branches. Selection through
  environment variables (issue ba7aa27a), which costs every shell and agent an
  export.
- **Reasoning:** Many checkouts and agents work one project concurrently. One
  store mounted at a derived location gives them a single state with no setting
  to keep, and its history costs one commit per landing instead of one per
  mutation.
- **Date:** 2026-11-15

### D-29: A gate verdict is repository data; its run record is evidence a repository may declare machine-local

- **Chosen:** The gate state in an issue record (status, latest run id,
  updater, timestamp) is the verdict and is always repository data. The run
  record under `gate-runs/` is the evidence behind it: repository data by
  default, machine-local when `[storage].gate_run_records = "machine-local"`
  declares it so, in which case the data root's engine-owned ignore region lists
  `gate-runs/`. Readers report a gate whose named run record is absent with the
  verdict from its gate state and mark the record absent; validation, not
  readers, decides whether the absence is a defect, reporting a
  `gate-run-reference` error for repository-data run records and nothing for
  machine-local ones. Run history, verdict reuse and gate evaluation treat an
  absent run record as no recorded run. This replaces the rule that showing an
  issue whose gate state names an absent run fails.
- **Rejected:** Keeping every run record as repository data, which forces an
  adopter that classes run output as execution logs to commit it or to see every
  gated issue fail to show and validate in a fresh clone. Moving the verdict out
  of the issue record with its run, which makes gating depend on evidence a
  checkout may lack. Readers that fail on absent evidence, which makes a
  machine-local declaration unusable.
- **Reasoning:** Run records grow with every run and rerun, and adopters class
  them as execution logs that are never committed. The verdict in the issue
  record carries what gating needs, so a store that commits verdicts but not run
  output stays complete for readiness and completion in every checkout.
- **Date:** 2026-11-16

### D-30: A store kept in its own Git repository holds its claims control plane and every checkout's identity

- **Chosen:** A data root that is the top level of its own repository (D-28)
  keeps the claims control plane (lease records, `claims.seq`, `claims.jsonl`,
  `locks/claims.lock`) in its machine-local `control/` directory, `.jit/control/`
  for the mounted store, which the data root's engine-owned ignore region lists
  in every layout. Every checkout's identity lives there too, keyed by the
  checkout's top-level path, so a checkout at a new path gets a new identity and
  jit writes nothing under the code repository's Git directory. The
  in-repository layout (D-1) keeps `<common dir>/jit/` of its checkout, and a
  data root outside every repository keeps that of the code repository holding
  the invocation, each with its identity rules. jit never reads the old
  location and contains no migration code. Claims state left in the old
  location is abandoned, and agents re-acquire their leases. Each checkout
  receives a new identity on first use.
- **Rejected:** Keeping the control plane in the code repository's `.git/jit/`,
  the reported defect: jit writes its lock state into a repository whose
  history it never owns. The store repository's `.git/jit/`, which still writes
  jit's lock state into a `.git` directory, the placement the adopter's owner
  objected to, while the data root already holds machine-local state under an
  engine-owned ignore region.
- **Reasoning:** Leases coordinate the checkouts that share one store, so the
  store is their natural scope. An adopter running this layout found every
  claims and identity file under the code repository's `.git/jit/`, and its
  owner stated that jit's lock state has no business in a `.git`. The data root
  already reserves an ignored scratch directory; a second reserved, ignored
  directory keeps the leases and the identities they name with the store
  without touching any Git directory.
- **Date:** 2026-11-19


### D-31: jit ships no Git hook and no branch-drift check

- **Chosen:** Remove `jit validate --branch-drift`, the shipped pre-commit hook
  and `jit hooks install`. Claims and leases are the only commands that require
  Git, as D-4 states. This supersedes D-24, whose prerequisite has no remaining
  subject.
- **Rejected:** Keeping both comparisons on a declared base-branch key, which
  adds a configuration key and an effective-configuration read for a check no
  CI workflow or gate runs. Keeping only the hook on that key.
- **Reasoning:** With the gate-registry guard removed, the hook's one function
  is the drift check on staged configuration, and that check is
  `git merge-base --is-ancestor <base> HEAD`. A repository that wants it writes
  that line in its own hook. Under D-9 the hook is a wrapper over one Git
  command, so removing it removes no product capability, and D-18 prefers
  deleting a guard to rewiring it.
- **Date:** 2026-11-21


### D-32: Issue documents live at a stable path in the data root

- **Chosen:** Each issue owns one directory, `<data root>/docs/<short_id>-<slug>`,
  or `<data root>/docs/<short_id>` for an issue stored without a slug. The name
  reads only the short id and the slug stored at creation. One configuration
  key may relocate the `docs` root into the code checkout; it is the only
  documentation path setting. The engine names and lists the directory and
  never writes, moves or deletes anything in it, so a state change never moves
  a document or rewrites a reference. Files in the directory are the issue's
  documents without a reference; a reference names a document elsewhere.
- **Rejected:** Archive relocation: keeping open work under development areas
  and moving each completed container's documents into an archive tree. Every
  move rewrote references and broke the relative links of documents that cited
  one another, and placing a file required inferring its owner from file-name
  prefixes, links or container membership.
- **Reasoning:** The issue's state already records its lifecycle, so a path that
  also encodes it is a second copy that drifts. In this repository the
  relocation machinery left 74 broken links on archived documents and needed an
  archive planner, a retirement pass and per-area configuration. A stable path
  removes that mechanism (D-18), lets every link and reference stay valid
  forever, and keeps a document's location a pure function of its issue record.
- **Date:** 2026-11-21

### D-33: jit supports Linux only

- **Chosen:** Linux is the one supported platform. The sources, scripts, CI and
  documentation carry no branch for and no mention of another operating
  system.
- **Rejected:** Keeping other platforms compiling without supporting them. No
  gate or CI job built the Windows target, so that build broke unnoticed after
  issue 661e35c9 repaired it, while every platform-dependent mechanism (locks,
  signals, atomic publication, file identity) kept a second, untested branch.
  Supporting further platforms fully, which needs a CI target and a release
  artifact per platform that no adopter has asked for.
- **Reasoning:** A branch that nothing builds is a claim nobody checks. Stating
  one platform removes the untested branches (D-18) and lets
  platform-dependent mechanisms use Linux primitives directly.
- **Date:** 2026-11-22

### D-34: A last gate pass completes an issue from `in_progress` or `gated`

- **Chosen:** A pass that clears an issue's last unpassed gate completes the
  issue from `in_progress` as well as from `gated`. The completion is the one a
  `done` request makes: the same rules, dependents' readiness corrections and
  events. A rule that blocks it is reported, and the issue keeps its state.
- **Rejected:** Completion only from `gated`, which leaves an `in_progress`
  issue whose gates all passed in progress until a separate state request.
- **Reasoning:** An adopter's leads assumed the last pass completes the work
  and found issues left in progress after every gate passed. A pass that
  clears the last gate already meets every gate condition a `done` request
  checks, so requiring that request adds a step without adding a check.
- **Date:** 2026-11-22

### D-35: Retire the Docker image

- **Chosen:** Remove the Dockerfile, the Compose example, the image workflow
  and its contract test, the Podman smoke script, and the container sections
  of the documentation. The `jit-server` binary from the release archive,
  which embeds the web UI, is the one supported way to serve the API and web
  UI. This supersedes D-10.
- **Rejected:** Keeping the image as a build-from-source convenience. No
  release publishes it, no adopter is known to use it, and it carries its own
  toolchain pins, CI workflow, contract test, and documentation that must
  track the native server.
- **Reasoning:** The image ran the same `jit-server` the archive ships, against
  a bind-mounted repository, so removing it removes no capability (D-9).
  Removing its maintenance follows D-18. A demonstrated adopter need can
  justify a new image; git preserves the old one.
- **Date:** 2026-11-28
