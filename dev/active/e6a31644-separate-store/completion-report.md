# Epic Complete: Share one tracker store kept in its own Git repository across checkouts (e6a31644)

A tracker store kept as its own Git repository at `.jit/` of the primary checkout is now one shared store for every checkout of the code repository. Commands, gates, validation, landing and the bundled skills all work against it from any checkout, and an adopter guide describes the setup.

### Success Criteria

- [x] REQ-01: Commands from the primary checkout and from a linked worktree without `.jit` use the shared store, and take the invoking checkout as code root with no `JIT_DATA_DIR` or `[worktree].root` (delivered by 851e3d88, 45f460f5).
- [x] REQ-02: Gate checkers run in the resolved code root, and evaluation from another checkout is refused, naming both paths (26da6a1a).
- [x] REQ-03: `jit worktree info` reports `code_root`, also outside Git and before the first commit (b10b7db1).
- [x] REQ-04: Each checkout keeps its own worktree identity, so claims and leases stay distinct (851e3d88, 45f460f5).
- [x] REQ-05: Gate runs are recorded in the shared store, and name the invoking checkout's branch and commit (26da6a1a).
- [x] REQ-06: Landing makes one neutral store commit without machine-local files, under the write lock, and no tracker commit in the code repository (7c78bf8b).
- [x] REQ-07: Validation from a checkout that lacks a branch-only document warns instead of failing (1f33e2fd).
- [x] REQ-08: The standards scan and fix take the code root and store separately, and run from a linked worktree without `.jit` (ba91c209).
- [x] REQ-09: Skill scripts locate the store through jit (7c78bf8b, ba91c209, 417b8abc).
- [x] REQ-10: Skill documents invoke scripts by base-relative paths (417b8abc).
- [x] REQ-11: The adopter guide `docs/how-to/separate-store-repository.md` covers mounting the store, linked worktrees, landing commits and a landing gate (7b2ed423).
- [x] REQ-12: Charter decision `@/charter/D-28` records the layout, and the container and its terminals cite it (80cfe056).

Stories 578b433d, d9b5d47b and f3c8a71f were closed after their criteria were mapped to these children.

### Key Decisions

- The lead accepted that worker-7c78bf8b's fix commit 4c01fadc6 included gate records, rather than rewriting landed history.
- ba91c209 had no cargo-ci gate, and its two new skill files broke the profile-coverage test on main. The lead fixed main directly: `standards-roots.sh` is now packaged, and the fixtures were renamed into the excluded `test-*.sh` pattern (60a4a46ba, 6fb20848b).
- 26da6a1a's executor policy test rejected the new public `with_invocation_dir`. It is a constructor of the same kind as `with_layout`, so the lead admitted it (911d8c82c).
- With other sessions keeping the host loaded, cargo-ci runs use a quiet window from the gf2 steward instead of waiting for load to fall.

### Escalations

- Owner rule: alternate Claude and Codex workers, choose the model tier by difficulty, and use no Fable. The dispatch log in `progress.json` follows it.
- Owner direction, outside this epic: time tests only at epic level. It is recorded in `progress.json` for a follow-up issue, informed by gf2's tiered-budget design.

### Issues Discovered During Execution

- None created. Rework counts: 851e3d88 1, 7c78bf8b 2, 1f33e2fd 1, ba91c209 2, 7b2ed423 1.

### Holistic Quality Notes

- Review findings concentrated on the edges of path resolution: relative environment values, store precedence and checkout identity. Every one was closed at HEAD; no advisory findings remain.
- A task whose gates skip cargo-ci can still break the Rust suite through repository-coverage tests. The lead runs the profile-coverage test for any task that adds files under `.agents/skills`.
- DEC-04 keeps event-log rotation and an engine landing hold out of scope; the landing gate ships as a documented pattern.
