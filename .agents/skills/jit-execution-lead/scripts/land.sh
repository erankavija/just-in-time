#!/usr/bin/env bash
# Land a branch on this checkout: under the repository write lock, commit all
# pending tracker state as its own neutral commit, then merge with a merge commit.
# The branch must already contain this checkout's HEAD: a branch catches up by
# rebasing onto the main branch, so the landing merge adds no hand resolution.
#
# The tracker state is the store at the data root jit resolves in the invocation
# directory. A store that is the top level of its own Git repository gets the
# commit there and the code repository gets none; a store inside this checkout
# gets it in the code repository; any other location is refused.
#
# A branch that does not contain HEAD is refused before any commit; rebase it
# onto the main branch and land again. A conflict in pending tracker state aborts
# the merge, keeps the sync commit, names the paths, and exits nonzero. Commit
# hooks run.
#
# Usage: scripts/land.sh <branch>
set -euo pipefail

refuse() { echo "land: $*" >&2; exit 1; }

# Runs only inside `jit worktree exec`: its text reaches the locked child through
# `bash -c`, so the script has no entry that reaches it without the lock.
land() { # branch data_root
    local foreign conflicts store_top rel='' repo_args=() skip=()
    local root data="$2"
    root="$(pwd -P)"
    data="$(cd "$data" && pwd -P)" || refuse "data root $2 does not exist"
    git rev-parse --verify --quiet --end-of-options "$1^{commit}" > /dev/null ||
        refuse "'$1' names no commit"
    store_top="$(git -C "$data" rev-parse --show-toplevel 2> /dev/null || true)"
    [[ -z "$store_top" ]] || store_top="$(cd "$store_top" && pwd -P)"
    if [[ "$store_top" == "$data" ]]; then
        repo_args=(-C "$data")
        [[ "$data" != "$root"/* ]] || skip=(":(exclude)${data#"$root"/}")
    elif [[ "$data" == "$root"/* && "$store_top" == "$root" ]]; then
        rel="${data#"$root"/}/"
        skip=(":(exclude)${rel%/}")
    else
        refuse "store $data is neither the top level of its own git repository nor inside $root"
    fi
    git merge-base --is-ancestor HEAD "$1" ||
        refuse "'$1' does not contain HEAD $(git rev-parse --short HEAD); rebase it onto the main branch first"
    # The store's content except its machine-local runtime state.
    local tracker=("${rel:-.}" ":(exclude,glob)${rel}.*.lock" ":(exclude)${rel}tmp"
        ":(exclude)${rel}control" ":(exclude)${rel}worktree.json" ":(exclude)${rel}server.log" ":(exclude)${rel}server.pid.json")
    foreign="$(git status --short -uall -- . "${skip[@]}" ':(exclude,glob)**/.jit-bootstrap.lock')"
    [[ -z "$foreign" ]] || refuse "uncommitted changes outside the store:"$'\n'"$foreign"
    if [[ -n "$(git "${repo_args[@]}" status --short -uall -- "${tracker[@]}")" ]]; then
        git "${repo_args[@]}" ls-files -z --modified --deleted --others --exclude-standard -- "${tracker[@]}" |
            git "${repo_args[@]}" add --pathspec-from-file=- --pathspec-file-nul
        git "${repo_args[@]}" commit -q -m 'chore(jit): sync tracker' -- "${tracker[@]}"
    fi
    git merge -q --no-ff --no-edit --end-of-options "$1" && return
    conflicts="$(git diff --name-only --diff-filter=U)"
    [[ -n "$conflicts" ]] || refuse "merging $1 failed"
    git merge --abort
    refuse "merging $1 conflicted and was aborted, in:"$'\n'"$conflicts"
}

[[ $# -eq 1 ]] || refuse "usage: scripts/land.sh <branch>"
root="$(git rev-parse --show-toplevel 2> /dev/null)" || refuse "requires a git repository"
data="$(jit worktree info --field data_root)" || refuse "cannot resolve the data root"
# Pin the store so the lock covers exactly the one landed, from any directory.
export JIT_DATA_DIR="$data"
cd "$root"
exec jit worktree exec -- bash -c \
    "set -euo pipefail; $(declare -f refuse land); land \"\$1\" \"\$2\"" land.sh "$1" "$data"
