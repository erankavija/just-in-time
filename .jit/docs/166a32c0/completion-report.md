## Complete: A separate store keeps its claims and leases out of the code repository's Git directory (166a32c0)

A store kept in its own Git repository now keeps its claims control plane and every checkout's identity in its gitignored `.jit/control/`, and jit writes nothing under the code repository's Git directory. Landed as merge c400b5891.

### Success Criteria

- [x] REQ-01: claim, heartbeat, release, recover and force-evict touch only `<data root>/control/` — `test_commands_over_store_repository_write_only_the_store_control_plane`
- [x] REQ-02: no write under the code Git directory; git runs with `GIT_OPTIONAL_LOCKS=0`, and control-plane access never follows links — the same test plus `test_control_writes_over_a_store_repository_refuse_*`
- [x] REQ-03: checkouts sharing a store contend for one lease — `test_linked_checkouts_share_claims_under_the_layouts_control_plane`
- [x] REQ-04: identity keyed by checkout path under `control/worktrees/<key>/`; a new path gets a new id; recorded in charter decision D-30 — `test_worktree_move_over_store_repository_gets_a_new_id_without_relocation`
- [x] REQ-05 (amended by the owner): the separate-store guide's "Move Claims Left in the Code Repository" procedure verifies before it removes anything; jit contains no migration code
- [x] REQ-06: the in-repository layout and data roots outside every repository are unchanged
- [x] REQ-07: the storage-format reference, the separate-store guide and `jit worktree info` (`control_plane`, `identity_file`) state the location for each layout

### Key Decisions

- Store-owned location: owner chose a gitignored `.jit/control/` over the store repository's `.git/jit/`; the engine-owned ignore region lists `/control/` in every layout.
- Owner: no migration code; REQ-05 amended to a manual, verified procedure. a4dfa8a0 (migration removal) rejected.
- Lead: in-store control writes go through the capability no-follow walk, matching the existing rule for machine-local files under the data root.

### Escalations

- Location (`.git/jit/` of the store vs `.jit/control/`): owner chose `.jit/control/`.
- REQ-05 without migration code: owner chose a manual move procedure.
- Rework past MAX_REWORK_ATTEMPTS (two medium code-review findings left): owner allowed one more targeted round, which passed.

### Issues Discovered During Execution

- a4dfa8a0: Remove the store-repository control-plane migration after v1.0 (rejected: no migration shipped)
- f7059f15: Recovery keeps the claims lock's inode (pre-existing race reported as advisory by code-review; backlog, unprioritized)

### Holistic Quality Notes

- One code-review round failed only because the branch's tracker copy predated the REQ-05 amendment. Commit criteria amendments before the gate runs.
- `jit validate` on main fails on the `artifact_archive_executed` event tag left in `.jit/events.jsonl` after bba2903f's archival removal; this issue did not cause it.
