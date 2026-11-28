# cd65f98a review evidence (round 5)

Main at 0c3491d64; start commit c99fc88ee.

## Touched set

Kept (exhaustively listed below):
- `crates/jit/src/validation/engine.rs`
- `crates/jit/src/validation/local.rs`
- `crates/jit/src/validation/desugar.rs`
- `crates/jit/src/domain/type_taxonomy.rs`
- `crates/jit/src/validation/mod.rs`
- `crates/jit/src/validation/strictness.rs`
- `crates/jit/src/domain/mod.rs`

Restored whole to c99fc88ee and outside the touched set: `graph/hierarchy.rs`, `validation/graph.rs`, `declarations/rules.rs`, `domain/item.rs`, `domain/queries.rs`, `validation/report.rs` (`git diff c99fc88ee HEAD` over them is empty).

## Mechanical checks over the kept files

```
$ token_equiv.py c99fc88ee HEAD <kept files>
token-equivalent
$ protected_check.py c99fc88ee HEAD <kept files>
clean
$ anchor_check.py c99fc88ee HEAD <kept files>
anchors ok
$ novel_check.py c99fc88ee HEAD <kept files>
crates/jit/src/validation/engine.rs:544: Kept local to the renderer so the message layer carries no dependency
crates/jit/src/validation/engine.rs:839: bypassing the TOML loader (which would reject the duplicate name).
crates/jit/src/domain/type_taxonomy.rs:1: Pure validation of configured issue-type labels and their membership labels; dependency
crates/jit/src/domain/type_taxonomy.rs:2: graph containment is handled by [`crate::graph::hierarchy`]. Dependencies are not
crates/jit/src/domain/type_taxonomy.rs:3: restricted by type: any issue may depend on any other.
5 novel comment line(s)
$ overview_check.py <kept files>
overviews ok
```

Novel lines, verified against the code: type_taxonomy.rs:1-3 is the REQ-06 correction (membership checks are implemented by validate_strategic_labels and validate_orphans; containment lives in crate::graph::hierarchy; dependencies are unrestricted by type). The two engine.rs lines are original lines with one sentence deleted (a restated function summary; a restated test property).

## REQ-08

```
git ls-files -z -- crates/jit/src/domain crates/jit/src/graph crates/jit/src/validation crates/jit/src/declarations crates/jit/src/document crates/jit/src/query_engine | xargs -0 grep -h -c -E "^\s*//" | awk "{s+=\$1} END {print s}"
5759
```

6,498 at c99fc88ee, so the scope fell by 739 lines (target: at least 500).

## REQ-09: jit --schema byte-identical to the baseline built at 9aee8fecb
