# Handoff: Keep issue documents at stable paths and give each CLI capability one command (bba2903f), session 2

**Date:** 2026-11-21
**Prior handoffs:** `dev/active/bba2903f-stable-docs-lean-cli/handoff.md`

## Current state

| Task | State |
|---|---|
| ed7f6f5f stable document directories | done (session 1) |
| 0efc3ea2 remove archival | done, landed 9952ef27c |
| f8077672 remove shell wrappers | done, landed d4bfe6080 |
| 5e925051 one command spelling per capability | done, landed 09ba35d50 |
| a69e3988 registries and checkers | in_progress; branch `worktree-agent-a69e3988`, HEAD 62027f14b, not landed; code-review round 5 failed on one finding (F10) |
| 77194044 demo script and sw-with-children eval | ready; filed this session; brief drafted |
| 47f1f24a migrate this repository's docs | ready; last |

- The epic is in backlog until its children close; repo-validate and holistic-review are pending.
- Claims held by `agent:lead-bba2903f`: a69e3988.
- Production Rust (`python3 scripts/production-lines.py`): 78983 baseline, 68868 on main at c894311fa, 66027 on the a69e3988 branch.
- Open escalations: none. Every owner decision is recorded in `progress.json` `escalations`.

## What happened

- 0efc3ea2 landed after 2 review rounds. Archived issues are hidden from default listings and shown on request.
- An unknown event tag fails every read of the event log. With owner approval, this session dropped this repository's historical `artifact_archive_executed` lines (7718097a8) and `issue_released` lines (c894311fa).
- f8077672 landed after 5 review rounds. The owner chose a fresh Opus worker once the rework limit was reached. The owner's directive: deleting tests of removed behaviour is clean removal, and deleted tests are not restored.
- 5e925051 landed after 3 review rounds. `issue list` gains `--closed`, `--strategic`, `--no-dependencies` and `--include-archived`. The owner retired `issue_released`, and REQ-05 is amended to say so.
- a69e3988 ran in parallel in a second worktree, with owner approval. Owner decisions:
  - validate drops external-URL checks and `ureq`;
  - broken links are errors for open issues and warnings for terminal ones;
  - the `gate_definition_*` events are retired;
  - gate presets are TOML;
  - the stored asset list is deleted. It served archival, not performance; validation scans content at the version a document resolves to;
  - `issue status --json` prints the same status object on an unmet gate and exits 4. The lead recommended this; the owner asked about it and did not object.
- Two a69e3988 workers were replaced: one for exhaustion, one for the redesign. The current worker is `worker-a69e3988-r3` (Opus).
- 77194044 was filed inside the epic, by owner choice, for two script failures found by a69e3988's docs sweep.

## Next

1. `jit recover`. Read `progress.json`, `handoff.md` and this file.
2. **a69e3988, F10 (owner: the lead fixes it).** At `crates/jit/src/declarations/gates.rs:176`, a TOML syntax error falls back to `GateDeclarationError::Toml`, which names neither the entry nor the line and column (`malformed_entry` needs a parseable document). Fix it in the worktree `/mnt/nvme/jit/agents/worktrees/agent-a69e3988`:
   - map the parser's `span()` to a line and column;
   - name the entry by the `key` of the nearest preceding `[[gates]]` table, else by its 1-based position;
   - add a syntax-invalid case to the diagnostic tests in that file.

   Commit it as `fix(jit:a69e3988): ...`, then run cargo-ci and docs-mechanical, then code-review round 6. Five failed runs are listable with `jit gate status a69e3988 code-review --all --status failed --json`.
3. **Land a69e3988.** Merge main into the branch first; epic 16c53cc2 shares `cli.rs`, `dispatch/`, `output/`, non-graph `validation/` and `docs/reference/`. Then land with `.agents/skills/jit-execution-lead/scripts/land.sh worktree-agent-a69e3988`. In the same landing, under `jit worktree exec`, make these owner-approved data repairs:
   - drop every `"type":"gate_definition_` line from `.jit/events.jsonl`;
   - strip `documents[].assets` from the 42 `.jit/issues/*.json` records that carry it.

   Then `jit validate` must pass with this tree's binary (`cargo run -q -p jit --bin jit -- validate`). Evaluate cargo-ci, code-review and docs-mechanical on main, then close the issue.
4. **Message the steward (`just-in-time-af`) the moment a69e3988 and its data rewrite are both on main.** The steward reinstalls the shared `jit` binary at that boundary. Do not reinstall it yourself.
5. **77194044.** Dispatch it to Codex in the reused worktree `agent-0efc3ea2`. Cut a new branch from main there, keep `target/`, and clean everything else. The brief is at `<scratchpad>/brief-77194044.md` (the scratchpad may be cleared; the brief can be rebuilt from the issue). Replace `__BASE__` with the main SHA.
6. **jq example (steward assignment).** Document one verified jq filter that enumerates the structured findings across every historical run from `jit gate status <id> --all --json`, in the gate how-to (`docs/how-to/custom-gates.md`). Run it against real output first. File it as a small task under the epic, or fold it into 77194044 if the content standards allow.
7. **47f1f24a.** Dispatch it to Claude Opus.
   - Epic f368ce3d's tree is already moved to `.jit/docs/f368ce3d/` by session just-in-time-a9. Expect it there.
   - A slug cannot start with a digit; a directory whose slug part starts with a digit needs a renamed slug.
   - Slugs live in the issue record's top-level `slug` field.
   - The 75 link warnings on terminal issues' documents must clear.
   - This epic's own directory moves too. Update every path to it in this handoff and in `progress.json` after the move.
8. **cd1da611 (steward assignment).** Container slugs are set at creation and usable in template interpolation.
   - Take over the claim from the dead `agent:worker-cd1da611`.
   - Its worktree `agent-cd1da611` holds 57 uncommitted files (512 insertions) across `cli.rs` and `commands/*`, with no commits. Judge whether that work is salvageable on current main, or restart.
   - The owner's design decisions of 2026-11-06 in the issue's Notes bind.
   - Sequence it after 47f1f24a. If the slug no longer earns its mechanism afterwards (`@/charter/D-18`), escalate to the steward with the evidence instead of building it.
9. Then reconcile `surfaced_pitfalls` against the epic's criteria. Check that the CHANGELOG states every adopter repair: drop retired event lines, remove `[documentation]`, rewrite JSON presets as TOML, strip `assets`. Evaluate repo-validate and holistic-review, write the completion report, and close.

## Traps

- **Gate runs recorded in a worker worktree do not land** (from session 1, still in force). Evaluate in the worktree to drive rework, then evaluate again on main after landing. To keep review history, copy a worktree's `.jit/gate-runs/<issue>/` records to main, as was done for a69e3988.
- **Generators refuse the symlinked worktree path** (session 1, still in force). Use `/mnt/nvme/jit/agents/worktrees/...`.
- **A worker's merge of main aborts on the lead's uncommitted tracker files in its worktree.** Back up `.jit/events.jsonl` and the issue record, then `git restore` them before the merge. Restore the issue record afterwards for the review history.
- **Claude workers go idle with "waiting for CI" and never wake up**, because their background notifications don't arrive. Check `ps -eo pid,comm` for cargo in the worktree (not `pgrep -f`, which a hook blocks), and nudge them to read the run's output file.
- **`land.sh` refuses while any untracked file outside the store sits in main**, including other leads' files. Merge under `jit worktree exec -- git merge --no-ff <branch>` instead, and commit only this epic's tracker files.
- **An unquoted heredoc expands backticks.** One brief edit ran `jit query all` and grew the brief to 7 MB. Quote every heredoc (`<<'EOF'`).
- **An unknown event tag fails every read of the log**, and the reader has no compatibility path. Any retired event type needs this repository's log lines dropped in the same landing, with owner approval.
- **Doc sweeps fail review piecemeal.** Brief workers to sweep capability wording, to diff every rewritten section for unintended deletions, and to include Archived issues in "all issues" examples.

## Open questions for the invoker

None.

## Owner and steward directives in force

- Model choice by difficulty, alternating Claude and Codex per task. No Fable. Opus is the Claude ceiling. Codex `gpt-6.2-astra` is the top tier for algorithmic work; verify the slug with `codex debug models`.
- Leave alone: 25b58c05, cd1da611 (until step 8), the worktrees of other leads, and graph-w*.
- Charter D-31: jit ships no Git hook and no `validate --branch-drift`. Epic f368ce3d deletes them after a69e3988. Leave hook and branch-drift prose to that task.

## References

- Plan: `dev/active/bba2903f-stable-docs-lean-cli/plan.md`
- Progress: `dev/active/bba2903f-stable-docs-lean-cli/progress.json`
- Review history: `jit gate status <id> code-review --all --json`
