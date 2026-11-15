# shellcheck shell=bash
# Sourced by scripts/test-standards-scan.sh and scripts/test-standards-fix.sh (not executable).
# Builds the roots layouts the standards scripts must serve. Every path lives
# under the caller's mktemp directory; nothing touches the invocation directory.

DOC_CONFIG='
[documentation]
development_root = "dev"
permanent_paths = ["docs/"]
archive_root = "dev/archive"
'
BAD_ISSUE_DESC=$'A summary line.\n\n## Success Criteria\n\n- Returns the value without any criticality marker.'

# build_split <dir>: a code repository whose ignored .jit is its own Git
# repository, plus a linked worktree <dir>-wt that carries no .jit. The
# worktree holds docs/wt-note.md with a bare variable; the primary holds none.
# Seeds one issue with an unmarked criterion; prints its short id.
build_split() {
    local dir="$1"
    git init -q -b main "$dir"
    (
        cd "$dir" || exit 2
        git config user.email test@example.com
        git config user.name Test
        git config commit.gpgsign false
        echo '.jit/' > .gitignore
        jit init > /dev/null 2>&1
        printf '%s' "$DOC_CONFIG" >> .jit/config.toml
        git add -A
        git commit -qm base
        git init -q -b main .jit
        git -C .jit config user.email test@example.com
        git -C .jit config user.name Test
        git -C .jit config commit.gpgsign false
        git -C .jit add -A
        git -C .jit commit -qm base
        git worktree add -q -b side "$dir-wt"
        mkdir -p "$dir-wt/docs"
        printf '# Note\n\nThe variable x belongs in math mode.\n' > "$dir-wt/docs/wt-note.md"
        git -C "$dir-wt" add docs
        git -C "$dir-wt" commit -qm side
    ) || return 1
    (cd "$dir" && jit issue create "Split store issue" -d "$BAD_ISSUE_DESC" --force --json 2> /dev/null) | jq -r '.short_id'
}

# build_plain <dir>: a code root outside Git with no .jit beside a store at
# <dir>-store. Prints the short id of one seeded issue.
build_plain() {
    local dir="$1"
    mkdir -p "$dir/docs"
    printf '# Note\n\nThe variable y belongs in math mode.\n' > "$dir/docs/plain-note.md"
    mkdir -p "$dir-store"
    (cd "$dir" && JIT_DATA_DIR="$dir-store" jit init > /dev/null 2>&1) || return 1
    printf '%s' "$DOC_CONFIG" >> "$dir-store/config.toml"
    (cd "$dir" && JIT_DATA_DIR="$dir-store" jit issue create "Plain store issue" -d "$BAD_ISSUE_DESC" --force --json 2> /dev/null) | jq -r '.short_id'
}
