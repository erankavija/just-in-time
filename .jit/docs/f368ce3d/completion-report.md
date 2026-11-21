# Completion report: f368ce3d

> **Diátaxis Type:** Reference

## Epic Complete: Take engine vocabulary and test switches only from declarations and caller inputs (f368ce3d)

The engine values the [investigation](investigation.md) classified as valid and open are now either read from a declaration or deleted, so a repository that declares nothing gets nothing. All seven tasks are done on main, each with every configured gate passed.

### Success Criteria

- [x] REQ-01: no production source names declared vocabulary. Delivered by:
  - 13b3c288: no namespace in label errors.
  - eeccfa43: the rejection namespace comes from its role.
  - cffb38fe: criterion markers come from item-kind declarations.
  - 5d3bfddf: no level fallback.
  - fdd3acfb: no level literal or type name in `web/src`.
  - 4c6ba734: no fabricated `main`.
  - 5c0731bf: no base branch, no hook.

  The link-validator path list went with a69e3988 (plan D4). S1, S4 and C22 are exempt (plan D5).
- [x] REQ-02: `--reason` records under the namespace declaring `role = "rejection-reason"`. With no such namespace it refuses, naming the declaration, and writes nothing. Delivered by eeccfa43.
- [x] REQ-04: `{container.criteria}` expands the declared-marker items as source text, in description order. Delivered by cffb38fe. Its REQ-01 was amended by the steward on 2026-11-21 to "separated by newlines".
- [x] REQ-06: no label-format message names a namespace (plan D10). Delivered by 13b3c288.
- [x] REQ-07: `issue list --strategic` returns declared strategic types only, and an empty list when none is declared; the fallback is deleted. Delivered by 5d3bfddf.
- [x] REQ-08: the web graph clusters on the served `strategic_types`, and `web/src` has no level literal. Delivered by fdd3acfb.
- [x] REQ-10: no production source reads `JIT_TEST_MODE` (already met, plan D6). 5c0731bf REQ-08 audited every remaining environment read: each is a documented product input, and the test switches compile only under `test-support`.
- [x] REQ-11: the product makes no branch comparison. `validate --branch-drift`, the shipped hook, `jit hooks install` and `compare_with_base` are deleted (`@/charter/D-31`). Delivered by 5c0731bf; the gate-registry guard went with a69e3988.
- [x] REQ-12: the comparison prose left with the code it described. Delivered by 5c0731bf.
- [x] REQ-13: each rebinding task has a test over differing declarations and a test over none (plan D8):
  - eeccfa43: a `closure` or `outcome` namespace, and no role declared.
  - cffb38fe: a `[must]` marker, and no marked kind declared.
  - 5d3bfddf: a level-3 strategic type, and none declared.
  - fdd3acfb: a foreign hierarchy, and no strategic types served or present.

  13b3c288 and 4c6ba734 delete their sites, so they have nothing to rebind.

### Key Decisions

- Dispatch:
  - Codex gpt-6-luna took 13b3c288 (narrow, exact criteria).
  - Codex gpt-6.1-sol took 5d3bfddf (moderate).
  - Claude Sonnet took 4c6ba734.
  - Claude Opus took fdd3acfb, eeccfa43, cffb38fe and 5c0731bf, which set contracts or had the widest footprints.
- Lead review sent back three changes:
  - fdd3acfb: primary clusters formed on the container's level rather than its type, which broke REQ-01.
  - cffb38fe round 1: items ordered by kind, and a clippy allow.
  - cffb38fe round 2: two parallel index functions, merged into one `index_items` in description order (`@/inv/one-computation`).
- Small fixes I made on main:
  - doc-review lines on 13b3c288, 4c6ba734, fdd3acfb, 5d3bfddf, eeccfa43 and 5c0731bf.
  - 13b3c288: removed a duplicate pattern test, and the lowercase rule now covers any uppercase character in the namespace.
- eeccfa43 landed in two steps: code first, then a jit reinstall, then the `.jit/config.toml` role line. This kept the PATH binary from failing on `unknown field 'role'`.
- Item parsers now record each entry's source span once, for all three formats. The span gives both document order and exact source text (cffb38fe).

### Escalations

- cffb38fe passed its rework limit on new gate findings: the hardcoded Markdown parser and flattened text. The steward approved one final attempt, with REQ-01's "source text" standing.
- cffb38fe had new findings after that final attempt: an inserted value was rescanned for tokens, and "one per line" was false for multi-line items. The steward ruled lead takeover. I made interpolation one-pass and amended REQ-01 and the plan contract.
- Cross-lead hazards I reported:
  - A cargo-ci run on main raced another lead's merge. This led to the main-tree reader-writer lock.
  - The eeccfa43 config needed a jit reinstall between landings.

### Issues Discovered During Execution

None. No issue was created.

### Holistic Quality Notes

- `crates/jit/src/storage/reference.rs` keeps an illustrative gate-run sample (`branch: "main"`, gate key `tests`) in the generator for the storage-records reference page. It is example data for a documentation page, the same class as the illustrative prose plan D5 exempts (S4), and no product behavior reads it.
- 5c0731bf kept the hidden `--divergence` stub, now pointing at `jit query divergence`, because the hidden-flag schema test needs a hidden flag. The validate leases response now carries exactly one check, and its JSON shape is unchanged.
- I could not add the `cargo-ci-features` gate to cffb38fe, whose rework touched the feature-gated HTML and XML parsers. Feature-enabled clippy and tests passed in its worktree instead, run by the worker and by me: `cargo clippy -p jit --features html,xml --all-targets -- -D warnings` was clean, and `cargo test -p jit --features html,xml` passed every suite (2982 and 958 among them, 22 doctests, 0 failed) on the rebased branch before landing. The run's log is not kept in the repository.
- Holistic-review advisory F3, pre-existing and left as a follow-up candidate: the glossary's Strategic entry (`docs/reference/glossary.md:50`) presents profile vocabulary without the declaration rule.
- Reported to the steward and out of scope: `cargo doc -p jit --no-deps` fails on existing private intra-doc links in `commands/document.rs`, `materialize.rs` and `lock_cleanup.rs`.
