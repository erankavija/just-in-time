## Epic Complete: Keep issue documents at stable paths and give each CLI capability one command (bba2903f)

Each issue owns one document directory in the data root, and no state change moves a document. The CLI keeps one spelling per capability: wrapper, archival and registry-editing commands are gone, and one validation command checks configuration, enforcement drift and document links. In this repository, every issue-owned development document sits in its issue's directory, and files with no owning issue sit in `dev/unowned/`.

### Success Criteria

- [x] REQ-01: the document directory is `<data root>/docs/<short_id>[-<slug>]`, and `[documentation] root` is the only documentation key. Delivered by ed7f6f5f.
- [x] REQ-02: a slug can be supplied at creation, singly or in a batch, and stays stable across changes. Creating without a slug hints at one. Delivered by ed7f6f5f.
- [x] REQ-03: `doc dir` takes the issue alone, prints the path and creates nothing. Delivered by ed7f6f5f.
- [x] REQ-04: `doc list` labels entries `owned` or `external`, and `doc add` refuses a path inside the issue's own directory. Delivered by ed7f6f5f.
- [x] REQ-05: no transition touches a document, and `Archived` differs only in listing visibility. Delivered by 0efc3ea2; the amendment that retires `issue_released` came with 5e925051.
- [x] REQ-06: archive planning and execution, conformance, classification, citation scanning and evidence records are absent. Delivered by 0efc3ea2 (with the `doc conformance` removal in ed7f6f5f).
- [x] REQ-07: there is no document-content, history or diff, asset, snapshot, event, worktree-listing, graph-export, label-listing or top-level search command. Delivered by f8077672.
- [x] REQ-08: one spelling per capability, and `issue list` gains `--closed`, `--strategic`, `--no-dependencies` and `--include-archived`. Delivered by 5e925051.
- [x] REQ-09: assignment changes only through `issue update`, children come from the dependency query and rollups from the count query, and no multi-gate or multi-issue evaluation remains. Delivered by 5e925051.
- [x] REQ-10: no gate or preset definition commands, no `config set` and no hierarchy printing. Delivered by a69e3988.
- [x] REQ-11: `validate` reports configuration errors, enforcement drift and broken document links, with a test per finding class. `issue status` exits 4 on an unpassed required gate. Delivered by a69e3988 and 58eec397, which limits scanning to recognised document formats.
- [x] REQ-12: the server, web UI, profiles, skills, schema and docs name nothing removed. Delivered by ed7f6f5f, 0efc3ea2, f8077672, 5e925051 and a69e3988, plus 77194044 for the demo script and eval fixture.
- [x] REQ-13: every issue-owned directory from `dev/active`, `dev/archive`, `dev/studies` and `dev/plans` is under `.jit/docs/`, every reference resolves, and `jit validate` passes with 0 warnings. The product ships no migration code. Delivered by 47f1f24a.
- [x] REQ-14: charter decision D-32 records that issue documents live at a stable path in the data root and that a state change never moves a document. Delivered by 47f1f24a.
- [x] REQ-15: production Rust (`scripts/production-lines.py`) fell from 78983 lines at 7728baa91 to 66280 at 52066f614, a cut of 12703. Delivered by 0efc3ea2, f8077672, 5e925051 and a69e3988.

### Adopter repairs stated in the CHANGELOG

- Drop `artifact_archive_executed`, `issue_released` and `gate_definition_*` lines from `.jit/events.jsonl`.
- Delete every `[documentation]` key other than `root`.
- Rewrite JSON gate presets as `.jit/config/gate-presets/<name>.toml`.
- Strip `documents[].assets` from issue records.

### Key Decisions

- Folding link checking into `validate` goes through `locate_document`, so validation and `doc dir` share one path computation.
- The F10 fix finds a TOML syntax error's gate entry by parsing the longest prefix that ends before the error line. The first fix scanned lines and misread `[` lines inside multiline strings as table headers.
- An unloadable `gates.toml` is a `gate-definition` finding and still stops the remaining passes. Making it a non-structural failure would have changed how `validate --fix` skips repairs.
- 58eec397 was filed when the document move exposed validation scanning fonts, scripts and vendored JavaScript as markdown. It decides scannability by path through the existing format registry.
- 47f1f24a also raised the `active`, `archive`, `studies` and `plans` levels nested inside archived container directories, so no issue directory keeps an old area name.

### Escalations

The owner's and steward's decisions are recorded in `progress.json` under `escalations`. This session added:

- cd1da611 (container slugs): the lead recommended rejection under D-18, since `{container.dir}` and ed7f6f5f's slug deliver it. The steward agreed and holds the decision for the owner; it is outside this epic.
- 47f1f24a landing: the steward coordinated a freeze on `dev/` across the other leads, and the landing was made under the main-tree lock.
- Steward assignment: the jq example for findings across every gate run replaces rejected e57095a4 (299c7342).

### Issues Discovered During Execution

- 77194044 — Demo script and sw-with-children eval run clean on the current CLI. Found by a69e3988's docs sweep.
- 299c7342 — Gate how-to lists findings across every recorded run. Steward assignment.
- 58eec397 — Validation scans only documents in a recognised format. Exposed by 47f1f24a's move.

### Holistic Quality Notes

- Deferred, advisory and pre-existing: a69e3988's code-review round 7 noted that registered document paths bypass filesystem checks (`crates/jit/src/document/link_validator.rs:95`). Whole-repository and issue-scoped validation can therefore disagree about one link. No epic criterion depends on it; it deserves its own issue.
- Retired event types fail every read of the event log, because the reader has no compatibility path. Each retirement therefore needed a same-landing data repair in this repository and a CHANGELOG repair for adopters.
- Gate runs recorded in a worker's worktree do not land, so each gate was re-evaluated on main after landing and the review history copied over.
