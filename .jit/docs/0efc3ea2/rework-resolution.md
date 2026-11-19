# Rework resolution: 0efc3ea2

> **Diátaxis Type:** Reference

All four findings from review run `5fdf7e3d` are resolved in the working tree.
No commit or tracker mutation was made by this worker. Tracker issue, event and
review-run changes were already present when this rework began.

## Resolution table

Round 1 is the current rework. Search rows quote the matching source text;
resolutions cite the current working tree. Repeated review and audit findings
are retained individually so the audit can be checked directly.

| # | Round | Source (reviewer / audit-1 / audit-2 / search) | Finding (verbatim) | Resolution (file:line) |
|---|-------|------------------------------------------------|--------------------|------------------------|
| F1 | 1 | reviewer | Default server issue listings bypass the Archived visibility filter. | `crates/jit/src/commands/issue.rs:645` delegates to the shared listing command; `crates/server/src/routes.rs:316` applies `query_listing` to the complete capture. Explicit state query at `routes.rs:306`; regression at `routes.rs:1518`. |
| F2 | 1 | reviewer | The CLI grammar reference still advertises the removed archive command group. | `docs/reference/cli-command-grammar.md:21`, `:25`, `:119` remove all three claims. The documentation sweep found no other occurrence of this command group. |
| F3 | 1 | reviewer | The standards sweep omits Archived issue records despite its all-state contract. | `.agents/skills/jit-project-lead/scripts/standards-scan.sh:143` combines default and explicit Archived listings; owning assertion in `test-standards-scan.sh:193`. |
| F4 | 1 | reviewer | Hardcoded document scan roots exclude the charter location the updated skill introduced. | `.agents/skills/jit-project-lead/scripts/standards-scan.sh:407` resolves each live issue directory through `jit doc dir`; updated scope at `:12` and `../SKILL.md:101`. |
| A1-1 | 1 | audit-1 | Default server issue listings bypass the Archived visibility filter. | Same F1 resolution; `crates/server/src/routes.rs:185` retains every state for graph captures. |
| A1-2 | 1 | audit-1 | The CLI grammar reference still advertises the removed archive command group. | Same F2 resolution at `docs/reference/cli-command-grammar.md:21`. |
| A1-3 | 1 | audit-1 | The standards sweep now omits Archived issue records despite its all-state contract. | Same F3 resolution at `.agents/skills/jit-project-lead/scripts/standards-scan.sh:143`. |
| A1-4 | 1 | audit-1 | Hardcoded document scan roots exclude the charter location introduced by the updated skill. | Same F4 resolution at `.agents/skills/jit-project-lead/scripts/standards-scan.sh:407`. |
| A2 | 1 | audit-2 | No matches. | The prescribed marker search over `verification.md` returned exit 1 with no output before editing. |
| S1 | 1 | search | `ctx.executor.issues().list_issues(None, None, None)?` (`crates/jit/src/dispatch/test_group.rs:48`) | `crates/jit/src/commands/issue.rs:645` now delegates to the canonical listing command for this caller. |
| S2 | 1 | search | `ctx.executor.issues().list_issues(None, None, None)?` (`crates/jit/src/dispatch/test_forms.rs:143`) | Same shared fix at `crates/jit/src/commands/issue.rs:645`. |
| S3 | 1 | search | `ctx.executor.issues().list_issues(None, None, None)?` (`crates/jit/src/dispatch/test_forms.rs:170`) | Same shared fix at `crates/jit/src/commands/issue.rs:645`. |
| S4 | 1 | search | `.list_issues(None, None, None)` (`crates/server/src/lib.rs:185`) | Same shared fix at `crates/jit/src/commands/issue.rs:645`; the startup test still uses the default visibility policy. |
| S5 | 1 | search | “The read-only `archive` noun uses a target selector in the verb slot, as specified below.” | Removed from `docs/reference/cli-command-grammar.md:21`. |
| S6 | 1 | search | `` `label`, `events`, `archive`, `snapshot`, `worktree`, `hooks`, `item`, `` | Removed the deleted noun at `docs/reference/cli-command-grammar.md:25`. |
| S7 | 1 | search | “claim, doc, and archive surfaces” | Corrected at `docs/reference/cli-command-grammar.md:119`. |
| S8 | 1 | search | `active_dir="$root/dev/active"` | Deleted; `.agents/skills/jit-project-lead/scripts/standards-scan.sh:407` uses canonical directory resolution. |
| S9 | 1 | search | `scan_doc_dir "$active_dir" 1` | Replaced with canonical directories at `.agents/skills/jit-project-lead/scripts/standards-scan.sh:415`. |
| S10 | 1 | search | “dev/active whose owning issue (by &lt;short-id&gt;- filename prefix or document link) is not done.” | Replaced the old scope comment at `.agents/skills/jit-project-lead/scripts/standards-scan.sh:12`; obsolete ownership maps and exemptions were removed. |
| S11 | 1 | search | “live dev/active doc scanned” | Replaced stale scope fixtures with a charter at `jit doc dir` in `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh:109`, with its owning assertion at `:191`. |
| S12 | 1 | search | “dev/active owned-by-Done doc exempt (filename prefix)” | Replaced filename inference with the canonical Done issue directory fixture at `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh:114` and assertion at `:192`. |
| S13 | 1 | search | “dev/active owned-by-Done doc exempt (doc linkage)” | Removed the obsolete linkage exemption fixture; Done directory behavior is owned by `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh:192`. |
| S14 | 1 | search | `$4: unbound variable` (`assert_present` failure rendering) | `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh:146` handles the optional detail argument even when an assertion fails. |
| S15 | 1 | search | `$4: unbound variable` (`assert_absent` failure rendering) | Same defect fixed at `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh:150`. |

## Computation and scope

`query_listing` owns visibility for CLI and HTTP listings. The domain
`query_all` remains necessary as the unrestricted field-filter computation
used by state rollups (`crates/jit/src/commands/query.rs:296`). It is also the
filter primitive used by `query_listing`. A complete repository capture is
separate from listing visibility and feeds the graph (`routes.rs:185`).
The web UI already requests `/graph`, so it retains its complete graph view.
The explicit HTTP listing path is documented at
`docs/reference/cli-commands.md:2371`.

The scanner retains `docs/` as the adopter documentation scope and obtains live
issue directories from `jit doc dir`, including configured roots and stores
outside the code checkout. Shared fixtures now seed those actual directories
(`test-standards-fixtures.sh:37`, `:54`). Tests cover default paths, Done
exemption, overrides replacing the default root, linked checkouts and separate
stores (`test-standards-scan.sh:191`, `:207`, `:230`, `:248`).

## Search disposition

The finding-specific searches covered `crates`, `docs`, `.agents`, `scripts`,
`contrib`, `web/src` and `README.md`. Other uses of the word archive concern the
retained issue state, profile tar files, release downloads or historical links.
The full removal-pattern search still finds only the benchmark observations
already recorded in [historical-matches.txt](historical-matches.txt).

## Changed paths for the lead

Code:

- `crates/jit/src/commands/issue.rs`
- `crates/jit/src/commands/query.rs`
- `crates/server/src/routes.rs`
- `.agents/skills/jit-project-lead/scripts/standards-scan.sh`
- `.agents/skills/jit-project-lead/scripts/test-standards-scan.sh`
- `.agents/skills/jit-project-lead/scripts/test-standards-fixtures.sh`

Docs:

- `docs/reference/cli-command-grammar.md`
- `docs/reference/cli-commands.md`
- `.agents/skills/jit-project-lead/SKILL.md`
- `.jit/docs/0efc3ea2/verification.md`
- `.jit/docs/0efc3ea2/rework-resolution.md`

Tracker config: none. The existing issue/event/review-run changes belong to the
lead's review run and are untouched.

## Validation verdict

All executable rework checks passed: `./scripts/cargo-ci.sh` (formatting,
zero-warning Clippy, 4,997 workspace tests, 25 doctests and build budgets),
web tests/lint/build (222 tests), scan tests (49 assertions) and fixer tests
(57 assertions). The lead runs `docs-mechanical` after committing.
Production Rust lines are 72,470 at HEAD and 72,466 in the working tree; the
original baseline was 78,360. See [verification.md](verification.md) for the
measurement method and final audit evidence.
