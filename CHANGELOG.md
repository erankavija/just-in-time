# Changelog

All notable changes to Just-In-Time (JIT) are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- **Adopter guide for a tracker store in its own Git repository.** Covers
  creating or moving the store, reaching it from linked worktrees, committing
  its history at landing, and a landing gate that holds dependents until merge.
  See [Keep the Tracker Store in Its Own Git Repository](docs/how-to/separate-store-repository.md).

### Changed

- **Each issue owns one document directory in the data root.** The directory
  is `<data root>/docs/<short-id>-<slug>`, or `<short-id>` alone, where the
  slug is chosen at creation (`jit issue create --slug`, batch entry `slug`) and
  stored on the issue; `[documentation] root` relocates the `docs` root.
  `jit doc dir <id>` takes no area and prints the absolute path; `jit doc list`
  labels each entry `owned` or `external`; `jit doc add` refuses a path inside
  the issue's own directory. Removed: `[documentation] issue_scoped_areas`, the
  `documentation-issue-scoped-areas` profile target, the template node
  `doc_area` field (`{container.dir}` always names the container's directory),
  and `jit doc conformance`.
  See [Issue document directories](docs/reference/configuration.md#issue-document-directories).

- **Gate evaluation checks the invoking checkout.** Checkers use the resolved
  code root and shared-store runs record its branch and commit. Evaluation from
  a different Git checkout refuses before running a checker or recording a run.
  See [Data and Worktree Roots](docs/reference/storage-format.md#data-and-worktree-roots).

- **Missing branch documents warn for shared stores.** Validation reports each
  unresolved unpinned document as a warning when the layout records a relocated
  code checkout. Whole-repository and per-issue validation name the issue and
  path; the in-repository layout and pinned references retain their checks.
  See [document reference validation](docs/reference/cli-commands.md#document-reference-validation).

- **`jit worktree info` reports roots without Git metadata.** Adds the resolved
  `code_root` alongside `data_root`; both remain available outside Git and
  before the first commit, while Git-dependent fields are `null`. See the
  [worktree reference](docs/reference/worktree-validate.md#jit-worktree-info).

- **`jit config set` checks the whole declaration set.** An edit is refused
  as an invalid argument when the edited configuration fails to assemble with
  the repository's other declaration files, such as an invalid
  `templates.toml` or `invariants.toml`; the error names the failing file and
  its cause. Before, only `config.toml` was checked.

- **Findings summaries stay on one stderr line.** Whole-repository `jit
  validate` prints a repository-integrity error, such as multi-line
  derived-state drift, in full in the stdout report and in
  `error.details.integrity_error`; stderr, the JSON `error.message`, and the
  report's `message` carry a one-line summary. Every findings summary escapes
  any control character it would carry, such as a line break in a `jit gate
  preset apply` preset name; that command's human report names the preset even
  when every target failed. See the
  [failure contract](docs/reference/cli-commands.md#cli-json-contracts) and
  [`jit validate`](docs/reference/cli-commands.md#jit-validate).

- **`jit validate --branch-drift` and `--leases` print failed checks on
  stdout.** Human output lists every check's line or failure details on stdout
  and carries a one-line summary of the failed checks on stderr. With `--json`,
  `error.message` is that summary and `error.details.validations` keeps each
  check's message. See
  [`jit validate`](docs/reference/cli-commands.md#jit-validate).

- **Archive citations are an advisory section beside the plan.** `jit archive
  document`, `jit archive container` (preview and `--execute`) and `jit archive
  candidates` report the in-content citations a relocation would break in an
  `advisory` section beside the plan instead of as `moving-path-citation` plan
  warnings. A preview or listing scans once after planning; an execution scans
  once per attempt before it writes, and a scan error aborts it with no write. A plan now derives only from its
  captured snapshot, so a preview equals the plan execution applies. A
  Markdown link, inline, angle-bracket or by reference, now cites the path it
  resolves to. See
  [Archive planning and execution](docs/reference/cli-commands.md#archive-planning-and-execution).

- **`jit doc check-links` reports real link lines.** Each link error and
  warning's `line` is the 1-based line where the link's destination is
  written, instead of `0`. See
  [`jit doc check-links`](docs/reference/cli-commands.md#jit-doc-check-links).

- **Search result paths are relative to the search root.** Each `jit search`
  result's `path` is relative to the `.jit/` data directory, and each
  linked-document match from the server's combined search is relative to the
  repository, rather than absolute, so a match path opens through the document
  routes. See [`jit search`](docs/reference/cli-commands.md#jit-search).

- **Every repository write appends an event.** A write that records no domain
  event, such as `jit config set`, `jit project render`, `jit validate --fix`
  repair or an export into the repository, now appends one `files_published`
  event naming the paths it writes, so the event log's length counts every
  commit. See [Event Log Tags](docs/reference/events.md).

- **Default validation rules apply when their rows are missing.** A repository
  that disabled a default by deleting its row sees that rule in force again,
  including with an empty or custom-only `rules.toml`. Config writes and
  `jit validate --fix` restore missing rows while preserving existing policy
  edits. To disable a default, set `severity = "off"` on its row; see
  [Validation](docs/reference/configuration.md#validation).

- **`jit doc check-links` exits `0` on warnings alone.** It exited `2` for
  advisory findings, which stopped `set -e` scripts and gates. It now fails
  (exit `1`) only on a broken link; warnings still appear in the output and
  the JSON result.

- **`jit doc show` and the server's document routes read through one core
  operation.** `jit doc show` reports the resolved short commit, as the server
  does, rather than echoing the requested reference. Document history outside
  a Git checkout, or before its first commit, is an empty list from both
  `jit doc history` and the server, and Git failures computing history are
  reported rather than hidden.

### Removed

- **The profile ownership lifecycle.** An applied package is now repository
  content, and git holds its history (`@/charter/D-8`): `jit profile list`,
  `validate`, `reconfigure`, `upgrade` and `capture` are removed with the
  applied-profile records, ownership claims, fingerprints and conflict remedies
  they served. A selector is a bare package directory path, so the `id:` and
  `path:` tags are gone, and a package's `origin` is its directory path.
  `jit profile show` prints a package's target set (`targets`) without the
  per-target `target_hashes`, and the package identity hash stays. Plan and
  apply report through one result, and a preview's `would_conflict` carries a
  `refusal`. A value a dependent package states wins at any depth, and
  packages with no dependency path between them that disagree are refused.
  Apply refuses with `PROFILE_UNCOMMITTED_TARGETS` while a path it would write
  differs from HEAD in a git repository, and `PROFILE_NOT_FOUND` is removed.
  Version requirements render normalized.

- **Inert configuration keys.** `[worktree] mode`, the `JIT_WORKTREE_MODE`
  environment variable, and the `[global_operations]`, `[locks]`, and
  `[events]` tables were parsed but applied by no command. `jit config show`
  and `jit config get` no longer report them, and `jit config validate` no
  longer checks `JIT_WORKTREE_MODE`. A `config.toml` that still sets them
  loads, and the values have no effect.

- **Transaction fields from profile and recover output.** `profile apply`
  no longer reports `plan_hash`, `transaction_id`,
  or the `warnings` list whose only entry was the transaction-cleanup-pending
  flag, and `profile apply --dry-run` entries no longer report `plan_hash`; a
  redo record has no digest to show, no journal directory to name, and no
  control directory to survive. No replacement identifier is emitted. The
  `jit recover` key `transactions_recovered` and its "Transactions recovered"
  line are now `redo_records_applied` and "Redo records applied", counting the
  leftover redo records the session open applied. The unreachable
  "repository absence restored" recover branch is gone.

- **The gate's ban on incremental compilation.** `scripts/cargo-ci.sh` exported
  `CARGO_INCREMENTAL=0` for every step, and three sites enforced that export: a
  runtime `incremental-state` verdict in the gate itself, a script-text check in
  `scripts/rust-build-budget.sh`, and two assertions in
  `build_profile_policy_tests.rs`. The ban rested on 19 GiB of incremental state
  measured on a tree of 140 integration targets and 712 test executables, and on
  the premise that a gate run compiles once and exits with no later rebuild to
  amortize against. The tree now reports 10 targets and 14 executables, and the
  runs that dominate its build cost are repeat runs against a warm target
  directory. Measured over the `clippy` and `suite-build` steps after one edited
  file, 54,409 ms with the ban against 25,299 ms without, at no cost to a cold
  run and about 3.9 GB of incremental state per target directory. The
  `incremental-baseline` and `incremental-state` steps, the three
  `scripts/cargo-ci-selftest.sh` scenarios that exercised them, and the
  `incremental=` field of the budget checker's summary line are gone with it.
  The workspace manifest's `[profile.dev]`/`[profile.test]`
  `incremental = true` is now the single declaration of the policy, and
  `build_profile_policy_tests.rs` still asserts it.

- **Build provenance, the stale-binary guard, and the disk-backed gate
  `TMPDIR`.** `crates/jit/build.rs` stamped a commit, a dirty flag, and a build
  timestamp into the binary; `jit --version` and `jit version --json` reported
  them; and a guard refused gate evaluation with exit code `10` and error code
  `STALE_BINARY` when the installed binary predated the tree under review.
  Proving that contract took three `#[ignore]`d tests that each compiled a whole
  crate into a fresh temporary target directory, which is why `scripts/cargo-ci.sh`
  moved `TMPDIR` off tmpfs onto a disk-backed cache directory for its entire run.
  Measured on one host at a single commit, that override cost the whole
  filesystem-heavy suite 104,285 ms against 18,341 ms on tmpfs — a 5.8x tax paid
  by every other test in the gate — while the suite itself took 116,971 ms of a
  192,994 ms gate. The guard's own remedy was a manual reinstall, which a stale
  binary made visible anyway. All of it is gone: the build script reads nothing
  ambient, `jit version` reports package, version, profile, and target,
  `scripts/install-jit.sh` is `cargo install --path crates/jit`, the
  `provenance` gate step and the `TMPDIR` override are removed, and exit code
  `10` no longer means a refusal on binary age.

- **The per-merge build guard.** `scripts/verify-commit-builds.sh` extracted a
  named commit with `git archive` and ran `cargo build --workspace` against it,
  and the worktree dispatch protocol ran it after every merge. `cargo build`
  compiles neither test targets nor dev-dependencies, so the guard passed a
  merge that broke only test code — observed here, where one branch changed a
  function's signature while another added a `#[cfg(test)]` caller of the old
  form — and passed a merge that compiled and failed when its tests ran; its
  implausibly short "cold build" was that blind spot showing. The protocol now
  runs the project's build-and-test gate on the merged tree, work that gate
  already performs, and states what a gate run does and does not establish about
  a merge commit. `scripts/cargo-ci-selftest.sh` seeds clean merges that break in
  each of those ways and asserts `scripts/cargo-ci.sh` reports them failing, so
  the replacement cannot silently go vacuous: substituting the removed guard's
  build-only command makes the self-test fail.

- **The configuration the binary wrote for a new repository.** `jit init`
  rendered a whole `config.toml` into every repository it created: a four-level
  type hierarchy, seven label namespaces, six item kinds, validation defaults,
  a development-area classification, and the commented guidance around them.
  None of it was asked for, and all of it is now declared by the `jit-default`
  profile package instead, so a bare initialization writes only what the engine
  derives from the repository — the schema version and the project name slugged
  from the directory — beside the empty gate and invariant registries, the event
  log, and the index. The rule set it derives shrinks with the registry it
  derives from: a repository declaring no namespaces and no type hierarchy
  receives the label grammar alone and the one schema projection that rule
  references. Such a repository is usable — it validates and accepts issues —
  and obtains a vocabulary by applying a package that declares one:
  `jit init --profile jit-default --from <path>` produces the configuration a
  plain `jit init` used to write.

- **The four named hierarchy presets, the `--hierarchy-template` flag, and
  `jit config list-templates`.** The presets (`default`, `extended`, `agile`,
  `minimal`) were a bundle of type names selected by name; the flag and the
  listing command existed only to select and enumerate them. All three are gone
  rather than left answering with an empty set, and `jit init --json` no longer
  reports a `hierarchy_template` field. An adopter who chose a taxonomy by
  asking the binary which ones existed now reads a package directory's
  `manifest.toml` and applies the one they want.

- **The compiled documentation-area classification.** `SHIPPED_DOCUMENTATION_POLICY`
  named this project's own development areas and supplied them to any repository
  whose `[documentation]` table omitted a key. An absent key now declares
  nothing, so no area name reaches a repository that never named one, and the
  generated `[documentation]` regions in `docs/reference/configuration.md` and
  `docs/reference/example-config.toml` are rendered from the `jit-default`
  package's own contributions.

- **The compiled-in workflow package and gate presets.** The binary carried the
  `jit-dogfood` workflow package and three gate presets derived from its plan
  template, and the dependency resolver could use those bytes as a last resort.
  Those routes are removed. Profile packages are read from directories inside the
  repository, and a dependency is resolved beside the package that declares
  it. The native archive
  supplies `packages/jit-default/` and `packages/jit-dogfood/`, so an adopter
  applies the package from the extracted directory, while gate names not
  supplied by a profile resolve from the repository's own `.jit/gates.toml`.

### Fixed

- **The build gate decides on the tree rather than on build-cache state.** Two
  of its steps read the machine instead of the change. `incremental-preflight`
  refused to run at all while `target/*/incremental` was non-empty — which any
  editor's rust-analyzer makes true continuously, in every checkout it has open
  — so a gate reported a policy breach for a directory no gate run produced, and
  the standing remedy was to clear that directory inside a lock before every
  run. What replaces it judges the ban instead of the directory:
  `incremental-state` asserts `CARGO_INCREMENTAL=0` in its own environment, the
  condition every compilation the run performed inherited, and fails when it
  does not hold. Entries that appear under the target directory — before the run
  or while it works — are reported against the baseline `incremental-baseline`
  records and decide nothing, because no filesystem comparison can attribute a
  write to a writer. The gate-run ban on incremental compilation is unchanged
  and still enforced in three places, now including that runtime assertion. Separately, the same commit's suite clocked 57,019 ms on a fresh
  target directory and 22,541 ms on a warm one, failing and passing the
  30,000 ms suite budget with 4512 tests passing either way; the documented
  remedy was folklore, to re-run and read the second number. Most of that gap
  was compilation the gate believed it had already taken out of the clock: a
  cargo-nextest setup script selected `-p jit` where the gate's build selects
  the workspace, and Cargo unifies features over the packages an invocation
  selects, so the suite resolved a second variant of its whole dependency graph
  and compiled 60 crates mid-run — 24,677 ms inside the measured span, on every
  fresh target. Setup scripts now reuse the workspace build's resolution, a
  policy test holds them to it, and the `suite-build` step additionally reads
  the executables it linked into the page cache. The same commit now measures
  27,723 ms cold against 22,571 ms warm and passes both, with the residual
  attributed to the suite's own first-run fixture construction
  (`dev/benchmarks/cold-warm-verdict-0708d692/`). Both steps' failures now name
  what they observed and what they compared it against.

- **A concurrency property decides on coordination rather than on how busy the
  host was.** The claim coordinator's concurrent-acquisition tests spawned a
  thread per issue and asserted every one was granted, but a thread reached the
  coordinator only through a lock wait measured in wall-clock seconds. A thread
  that was still queued when its wait expired failed a property about mutual
  exclusion for want of time, so the authoritative quality gate returned a
  different verdict for the same tree depending on what else the machine was
  doing — enough that the gate script capped its test threads below the core
  count to narrow the window, and named that proptest as the reason it
  serializes builds host-wide. An expired wait is now its own error type,
  `storage::lock::LockTimeout`, distinct from any answer the locked operation
  gave, and every concurrent-acquisition test — the two properties and the three
  example-based cases — treats it as "not there yet" and asks again. Load
  changes how many times a caller asks and nothing about what it is told, so the
  cap and both stated reasons for it are gone; the build lock keeps the reasons
  that survive, CPU oversubscription and peak RAM. The retry is bounded on the
  claimants' own progress rather than on a clock: it fails loudly when no
  claimant at all has been answered for thirty seconds, which is a stuck lock
  rather than a lost race. Two tests hold the separation deterministically by
  holding the claims lock until every claimant has been refused it, the
  condition an arbitrarily busy host produces on its own, and a third observes
  that a caller still queued for a held lock reports an expired wait and is
  granted the same claim once the lock is free. A survey of every remaining
  assertion in the gate's suite whose outcome could turn on host load, and the
  result recorded for each, is in `dev/archive/f3f7de97-guards-and-ergonomics/active/57675b68/`.

- **The shutdown drain property is proven against a server that breaks it.** The
  real-process graceful-shutdown case asserts that a connection stuck mid message
  received the whole drain deadline before the server retired it, reading the
  duration the server measured across its own drain. That comparison holds
  whatever the host is doing, and it held equally against a server that never
  drained at all, because nothing exercised the failure. `jit-server` built for
  its own tests now resolves the drain deadline through a fault-injection seam,
  and one case spawns that binary with no deadline at all: the same fixture, the
  same signal, the same forced close, and the same assertion, which must reject
  the log it produces. Neutralising either half — the seed or the comparison —
  makes that case fail. The seam is compiled only when the crate's `test-support`
  feature is on, which shipped builds resolve without.

### Added

- **A linked worktree without `.jit` finds the store its primary checkout
  mounts.** When discovery from a linked worktree stops at its `.git` without
  a store, the primary checkout's `.jit/` is selected if it is a store at the
  top level of its own Git repository, with no `JIT_DATA_DIR`; the linked
  worktree's top level is the code root, and `jit serve` serves that store. A
  `.jit/` the primary checkout tracks is never selected, and
  `REPOSITORY_NOT_FOUND` names the primary checkout's `.jit/` it probed. See
  [Data and Worktree Roots](docs/reference/storage-format.md#data-and-worktree-roots).

- **A store kept in its own Git repository works from the code checkout that
  mounts it.** A `.jit/` that is the top level of its own repository resolves
  as a relocated store, with no `[worktree].root`: the invoking code checkout
  supplies the code root, branch, worktree identity and lease directory, and
  the linked-checkout write policy does not refuse writes to it. Opened from a
  directory in no other checkout, it fails with `REQUIRES_GIT`. With
  `JIT_DATA_DIR` naming a store outside every checkout, a command run from a
  checkout subdirectory now takes that checkout's top level as its code root.
  See [Data and Worktree Roots](docs/reference/storage-format.md#data-and-worktree-roots).

- **An issue's documents include the files under its artifact directories.** A
  file under the directory an issue owns in a declared issue-scoped area is one
  of its documents by location, with no `jit doc add`: `doc list`, `doc show`,
  `history`, `diff`, `doc check-links`, and the server's document routes and
  search treat it as tracked. Artifacts a worker commits in a linked worktree
  are listed once the branch merges, with no tracker write. A derived document
  carries no pin, type, or label; an explicit link still attaches a path
  elsewhere or metadata. The server executor's `get_linked_document_paths` is
  now `get_issue_document_paths`.

- **Linked checkouts follow a declared write policy, and a linked store that
  diverged anyway is now discoverable and recoverable.** A state-mutating
  command inside a linked non-primary checkout previously wrote to that
  checkout's own `.jit/` store without comment, silently building a divergent
  history — the failure a field adopter hit, where issue and event records
  survived only on a dangling commit. Now the repository declares its stance as
  `write_policy` under `[worktree]` (`"refuse"` or `"allow"`; absent key and
  absent section both refuse), and under the refusing stance such an invocation
  fails with `LINKED_CHECKOUT_WRITE_REFUSED` before any write, lock, lease, or
  event append, naming the checkout, the stance, and both permit surfaces. A
  per-invocation `JIT_WORKTREE_WRITE_POLICY` override outranks the declaration,
  and an override that permits what the declaration would have refused appends
  a `linked_checkout_write_overridden` event in the same transaction as the
  mutation it permitted, so the mutation and its audit record land together or
  not at all. Issue deletion's standalone secondary-worktree refusal dissolved
  into this policy rather than surviving as a parallel rule. For stores that
  already diverged, `jit worktree store-divergence` reports — read-only, in
  both directions — the issue records and event history one checkout's store
  holds and the other does not, plus same-id records whose values conflict, and
  the multi-agent coordination guide now carries a lossless recovery procedure
  proven end to end by an executable journey test: preserve both sides, merge
  onto a retained branch, resolve the deterministic index conflict to the union
  of records, and confirm agreement with a clean re-run.

- **Machine consumers get the same failure guidance humans read.** A refused
  profile publication and a divergence report now carry structured
  `details` naming each conflicting or diverged target and its class. Gate evaluation durability — success
  reported only after the gate run, the issue gate status, and the event are
  durably recorded, on both the automated and the manual-attestation path — is
  now pinned by regression coverage that injects persistence failures and
  inspects the recovered repository from a separate process.

- **`jit profile diff` states what a selection would change before anything is
  published.** The command family could report a package and it could publish
  one, but nothing answered what publishing would do to this repository, so an
  adopter learned a decision by making it. `jit profile diff --profile
  <SELECTOR>...` now resolves the selection, closes it over the packages it
  depends on, and plans it through the same preparation a publication runs, then
  states every target and registry declaration each participating profile
  decided: the values it would create or update, the ones already exact, and the
  ones it cannot publish, each beside the packages that define it differently.
  A declaration is named by its semantic identity, as in
  `.jit/config.toml:map-entry:namespaces:workflow`, because that is how packages
  compose declarations: several of them contribute to one registry file and each
  declaration is decided on its own. The report writes nothing and exits `4`
  when any profile decided a target or a declaration that cannot be published,
  so it serves as a repository check; a package this repository has not applied
  is reported from its directory path, which is what lets an adopter inspect a
  package before applying it.

  The decision behind it is now complete rather than first-failure, for
  declarations as well as files. Composing a profile's targets used to stop at
  the first target it could not publish, and composing its declarations aborted
  on the first identity two owners defined differently — which meant a contested
  declaration could not be reported at all, because no plan was ever built. Both
  now decide everything they were asked about, the plan carries the whole
  decision, and one refusal reads it: a selection with three unpublishable
  targets reports three rather than revealing them one run at a time, and a
  contested declaration is stated by the report and refused by the publication
  from the same entry. The three single-conflict error shapes — including the
  semantic-composition conflict, which no longer exists — are replaced by that
  one refusal, and a refusal now renders its facts instead of debug-printing
  them: a package reaches a reader as who it is, and every refusal names what resolves
  it.

- **`jit profile pack` and `jit profile add` move a package as one verifiable
  file.** Sharing a package meant copying a directory, with nothing stating what
  was copied and nothing confirming it arrived whole; a truncated copy became a
  package that decoded and was wrong. `jit profile pack --source <DIR> --output
  <FILE>` now writes one uncompressed tar carrying one entry per package file
  beside its id, version, and the content digest that is already the package's
  identity, and `jit profile add --archive <FILE> --destination <DIR>`
  recomputes that identity from the extracted content and refuses an archive
  whose content does not reproduce it. Packing the same package twice produces
  byte-identical output, so an archive can be compared or checksummed without
  re-reading the package. The archive carries no directory entries — the
  publication builds the tree from the file paths — which is what makes what an
  archive holds a function of a package's file count rather than of how deeply
  its paths nest, so the bounds the read enforces hold for every package the
  package model accepts. The digest travels inside the archive: it establishes integrity, not
  origin. An arriving archive is read as untrusted input — an entry naming an
  absolute path or a parent-directory traversal, an entry that is not a regular
  file or a directory, an entry carrying an unexpected mode, and content past
  the package file or byte budget are each refused, the budgets against running
  counts while the archive is being read rather than after its bytes have
  landed. Every mode is compared and never adopted: a package file's against the
  mode its manifest declaration implies, and the metadata entry's and any
  directory entry's against the mode the archive format defines. Extraction produces a value in memory and the
  finished tree is published through one redo record, so a refused or interrupted add leaves no partially extracted package
  and an occupied destination is never published over.

- **A profile package is applied together with the packages it depends on.** A
  manifest could declare a dependency, and nothing read it: a package carrying
  only its delta over another applied against a repository missing the
  vocabulary it extends. Applying a package now resolves everything it declares
  a dependency on, transitively, and applies each before the package that
  declares it, so a delta package and a self-contained one produce the same
  repository. A dependency is looked for beside the declaring package's own
  directory, under the dependency's own id, — so one obtained directory of packages applies as a set without every
  member being named. Each applied package appends its own
  audit event, a package two others depend
  on is applied once, and re-applying a set that is already applied reports no
  work anywhere in it. Declared dependencies that close a cycle are rejected
  naming the cycle, and a dependency that resolves through no route fails the
  application naming the package that declared it beside the one that could not
  be found; both refusals are raised over the whole set before any of it is
  applied. `jit profile apply --json` therefore answers with the standard
  count-wrapped envelope, one result per applied package.

- **One native download now carries the `jit-dogfood` workflow package
  for offline profile application.** An adopter could previously download the
  native archive but still needed a second source to apply the workflow package
  offline; the archive now carries the package under
  `packages/jit-dogfood/`. The `jit` and `jit-server` binaries and both license
  texts remain at the extraction root, so the documented install step is
  unchanged. The published asset set and checksum file are unchanged because
  the package rides inside the archive they already cover.

- **The native archive now carries the default vocabulary beside the workflow
  package.** The extracted `jit-dogfood` package can therefore resolve and apply
  its `jit-default` dependency from `packages/jit-default/`, so one native
  download contains the complete profile set needed for offline application.
  Both package directories remain inside the existing native archive, so the
  published asset set and checksum coverage are unchanged.

- **A gate verdict is reused when its declared inputs are unchanged.** A quality
  gate runs once per issue, so several issues sitting on one repository state
  each paid for a whole-tree checker to re-derive an identical verdict; nothing
  in a run record supported avoiding it, because a gate pipeline dirties the
  tree by running and consecutive runs over one unchanged source state
  therefore disagreed about whether the tree was clean. A gate declaration now
  carries the repository files its checker reads, as a `[gates.inputs]` table of
  roots with glob exclusions — the same root-and-exclusion shape a profile
  manifest states its live sources in, and the same one the binary's own
  build-input inventory is now expressed as. Evaluating a gate that declares
  inputs digests their content first, over every file beneath a declared root
  that no declared pattern removes — an uncommitted source file changes what a
  compiler reads, and so does a file the ignore rules name, so both change the
  digest — and over content rather than modification times. The ignore rules
  are deliberately not consulted: they describe what a project declines to
  version, not what a checker reads, and material a checker really does read is
  routinely ignored, so letting them drop a path would leave the digest still
  while the checker's inputs moved. Generated material leaves a gate's inputs by
  being declared out, and naming a directory skips it whole. When a prior run of that gate recorded the same digest,
  the evaluation carries that run's verdict — passed or failed — instead of
  executing the checker. The reuse stays visible: the record names the run it
  was taken from, and `jit gate status --json` reports `inputs_digest` and an
  `origin` distinguishing `executed` from `reused`, so a container whose issues
  all report a passed gate is not read as that many independent verifications.
  Declaring inputs is what opts a gate in: a gate that declares none executes
  its checker on every evaluation, which is the right answer for a checker
  scoped to one issue or one that consults the clock, the network, or machine
  state, and `jit gate evaluate --force` re-executes a gate that would otherwise
  reuse.
- **A profile package declares the repository roots its live assets are drawn
  from.** Some of a package's assets are drawn from repository files the same
  repository also consumes at their working paths, and which directories those
  are was stated nowhere: the root set existed only implicitly, in the shape of
  the declared asset paths, so anything needing it — a step deciding which
  directories to watch, a check asking whether every live consumer was packaged
  — had to infer it or restate it. A manifest now carries one `[[live-source]]`
  entry per root, each with its own `exclude` list. Exclusions are shell-style
  patterns describing categories of repository material the package
  deliberately does not carry, because a literal list of those files would
  itself be a hand-maintained inventory: `*` stays inside one path segment and
  `**` spans segments, both matched against the repository-relative path. A
  root and an exclusion pattern are constrained types rather
  than free strings — a root that is not a relative path of ordinary segments,
  and a pattern that does not compile, are rejected where the manifest is
  parsed rather than by whichever consumer matches first — and a manifest
  declaring two roots that overlap is rejected as an invalid package, since a
  path beneath both would have two exclusion lists and no rule for choosing
  between them. The declaration is additive: a manifest carrying none parses
  unchanged and no existing key changes meaning. `jit profile show --json`
  reports it beside the assets it bounds, and the shipped `jit-dogfood` package
  declares the three roots its live assets come from.
- **A profile package is read from a directory on disk.** The package model
  validates untrusted external data — bounded file count and total size,
  rejected absolute, traversal, platform-prefix, control-character and
  backslash paths, a declared source that is absent, a package file no
  declaration claims, and a content address over the manifest and every path.
  `ProfilePackage` owns the bytes it validates, and
  `ProfilePackage::from_directory` walks a directory into one path-to-bytes map,
  so packages built from identical content agree in manifest and package hash. No defence is weakened for directory packages. The
  reader rejects a directory entry that is neither a regular file nor a
  subdirectory, and an entry resolving outside the package root — which is how a
  symbolic link out of the tree is caught before its content is used. Both are decided against
  the entry the walk opened rather than against its name, and every entry is opened
  without following links, and without blocking, against the directory handle
  that listed it: a name relinked out of the tree while the package is being
  read fails to open instead of substituting content from outside it, and a name
  replaced by a pipe or a device is refused by name instead of holding the read
  open waiting for something to write to it. A package directory that is
  absent or unreadable reports that filesystem failure instead of an invalid
  package, so a location that does not exist is not diagnosed as bad content.
  Where a package directory comes from is decided elsewhere; this is the reader.

- **A stale shipped-policy region in the adopter configuration documents fails
  the mechanical documentation checks.** Generating those regions made them
  right once; nothing kept them right, so a change to the shipped
  development-area classification left them correct-looking until someone
  reran the generator. `scripts/docs-check-shipped-policy.sh` joins the
  `docs-mechanical` fan-out as M7 and reruns
  `scripts/generate-shipped-policy-regions.sh` against a scratch clone of the
  repository under check, carrying that repository's uncommitted tracked
  changes so the comparison is against the working tree while every write lands
  in a temporary directory. Drift is the difference between the fixture's tree
  object before and after that run, so the check states no classification
  value, no region marker, and no target path: the generator owns all three.
  `scripts/docs-check-selftest.sh` covers a fresh tree and a seeded stale
  region. The
  `docs-mechanical` gate description no longer lists its members, so adding one
  cannot make it stale.

- **The normal validation suites are callable from another workflow.** `ci.yml`
  accepts `workflow_call` beside its branch-push and pull-request triggers, so
  a branch build, a pull request, and any workflow of this repository that
  calls it run one maintained definition of the repository-validation, Rust,
  exact-MSRV, MCP, and web jobs on their own commit. The call takes no input
  and no secret, so a caller cannot aim the suites at a different commit.
  `.github/workflow-contract.yml` gains a `callers.require_needs` declaration
  for that promise: a reusable workflow names the jobs a caller inherits, and
  the verifier then requires each of them to exist and to carry no `if:`
  condition, and requires every job a caller runs of its own to reach the call
  through `needs`. A caller job that calls another workflow of this repository
  is exempt, so sibling calls run beside each other. Case vectors under
  `test-vectors/workflow-contract/` cover an unrouted caller job, an absent
  and a conditional promised job, a caller obligation on a workflow nothing can
  call, and the conforming shape.

- **CI validates the repository's own tracked data.** A `repo-validate` job in
  `ci.yml` runs `jit validate` with no issue id — every rule over the whole
  repository plus the repository-integrity checks — against a full-depth
  checkout, since integrity resolves document references pinned to a commit
  that a shallow checkout cannot look up. It is one of the jobs a caller of
  `ci.yml` inherits.

- **`jit-server` shuts down gracefully instead of dying mid-connection.** The
  server awaited `axum::serve` bare, with no signal handling at all, so a
  `SIGTERM` from `jit serve --stop` (or Ctrl+C under `jit serve --fg`) killed
  the process wherever it happened to be: in-flight responses were truncated
  and the exit was a signal death rather than an exit status. On a registered
  Ctrl+C or `SIGTERM` the server now cancels one process-wide
  `CancellationToken` — cloned into the application state and from there into
  every live SSE stream, so `/api/events/stream` subscribers reach EOF instead
  of being held open behind their 15-second keepalive — and then establishes
  its sole five-second drain boundary. It calls `graceful_shutdown(None)` on
  the `axum-server` handle that owns the listener and connections to stop
  acceptance and allow an indefinite cooperative drain, so the port is
  released at once and ordinary connections get the full boundary to finish.
  At that boundary JIT samples the connection count and calls `shutdown()` to
  force-close only survivors. The process exits `0`, and its log records the
  signal, the deadline, the connection count at the signal and at expiry, how
  long the drain actually ran before it ended, the forced-close path, and clean
  completion.

- **The declared MSRV is checked against current stable and proven by a test
  run.** `scripts/rust-version-policy.py` derives the declaration from
  `cargo metadata` and the current stable release from the Rust release channel
  manifest, both at run time, and reports whether current stable is at most one
  minor release ahead of the declaration. Its verdict is one JSON object naming
  both versions, the distance between them, and the window that distance was
  judged against; an underivable version exits `2`, keeping an unmade
  comparison separate from a stale declaration. CI's `msrv` job takes the
  declared version from that command instead of grepping `Cargo.toml`, runs the
  window check, and then both builds and tests the workspace `--locked` on the
  declared compiler, so `axum-server`, `tokio-util`, and the rest of the
  committed lockfile are exercised there rather than only compiled.
  `docs/reference/release-policy.md` is the policy's canonical home and states
  the refresh procedure.

### Fixed

- **Archive destinations no longer repeat the configured development root.**
  Artifact paths beneath a document or container destination are now relative
  to `documentation.development_root`, so `dev/active/plan.md` archives as
  `<container>/active/plan.md` instead of `<container>/dev/active/plan.md`.
  Planning, execution, relinking, recovery, and reruns share that canonical
  derivation, and the repository's existing archive trees and live links have
  been migrated to it.

- **An archive preview's `moving-path-citation` warnings no longer fire on
  citations that already name the archived destination.** The scan matched a
  moving artifact's source path as a plain substring. Before the canonical
  archive-relative layout above, a destination repeated the entire source path
  after its root, so a citation corrected to that pre-cutover destination still
  contained the source path and still warned — with the column shifted by the
  length of the inserted destination root.
  Repointing a citation therefore never emptied the report, and the warning set
  could not be used as a work list. The scan now reports an occurrence only
  where the surrounding text names the moving path whole: text naming a longer
  path that ends with it warns for neither, whether it is the published
  destination, an unrelated root above it, a directory whose name ends with its
  first segment, or a longer file name past its end. A citation of the source
  path alone is still reported, at the column where that path begins.

- **`jit doc check-links` honours a document reference's commit pin.** It read
  the working tree for every reference, so a reference pinned to a commit whose
  file had since been deleted was reported `missing_document` — permanently, for
  every historical reference the archival workflow pins by design — while `jit
  validate` resolved the same reference at its pin and passed. Both commands now
  apply one rule (`crate::document::resolve_document_reference` over
  boundary-captured evidence): a pinned reference resolves at its commit and an
  unpinned one in the working tree with a `HEAD` fallback. A pinned reference is
  read at its commit throughout — file, assets, and internal links — so its
  neighbourhood resolves as it stood at the pin. A pin is a claim about Git
  history, so without Git a pinned reference is reported unresolved carrying the
  boundary's reason, the answer `jit validate` already gave; unpinned references
  still resolve from the working tree, keeping link checking usable without Git.

- **Graph-template application no longer leaves a node `ready` while a
  dependency it just wired blocks it.** `jit apply` added the edge, then read
  the dependent's dependency set back from the already-mutated map. When the new
  edge introduced no transitive redundancy the set compared equal to itself and
  a guard skipped the rest of the loop body — which held both the `ready →
  backlog` demotion and the `dependency-add` event. Applying the planning
  bracket therefore left the breakdown node and the container `ready` with unmet
  dependencies, and recorded neither event. The guard now exempts the dependent
  whose set grew, and both paths that mutate a dependency edge — `jit dep
  add`/`rm` and template application — derive readiness through the single
  domain helper `Issue::derive_readiness_correction`. `jit validate` reports any
  issue stored as `ready` while carrying unmet dependencies, and `jit validate
  --fix` demotes it to the state its dependencies imply.

### Removed

- **The legacy gate-verb aliases `pass`, `pass-all`, `check`, and `check-all`
  are gone.** Issue 949cd9d0 renamed these verbs to `evaluate`, `evaluate-all`,
  `status`, and `status-all` and kept the old spellings as silent aliases so no
  caller broke at rename time. This change drops the four aliases: invoking
  any of them now fails with clap's standard unrecognized-subcommand error,
  the same as any other unknown command. The short alias `eval` (for
  `evaluate`) is unaffected and continues to work. `jit gate --help` and the
  schema's `gate` subcommand listing now show only the canonical verbs
  (`evaluate`/`eval`, `evaluate-all`, `fail`, `status`, `status-all`, plus the
  configuration and inspection verbs), and in-repo docs and tests were swept
  to the canonical spellings.

- **The split API/web images, the CLI image, and every container registry
  publication are gone.** Docker support was four overlapping topologies —
  `docker/Dockerfile.api`, `docker/Dockerfile.web`, `docker/Dockerfile.cli` with
  their `docker/entrypoint.sh` and `docker/nginx.conf`, plus the root all-in-one
  image — wired together by a Compose file that ran three services against a
  detached `jit-data` volume at `/data`, and published by a workflow that pushed
  six image names to `ghcr.io`. Docker support is now the root `Dockerfile`
  alone: one `jit-server` process serving the API and the built web UI on port
  3000 against a whole repository bind-mounted at `/repo`, so `.jit/` and the
  documents linked from it keep their repository context. `docker-compose.yml`
  declares that one service, mounting `JIT_REPO` and running as
  `JIT_UID`:`JIT_GID`, which a deployment derives from the served repository's
  owner; unset, the service runs as the image's fixed `10001:10001`. The
  container workflow builds and runtime-smokes that image on pull requests and
  `main`, and pushes to no registry: the image is something an operator builds
  from the repository. `scripts/test-podman.sh` drives the same contract suite
  under Podman, and `scripts/validate-setup.sh`, `INSTALL.md`, and
  `docs/how-to/deployment.md` describe the repository-mount contract.

### Changed

- **Regenerating a generated artifact of this checkout has one invocation
  form.** Six of the eight generators were `#[ignore]`d tests beside their
  asserting sibling, reached by naming the ignored test on a cargo command line
  — one of them by setting an environment variable while running the assertion
  itself — while the other two were scripts, so a contributor who learned one
  shape could not regenerate anything using the other. Every generator is now a
  script under `scripts/`, named after its artifact and taking no arguments,
  printing one `updated: <path>` line per file it rewrote and then one `OK: …`
  summary, and exiting 0 when the artifact holds its rendered values, 1 when the
  render or the publication failed, and 2 when the run was refused or the
  environment could not support it.
  `crates/jit/src/generated_artifacts.rs` declares the set — each artifact's
  target, its entry point, and where its render lives — and the drift assertions
  cite the same declarations, so an assertion and the repair it names read one
  render. A generator whose values come from library code renders through the
  single `regenerate` example rather than one example apiece, and one whose
  values can only be read out of an already-installed binary keeps its render in
  its own script. `dev/index.md` states the convention.

- **The shipped development-area classification reaches the adopter
  configuration documents by generation.** `docs/reference/configuration.md`
  restated all three area lists by hand and `docs/reference/example-config.toml`
  carried a reduced illustrative subset, with nothing binding either to the
  constant `jit init` renders, so both drifted silently. Each file now carries
  one marked region — `<!-- jit:shipped-documentation-policy:begin/end -->` in
  the reference, `# jit:shipped-documentation-policy:begin/end` in the example
  — that `scripts/generate-shipped-policy-regions.sh` fills with the
  `[documentation]` table a throwaway `jit init` writes into a temporary
  directory, the one route to the shipped values that reads no policy belonging
  to this repository. The example configuration therefore ships the
  classification a fresh repository actually receives. Because that table comes
  from the installed binary rather than from the working tree, the generator
  establishes currency positively before writing — the binary must report a
  build commit, that commit must resolve in the repository being written to,
  and the binary must report itself current there — and refuses on anything
  less, since an unknown build commit, an unresolvable head, and an unrelated
  repository all produce the same silence as a current binary.
  `scripts/generate-shipped-policy-regions-selftest.sh` holds the regression
  evidence for idempotence, for byte preservation outside the markers, and for
  each refusal arm.

- **Installation, deployment, MCP, and release facts each have one documented
  home.** The installation guide carried the container deployment, the web
  bundle build, and the MCP install beside the native archive, while the
  README, the deployment guide, and the package READMEs restated pieces of
  each, so one command lived in several places and drifted independently.
  `INSTALL.md` now owns the published archive — download, checksum
  verification, and the version, target and profile `jit version --json`
  reports — plus the contributor build from a source checkout.
  `docs/how-to/deployment.md` owns the container deployment including building
  the image, and the web bundle `jit-server` embeds. A new
  `docs/how-to/mcp-integration.md` owns installing the released MCP tarball and
  starting it from a client, and the CLI reference's MCP section points there
  for setup instead of naming the package README authoritative.
  `docs/reference/release-policy.md` owns the product-version procedure and the
  release's complete published output — one GitHub release per version tag, no
  package registry, no container registry, no separate web bundle — and cites
  the compatibility record the version contract reads rather than absorbing it.
  Every command, artifact name, mount path, health URL and prerequisite on
  those pages names the workflow, manifest, or image definition that keeps it
  true. The entry points that carried copies route to those homes instead:
  `README.md` sent MCP adopters to the component directory and restated the
  native install walkthrough, and `mcp-server/README.md` carried its own
  install and client-configuration walkthrough; each now links the guide that
  owns the workflow, while README keeps the product overview and the preferred
  quickstart and the package README keeps its component architecture.

- **The documentation gate fails when a canonical home rots.**
  `docs-mechanical` gains a fourth check, `scripts/docs-check-canonical.sh`
  (M6), over the canonical-home manifest `scripts/docs-canonical-homes.toml`.
  Each entry binds one adopter-facing fact to the page that owns it, the
  literal an adopter acts on, and the automation carrying that literal: the
  check reports MISSING when the home, its anchor, its statement, or its
  navigation link is gone, STALE when a source stops carrying what the page
  states, and DUPLICATE when a second scanned page states the same literal. Its
  scan covers the adopter documentation root together with the entry-point and
  component pages a reader arrives through — `README.md`,
  `mcp-server/README.md`, `contrib/README.md`, and `AGENTS.md` — since a copied
  adopter workflow otherwise hides exactly there. Where a contributor file
  legitimately spells the same literal for a different purpose, a
  `[[fact.binding.exempt]]` entry states the path and the reason, and an
  exemption whose page stops stating that literal is itself reported. The
  orchestrator appends every declared home to the resolved footprint, so the
  link and citation checks reach a canonical page outside the adopter
  documentation root — the installation guide is one. Each defect class is
  seeded and reverted against an isolated fixture repository in
  `scripts/docs-check-selftest.sh`.

- **The release is published by one tag-triggered workflow.** `release.yml`
  packaged binaries on any `v*` tag: it ran no validation suite and no security
  audit, never started what it packaged, carried no license text, and rendered a
  hand-written body advertising an npm install it never performed. Two workflows
  replace it. `release-publish.yml` answers a version tag alone, under a
  non-cancelling concurrency group that keeps two release runs from overlapping.
  It calls `ci.yml` and `security-audit.yml` on the tagged commit, builds and
  smokes every artifact downstream of both, verifies that the tag is annotated
  and names the version the manifests declare, and then creates one GitHub
  release carrying the Linux x86_64 musl archive, the MCP tarball, a SHA-256
  file covering both, both license texts, and `docs/release-notes/v<version>.md`
  as its body — reaching no package registry and no container registry, and
  creating, moving and deleting no git ref. `release-artifacts.yml` owns the
  build: the web bundle is a predecessor of the native build, since
  `crates/server/build.rs` embeds whatever `web/dist` holds when `jit-server`
  compiles and substitutes an empty stub when it is absent, and the smoke job
  extracts the archive into a clean prefix, runs `jit version`, `jit init`, the
  profile quickstart and the `--json` and `--schema` surfaces, and reads the
  document the archived server actually serves. That workflow also runs on every
  pull request, so the artifact path is exercised continuously rather than first
  on the release tag, and it holds no publication step for a pull request to
  reach. `.github/workflow-contract.yml` gains two assertions for the shape:
  `jobs.<name>.uses` states the workflow a caller job calls, so a `needs` edge
  keeps the content the call gave it, and `global.publication` names the one
  workflow that may create a GitHub release and forbids package- and
  container-registry publication everywhere, following local composite actions
  so a second publication path cannot hide one level down. Case vectors under
  `test-vectors/workflow-contract/` cover a replaced call, a release published
  from another workflow and from a composite it uses, a registry push inside and
  outside the publication workflow, a publication declaration naming an
  uncommitted file, and publication reaching past the validation and artifact
  calls. `scripts/release-version-contract.py --declared` prints the
  manifest-derived product version, which is how publication names the release
  note it renders without carrying a version literal of its own.

- **Debug info and incremental compilation are bounded by policy instead of
  Cargo's undocumented defaults.** Full debug sections dominated a
  representative test executable's size, and incremental state accumulated
  without bound across gate runs (the measurements behind both policies are
  placed under "Provenance" in `dev/benchmarks/rust-build-budgets/README.md`).
  The workspace manifest's `[profile.dev]` and `[profile.test]` now set
  `debug = "line-tables-only"`, keeping line-number backtraces without the
  full debugger payload, and both
  state `incremental = true` explicitly so ordinary interactive builds and
  test runs keep Cargo's incremental cache on purpose rather than by
  accident. `scripts/cargo-ci.sh` exports `CARGO_INCREMENTAL=0` for every
  step and now runs a dedicated
  `incremental-state` step afterward that fails the gate when that ban was not
  in force for the compilation it performed: a gate run compiles once and exits,
  so incremental state has no later rebuild to amortize its cost against.

- **Documentation projections are declared generically and rendered by one
  command.** A single `[projection.<name>]` config registry (fields `kind`,
  `mode`, `target`, `style`, optional `region-begin`/`region-end`) drives every
  projection, rendered by `jit project render [--name <name>]`. This replaces the
  bespoke `[invariant_projection]` and `[rules_gates_projection]` config tables
  and the separate `jit invariant render` / `jit reference render` commands
  (removed). Any addressable item kind projects its `- **{id}** — {text}` rows
  through the generic `id-anchor` style with no dedicated code; the built-in
  `full` style renders the rich invariant and rule+gate registry views.

- **Profile manifests declare projections instead of singleton tables.** The
  `singleton-table` contribution (with its `invariant-projection` /
  `rules-gates-projection` targets) is replaced by a `projection` contribution
  (`kind = "projection"`, `name = "<projection-name>"`, and a complete `value`
  carrying `kind`/`mode`/`target`/`style`) that merges into the `[projection.*]`
  registry, so a profile's projection is byte-equal to the config an adopter
  reads.

- **The dependency audits block a pull request and every workflow that calls
  them.** `security-audit.yml` previously ran one job whose audits were advisory
  in practice: `cargo install cargo-audit` took no version, `npm audit
  --production` took no `--audit-level`, and the workflow answered to a weekly
  schedule, a lock-file push, and a manual dispatch but never to a pull request.
  It is now three jobs, one per committed lock — `cargo-audit`,
  `npm-audit-mcp-server`, and `npm-audit-web` — running `cargo audit -D
  warnings` after installing `cargo-audit 0.22.2` with `--locked`, and `npm
  audit --omit=dev --audit-level=info` against each `package-lock.json`. A
  failed toolchain or auditor install, an unreachable registry or advisory
  database, and any finding each end as a red job; the workflow carries no
  `continue-on-error`, shell fallback, ignore flag, or allowlist. `pull_request`
  — filtered by neither base branch nor changed path, because an advisory
  reaches a lock no commit touched — and `workflow_call` join the existing
  triggers. The workflow's `callers.require_needs` entry names all three
  boundaries, so every job a calling workflow runs of its own has to reach the
  call through `needs`, artifact production and publication alike. Two case
  vectors under `test-vectors/workflow-contract/` cover the conforming
  three-boundary shape and an artifact job wired beside the call while
  publication is wired behind it.

### Added

- **One static harness verifies every committed GitHub workflow.**
  `scripts/workflow-contract.sh` runs a pinned, checksum-verified `actionlint`
  and this repository's own structural verifier over the workflow tree, and the
  `workflow-contract` job in `ci.yml` runs both on every pull request. Each
  workflow declares what it guarantees in `.github/workflow-contract.yml` —
  required and forbidden triggers, `workflow_call` inputs and outputs,
  transitive `needs` edges, workflow- and job-level permissions, required jobs
  — instead of carrying a verifier of its own. Repository-wide rules reject any
  `continue-on-error`, any condition that survives a failed predecessor, any
  shell-level suppression of a non-zero exit, and any external `uses:` that is
  not an exact 40-character commit SHA with an upstream-version comment; the
  `uses:` scan follows local `./…` references into composite actions
  recursively. Twenty case vectors under `test-vectors/workflow-contract/` seed
  one defect class each, and `scripts/workflow-contract-selftest.sh` replays
  them plus an actionlint-only defect. `dev/workflow-contract.md` documents the
  declaration grammar and what a pin-update pull request has to establish
  before a maintainer merges it.

  Every external action in the CI, security, container, documentation, and
  release workflows moved to a resolved commit SHA in the same change, every
  workflow gained an explicit least-privilege token, and the `profile-adoption`
  test command was quoted — its `:: ` test-path filter made `ci.yml`
  unparseable to a strict YAML parser.

- **Automatic Rust build-footprint budget enforcement in the `cargo-ci` gate.**
  A committed checker, `scripts/rust-build-budget.sh`, derives the logical test
  topology and active-executable footprint from Cargo output rather than
  scanning stale `target/` artifacts: it counts integration-test targets from
  `cargo metadata` (fails above 12) and sums the unique active test-executable
  sizes from `cargo test --workspace --no-run --message-format=json` (fails
  above 2 GiB), and it asserts the debug-profile, gate-incremental, and
  dependency-feature (no remote JSON Schema resolution, one TLS backend)
  policies against the committed manifests and gate script. The budgets are
  declared once in the checker and derived from a measurement of the tree they
  are enforced against in `dev/benchmarks/rust-build-budgets/README.md`.
  `scripts/cargo-ci.sh` runs it as a `budget` step after its test step, reusing
  warm Cargo artifacts (no second cold build), and folds a concise footprint
  summary into the persisted gate summary; over-budget or policy-drift runs
  fail with a diagnostic naming the observed value, the limit, and the
  corrective area. Each failure mode has
  an injectable-input regression fixture in
  `crates/jit/tests/scratch_build/rust_build_budget_checker_tests.rs` that runs
  without compilation.

- **Help cross-references from mutation/inspection commands to the reporting
  commands that answer "what happened".** `jit issue show --help` now names
  `jit issue status` (compact one-line view), `jit gate status-all`/`jit gate
  status <id> <gate>` (per-issue gate readiness/history), and summarizes the
  JSON response's top-level fields (`dependencies`, `unmet_dependencies`,
  `gates`, `documents`, etc.) so a caller doesn't have to run `--json` and
  inspect the shape to discover them. `jit issue create`/`update` and `jit doc
  add`/`remove` `--help` now point at `jit events query --issue-id`/`jit
  events tail` for verifying a recorded change. Gate failure output (`jit gate
  evaluate`'s error message and JSON suggestions, and the gate-blocked
  transition error's remediation) now also names `jit gate status <id> <gate>
  --all`, the run-history view, alongside the existing single-run and
  readiness commands. Top-level `jit --help`/`-h` now names `jit --schema` for
  JSON response shapes and exit code documentation.

- **Canonical hierarchy resolution in the core, shared by the CLI and web UI.**
  Parent, children, cluster, and rank per node are now resolved once in the core
  library (`jit::graph::hierarchy`) treating the **dependency DAG as
  authoritative and membership labels as advisory** — the model previously lived
  only in the web UI's TypeScript, forcing external tools to re-port it. A
  container is any type below the configured leaf level; a node's parent is the
  nearest dominating container, its cluster is the strategic root, and its rank is
  the longest dependency-path depth. New surfaces:
  - **`jit graph tree [<root-id>] --json`** emits the resolved parent/children/
    cluster/rank per node (`{count, root, nodes}` envelope); a root id scopes the
    view to that node's dependency closure.
  - **`jit graph export --format json --full`** nodes gain the same four
    additive resolution fields as `graph tree` (`parent`, `children`, `cluster`,
    `rank`). The default summary shape is byte-for-byte unchanged.
  - **`GET /graph`** on the web server carries each node's resolved `parent`,
    `children`, `cluster`, `rank`, and `type` value, computed by the core
    resolver over the repository's configured type levels.
  - **`jit --schema`** publishes the `graph tree` response shape
    (`GraphTreeResponse`) alongside the other command output schemas.
  - **`jit query divergence [--json]`** reports membership labels the DAG does not
    back (an issue labeled `epic:foo` that the `foo` epic does not depend on).
    `jit validate` surfaces the same as an advisory `divergence_count` that never
    changes its exit status.

  The web UI reads those served fields; the core resolver is the sole
  implementation, pinned by the fixture `test-vectors/hierarchy_resolution.json`.
  See [Hierarchy Resolution](docs/concepts/hierarchy-resolution.md).

- **Full-record bulk graph export (`jit graph export --format json --full`) and
  issue lifecycle timestamps.** The JSON graph export gains a `--full` flag that
  emits the complete issue record for each node — every field of the on-disk
  `issues/<id>.json` file, including `assignee`, `labels`, `gates_status` (each
  gate's key/status/`updated_by`/`updated_at`), `dependencies`, `description`,
  `created_at`/`updated_at`, and the new lifecycle timestamps — alongside the
  same `edges` list. This lets a bulk consumer read every node's full record in
  one call instead of globbing the issue files and streaming the event log.
  Without `--full` the output is byte-identical to the previous summary shape
  (`id`, `short_id`, `title`, `state`, `priority`, `labels` + edges); `--full`
  applies only to `--format json` (combining it with `dot`/`mermaid` is a usage
  error, exit 2).

  The issue record now stores three lifecycle timestamps written **once**, at
  the transition: `first_ready_at` (first time the issue enters `ready`,
  including the dependency-free auto-promotion at creation), `claimed_at` (first
  claim/assignment), and `done_at` (first time it reaches `done` — re-opening and
  re-completing does not overwrite it). All three are optional and omitted from
  JSON when unset. They are carried on the stored issue record and surface in the
  full-fidelity single-issue view `jit issue show --json` and in the `--full`
  graph export; the compact `issue status` projection stays lean and omits them.

  These fields are additive and optional, so they do **not** bump the repository
  `schema_version` (still `2`): the issue record does not use serde
  `deny_unknown_fields`, so an older binary ignores the unknown keys and a newer
  binary defaults them when reading an older file. Documented in
  [cli-commands.md § `jit graph export`](docs/reference/cli-commands.md#jit-graph-export)
  and [storage-format.md § lifecycle timestamps](docs/reference/storage-format.md#lifecycle-timestamps).

  **Migration for existing repositories:** run `jit migrate lifecycle-timestamps`
  once to backfill the timestamps for pre-existing issues from `.jit/events.jsonl`
  (first Ready transition, first claim, first Done transition). It is idempotent
  (a second run writes nothing) and fills only still-absent fields. Issues whose
  event log carries no relevant transition stay unset. `--json` reports
  `{issues_scanned, issues_updated}`.

- **Structured gate findings in machine output.** An automated checker can
  append a machine-readable block to its stdout, fenced by the line-exact markers
  `<<<JIT-FINDINGS-JSON` / `JIT-FINDINGS-JSON>>>`, carrying
  `{verdict, summary, findings:[{id, severity, summary, file?, line?}]}`. jit
  parses it once at gate-run record time and surfaces the parsed structure as a
  `findings` object on the run across the gate views (`gate status` latest-run
  and `--all` history, `gate status-all`, and the gate-blocked transition error
  envelope's `checker_result`). Raw stdout is kept alongside it, and the
  structure is retained even in the lean `status-all` projection that drops raw
  stdout for passing runs. A new findings view, `jit gate status <id> <gate>
  --findings`, prints only the verdict and findings — one greppable finding per
  line as text, or `{key, run_id, has_findings, verdict, summary, findings}`
  with `--json`. The contract is opt-in and degrades gracefully: a checker that
  emits no block, or a malformed block, yields no `findings` field and no error,
  leaving existing plain-text behaviour unchanged. Documented in
  [custom-gates.md](docs/how-to/custom-gates.md#structured-findings-machine-readable-output);
  the bundled `contrib/gates/ai-review.sh` is the first conforming checker.

- **`jit issue children <id>` — a container's direct children at a glance.**
  Lists the container's immediate dependencies (depth 1), each rendered exactly
  like `issue status` (one greppable line, ascending short-id order), or as the
  `{container: {short_id, title, state}, count, issues: [...]}` envelope with
  `--json` (`issues` is the same compact status projection). Containment follows
  the dependency DAG — a container's children are the issues it directly
  depends on; membership labels are advisory and not consulted. A non-container
  leaf simply lists nothing; for a deep rollup use `jit graph deps <id>
  --depth`. Replaces the per-child `show`/`status` loop agents ran to see where
  each child stands. A dependency edge pointing at a missing issue is surfaced
  in an optional `dangling` array (text: a `dangling:` line) rather than
  silently dropped, following the `issue show` `dangling_dependency_ids`
  precedent; a real storage error still propagates.

- **`jit issue progress <id>` — counts by state and a done/total rollup over a
  container's direct children.** Text prints the container line then `by state:
  backlog=… …` and `done <done>/<total> (<percent>%)  open …  rejected …`;
  `--json` emits `{container, count, by_state:[{state,count}], total, done,
  rejected, open, percent}`. `by_state` lists every lifecycle state (zero-count
  states included). Terminal-state semantics: `done` and `rejected` are counted
  distinctly (a rejected child is terminal but not delivered), `open` is every
  non-terminal child (`total − done − rejected`), and `done/total`/`percent`
  measure delivery. Totals cover resolvable children only; a broken dependency
  edge is surfaced in `dangling` (as for `issue children`). Membership follows
  the dependency DAG.

- **`jit query count --by state [--label ns:v ...]` — the same state rollup over
  a label bucket.** Aggregates every issue matching all `--label` patterns
  (ANDed; none given aggregates the whole repository) into the same
  `{count, by_state, total, done, rejected, open, percent}` shape as
  `issue progress`, minus the `container` header. This is the advisory-grouping
  counterpart to `issue progress`: DAG containment for the former, shared labels
  for the latter. `--by` is typed (`state` today); an unknown value is a usage
  error (exit 2). State counts enumerate the domain `State` enum, so the shape
  stays complete and stable.

- **`jit issue status <id>...` — the compact "where does this issue stand"
  view.** Prints state, per-gate status, and still-unmet dependencies as one
  greppable line per issue (`<short_id> [<state>] gates: <key>=<status>,...
  unmet: <short_id>,... title: <title>`; empty sections read `none`), or as one
  small object per issue with `--json`
  (`{short_id, state, gates:[{key,status}], unmet_dependencies:[short_id,...],
  title}`). It accepts multiple ids in argument order; two or more with `--json`
  use the `{"count": N, "issues": [...]}` list envelope. This replaces the
  hand-rolled `jq`/`python` projections agents previously reconstructed from
  full issue JSON. The unmet-dependency filter follows readiness semantics — a
  dependency is met exactly when it is terminal (`done`/`rejected`), the same
  test `jit query ready` applies.

- **`issue show --json` now exposes `unmet_dependencies`.** The full record
  gains an `unmet_dependencies` array — the subset of `dependencies` that are
  not yet met (state not terminal), each as `{id, short_id, title, state}` —
  computed by the same readiness-consistent predicate. Additive: existing fields
  are unchanged, and the array is always present (empty `[]` when nothing is
  blocking), so callers no longer recompute the filter client-side.

- **`jit config get` now covers the whole configuration surface.** The
  dotted-key accessor previously recognized only a hand-mapped subset
  (`worktree.*`, `coordination.*`, `global_operations.*`, `locks.*`,
  `events.*`); it now walks the full `config.toml` schema generically,
  including `type_hierarchy` (e.g. `type_hierarchy.strategic_types`,
  `type_hierarchy.types.epic`), `namespaces` (e.g.
  `namespaces.type.unique`), `item_kinds`, `documentation`, `validation`,
  `project`, and `version`. An intermediate key returns the whole subtree
  (`jit config get documentation`) rather than erroring; an unknown
  top-level key fails exit 2 naming the valid sections, and an unknown
  nested key fails exit 2 naming the missing segment. The five
  system/user/repo-layered sections keep resolving exactly as before;
  every other section reads the repo's `config.toml` only, with no
  built-in defaults layered in.

- **Wrong-verb hints for observed wrong-guess spellings.** `jit dep
  remove`/`delete`, `jit issue rm`/`remove`/`complete`/`edit`, `jit gate
  rm`/`delete`, `jit doc rm`/`delete`, and `jit label add`/`rm`/`remove` now
  fail fast (exit 2) with a message naming that group's canonical command
  (`jit dep rm`, `jit issue delete`, `jit issue update --state
  done`/`--label`/`--remove-label`, `jit gate remove`, `jit doc remove`)
  instead of clap's generic "unrecognized subcommand" error. These are hints,
  not new aliases — the wrong verb still fails, and canonical spellings are
  unchanged. `jit label --help` now also clarifies that the `label` group
  manages the namespace registry, not an issue's labels.

- **Repeatable, AND-combined `--label` filter across the query family.**
  `jit issue list`, the top-level `jit list` alias, the bare `jit query` form,
  and `jit query all`/`available`/`blocked`/`strategic`/`closed` now accept
  `--label`/`-l` multiple times; an issue is returned only when it matches
  every pattern given (wildcard `namespace:*` patterns still supported per
  occurrence). This matches `jit issue search --label`'s existing repeatable
  AND semantics. A single `--label` occurrence behaves exactly as before.

- **`jit init --json` and `jit graph export --json`.** `jit init` accepts
  `--json`, reporting `{repository_root, data_dir, repository_id,
  hierarchy_template, created_paths, modified_paths, message}` —
  `repository_id` is the git worktree id (`null` outside a git repository),
  `created_paths` lists only the files this run created (empty on a
  re-init), and `modified_paths` covers the one file init can update in
  place: an existing `.gitattributes` without the jit merge-driver block
  gets the block appended and is reported there rather than in
  `created_paths`. An unknown `--hierarchy-template` name emits the standard
  `--json` error envelope (`INVALID_ARGUMENT`, exit `2`). `jit graph export`
  gains `--json`, sugar for `--format json` on stdout; combining it with an
  explicit `--format dot`/`--format mermaid` is a usage error (exit `2`), and
  it composes with `--full`.

### Changed

- **Uniform JSON list envelope across list- and query-family commands.** Every
  command that emits a collection now wraps it in `{"count": N, "<collection>":
  [...]}`, where `count` equals the length of the collection and the key is
  plural and collection-typed. A single parse path now works for every
  list/query command — agents no longer need bare-array or dual-shape
  fallbacks. Collection keys: `issues` (`issue list`, `list`, `query
  all`/`available`/`blocked`/`strategic`/`closed`, `issue search`, multi-id
  `issue show`), `results` (`search`), `gates` (`gate list`), `presets` (`gate
  preset list`), `events` (`events tail`/`query`), `documents` (`doc list`),
  `assets` (`doc assets list`), `leases` (`claim list`/`status`), `namespaces`
  (`label namespaces`), `values` (`label values`), `templates` (`config
  list-templates`), `items` (`item list`/`search`), `worktrees` (`worktree
  list`), `roots` (`graph roots`), `dependents` (`graph rdeps`, `rdeps`),
  `nodes` (`graph deps`), `results` (`gate status --all`/`--limit`),
  `gates` (`gate status-all`), and `findings` (`invariant check`). Inner
  record shapes are unchanged. Where a command already carried an aggregate
  count, `count` is the size of the named collection specifically: `graph deps`
  keeps `summary.total` (unique dependencies across the whole tree) while `count`
  is the number of top-level `nodes`; `gate status-all` keeps `total` / `passed`
  (readiness tallies) while `count` is the number of `gates` entries.
- **Unified gate field naming across JSON outputs.** Everywhere a gate appears
  in `--json` output it is now identified by `key` and its state by `status`,
  matching `issue show`'s existing `gates[].key` — the larger, pre-existing
  surface. See the Migration section below for the renamed fields.
- **Typed exit codes for prefix and batch-usage errors; JSON envelope for
  startup failures.** Argument-class failures that previously fell through to the
  generic exit `1` are now classified:
  - An **ambiguous id prefix** (matches multiple issues) and a **too-short id
    prefix** (fewer than 4 characters) are argument errors (exit `2`), carrying
    the distinguishing `code` `AMBIGUOUS_ID` / `INVALID_ID_PREFIX` under
    `--json`. Human messages are unchanged.
  - The **batch-mode usage guards** on `jit issue update --filter` (mutually
    exclusive id/filter, and the `--content-format` / `--type` / description-flag
    rejections) now exit `2`, matching clap's own usage errors, and emit a JSON
    envelope under `--json`.
  - The **misplaced query-filter guard** (`--state`/`--assignee`/`--priority`/
    `--label`/`--full`/`--json` given before a `jit query` subcommand, where they
    would be silently dropped) now exits `2` and emits a JSON envelope under
    `--json`, matching the other query-family usage guards.
  - `jit dep rm <from> <target>` now validates **both** id arguments identically:
    a too-short or ambiguous prefix in either position is the same argument error
    (exit `2`), where previously a short `<target>` was silently reported as "not
    found" (exit `0`) while a short `<from>` exited `1`.
  - `jit dep add <from> <target>...` now emits the refined `INVALID_ID_PREFIX` /
    `AMBIGUOUS_ID` code (exit `2`) under `--json` for a too-short or ambiguous
    prefix in either the `<from>` or any `<target>` position, instead of the
    generic `DEPENDENCY_ERROR` (exit `1`). The non-`--json` exit code was already
    `2`; this aligns the `--json` code with it.
  - **Startup failures under `--json`** (repository not found, repository format
    too new) now emit a structured error object on stdout (`code`
    `REPOSITORY_NOT_FOUND` / `REPOSITORY_FORMAT_TOO_NEW`) while keeping their
    exit codes (`3` / `10`) and the human line on stderr. Previously `--json`
    produced an empty stdout for these.

### Fixed

- **`jit dep add` with multiple targets is now atomic.** Previously, a variadic
  add (`jit dep add <from> <to1> <to2> ...`) applied edges one at a time, so an
  edge that failed validation (e.g. a redundant edge under the default
  `--reduce`-less policy) left any earlier, already-applied edges persisted —
  the exit code no longer meant "nothing changed." Every requested edge is now
  validated against the would-be-final graph (every edge of the call applied at
  once, so a violation that only emerges from the COMBINATION of two edges in
  the same call is also caught) before anything is written; if any edge fails,
  none of them are added and no event is logged for any of them. The error now
  names every rejected edge, not only the first, and under `--json` carries a
  `details.rejected` array of `{from, to, code, message}` per rejected edge. A
  batch mixing an id-resolution failure with a graph-validation failure exits
  with the resolution failure's code (resolution runs before graph
  validation).
- **Doubled "Error: Error:" prefix on `ActionableError` paths.** Any command
  surfacing an `ActionableError`-derived failure (e.g. an already-claimed
  lease, a missing acting identity, the claims-require-git failure) now prints
  exactly one `Error:` prefix. `ActionableError::to_error_message()` no longer
  embeds its own prefix; the top-level CLI printer is the sole place that adds
  it.
- **`jit issue claim` on an issue already assigned to a different assignee**
  now names the current assignee and states that re-claiming as that same
  assignee succeeds (and promotes it to `in_progress`), instead of the bare
  "Issue is already assigned".
- **`jit claim acquire`/`jit claim release` outside a git repository** now
  distinguishes two causes instead of always suggesting `git init`: no git
  repository at all (still hints `git init`) vs. a git repository with no
  commits yet, so `HEAD` doesn't resolve to a branch (hints making an initial
  commit instead). Same typed error and exit code (`10`) for both; only the
  message differs.
- **`jit issue claim --help`** documents the idempotent same-assignee
  re-claim and the in_progress promotion.
- **Help text cross-references between assignment and lease commands.**
  `jit issue assign`/`claim`/`release`/`unassign` (assignee bookkeeping) and
  `jit claim acquire`/`release` (exclusive, time-boxed leases) share verbs but
  are different mechanisms; each command's `--help` now names its counterpart.
- **A downstream reader closing the pipe mid-write no longer panics.** Piping
  any command into something that exits early (`jit query all | head -1`,
  `jit --schema | head -c1`) used to surface Rust's raw panic banner (`thread
  'main' panicked ...: Broken pipe (os error 32)`, plus a backtrace hint) and
  exit `101`, because most of `main.rs`'s output goes through direct
  `println!`/`print!` calls that panic on a write error. `jit` now exits
  quietly with `141` (`128 + SIGPIPE`, the exit status a shell reports for a
  process a signal actually terminated), matching how everyday Unix pipelines
  compose.

### Migration

- **BREAKING — `jit dep add` with multiple targets no longer partially
  applies on failure.** A variadic add where one target fails validation used
  to leave every edge before the failure persisted; it now leaves the
  dependency set completely unchanged. Scripts that relied on the partial
  application (e.g. retrying only the failed target) must instead retry the
  whole batch. The `--json` success/error response no longer includes an
  `errors` array — a failure is now the command's `Err`/nonzero-exit path,
  carrying every rejected edge under `error.details.rejected` instead.
- **BREAKING — exit codes for prefix and batch-usage errors changed from `1` to
  `2`.** Scripts that branch on the exit code of an ambiguous/too-short id prefix,
  a `jit issue update --filter` usage guard, a misplaced pre-subcommand `jit
  query` filter, or `jit dep rm` with a bad id must
  treat `2` (invalid argument) as the failure code for these cases. A short
  `<target>` to `jit dep rm` that previously succeeded (exit `0`, reported under
  `not_found`) now fails with exit `2`; pass a ≥4-character prefix or the full id.
  `jit dep add` with a too-short/ambiguous prefix already exited `2`, but its
  `--json` `code` changes from `DEPENDENCY_ERROR` to `INVALID_ID_PREFIX` /
  `AMBIGUOUS_ID`. Consumers on `--json` can branch on the new `code` values
  (`AMBIGUOUS_ID`, `INVALID_ID_PREFIX`) instead of the exit code. No
  human-readable messages changed.
- **Additive — startup failures emit JSON on stdout under `--json`.** Callers of
  any command with `--json` in an uninitialized repository, or against a
  repository whose on-disk format is newer than the binary, now receive a parsable
  `{"error": {...}}` object on stdout (previously stdout was empty). Exit codes
  (`3` / `10`) and stderr are unchanged; consumers that only read the exit code
  are unaffected.

- **BREAKING — `jit issue show <id> <id> …` with `--json`.** Passing two or more
  ids previously emitted a bare JSON array (`[ {…}, {…} ]`). It now emits the
  list envelope `{"count": N, "issues": [ {…}, {…} ]}`. Consumers that indexed
  the top-level array must read `.issues` instead (e.g. `jq '.issues[]'` in
  place of `jq '.[]'`). Single-id `issue show --json` is unchanged: it still
  returns a bare issue object.
- **BREAKING — `jit graph deps --json` node collection renamed.** The node
  collection key changed from `tree` to `nodes` (`{"count": N, "nodes": [...]}`).
  Consumers must read `.nodes` instead of `.tree`; each node's inner shape
  (including nested `children`) is unchanged, and `summary` / `issue_id` /
  `depth` remain alongside.
- **Additive — `count` field added.** `gate preset list`, `doc assets list`, and
  `gate status-all` gained a top-level `count` alongside their existing
  collection. `doc assets list` continues to carry its `summary` object; its
  `count` mirrors `summary.total` (the length of `assets`). `gate status-all`
  keeps its `results` / `not_run` / `total` / `passed` keys; its `count` is the
  length of `gates`, not a readiness tally. Existing consumers that
  ignored unknown keys are unaffected.
- **Documentation — `gate status --all`/`--limit`.** The history view already
  emitted `{"count": N, "results": [...]}`; the envelope is now stated in the
  command help and the CLI reference (no shape change).
- **BREAKING — gate identification unified to `key` across all JSON output.**
  Every place a gate previously appeared under `gate_key` now appears under
  `key`; `gate status-all`'s collection also renamed `gate_statuses` to
  `gates`. Affected shapes:
  - `gate status-all` (`check-all`): `{"count": N, "gates": [{"key": ..., "status": ...}], ...}`
    (was `gate_statuses`, entries carried `gate_key`). The `results` entries
    (one per recorded automated run) also switch from `gate_key` to `key`.
  - `gate status`/`check`: the latest-run view, the `--all`/`--limit` history
    view's `results` entries, and the `--stdout`/`--stderr` flat view all carry
    `key` instead of `gate_key`.
  - `gate evaluate`/`pass` and `gate fail`: the success response's `gate_key`
    field is now `key`.
  - `gate evaluate-all`/`pass-all`: each entry in the `gates` array carries
    `key` instead of `gate_key` (the `gates` collection key itself was already
    correct).
  - `gate define` and `gate remove`: the response's `gate_key` field is now
    `key`.
  - A gate-blocked transition error's `error.details.blockers[]` entries
    (`type: "gate"`) carry `key` instead of `gate_key`.
  - A failed `gate evaluate`/`pass` error's `error.details` carries `key`
    instead of `gate_key`, and its nested `checker_result` is now the same lean
    run-summary shape used elsewhere (`key`/`status`/...) instead of the raw
    stored gate-run record (so it also drops `schema_version` and a duplicate
    `issue_id`).
  - The web UI's single gate-run endpoint (`GET
    /issues/:id/gate-runs/:run_id`) now returns the same run-summary shape
    (`key`, no `schema_version`/duplicate `issue_id`) instead of the raw stored
    record.
  Consumers must read `.key` wherever they previously read `.gate_key`, and
  `.gates` wherever they previously read `.gate_statuses` from `gate
  status-all`. The on-disk gate-run storage format
  (`.jit/gate-runs/**`) and `events.jsonl` gate-related event entries are
  unaffected — both keep `gate_key` as an internal/audit field; only the
  `--json` command output surface changed.

### Removed

- **The `jit::storage::lease` module.** It declared a second `Lease` type,
  superseded by `claim_coordinator::Lease` — which is what `jit::storage::Lease`
  re-exports and what every claim path uses. Nothing in the workspace reached
  the older one. The two were different designs rather than two names for one:
  the removed type carried an unserializable monotonic `Instant`, a wall-clock
  fallback for when that `Instant` was absent, and a `from_serde` reconstruction
  that approximated it across a reload, while the canonical type is plain data
  whose `is_expired` takes the instant as a parameter. Callers use
  `jit::storage::Lease` (`@/invariant/canonical-cutover`).

### Changed

- **`RepoWriteLock::acquire` reports an expired in-process wait by type.** A
  wait for another thread of the same process to release returned a plain
  string error, while the cross-process file-lock wait returned
  `jit::storage::lock::LockTimeout`. Both now return `LockTimeout`, so a caller
  distinguishing "I am still queued" from "the operation was refused" matches
  the type through `is_lock_timeout` rather than the message.

- **The shutdown drain takes its whole schedule from its caller.** The drain
  samples the live connection count until its deadline expires, and the wait
  between two counts was fixed inside the loop while the deadline arrived from
  outside it. Both now arrive together, and the serving process passes the same
  interval it has always enforced, so the deadline a stalled connection receives
  is unchanged. The case for a connection that finishes in the last sampling
  interval is what the seam is for: it used to give the drain four 100 ms
  intervals of deadline, sleep 3.5 of them and then complete the connection, so
  50 ms of host scheduling separated a reported drain from a reported forced
  close. Supplying a boundary the case triggers itself, and no periodic wake-up,
  orders its three events by observation — the drain reports the sample that
  found the connection live, the handle reports the retirement, and only then
  does the deadline expire — so a slow host delays each step instead of changing
  which branch the drain takes.

### Fixed

- **`jit serve` reports the start on what the server did.** The daemonizing
  start spawned the server, slept 300 milliseconds, and asked once whether the
  child had exited. A child that exited at 301 milliseconds was reported as a
  started server and left a PID file naming a process that was not running —
  the stale record that check exists to prevent — and the failure was likelier
  the slower the host, which is when an adopter can least afford to be told the
  wrong thing. The start now follows the child until it answers on its port or
  exits, whichever comes first, and reports that. An exit is a startup failure
  whenever it happens, a server that answers is reported at the moment it
  answers rather than after a fixed pause, and a child that does neither ends
  the start at a bound, is terminated, and is reported as unreachable, so no
  start can wait unboundedly and none leaves a survivor nothing is tracking. The
  bound tracks the repository's own configured storage-lock timeout plus room to
  serve past it, so raising that timeout raises what a start will follow rather
  than terminating a server still waiting for a lock it is entitled to wait for.
  The PID file is written only after the server has answered. What answering means,
  how often it is observed, and how long the start follows the child all arrive
  from the caller, so the cases decide on the outcome the start produced: one
  releases a blocked child through a FIFO on the very observation the start
  makes, so the child's exit strictly follows an observation of it running and
  no pause of any length could have concluded otherwise. Restoring the "it has
  not died yet" conclusion fails them.

- **The daemonizing `jit serve` releases the recovery lock its child needs.**
  The parent takes the bootstrap recovery lock at startup, and the foreground
  start already released it before waiting on its child. The daemonizing start
  did not, and the omission was invisible only because that start returned
  moments after spawning and the parent then exited; a start that follows its
  child holds the lock while the child waits for it, so the child times out and
  dies. Both starts now release the session at the same point, before either
  begins waiting. Two cases cover the pair end to end: the foreground one that
  already existed, and one asserting a reported start names a server answering
  on the port it reported.

- **The orphan-cleanup case reaches the orphan cleanup.** It blocked the PID
  write by placing a directory at the PID file path, which `start_server` reads
  before it spawns anything: the start failed at that first read, having spawned
  no child, and the case's assertions — that the error mentions PID persistence
  and that the blocker survives — both held without any of the cleanup running.
  The blocker now sits on the path the atomic write stages through, so the start
  spawns its child, succeeds at everything up to the write, and fails there; the
  case asserts that the child it spawned is gone and that no record was
  published.

## [1.0.0] - 2026-07-30

The first stable release. [The v1.0.0 release
note](docs/release-notes/v1.0.0.md) is the source the published release body is
rendered from.

### Added

- **One product version spans every supported capability.** The CLI, the
  server and its API, the built web UI, and the MCP server ship under a single
  version. [The product compatibility
  record](docs/reference/compatibility.md) enumerates that capability set,
  draws the boundary against the independent format version that governs
  repository data, and states the upgrade expectations: an upgrade replaces the
  installed artifacts together and leaves repository data in place.

- **The repository carries both texts of its declared `MIT OR Apache-2.0`
  license.** `LICENSE-MIT` and `LICENSE-APACHE` sit at the repository root and
  ship inside the published native archive. The workspace manifest declares the
  copyright holder once; the crate manifests inherit it, the npm manifests
  restate it, and the MIT copyright line is checked against that declaration
  rather than maintained by hand. The release-metadata check refuses a release
  whose license texts, changelog entry, compatibility-and-upgrade record, or
  release-note source is missing or names a version other than the declared
  product version.

### Removed

- **Publication paths outside the single GitHub release.** v1.0.0 publishes one
  GitHub release carrying the native archive, the MCP server tarball, their
  SHA-256 checksums, and both license texts. The MCP server is installed from
  that release tarball rather than a package-registry version; container images
  are no longer published to a registry, and no source distribution is produced
  beyond the source archives GitHub generates for the tag.
