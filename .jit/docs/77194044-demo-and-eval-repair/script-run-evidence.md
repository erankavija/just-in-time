# Script and eval runs for 77194044

Runs on 2026-11-21 against the binary built from branch `worktree-agent-77194044` (commit bbf067a67).

- REQ-01: `scripts/agent-init-demo-project.sh`, run in a fresh `git init` + `jit init` directory, exits 0, and `jit validate` there passes.
- REQ-02: `setup-test-repo.sh <dir> sw-with-children` exits 0 and `jit validate` passes. An execution-lead agent (Claude Sonnet) then ran eval 1 (`sw-epic-with-children`) to completion. Epic 5b875e8c and its children 7adbd260 and 544eeae9 are done with every gate passed, `src/strings.py` defines `slugify` and `truncate`, `pytest tests/` reports 15 passed, and the completion report is written. The other two scenarios, `sw-needs-breakdown` and `content-project`, also set up with exit 0 and pass validation.
- REQ-03: the diff touches only `scripts/agent-init-demo-project.sh` and `.agents/skills/jit-execution-lead/evals/setup-test-repo.sh`.

## Recorded artifacts

Each claim above has a log or record in [`evidence/`](evidence/). The demo and the three setup scenarios were re-run on main with the reinstalled binary named in [`jit-version.txt`](evidence/jit-version.txt). The eval files are read from the eval repository, `/mnt/nvme/jit/agents/worktrees/.eval-run-sw`, which the run on bbf067a67 left behind.

- REQ-01: [`demo-run.log`](evidence/demo-run.log) ends with `exit=0`, then `Repository validation passed` and `validate_exit=0`.
- REQ-02 setup: [`setup-sw-with-children.log`](evidence/setup-sw-with-children.log), [`setup-sw-needs-breakdown.log`](evidence/setup-sw-needs-breakdown.log) and [`setup-content-project.log`](evidence/setup-content-project.log) each record `exit=0` and `validate_exit=0`.
- REQ-02 eval end state:
  - [`eval-sw-with-children-issues.json`](evidence/eval-sw-with-children-issues.json): the epic and both children in state `done`.
  - [`eval-sw-with-children-gate-runs.jsonl`](evidence/eval-sw-with-children-gate-runs.jsonl): each child's `tests` run (`auto:executor`) and `code-review` attestation, all `passed`.
  - [`eval-sw-with-children-pytest.txt`](evidence/eval-sw-with-children-pytest.txt): `15 passed`, `exit=0`.
  - [`eval-sw-with-children-git-log.txt`](evidence/eval-sw-with-children-git-log.txt): the eval repository's commits.
  - [`eval-sw-with-children-completion-report.md`](evidence/eval-sw-with-children-completion-report.md): a copy of the eval lead's completion report.
