# shellcheck shell=bash
# Sourced by scripts/standards-scan.sh and scripts/standards-fix.sh (not executable).
#
# resolve_roots <code-root|""> <store|"">
#   Sets and exports the absolute `root` (code root: documents, jit working
#   directory) and `store` (tracker data root: configuration and issues).
#   An omitted code root defaults to `jit worktree info --field code_root` in
#   the invocation directory; an omitted store to `--field data_root` in the
#   given code root, or in the invocation directory when the code root is
#   defaulted. Both work outside Git and before the first commit. Pins the
#   result with JIT_DATA_DIR and JIT_WORKTREE_ROOT so every jit call agrees.
#   An inherited relative JIT_DATA_DIR resolves against the invocation
#   directory; an inherited relative JIT_WORKTREE_ROOT stays as given, since jit
#   resolves it against the selected data root. A given store applies to the
#   code-root lookup too.
#   Exits 2 naming the path tried when either cannot be resolved.

resolve_roots() {
    local given_root="$1" given_store="$2" err out
    err="$(mktemp)"

    [[ -z "${JIT_DATA_DIR:-}" || "$JIT_DATA_DIR" == /* ]] || export JIT_DATA_DIR="$PWD/$JIT_DATA_DIR"

    if [[ -n "$given_store" ]]; then
        if [[ ! -d "$given_store" ]]; then
            echo "ERROR: store $given_store is not a directory." >&2
            rm -f "$err"
            exit 2
        fi
        store="$(cd "$given_store" && pwd)"
        export JIT_DATA_DIR="$store"
    fi

    if [[ -n "$given_root" ]]; then
        if [[ ! -d "$given_root" ]]; then
            echo "ERROR: code root $given_root is not a directory." >&2
            rm -f "$err"
            exit 2
        fi
        root="$(cd "$given_root" && pwd)"
    elif ! root="$(jit worktree info --field code_root 2> "$err")" || [[ "$root" != /* ]]; then
        echo "ERROR: cannot resolve the code root from $PWD." >&2
        cat "$err" >&2
        rm -f "$err"
        exit 2
    fi

    # A defaulted code root keeps every lookup in the invocation directory.
    local lookup_dir="${given_root:+$root}"
    lookup_dir="${lookup_dir:-$PWD}"

    if [[ -n "$given_store" ]]; then
        if ! out="$(cd "$lookup_dir" && jit worktree info --field data_root 2> "$err")" \
            || [[ "$out" != /* ]]; then
            echo "ERROR: store $store is not a usable jit store." >&2
            cat "$err" >&2
            rm -f "$err"
            exit 2
        fi
    elif ! store="$(cd "$lookup_dir" && jit worktree info --field data_root 2> "$err")" || [[ "$store" != /* ]]; then
        echo "ERROR: cannot resolve the store from code root $root." >&2
        cat "$err" >&2
        rm -f "$err"
        exit 2
    fi
    rm -f "$err"

    export JIT_DATA_DIR="$store" JIT_WORKTREE_ROOT="$root"
}
