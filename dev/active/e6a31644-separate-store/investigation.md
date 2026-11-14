# Investigation: shared tracker store in its own Git repository

Container: `e6a31644`. Read-only investigation at `ea266ed84`. No repository file, tracker state, or configuration was changed. Line citations are against that commit.

## Method and reproduction

Source reading, plus one live experiment with the installed `jit 1.0.0` (`~/.cargo/bin/jit`, built 2026-11-11; no commit since then touches `storage/discovery.rs`, `storage/worktree_paths.rs`, `storage/worktree_identity.rs`, `commands/bootstrap.rs`, `commands/gate*` or `commands/worktree*`). The experiment built the gf2 layout in a scratch directory:

1. `git init code`; `.gitignore` holds `.jit/`; `jit init`.
2. `git init` inside `code/.jit` and commit the store there.
3. `git worktree add ../linked -b feat`.
4. Define a gate whose checker is `pwd`, create one issue requiring it, and run `jit worktree info` and `jit gate evaluate` from both checkouts.

Observations cited below as **E1..E9**:

| # | Invocation | Result |
|---|---|---|
| E1 | primary, no `[worktree].root` | every command fails `failed to construct repository layout` |
| E2 | primary, `[worktree] root = ".."` | works; `root_path` = `code/.jit`, `common_dir` = `code/.jit/.git`, `branch` = the store repository's branch, `is_main_worktree` true |
| E3 | linked, no `JIT_DATA_DIR` | `REPOSITORY_NOT_FOUND` at `linked/.jit` |
| E4 | linked, `JIT_DATA_DIR=code/.jit` | same `worktree_id` as the primary (`wt:f14170aa`), same `root_path` and `common_dir` as E2 |
| E5 | linked, `JIT_DATA_DIR` + `JIT_WORKTREE_ROOT=linked` | `jit worktree info` identical to E4 |
| E6 | `gate evaluate` from linked, `JIT_DATA_DIR` only | checker ran in `code` (primary); run records branch `main` |
| E7 | `gate evaluate` from linked, `JIT_DATA_DIR` + `JIT_WORKTREE_ROOT=linked` | checker ran in `linked`; run records branch `feat` |
| E8 | after E6, E7 | both runs under `code/.jit/gate-runs/`; store repository shows `M worktree.json`, `M events.jsonl`, `?? .events.lock`, `?? .repo-write.lock`, `?? gate-runs/`, `?? issues/` |
| E9 | `cd code/.jit/issues && jit issue list` | `REPOSITORY_NOT_FOUND` (discovery stops at `code/.jit/.git`) |

`land.sh feat` from the primary (after committing the `.gitattributes` that `jit init` wrote before the store became its own repository) merged `feat` and made no tracker commit. From `linked` with `JIT_DATA_DIR` it refused.

## 1. Claim classification

Counts: already-done 0, valid-and-open 11, invalid-as-stated 2.

### Claim 1 — discovery from a linked worktree: valid-and-open

- `discover_from` walks `start.ancestors()`, returns `<ancestor>/.jit` when `<ancestor>/.jit/index.json` exists, and breaks after the first ancestor where `.git` exists (`crates/jit/src/storage/discovery.rs:52-63`). `Path::exists` is true for a linked worktree's `.git` file, so the walk stops at the linked checkout's top level. The recovery variant also accepts a pending redo record (`discovery.rs:91-104`).
- Discovery has no fallback to the git common directory or the primary checkout. On `None`, `select_data_root` falls back to `<current_dir>/.jit` (`crates/jit/src/commands/bootstrap.rs:213-216`), which yields `REPOSITORY_NOT_FOUND` (E3).
- `JIT_DATA_DIR` is read at the dispatch boundary: `crates/jit/src/dispatch/mod.rs:142`, `crates/jit/src/dispatch/init.rs:28`, and as a clap `env` default for the server (`crates/server/src/main.rs:32`). `select_data_root` resolves it against `current_dir` and lexically normalizes it (`bootstrap.rs:224-232`); the non-Git worktree root is then the invocation directory unless discovery found the same store (`bootstrap.rs:227-230`).
- A read-side fallback to the primary checkout's store exists, but only for issues a local store lacks (`crates/jit/src/storage/json.rs:806`, `:885`, `:1118`, via `WorktreePaths::primary_data_root`, `crates/jit/src/storage/worktree_paths.rs:427-436`). It never applies when the checkout has no store.
- Additional fact: in the primary checkout of the gf2 layout, discovery succeeds but layout construction fails unless `[worktree].root` is declared (E1). The data root probe classifies `code/.jit` as its own checkout, so the derived worktree root equals the data root (`worktree_paths.rs:196-219`, `bootstrap.rs:131-135`). Discovery from inside the store directory fails at the store's `.git` (E9).

### Claim 2 — no distinct code root: invalid-as-stated

jit already has a code root separate from the data root's parent:

- `[worktree].root` (`crates/jit/src/config.rs:1056-1058`) and `JIT_WORKTREE_ROOT` (`dispatch/mod.rs:143`, `dispatch/init.rs:29`, `crates/server/src/lib.rs:85`) select it. Environment wins over configuration (`bootstrap.rs:116-125`). Both resolve relative to the selected data root (`bootstrap.rs:247`). `validate_worktree_root` rejects empty, symlinked, missing and data-root-overlapping roots with `InvalidWorktreeRootError` (`bootstrap.rs:242-266`, `crates/jit/src/errors.rs:1364`).
- `WorktreePaths::with_worktree_root` keeps data and coordination authority and replaces only code facts (`worktree_paths.rs:277-287`). This was issue 5046408a; its design is `dev/active/5046408a/design.md`.
- Documented at `docs/reference/storage-format.md:305-336`, which already names "a `.jit/` directory with its own `.git`".

What the claim gets right, restated precisely:

- `jit worktree info` derives `root_path` from `checkout_top_level()` (`crates/jit/src/commands/worktree.rs:151`), which is the data checkout, or the relocated checkout for a store outside every checkout (`worktree_paths.rs:383-387`). `data_root` is `layout.data_root()` (`worktree.rs:152-157`). `common_dir` is the data checkout's common directory (`worktree.rs:159`, `worktree_paths.rs:196-205`). `branch` is the head of `write_checkout()` (`worktree.rs:133-143`, `worktree_paths.rs:291-297`). `worktree_id` comes from the identity file (`worktree.rs:145`). The code root is not reported (E5). 5046408a ruled this deliberately: "`worktree` output identifies the coordination checkout consistently with its branch, not an unrelated selected code root" (`dev/active/5046408a/design.md`, authority table, row `commands/claim.rs …`).
- The gate checker's working directory is `layout.worktree_root()` (`crates/jit/src/commands/gate_check.rs:1033-1040`), joined with the checker's `working_dir` (`gate_check.rs:1702-1709`). The recorded head comes from `code_checkout()` (`gate_check.rs:1718-1723`, `worktree_paths.rs:266-270`).
- A data-relative `[worktree].root` names one directory. It cannot name each linked worktree, so with only `JIT_DATA_DIR` set, checkers run in the primary and record its branch (E6). Only a per-process `JIT_WORKTREE_ROOT` makes the invoking checkout the code root (E7). Issue ba7aa27a records the same limit in its Background.

### Claim 3 — worktree identity and collisions: valid-and-open

- An identity is `wt:` plus the first 4 bytes of SHA-256 over the checkout path and creation timestamp (`crates/jit/src/storage/worktree_identity.rs:59-70`). It records `root` = `checkout_top_level()` (`worktree_identity.rs:123`).
- `identity_file` puts it under `<checkout git dir>/jit/worktree.json` when `checkout_control_dir()` is `Some`, that is, only for a store outside every checkout (`worktree_identity.rs:195-205`, `worktree_paths.rs:355-367`). Otherwise it is `<data root>/worktree.json`.
- In the gf2 layout the store is its own checkout, so every code checkout shares `<store>/worktree.json` and one id (E4). The recorded root is the store checkout for every caller, so no relocation warning separates them.
- Leases live under `shared_jit = common_dir/jit` (`worktree_paths.rs:205`, `:234-242`). In the gf2 layout that is `<store>/.git/jit/`, not the code repository's `.git/jit/`. Coordination is shared across code checkouts, but every lease carries the same `worktree_id`. `jit hooks install` likewise targets `paths.common_dir` (`crates/jit/src/dispatch/hooks.rs:13`), the store repository.
- The per-checkout mechanism already exists for the external non-Git store (issues 7dd59ebf, c4e07f6d; tests `crates/jit/tests/cli_repo_workflow/external_data_root_tests.rs:74-363`). The gf2 layout misses it only because the data-root probe finds the store's own repository (`worktree_paths.rs:149-157`, `:165`).

### Claim 4 — ignored gate-runs copied by hand: invalid-as-stated

- `.jit/gate-runs/` is not ignored. The root `.gitignore` ignores only lock files, server files and `worktree.json` under `.jit` (`.gitignore:5-13`), and `git ls-files .jit/gate-runs` lists 8883 tracked records. The data-root ignore region holds only `/tmp/` (`crates/jit/src/repository_state/materialize.rs:421-435`).
- Gate runs are data-root paths (`crates/jit/src/repository_state/path.rs:294`) published through the mutation session's redo record into whichever store the command resolved. Runs recorded in a linked worktree's own `.jit` reach main by merging that branch, not by hand-copy.
- With the store resolved to the shared store, runs already land there (E8). REQ-05 follows from REQ-01's store resolution. The open part is the evidence: the recorded commit and branch are correct only when the code root is the invoking checkout (E6 versus E7).

### Claim 5 — commit hook point and git module: valid-and-open

- Publication is `publish_through_record`: derive the record, check the write set, `commit_redo_record_with` (the commit point), `RedoApplier::apply` (`crates/jit/src/storage/repository_state_store.rs:1475-1494`), called from session apply with the events lock held (`repository_state_store.rs:1439-1453`). An absent data root publishes through `publish_absent_data_root` (`:1503-1560`). A leftover record is applied at session open by `apply_leftover_record` (`:763-775`). Each is a point after which the mutation's files are live.
- The record's write set is `make_directories`, `puts`, `deletes` and `event_append` (`crates/jit/src/storage/redo_record.rs:174-190`). Its paths carry a root class, Data or Worktree (D-17, `dev/vision/9db27a3a-charter.md:308-330`).
- The apply pass deletes the record at its end (`crates/jit/src/storage/redo_apply.rs:1-11`). A crash after apply and before a store commit leaves no record of which files that mutation wrote.
- The storage-owned git module is `crates/jit/src/storage/git.rs` (`git.rs:1-3`). Every process is `<program> -C <dir> …` (`git.rs:141-146`). It has no `add` or `commit` operation (public surface `git.rs:100-1437`: probe, head, list_worktrees, user_name, file_history, origin_url, compare_with_base, dirty_paths, object reader, pinned reads). Production code starts git nowhere else; the other `Command::new("git")` sites are in test modules (`storage/json.rs:1816-2575`, `profile/repository_package.rs:288` under `#[cfg(test)]` at `:3`, `commands/archive.rs:2636` under `:938`).
- It can target a repository other than the code repository. `GitCheckout::new(git, root)` takes any checkout root (`git.rs:193`, `pub(super)`), and `WorktreePaths::git()` already returns the data checkout (`worktree_paths.rs:261-264`), which in the gf2 layout is the store repository.

### Claim 6 — validation of branch-only document links: valid-and-open

- An unpinned reference resolves when the path is a file in the code root's working tree or exists at `HEAD` (`crates/jit/src/document/reference.rs:223-246`, `UNPINNED_REVISION = "HEAD"` at `:40`). Evidence is read from the code checkout (`crates/jit/src/storage/json.rs:543-571`). A document present only on another branch fails whole-repository validation with `Invalid document reference` (`crates/jit/src/commands/validate.rs:1341-1356`, requested by `discover_repository_history`, `validate.rs:1397-1406`).
- "Pinned" means the reference carries `commit`, set by `jit doc add --commit <rev>` (`reference.rs:72-83`). The revision string is stored as given (`crates/jit/src/commands/document.rs:697-701`). It resolves through git objects at that revision in the code checkout (`json.rs:571`). Linked worktrees share one object database, so a full commit id resolves from every checkout. A `HEAD` pin resolves per checkout and fails like an unpinned link.
- `jit validate` has no option to skip document references (`jit validate --help`).
- Options: (a) pin branch-only documents to a full commit id; (b) resolve an unpinned reference through any local branch's objects, which conflicts with its working-tree meaning; (c) classify an unresolved unpinned reference to an issue not yet done as a non-failing finding. Not verified: how gf2's failing links are pinned today.

### Claim 7 — landing script: valid-and-open

- Line 27 commits `.jit` in the code repository (`.agents/skills/jit-execution-lead/scripts/land.sh:24-28`). Line 37 refuses a set `JIT_DATA_DIR`. The tracker pathspec excludes machine-local files by name (`land.sh:18-19`). The merge runs under `jit worktree exec` (`land.sh:40-41`).
- With an ignored store, `git status -- .jit` is empty and the sync commit is skipped, so landing from the primary already makes no tracker commit (experiment). It depends on `[worktree].root` being declared (E1). An unignored nested store repository would show as `?? .jit/` and be staged by line 25 as an embedded repository.
- `test-land.sh` asserts the refusal (`.agents/skills/jit-execution-lead/scripts/test-land.sh:186-189`) and builds only in-repository fixtures (`test-land.sh:54-55`).
- aeafc378 (done) decided the neutral sync commit under the write lock (REQ-01, REQ-02 there).

### Claim 8 — standards scripts: valid-and-open

- `standards-scan.sh` takes one `root` (`.agents/skills/jit-project-lead/scripts/standards-scan.sh:73`), requires `$root/.jit` or exits 2 (`:82-86`), reads `$root/.jit/config.toml` with gawk (`:88-109`, `:120+`), resolves documents under `$root` (`:111`, `:422`, `:432`), and runs `jit` after `cd "$root"` (`:141`).
- `standards-fix.sh` takes one positional root (`.agents/skills/jit-project-lead/scripts/standards-fix.sh:64-86`), requires `$root/.jit` (`:95-98`), invokes the scanner with `$root` (`:117`), and runs `jit` after `cd "$root"` (`:419`, `:443`, `:456`).
- Neither references `JIT_DATA_DIR`. An exported `JIT_DATA_DIR` would make the `jit` calls work, but the `$root/.jit` check exits 2 first.

### Claim 9 — `.agents/skills/...` invocations: valid-and-open, with one correction

The inventory is in §3.4. Correction: the path does not exist "only in this repository". The `jit-dogfood` profile installs every skill file, scripts included, at `.agents/skills/...` of the adopting repository (`profiles/jit-dogfood/manifest.toml:487-499` live source, assets from `:519`, `land.sh` at `:564-567`). There the path resolves in every checkout. It fails for a user-level install such as `~/.claude/skills/<skill>` symlinks (gf2's `.agents/skills/` is empty; its skills resolve through `~/.claude/skills`).

### Claim 10 — scripts calling jit or reading `.jit`: valid-and-open

The inventory is in §3.5.

### Claim 11 — skill-script gates: valid-and-open

The table is in §3.6. A fifth skill gate, `manifest-tool-test`, also exists (`.jit/gates.toml:362-383`). Every fixture builds the in-repository layout except `test-worktree-cache.sh`, which also builds an external non-Git store (`.agents/skills/jit-execution-lead/scripts/test-worktree-cache.sh:94-134`). None builds a store that is its own Git repository.

### Claim 12 — adopter documentation: valid-and-open

The homes are in §2 and §3.7. No document describes mounting the store as its own repository, how linked worktrees reach it, committing its history, or a landing gate.

### Claim 13 — overlap with open work: valid-and-open

- **ba7aa27a** (ready, not started): "Code checkouts select an external data root without environment variables". Its REQ-01, REQ-03, REQ-04 and REQ-05 match this container's REQ-01, REQ-02 (checker in invoking worktree) and part of REQ-04. Its dependencies 5046408a, 7dd59ebf and c4e07f6d are done.
- **ea1745ee** (ready, assigned `agent:jit-execution-lead`): `jit init` writes no ignore rule for machine-local `.jit` state. In a store repository that state (E8: locks, `worktree.json`) would enter store commits unless ignored. This bears on REQ-06.
- **f368ce3d** (backlog, epic) REQ-11: branch comparisons take their base from a declaration. Its gate-registry guard `require_common_history_with_main` compares the data checkout with `origin/main` (`crates/jit/src/commands/worktree.rs:108-126`). In the gf2 layout that is the store repository's `origin/main`. 5046408a ruled that the guard uses data history. REQ-05 there (declared permanent paths for link classification) touches the document-link code that REQ-07 changes.
- **f14fe734** (ready): converges `bootstrap.rs` `normalize_absolute_path` (`bootstrap.rs:268-280`), which `JIT_DATA_DIR` and root selection use.
- No open issue changes `storage/discovery.rs`.

## 2. Prior art

| Document | Facts recorded |
|---|---|
| `dev/active/5046408a/design.md` (also archived under `dev/archive/b697a3f7-one-mutation-path/active/5046408a/`) | Code root independent of data root; data versus code authority table; worktree output names the coordination checkout; gate-registry guard uses data history; process budget per distinct checkout context; D-26 root binding of redo records |
| `dev/active/f4d9502a-git-cli-module/` (`plan.md`, `investigation.md`, `layout-probe-investigation.md`) | D-21 git module; one probe per distinct checkout context; layout probe semantics |
| `dev/archive/4a559332-gf2-adopter-reliability/investigation.md` | Earlier gf2 worktree safety and gate durability findings |
| Issue aeafc378 (done) | Neutral sync commit under the write lock; `jit worktree exec`; per-checkout stores rejected (index and issue-record conflicts in 4 of 4 runs) |
| Issues 7dd59ebf, c4e07f6d (done, no documents) | Separate identities and claims from linked worktrees over an external non-Git store |
| Issue ba7aa27a (ready) | `JIT_DATA_DIR` costs across about 17 gf2 worktrees; a data-relative `[worktree].root` cannot name many worktrees |
| `docs/reference/storage-format.md:305-336`, `:516-567`, `:569-592` | Root selection, `.git/jit/` control plane, worktree identity placement |
| `dev/vision/9db27a3a-charter.md:53-65` (D-1), `:308-330` (D-17), `:406-418` (D-21) | Storage, mutation commit protocol, git access |

## 3. Consumers

### 3.1 Store discovery (`discover_jit_dir`, `discover_recovery_jit_dir`, `select_data_root`)

- Code: `crates/jit/src/commands/bootstrap.rs:12`, `:211-239`. Server startup builds its invocation at `crates/server/src/lib.rs:85-97`.
- Tests: `crates/jit/src/storage/discovery.rs:106-281` (unit; `test_discover_from_finds_repo_when_cwd_is_inside_dot_jit` assumes the store has no `.git`), `crates/jit/tests/cli_repo_workflow/repo_discovery_tests.rs:117-316`, `external_data_root_tests.rs`, `worktree_cli_tests.rs:31-748`, `claim_integration_tests.rs:66-119`, `divergence_recovery_journey_tests.rs:49-55`, `git_process_budget_tests.rs:75-93`, `crates/jit/src/test_cli.rs:104`, `:375-381`.
- Documents: `docs/reference/storage-format.md:307-325`, `discovery.rs:1-17` and `bootstrap.rs:205-210` rustdoc, `docs/how-to/deployment.md:215`, the `REPOSITORY_NOT_FOUND` hint (`crates/jit/src/storage/errors.rs:172`), `docs/how-to/multi-agent-coordination.md:199-235`.

### 3.2 `jit worktree info` (`WorktreeInfo`; adding a code root)

- Type and derivation: `crates/jit/src/commands/worktree.rs:68-82`, `:131-163` (`JsonSchema`, so `jit --schema` changes).
- Rendering: `crates/jit/src/output/worktree.rs:26-33`.
- Tests: `commands/worktree.rs:458-466`, `crates/jit/tests/cli_repo_workflow/worktree_cli_tests.rs:26`, `:113`, `:173-176`, `external_data_root_tests.rs:82-83`, `:188-363`.
- Scripts: `.agents/skills/jit-execution-lead/scripts/dispatch-worker-worktree.sh:76` (`--field data_root`).
- Documents: `docs/reference/worktree-validate.md:28-100`.

### 3.3 Worktree identity placement and checker working directory

- Identity: `crates/jit/src/storage/worktree_identity.rs:92-205`, `worktree_paths.rs:355-373`, `storage/atomic_write.rs:91-160`; claims through `commands/claim.rs`, `storage/claim_coordinator.rs`; `docs/reference/storage-format.md:569-592`; `.gitignore:13`; `land.sh:19`.
- Checker directory and evidence: `gate_check.rs:1033-1057`, `:1702-1723`, `crates/jit/src/gate_execution.rs:81-131`, `:194-222`; documents `docs/reference/storage-format.md:327-334`.

### 3.4 Skill documents and scripts naming `.agents/skills/...`

Documents (agent-facing invocations):

- `.agents/skills/jit-execution-lead/references/worktree-dispatch-protocol.md:11`, `:30`, `:42`, `:54`
- `.agents/skills/jit-project-lead/SKILL.md:92`, `:93`
- `.agents/skills/jit-planning-lead/SKILL.md:48`, `:68`, `:73`, `:75`
- `.agents/skills/jit-planning-lead/references/breakdown.md:31`, `:35`
- `.agents/skills/jit-planning-lead/references/researcher-prompt.md:29`, `investigator-prompt.md:38`, `breakdown-analysis-prompt.md:60`, `synthesizer-prompt.md:55` (cross-skill `jit-execution-lead/references/return-contract.md`)
- Evals: `.agents/skills/jit-planning-lead/evals/evals.json:10`, `:19`, `:28` (`~/.agents/skills/...`), `.agents/skills/jit-execution-lead/evals/evals.json:9`, `:17` (absolute host paths)

Script headers and messages:

- `jit-execution-lead/scripts/check-leak-into-main.sh:14`, `:27`; `dispatch-worker-worktree.sh:14`, `:195`; `reclaim-worker-worktree.sh:25`
- `jit-project-lead/scripts/standards-scan.sh:44`, `standards-fix.sh:36`, `test-standards-scan.sh:19`, `test-standards-fix.sh:21`

Outside the skills:

- Gates: `.jit/gates.toml:347`, `:355-356`, `:373`, `:381-383`, `:612`, `:620-622`, `:639`, `:647-648`, `:694`, `:702-704`. These are this repository's policy and run from its root.
- Packaging: `profiles/jit-dogfood/manifest.toml:487-499`, `:519-…` (63 lines name the path), `crates/jit/src/profile/manifest.rs:415-549` (tests), `crates/jit/src/test_utils.rs:1159-1161`.
- `scripts/docs-policy-phrases.toml:116`, `dev/eval/skill-triggers/README.md`, `dev/eval/lead-skills-eval-baseline.md`. Archived plans under `dev/archive/` are history.

Skill documents that tell agents to read tracker files at `<cwd>/.jit` (bears on REQ-10 and REQ-11 in a linked worktree without `.jit`):

- `jit-planning-lead/SKILL.md:23-25`, `:69`; `references/breakdown.md:9-10`, `:32`
- `jit-project-lead/SKILL.md:23-24`, `:104`
- `jit-planning-lead/scripts/breakdown_manifest.py:538` (`--config` default `.jit/config.toml`)

### 3.5 Skill scripts that call jit or read `.jit`

| Script | jit / `.jit` use | Separate store from a linked worktree |
|---|---|---|
| `jit-execution-lead/scripts/land.sh` | `.jit` pathspecs `:18-27`; refuses `JIT_DATA_DIR` `:37`; `git rev-parse --show-toplevel` `:38`; `jit worktree exec` `:40` | From the primary it works once `[worktree].root` is declared; from a linked worktree it refuses |
| `jit-execution-lead/scripts/dispatch-worker-worktree.sh` | `jit worktree info --field data_root` `:76`; excludes the data root from the tracked-change check when it lies under the repository root `:81-85` | Works where jit resolves the store; fails under E1 or E3 |
| `jit-execution-lead/scripts/reclaim-worker-worktree.sh`, `check-leak-into-main.sh` | no jit call; `git rev-parse --show-toplevel` (`:39`, `:31`) | Unaffected |
| `jit-project-lead/scripts/standards-scan.sh` | `$root/.jit` `:82-86`; reads `config.toml` `:88-120`; `cd $root && jit` `:141` | Exits 2 |
| `jit-project-lead/scripts/standards-fix.sh` | `$root/.jit` `:95-98`; `cd $root && jit` `:419`, `:443`, `:456` | Exits 2 |
| `jit-planning-lead/scripts/breakdown_manifest.py` | default `--config .jit/config.toml` `:538` | Fails unless `--config` is passed |
| `jit-execution-lead/scripts/test-land.sh` | in-repository fixture `:54-55`; `git show …:.jit/events.jsonl` `:44`, `:87`, `:142` | Test fixture; no separate-store case |
| `jit-execution-lead/scripts/test-worktree-cache.sh` | unsets `JIT_DATA_DIR` `:20`; external non-Git store `:125-134` | Test fixture |
| `jit-project-lead/scripts/test-standards-scan.sh`, `test-standards-fix.sh` | `jit init` fixture, append to `.jit/config.toml` (`:49-55`, `:54-55`) | Test fixtures |
| `*/evals/setup-test-repo.sh` | `git add .jit` (`jit-execution-lead/evals/setup-test-repo.sh:112`, `:248`); copies `.jit/*.toml` (`jit-planning-lead/evals/setup-test-repo.sh:40-46`, `jit-project-lead/evals/setup-test-repo.sh:32-61`) | Eval fixtures |

### 3.6 Skill-script gates (`.jit/gates.toml`, repository-local policy)

| Gate | Command | Inputs | Fixture |
|---|---|---|---|
| `land-script-test` (`:338-358`) | `./.agents/skills/jit-execution-lead/scripts/test-land.sh` | `land.sh`, `test-land.sh` | own repositories, in-repository store |
| `standards-fix-test` (`:603-624`) | `./.agents/skills/jit-project-lead/scripts/test-standards-fix.sh` | `standards-fix.sh`, `standards-scan.sh`, `test-standards-fix.sh` | `jit init` fixture |
| `standards-scan-test` (`:630-650`) | `./.agents/skills/jit-project-lead/scripts/test-standards-scan.sh` | `standards-scan.sh`, `test-standards-scan.sh` | `jit init` fixture |
| `worktree-cache-test` (`:685-706`) | `./.agents/skills/jit-execution-lead/scripts/test-worktree-cache.sh` | dispatch, reclaim, test scripts | own repository and pool; external non-Git store case |
| `manifest-tool-test` (`:362-385`) | `./.agents/skills/jit-planning-lead/evals/test-manifest-tool.sh` | evals fixtures, `breakdown_manifest.py` | manifest fixtures |

All commands run from the checker working directory, the code root.

### 3.7 Documents with layout-dependent instructions

- `docs/reference/storage-format.md:305-336` (roots), `:516-567` (control plane), `:569-592` (identity)
- `docs/reference/configuration.md:484-560` (`[worktree]`; documents `enforce_leases` and `write_policy` but not `root`, which only `storage-format.md:313-319` documents)
- `docs/how-to/deployment.md:215` (environment variables)
- `docs/how-to/multi-agent-coordination.md:38-58`, `:176-197`, `:199-235` (`git add .jit/...` for sharing)
- `docs/tutorials/parallel-work-worktrees.md:22-68`, `:168-185`
- `docs/reference/worktree-validate.md:28-100`, `:206-335`
- `docs/how-to/troubleshooting.md` "Worktree Issues" (`:347`)
- `docs/how-to/custom-gates.md` (gate authoring; no landing gate)

Canonical homes under `@/charter/D-13`: setting, precedence and layout classification belong in `docs/reference/storage-format.md` "Data and Worktree Roots", with `docs/reference/configuration.md` `[worktree]` pointing there. The task-oriented setup (mount, linked worktrees, committing history, landing gate) has no existing home. Candidates are a new section in `docs/how-to/multi-agent-coordination.md` or a new how-to that cites the reference.

### 3.8 Other consumers of the layout classification

- `jit hooks install` writes to `paths.common_dir/hooks` (`dispatch/hooks.rs:13`, `commands/hooks.rs:21-43`). In the gf2 layout that is the store repository, where `scripts/hooks/pre-commit:24` matches `^\.jit/(config|gates)\.toml$` and so never matches the store's root-level paths.
- `jit init` scaffolds `.gitattributes` (`.jit/events.jsonl merge=union`) only when data and code share a checkout (`docs/reference/storage-format.md:321-323`).
- The gate-registry guard (`commands/worktree.rs:108-126`).
- `jit worktree store-divergence` (`commands/worktree.rs:172-200`) and the primary fallback in `storage/json.rs:806`, `:885`, `:1118`, both through `primary_data_root`.

## 4. Primitives

| Property the plan may assert | Operation | Delivers? |
|---|---|---|
| Linked worktree maps to the primary's store without environment | `WorktreePaths::primary_worktree_root` / `primary_data_root` (`worktree_paths.rs:398-436`) | Partly. It maps through `common_dir` when `common_dir` is named `.git`, but needs `WorktreePaths` built from a found store. Discovery is lexical (`discovery.rs:52-63`) and has no git access. The linked worktree's `.git` file names the common directory, but D-21 routes git facts through `Git::probe` (`git.rs:100-139`) |
| Code root is the invoking checkout | `JIT_WORKTREE_ROOT` / `with_worktree_root` (`bootstrap.rs:116-136`, `worktree_paths.rs:277-287`) | Yes when supplied per process (E7). A data-relative `[worktree].root` cannot express it |
| Code root validated first, with typed error | `validate_worktree_root`, `InvalidWorktreeRootError` (`bootstrap.rs:242-266`, `errors.rs:1346-1364`) | Yes for a supplied root. No check compares `RepositoryInvocation.current_dir` (`bootstrap.rs:24`) with the code root (REQ-02 refusal) |
| Per-checkout identity over a shared store | `identity_file` GitDir branch (`worktree_identity.rs:195-205`) with `checkout_control_dir` (`worktree_paths.rs:365-367`) and its lock (`worktree_identity.rs:207-216`) | Yes, but only when `relocated_worktree_checkout` is `Some`, which the gf2 layout never produces |
| Claims shared across checkouts | `shared_jit = common_dir/jit` (`worktree_paths.rs:205`) | Yes; in the gf2 layout this is the store repository's git directory |
| Gate runs recorded in the shared store | mutation-session publication into the selected data root (`repository_state_store.rs:1475-1494`) | Yes (E8) |
| Gate evidence names the invoking checkout | `code_checkout().head()` (`gate_check.rs:1718-1723`) | Yes when the code root is the invoking checkout (E7) |
| Store commit is atomic with publication | redo record is the only commit point (`redo_apply.rs:31-35`) | No. A post-apply git commit is a second, non-atomic step; apply deletes the record (`redo_apply.rs:1-11`) |
| Store commit holds exactly the mutation's files | record write set (`redo_record.rs:174-190`) | Yes as data, filtered to the Data root class. Worktree-class paths (projections, profile assets, archived documents; D-17) belong to the code repository |
| Store commit serialized against other writers | session holds bootstrap, repository and events locks through apply (`crates/jit/src/storage/repo_lock.rs:1-28`, `repository_state_store.rs:865-883`, `:1439-1442`) | Yes, if the commit runs inside the session before its guards drop. Sessions from different code checkouts take different worktree bootstrap locks but share the data root's repository lock |
| Replay is idempotent | redo apply converges (`redo_apply.rs:4-9`) | Yes for files; a commit step would need its own idempotence (nothing to commit when files match `HEAD`) |
| git can target the store repository | `GitCheckout::new` (`git.rs:193`), `-C dir` (`git.rs:141-146`), `WorktreePaths::git()` (`worktree_paths.rs:261-264`) | Yes for reads; no write operation exists yet |
| Pinned links resolve from every checkout | pinned evidence through `inspect_pinned_targets` in the code checkout (`json.rs:571`, `git.rs:1084`) | Yes for a full commit id; no for `HEAD` |
| Machine-local files kept out of store commits | data-root ignore region (`materialize.rs:421-435`) | No. It holds only `/tmp/`; locks and `worktree.json` show as changes in the store repository (E8) |

## 5. Architecture fit

- **Storage** owns discovery (`storage/discovery.rs`), layout classification (`storage/worktree_paths.rs`), identity (`storage/worktree_identity.rs`), publication (`storage/repository_state_store.rs`, `redo_apply.rs`) and git (`storage/git.rs`, D-21). A store commit and any new git probe belong there.
- **Commands** select roots (`commands/bootstrap.rs`) and run checkers (`commands/gate_check.rs`). A REQ-02 refusal belongs in bootstrap or gate orchestration, taking `current_dir` from `RepositoryInvocation` (`bootstrap.rs:24`) rather than reading process state. `checker_repo_root` currently reads `std::env::current_dir()` for non-file-backed stores (`gate_check.rs:1034-1036`).
- **Configuration**: a declaration that the store commits each mutation belongs in data-root configuration (`config.rs:1056-1065` is the `[worktree]` precedent), parsed through the shared declaration parser (`declarations/mod.rs`, per the 5046408a design).
- **Dispatch and CLI** capture environment once (`dispatch/mod.rs:142-143`). The server repeats that capture (`crates/server/src/lib.rs:85`).
- **Reuse**: `relocated_worktree_checkout` / `checkout_control_dir` for per-checkout identity, the `LayoutContext` probe cache (`worktree_paths.rs:30-74`) for the process budget, `primary_worktree_root` for the linked-to-primary mapping, `ManagedDocumentClaim` data-root ignore region (`materialize.rs:421-435`) for store ignores, and `jit worktree exec` for script-side locking.
- **Skills**: scripts take paths from `jit worktree info` fields rather than `<checkout>/.jit`. `dispatch-worker-worktree.sh:76` is the existing pattern.

## 6. Invariants

| Change | Invariant / decision | Preserved? |
|---|---|---|
| Separate store as a declared layout | `@/charter/D-1` "versioned by the project's own git history" (`dev/vision/9db27a3a-charter.md:53-65`) | The store is versioned by its own repository; the decision text names the project's history. Charter wording decision needed |
| Discovery reaching the primary's store | `@/charter/D-4`, `@/charter/D-24` git optional (`dev/vision/9db27a3a-charter.md:89`, `:458`) | Preserved if non-Git discovery is unchanged and the git step runs only where a `.git` boundary stopped the walk |
| Discovery adding a git probe | `@/charter/D-21`, process budget (`dev/active/5046408a/design.md` "Process budget") | Preserved if the probe goes through `Git::probe` and reuses `LayoutContext` |
| Store commit after publication | `@/inv/atomic-writes` (`.jit/invariants.toml:41-44`) | File publication stays atomic. The commit is a second state; an interruption between apply and commit leaves published, uncommitted files with no record of the write set |
| Store commit | `@/charter/D-17`, `@/inv/history-independent-cost` (`.jit/invariants.toml:133-136`) | At risk. `git commit` reads and writes the store index, whose size grows with every record kept (this repository tracks 8883 gate-run files). Cost scales with record count, not with the mutation's write set |
| Store commit | `@/inv/derived-state-coherence` (`.jit/invariants.toml:46-49`) | Preserved if the commit takes only the record's Data-class paths inside the session |
| Store commit | `@/charter/D-22`, `@/charter/D-25` | Preserved if readers take no new lock |
| Per-checkout identity | D-17 machine-local control files stay outside the record (`charter:308-330`) | Preserved: identity publication uses `publish_git_control_file` (`atomic_write.rs:149-160`) |
| Code root per checkout | `@/charter/D-26` record root binding (5046408a) | Preserved; records already bind their worktree root |
| New layout class | `@/inv/one-computation`, `@/inv/convention-convergence` | Preserved if the gf2 layout reuses the relocated-checkout identity and coordination path instead of adding a parallel one |
| Script changes | `@/inv/domain-agnostic` | Skill scripts are repository material; engine changes add no paths beyond the engine's own storage paths |
| Tests | `@/inv/orthogonal-tests`, `@/inv/shared-test-contracts` | Separate-store fixtures should join the existing `external_data_root_tests.rs` and `JitCli` fixtures rather than adding a parallel harness |
