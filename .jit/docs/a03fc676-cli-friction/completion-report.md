# Epic Complete: Remove the highest-frequency CLI friction measured in agent sessions (a03fc676)

> **Diátaxis Type:** Reference

The four causes above the investigation's frequency floor are removed. A failed
item address now names the addresses that resolve. `gate status` needs no key,
and its latest and history views share one envelope. `issue show` and
`issue status` each have one JSON shape. Every dependency-edge writer keeps the
graph reduced and reports what it skipped or removed. No command, flag or alias
was added, and `dep add --reduce` was removed.

### Success Criteria

- [x] REQ-01: Item-address failures print the resolvable forms for an issue reference alone, a bare issue id, an issue address without its kind, a project kind without `@/` and a bare self-id, or state that no matching item exists. Delivered by 38269d11.
- [x] REQ-02: `jit gate status <id>` without a key reports the run each required gate's state names, in required order. An issue with no required gates yields `count: 0`. Delivered by 108d717f.
- [x] REQ-03: The latest and history views serialize through one `{count, message, results}` envelope. A gate without a recorded run is an entry with `key` and `status`, plus `run_id` when its record is absent. Delivered by 108d717f.
- [x] REQ-04: `jit issue show` takes exactly one id. `jit issue status --json` always emits `{count, issues}`. Delivered by f84a2163.
- [x] REQ-05: `jit dep add`, template application and batch creation write edges through one derivation, `derive_dependency_edits`. `jit dep add` and template application report removed edges (`reduced`) and implied edges with their path (`skipped`). Batch creation creates only new issues, so it reports its unwritten edges under `skipped` with their path and has no `reduced` list. An implied edge changes nothing, and `--reduce` is gone. Delivered by 27edc1be, ee24f130 and d78bd456.
- [x] REQ-06: The CLI reference, `--help`, `jit --schema`, the agent skills, the content standards and the README describe only the resulting forms. `--reduce` and multi-id `issue show` appear only in history. Each child swept its own surface.
- [x] REQ-07: Each of the four observed failing address forms has a test asserting that its message contains a form that resolves (`crates/jit/src/commands/item.rs`). Delivered by 38269d11.

### Key Decisions

- **Sequenced tasks:** the gate, issue, dep and batch tasks ran one after another, because each edits `cli.rs`, `output.rs` and the CLI reference. The item task ran beside the gate task.
- **Earlier WIP reused:** abandoned WIP branches from an earlier session for 38269d11 and 108d717f are archived as `wip-archive/<id>`. Their diffs seeded the wave-1 workers as an unverified starting point.
- **Snapshot read for gate status:** the 108d717f rework added `GateOps::get_selected_gate_runs`. It projects only the selected gates from one issue load, so a response never mixes issue versions or reads an unselected record.
- **Template reports:** the 27edc1be rework finalizes template reports over the completed graph. Implied paths and `reduced` therefore describe the published graph. ee24f130 lifted these helpers into `commands/dependency.rs`, and template application and batch creation share them.
- **Batch report:** batch creation reports skipped edges by manifest key, and its implying path follows entry order. Dry-run and creation therefore print identical reports, and a batch has no `reduced` list because every batch issue is new.
- **Staffing:** workers alternated Claude and Codex, with the tier chosen by difficulty: Sonnet (38269d11, ee24f130), gpt-6.1-sol high (108d717f), Opus (27edc1be) and gpt-6-luna xhigh (f84a2163).

### Escalations

- **holistic-review F1, round 1:** the investigation's per-cause counts had no preserved classification ledger. The steward ruled to reword the frequency claims rather than rebuild or commit transcript-derived records. `investigation.md` and the epic Background now state that the counts come from one unpreserved LLM classification run, and that the candidate extraction and the replay are the reproducible evidence. The counts and criteria are unchanged.
- **holistic-review F1, round 2:** the reviewer required a recorded decision accepting the gap. The project owner decided to accept it, and the steward relayed that decision. It is recorded as `@/issue/a03fc676/decision/D-01`. Follow-up fe2ae24c recomputes the November baseline with a preserved detector.

### Issues Discovered During Execution

- d78bd456 — Skipped implied template edges change no repository data (wave 5). holistic-review F2: the shared edge writer still emitted a dependency-add event and reordered dependencies for an implied template or batch edge. It passed all gates in one round.

### Holistic Quality Notes

- **Code review found real defects.** Rework counts: 108d717f 1, 27edc1be 2, f84a2163 1, ee24f130 2. The blocking findings were read consistency, implied requests that mutated storage, invalid witness paths, dry-run instability, and test-ownership duplication (`@/inv/orthogonal-tests`). Every one is closed at HEAD.
- **Tracker state in a worktree:** gate evaluations in a worker worktree write that worktree's store. The lead commits that state on the branch as a separate `chore(jit:<id>)` commit before `land.sh`, which syncs only the invoking checkout's store. One early 38269d11 docs commit (`1c433f17c`) also contains tracker files from an `-a` commit.
- **Gate-run infrastructure faults:** one `cargo-ci` run errored because the sccache server kept a reclaimed worktree's `TMPDIR`; stopping the server fixed it. One `clippy` run hit a rustc internal compiler error that did not reproduce. Neither was a repository defect.
