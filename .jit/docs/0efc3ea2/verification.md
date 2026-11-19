# 0efc3ea2 verification

> **Diátaxis Type:** Reference

The document-relocation subsystem, its command group, policy contributions,
records, event and output/error surfaces are removed. Stable document lookup,
listing and external references remain. CLI and HTTP listings share the
visibility computation; complete graph captures retain every state.

## Rework outcome

The four findings from failed review run `5fdf7e3d` are resolved. The complete
[resolution table](rework-resolution.md#resolution-table) includes the review,
both prescribed audits, every additional matching defect, and working-tree
file and line citations. Its changed-path inventory separates code, docs and
tracker configuration for the lead.

The server regression reproduced the default-listing failure before the fix.
It now proves default omission, explicit state selection and complete graph
capture through the shared server snapshot. The scan regressions reproduced
omissions of an Archived record, a charter at the default stable path and a
configured document root. Shared fixtures also cover linked checkouts and a
store outside the code repository.

## Validation evidence

This rework's completed checks:

- `./scripts/cargo-ci.sh`: formatting passed; workspace/all-target Clippy
  passed with warnings denied; 4,997 workspace tests passed with no skips;
  25 doctests passed with none ignored; build-budget checks passed.
- Web tests: 222 passed; lint and production build passed, invoked from the
  worktree root with `npm --prefix web`.
- Skill scan suite: 49 assertions passed. Skill fixer suite: 57 assertions
  passed after the shared fixture changes.
- `git diff --check` passed.
- Audit 1 returned one failed review run with four findings. Audit 2 returned
  no matching lines before editing and after the evidence update.

The original preservation test covers every source and target state pair
against a populated document directory, a binary asset and an external
reference, comparing repository files and reference records. The full Rust
suite above includes it and the existing listing-visibility owner test.

No commit or tracker mutation was made by this worker. Issue, event and
review-run changes were already present at the start of this rework and remain
untouched.

## Production Rust lines

`python3 scripts/production-lines.py 63412aef0` reports **78,360** production
lines before the original removal. The committed rework starting point,
`python3 scripts/production-lines.py HEAD`, reports **72,470**. The working tree
reports **72,466**, a total reduction of **5,894**, exceeding the deleted
modules' **5,294** production lines.

For the working tree, the counter's source enumeration was replaced with
`Path('crates/jit/src').rglob('*.rs')` and Git blob reads with `Path.read_text()`.
All other counting logic was unchanged, including discovery of test-only child
modules from their parent declarations. Independent single-file counts cannot
see those parent declarations.

## Lead validation

The lead runs `./scripts/docs-mechanical.sh` after committing. This worker
cannot stage or commit, and the checker compares projected output against the
Git index. The rework does not change any generated region or its source.

## Retained historical search matches

The prescribed removal-pattern search still returns 5,975 matching lines in
62 saved benchmark and suite-inventory files under `dev/benchmarks/`. These are
recorded observations of prior revisions. No current source, configuration,
skill or adopter-documentation surface matches.
[The inventory](historical-matches.txt) identifies every remaining matching
line and its retention reason.
