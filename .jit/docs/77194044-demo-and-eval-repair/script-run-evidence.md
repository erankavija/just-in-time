# Script and eval runs for 77194044

Runs on 2026-11-21 against the binary built from branch `worktree-agent-77194044` (commit bbf067a67).

- REQ-01: `scripts/agent-init-demo-project.sh`, run in a fresh `git init` + `jit init` directory, exits 0, and `jit validate` there passes.
- REQ-02: `setup-test-repo.sh <dir> sw-with-children` exits 0 and `jit validate` passes. An execution-lead agent (Claude Sonnet) then ran eval 1 (`sw-epic-with-children`) to completion. Epic 5b875e8c and its children 7adbd260 and 544eeae9 are done with every gate passed, `src/strings.py` defines `slugify` and `truncate`, `pytest tests/` reports 15 passed, and the completion report is written. The other two scenarios, `sw-needs-breakdown` and `content-project`, also set up with exit 0 and pass validation.
- REQ-03: the diff touches only `scripts/agent-init-demo-project.sh` and `.agents/skills/jit-execution-lead/evals/setup-test-repo.sh`.
