# 0efc3ea2 verification

> **Diátaxis Type:** Reference

The document-relocation subsystem, its command group, policy contributions,
records, event and output/error surfaces are removed. Stable document lookup,
listing and external references remain. The listing view hides retired issues
unless their state is requested; filtering and delivery counts retain their
previous semantics.

## Evidence

- The file-preservation test passed before deletion. It exercises every source
  and target state pair against a populated document directory, a binary asset
  and an external reference, comparing repository files and reference records.
- The visibility regression failed before its implementation and passes now.
- Binary schema inspection finds neither removed command family.
- All 4,996 workspace tests and 25 doctests pass; no tests were skipped.
- Formatting and workspace/all-target Clippy pass without warnings.
- Web tests (222), lint and production build pass.
- The changed skill's scan and fix suites pass (45 and 57 assertions).
- Generated event, storage-record and exit-code references were regenerated.
  Configured project projections were rendered and a second render was
  byte-identical.
- Existing issue records, gate-run records and event history have no diff.
  No issue state or gate verdict was changed, and no commit was made.

## Production Rust lines

The baseline is `python3 scripts/production-lines.py HEAD`: **78,360**.
The working tree is **72,470**, a reduction of **5,890**. The deleted modules
accounted for **5,294** under the same counter.

For the working tree, the counter's source enumeration was replaced with
`Path('crates/jit/src').rglob('*.rs')` and Git blob reads with `Path.read_text()`.
All other counting logic was unchanged, including discovery of test-only child
modules from their parent declarations. This preserves the baseline's exclusions;
independent single-file counts cannot see those parent declarations.

## Remaining gate result

`./scripts/docs-mechanical.sh` exits 1 solely at M5:

```text
DRIFT: projected region(s) are stale — the committed copy does not match
```

Its checker compares the rendered target against the Git index. The intended
one-line deletion in `docs/reference/rules-and-gates.md` remains uncommitted
because this worker cannot stage or commit. Rendering is idempotent; the lead
must commit the source and regenerated reference, then rerun the gate. All
other mechanical documentation checks pass.

## Retained historical search matches

The requested search returns 5,975 matching lines in 62 saved benchmark and
suite-inventory files under `dev/benchmarks/`. These are recorded observations
of prior revisions. No current source, configuration, skill or user-documentation
surface matches. [The inventory](historical-matches.txt) identifies every
remaining matching line and its retention reason.
