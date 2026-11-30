# Worktree Dispatch Protocol

Use it when parallel workers need separate checkouts. Each script's header
documents its environment variables and exit codes.

## 1. Create

From the main checkout, with no tracked change outside the tracker's data root:

```bash
scripts/dispatch-worker-worktree.sh <short-id>...
```

The script creates one worktree and branch per issue at the main branch's
current commit, records the main checkout's status for the leak check, seeds
build caches, and prints a header block per issue.

## 2. Dispatch

Prefix each brief with its header block and dispatch without the Agent tool's
`isolation` parameter; the script already made the worktree. Workers read the
tracker and leave issue state to you.

## 3. Verify

A worker is finished when its branch holds its commits and its worktree is
clean. When every worker has stopped, run:

```bash
scripts/check-leak-into-main.sh
```

It lists files the workers wrote into the main checkout, with the command that
restores or moves each. Repeat until it reports none.

## 4. Land

When the project's agent guidance or development index documents a landing
flow, land by that flow instead of `land.sh`. Otherwise land with `land.sh`.

A branch catches up with the main branch by rebasing onto it, never by
merging it. Land one branch at a time, rebased onto the current main branch,
and run the project's build-and-test gate on the clean result before landing
the next:

```bash
scripts/land.sh worktree-agent-<short-id>
```

The script takes the store from the data root `jit worktree info` resolves, and
under the repository write lock commits its pending state as one
`chore(jit): sync tracker` commit, then merges. Machine-local files (locks,
`tmp/`, `worktree.json`, the server log and pid file) are never committed.

- Store inside the code checkout: the commit is in the code repository, covering
  the store directory.
- Store that is the top level of its own Git repository: the commit is in the
  store repository, and the code repository gets only the merge.
- Any other store location is refused before any commit.

It refuses a branch that does not contain the main branch's tip, before any
commit; rebase the branch and land again. On a conflict in pending tracker state
it aborts the merge, keeps the store commit, and names the paths; resolve them
and land again.

## 5. Reclaim

When the wave is closed and no build is running:

```bash
scripts/reclaim-worker-worktree.sh <short-id>...
```

It returns each worktree's build caches to the shared pool and removes the
worktree. It refuses a branch with unmerged commits unless
`LEAD_RECLAIM_FORCE=1`. Branches are kept.

## A worker that stops with uncommitted work

Commit its changes on its own branch as `wip(jit:<short-id>): ...`. Such a
commit stays off the main branch; the next lead rebases, reworks, or discards
it.
