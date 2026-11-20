# How-To: Keep the Tracker Store in Its Own Git Repository

> **Diátaxis Type:** How-To Guide

Keep issues, events, and configuration in a Git repository of their own, shared
by every checkout of the code repository. Tracker history then never lands in
code branches or merges. The
[Data and Worktree Roots](../reference/storage-format.md#data-and-worktree-roots)
section of the storage-format reference owns how JIT classifies this layout and
which root settings take precedence; this guide gives the setup.

## Create the Store Repository

Run from the primary checkout of the code repository.

```bash
mkdir .jit
git -C .jit init -b main
jit init
```

`jit init` scaffolds the store inside the new repository and writes its
`.gitignore`. Ignore `.jit/` in the code repository:

```bash
echo '/.jit/' >> .gitignore
git add .gitignore
git commit -m "chore: ignore the tracker store repository"
```

## Move an Existing Store

For a store the code repository tracks today, untrack it, ignore it, and
start its repository over the files already in place:

```bash
git rm -r -q --cached .jit
echo '/.jit/' >> .gitignore
git add .gitignore
git commit -m "chore: move the tracker store out of the code repository"
git -C .jit init -b main
git -C .jit add -A -- . ':(exclude,glob).*.lock' ':(exclude)worktree.json' \
  ':(exclude)control' ':(exclude)server.log' ':(exclude)server.pid.json'
git -C .jit commit -m "chore(jit): sync tracker"
```

The exclusions are the store's machine-local files; the landing script leaves
them out the same way on every landing.

Existing linked worktrees still track `.jit/` on their branches and keep using
that local copy. Land or copy into the store any tracker change a branch holds
only in its own `.jit/`, then bring the untracking commit into the branch
(`git merge main` or a rebase). The merge removes the branch's tracked copy, and
the worktree then selects the primary checkout's store. Confirm it:

```bash
jit worktree info --field data_root   # names the primary checkout's .jit/
```

A leftover untracked `worktree.json` inside that `.jit/` is machine-local and harmless.

## Reach the Store From Linked Worktrees

The store is the `.jit/` of the primary checkout. A linked worktree finds it
with no `JIT_DATA_DIR` and no `[worktree]` root declaration, and treats the
invoking checkout as the code root:

```bash
git worktree add ../my-feature -b my-feature
cd ../my-feature
jit worktree info      # data_root names the primary checkout's .jit/
jit query available
```

Every checkout reads and writes the one store, and each keeps its own
worktree identity. Claims, leases, their locks and every checkout's identity
live in `.jit/control/`, machine-local, shared by every checkout and listed in
the engine-owned region of `.jit/.gitignore`; jit writes nothing under the code
repository's `.git/`. The
[control-plane reference](../reference/storage-format.md#the-gitjit-control-plane)
owns the layout, and `jit worktree info` reports `control_plane` and
`identity_file`.

## Move Claims Left in the Code Repository

Releases before `.jit/control/` kept this layout's claims state in the code
repository's `.git/jit/` and each checkout's identity in its own Git
directory. jit no longer reads that location, so its leases are invisible
until moved. With no jit command running in any checkout, save these lines as
`move-claims.sh` and run `sh move-claims.sh` from the primary checkout:

```sh
set -eu
common="$(git rev-parse --path-format=absolute --git-common-dir)"
legacy="$common/jit"
control=.jit/control
mkdir -p "$control/leases"
if [ -d "$legacy/leases" ]; then
    for lease in "$legacy"/leases/*.json; do
        [ -e "$lease" ] || continue
        target="$control/leases/${lease##*/}"
        [ -e "$target" ] || cp -p "$lease" "$target"
        cmp "$lease" "$target"
    done
fi
legacy_seq=0
if [ -e "$legacy/claims.seq" ]; then legacy_seq="$(cat "$legacy/claims.seq")"; fi
store_seq=0
if [ -e "$control/claims.seq" ]; then store_seq="$(cat "$control/claims.seq")"; fi
printf '%s\n' "$(( legacy_seq > store_seq ? legacy_seq : store_seq ))" > "$control/claims.seq"
[ "$(cat "$control/claims.seq")" -ge "$legacy_seq" ]
if [ -e "$legacy/claims.jsonl" ]; then
    touch "$control/claims.jsonl"
    cat "$legacy/claims.jsonl" "$control/claims.jsonl" > "$control/claims.jsonl.new"
    mv "$control/claims.jsonl.new" "$control/claims.jsonl"
    head -c "$(wc -c < "$legacy/claims.jsonl")" "$control/claims.jsonl" | cmp - "$legacy/claims.jsonl"
fi
rm -rf "$legacy" "$common"/worktrees/*/jit
```

The script stops at the first failure and removes nothing before every check
passes: each lease is copied unless `.jit/control/` already holds one for that
issue and is then compared byte for byte with its source, so a lease that
cannot be read or that differs from the store's stops the move. An unreadable
or non-numeric `claims.seq` stops it too; the store's sequence is set to the
greater of the two and checked to be no lower than the old one. The old claim
log is placed before any new history and checked. Only then does the last line
remove every jit file from the code repository's Git directories, the old
identities included. After a stop, the old files are all still in place: fix
the cause and run the script again.

Each checkout receives a new worktree identity on first use, so a moved lease
names an identity no checkout holds. The lease still binds its issue: `jit claim list` shows it, other agents cannot
acquire the issue, and its agent can still heartbeat, renew, release it and
write under it. Its agent's own `jit claim acquire` of the issue is refused
until the lease ends; release it (`jit claim release <issue>`) and acquire
again to record it under the checkout's new identity. A lease whose agent is
gone ends with `jit claim force-evict <issue> --reason ...` or its expiry.

## Commit Store History

Commit the store's pending state in the store repository, never in a code
branch. The `jit-dogfood` package ships a landing script,
`.agents/skills/jit-execution-lead/scripts/land.sh`, that does both steps of a
landing under the repository write lock. Plain `jit init` does not install it:
[obtain the package](../reference/profiles.md#obtaining-a-package) and apply it
from the primary checkout, with `jit profile apply --profile packages/jit-dogfood`
for an initialized repository.

```bash
.agents/skills/jit-execution-lead/scripts/land.sh my-feature
```

It makes one neutral `chore(jit): sync tracker` commit in the store repository,
leaving out machine-local files (locks, `tmp/`, `control/`, `worktree.json`,
the server log and pid file), then merges `my-feature` into the current branch. The code
repository receives the merge and no tracker commit.

`jit hooks install` refuses in this layout, so no jit hook guards store
commits.

## Hold Dependents Until Merge

In this layout an issue's gates are evaluated against the invoking checkout, so
a gate can require that the issue's work reached the main branch. A dependent
becomes ready only once the issue is done, so a required gate whose checker
passes only after the merge keeps the issue short of done, and its dependents
blocked, until then.

Commit the checker in the code repository as `landed.sh`, in a `scripts`
directory, executable (`chmod +x scripts/landed.sh`, then `git add` and commit). It matches
commits by a `jit:<short-id>` tag in the commit message, so commits on the
issue's branch must carry it:

```bash
#!/usr/bin/env bash
# Passes when the issue has commits tagged jit:<short-id> and all are on main.
set -euo pipefail
tag="jit:${JIT_ISSUE_ID:0:8}"
git rev-parse --verify --quiet refs/heads/main > /dev/null || {
    echo "no local branch 'main'" >&2
    exit 75
}
landed="$(git rev-list --count --fixed-strings --grep "$tag" main)"
pending="$(git rev-list --count --fixed-strings --grep "$tag" --all --not main)"
if [ "$landed" -gt 0 ] && [ "$pending" -eq 0 ]; then
    echo "ok: $landed commit(s) tagged $tag on main"
else
    echo "$tag: $landed commit(s) on main, $pending not yet merged" >&2
    exit 1
fi
```

Declare the gate and require it on each issue that has dependents:

```toml
# .jit/gates.toml
[[gates]]
key = "landed"
title = "Landed on main"
description = "Every commit tagged with the issue's jit:<short-id> is on main"
stage = "postcheck"
mode = "auto"
checker = { type = "exec", command = "./scripts/landed.sh", timeout_seconds = 30 }
```

```bash
jit validate

jit gate add $ISSUE landed
```

A checker run is a verdict on the commits: it fails for an issue with no tagged
commit on `main` and for one with any tagged commit still on a branch, and
passes otherwise. Exit `75` reports a repository without a local `main`, which
records an error run rather than a failure. After landing, evaluate the gate
from any checkout of the code repository:

```bash
jit gate evaluate $ISSUE landed
```

See [Custom Gates](custom-gates.md) for gate stages, checker environment, and
exit codes.

## See Also

- [Storage Format: Data and Worktree Roots](../reference/storage-format.md#data-and-worktree-roots) - Classification and precedence
- [Multi-Agent Coordination](multi-agent-coordination.md) - Claims and parallel work
- [Custom Gates](custom-gates.md) - Gate definitions and checkers
