#!/usr/bin/env bash
# Test suite for scripts/standards-scan.sh.
#
# Builds a self-contained jit fixture project (temp dir, `jit init`), seeds
# issues and documents that exercise every asserted behavior, runs the
# scanner, and checks the emitted findings. Covers:
#   - mechanical criterion cases, including the malformed-REQ-NN variants
#     (one digit, three digits, missing colon, missing REQ token);
#   - a well-formed `[hard] REQ-NN:` criterion producing no finding;
#   - other mechanical cases: embedded-id title, missing Success Criteria;
#   - the judgment standalone case (bare-pronoun opening);
#   - the math rules the scanner must evaluate (a/b in display math, bare
#     variable outside math mode);
#   - scope filtering: docs/ and live issue directories scanned, Done issue
#     directories exempt, default and configured document roots respected;
#   - Archived issue records scanned alongside the default issue listing;
#   - determinism: two runs on the unchanged fixture are byte-identical.
#
# Run:
#   scripts/test-standards-scan.sh
# Exit 0 when all assertions pass; 1 otherwise. Requires jit, jq, gawk.

# Not `-e`: assertions inspect command output rather than aborting on it.
set -uo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; NC='\033[0m'
PASS=0; FAIL=0

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCANNER="$SCRIPT_DIR/standards-scan.sh"

for tool in jit jq gawk; do
    command -v "$tool" > /dev/null 2>&1 || { echo "ERROR: '$tool' not on PATH"; exit 2; }
done
# shellcheck source=test-standards-fixtures.sh disable=SC1091
source "$SCRIPT_DIR/test-standards-fixtures.sh"
[[ -x "$SCANNER" ]] || { echo "ERROR: scanner not found at $SCANNER"; exit 2; }

FIX="$(mktemp -d)"
FINDINGS="$FIX.findings.jsonl"
FINDINGS2="$FIX.findings2.jsonl"
# shellcheck disable=SC2329  # invoked via trap
cleanup() { rm -rf "$FIX" "$FINDINGS" "$FINDINGS2"; }
trap cleanup EXIT

# --- Fixture project ------------------------------------------------------
(
    cd "$FIX"
    git init -q
    git config user.email test@example.com
    git config user.name Test
    jit init > /dev/null 2>&1
) || { echo "ERROR: fixture init failed"; exit 2; }

mk() { # title, description, extra-args... -> prints short_id
    (cd "$FIX" && jit issue create "$1" -d "$2" "${@:3}" --json 2>/dev/null) | jq -r '.short_id'
}

# 1. Clean issue: well-formed REQ-NN, no triggers -> expect zero findings.
GOOD="$(mk "Clean parser issue" $'The parser reads configuration files.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the parsed value for valid configuration.')"

# 2. Malformed REQ-NN variants (marker present, id malformed) -> REQID each.
MALF="$(mk "Malformed criteria issue" $'A summary of malformed criteria.\n\n## Success Criteria\n\n- [hard] REQ-1: one digit is malformed.\n- [hard] REQ-123: three digits is malformed.\n- [hard] REQ-02 missing the colon.\n- [hard] no req token at all.\n- [aspirational] REQ-03: this one is well formed.' --force)"

# 3. Unmarked criterion -> UNMARKED.
UNMARK="$(mk "Unmarked criteria issue" $'A summary here.\n\n## Success Criteria\n\n- Returns the value without any criticality marker.' --force)"

# 4. Embedded-id title + no Success Criteria -> TITLE-EMBEDDED-ID + SC-MISSING.
BADTITLE="$(mk "abc1234/S0: embedded id title" "A description with no success criteria section." --force)"

# 4b. An Acceptance Criteria heading is not the criteria section: SC-MISSING
#     fires and its bullets are never judged as criteria.
ACCEPT="$(mk "Acceptance heading issue" $'A summary line.\n\n## Acceptance Criteria\n\n- Returns the value without any criticality marker.' --force)"

# 5. Bare-pronoun opening -> STANDALONE (judgment).
STANDALONE="$(mk "Depends on outer context" $'It cannot be understood without the parent spec.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the completed result.' --force)"

# 6. Missing leading summary (description opens with a heading) -> STRUCT-SUMMARY.
NOSUMMARY="$(mk "No summary issue" $'## Success Criteria\n\n- [hard] REQ-01: Returns the value for a valid input.' --force)"

# 7. Non-trivial issue with a substantial pre-criteria context region but no
#    `## Background` heading -> STRUCT-BACKGROUND. Six context prose lines.
NOBG="$(mk "Unstructured context issue" $'A summary sentence.\n\nThe subsystem has a long history.\nSeveral components interact in non-obvious ways.\nThe prior implementation had performance issues.\nA redesign was proposed in an earlier quarter.\nThat redesign informs the current approach here.\nOne more line of loose context to cross the bar.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the value for a valid input.' --force)"

# 8. Non-trivial issue that DOES structure its context under `## Background`
#    -> no STRUCT-BACKGROUND even though the region is long.
HASBG="$(mk "Structured context issue" $'A summary sentence.\n\n## Background\n\nThe subsystem has a long history.\nSeveral components interact in non-obvious ways.\nThe prior implementation had performance issues.\nA redesign was proposed in an earlier quarter.\nThat redesign informs the current approach here.\nOne more line of loose context to cross the bar.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the value for a valid input.' --force)"

# 9. LEADING position code (`S0/W1: ...`) -> TITLE-EMBEDDED-ID (mechanical). The
#    scanner's position-code branch is `^`-anchored, in lockstep with the fixer,
#    which strips only a leading position code.
LEADPOS="$(mk "S0/W1: build the worker pool" $'A summary line.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the value for a valid input.' --force)"

# 10. MID-title position code (`Build S0/W1: worker`) -> NOT flagged. Per the
#     standard, STD-TITLE-EMBEDDED-ID is a *leading* short-id/ordinal/prefix; a
#     mid-title `S0/W1` is not that rule and the fixer cannot deterministically
#     strip it, so the scanner must not classify it mechanical.
MIDPOS="$(mk "Build S0/W1: worker" $'A summary line.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the value for a valid input.' --force)"

# --- Documents ------------------------------------------------------------
# In-scope docs/ file with math violations (display a/b + bare var outside math).
mkdir -p "$FIX/docs"
cat > "$FIX/docs/math.md" <<'MD'
# Math notes

The ratio is written badly below.

$$
r = a/b + 1
$$

The variable x should be in math mode here.
MD

# Issue-owned documents resolve through the same CLI as the scanner.
LIVEDIR="$(cd "$FIX" && jit doc dir "$GOOD" --json | jq -r '.directory')"
mkdir -p "$FIX/$LIVEDIR"
printf '# Charter\n\nThe quantity n grows without bound.\n' > "$FIX/$LIVEDIR/charter.md"

DONEOWNER="$(mk "Done owner issue" $'A finished issue.\n\n## Success Criteria\n\n- [hard] REQ-01: Returns the finished output.')"
(cd "$FIX" && jit issue update "$DONEOWNER" -s done > /dev/null 2>&1)
DONEDIR="$(cd "$FIX" && jit doc dir "$DONEOWNER" --json | jq -r '.directory')"
mkdir -p "$FIX/$DONEDIR"
printf '# Finished\n\nThe variable z appears in a completed document.\n' > "$FIX/$DONEDIR/note.md"

ARCHIVED="$(mk "Retired criteria issue" "$BAD_ISSUE_DESC" --force)"
(cd "$FIX" && jit issue update "$ARCHIVED" -s archived > /dev/null 2>&1)

# Out-of-scope tree: markdown outside docs/ and issue directories. Seed a
# violation; expect none.
mkdir -p "$FIX/dev/notes"
printf '# Note\n\nThe variable q is here but out of scope.\n' > "$FIX/dev/notes/old.md"

# --- Run scanner ----------------------------------------------------------
"$SCANNER" "$FIX" > "$FINDINGS" 2> /dev/null
SCAN_RC=$?

# --- Assertion helpers ----------------------------------------------------
# count RULE TARGET [DETAIL_SUBSTR]
count() {
    jq -c --arg r "$1" --arg t "$2" --arg d "${3:-}" \
        'select(.rule==$r and .target==$t and ($d=="" or ((.detail|tostring)|contains($d))))' \
        "$FINDINGS" 2>/dev/null | wc -l | tr -d ' '
}
pass() { echo -e "${GREEN}✓${NC} $1"; PASS=$((PASS + 1)); }
fail() { echo -e "${RED}✗${NC} $1"; FAIL=$((FAIL + 1)); }

assert_present() { # desc RULE TARGET [DETAIL]
    local n; n="$(count "$2" "$3" "${4:-}")"
    if [[ "$n" -ge 1 ]]; then pass "$1"; else fail "$1 (expected >=1 ${2} on ${3}${4:+ ~ }${4:-}, got $n)"; fi
}
assert_absent() { # desc RULE TARGET [DETAIL]
    local n; n="$(count "$2" "$3" "${4:-}")"
    if [[ "$n" -eq 0 ]]; then pass "$1"; else fail "$1 (expected 0 ${2} on ${3}${4:+ ~ }${4:-}, got $n)"; fi
}
target_count() { jq -c --arg t "$1" 'select(.target==$t)' "$FINDINGS" 2>/dev/null | wc -l | tr -d ' '; }

# --- Assertions -----------------------------------------------------------
if [[ "$SCAN_RC" -eq 0 ]]; then pass "scanner exits 0"; else fail "scanner exit code ($SCAN_RC)"; fi

# Mechanical: malformed REQ-NN variants each flagged (finding 2 regression).
assert_present "malformed REQ-1 (one digit) -> REQID"          STD-CRIT-REQID "$MALF" "REQ-1:"
assert_present "malformed REQ-123 (three digits) -> REQID"      STD-CRIT-REQID "$MALF" "REQ-123:"
assert_present "malformed REQ-02 missing colon -> REQID"        STD-CRIT-REQID "$MALF" "missing the colon"
assert_present "marker present but no REQ token -> REQID"       STD-CRIT-REQID "$MALF" "no req token"
# Well-formed REQ-NN must NOT be flagged, in the same issue or the clean one.
assert_absent  "well-formed REQ-03 not flagged (same issue)"   STD-CRIT-REQID "$MALF" "well formed"
if [[ "$(target_count "$GOOD")" -eq 0 ]]; then pass "clean issue (well-formed REQ-01) has zero findings"; else fail "clean issue has $(target_count "$GOOD") findings: $(jq -c --arg t "$GOOD" 'select(.target==$t)' "$FINDINGS")"; fi

# Other mechanical cases.
assert_present "unmarked criterion -> UNMARKED"                STD-CRIT-UNMARKED "$UNMARK"
assert_present "embedded-id title -> TITLE-EMBEDDED-ID"        STD-TITLE-EMBEDDED-ID "$BADTITLE"
assert_present "missing Success Criteria -> SC-MISSING"        STD-SC-MISSING "$BADTITLE"
assert_present "Acceptance Criteria heading -> SC-MISSING"    STD-SC-MISSING "$ACCEPT"
assert_absent  "Acceptance Criteria bullets not judged as criteria" STD-CRIT-UNMARKED "$ACCEPT"
# Position-code title branch is `^`-anchored (lockstep with the fixer's strip).
assert_present "leading position code -> TITLE-EMBEDDED-ID"    STD-TITLE-EMBEDDED-ID "$LEADPOS"
assert_absent  "mid-title position code NOT flagged"          STD-TITLE-EMBEDDED-ID "$MIDPOS"
if [[ "$(target_count "$MIDPOS")" -eq 0 ]]; then pass "mid-title position-code issue has zero findings"; else fail "mid-title position-code issue has $(target_count "$MIDPOS") findings: $(jq -c --arg t "$MIDPOS" 'select(.target==$t)' "$FINDINGS")"; fi

# Judgment: standalone bare-pronoun opening.
assert_present "bare-pronoun opening -> STANDALONE"            STD-STANDALONE "$STANDALONE" "It cannot be understood"

# Required-structure rules (required-structure coverage; finding 66aeee5f).
assert_present "no leading summary -> STRUCT-SUMMARY"          STD-STRUCT-SUMMARY "$NOSUMMARY"
assert_absent  "summary present -> no STRUCT-SUMMARY"          STD-STRUCT-SUMMARY "$GOOD"
assert_present "non-trivial, no Background -> STRUCT-BACKGROUND" STD-STRUCT-BACKGROUND "$NOBG"
assert_absent  "Background present -> no STRUCT-BACKGROUND"    STD-STRUCT-BACKGROUND "$HASBG"
assert_absent  "trivial leaf -> no STRUCT-BACKGROUND"         STD-STRUCT-BACKGROUND "$GOOD"

# Math rules the scanner must evaluate.
assert_present "a/b in display math -> MATH-SLASH-FRAC"        STD-MATH-SLASH-FRAC "docs/math.md" "a/b"
assert_present "bare variable outside math -> MATH-BARE-VAR"   STD-MATH-BARE-VAR   "docs/math.md" "variable x"

# Scope filtering.
if [[ "$(target_count "docs/math.md")" -ge 1 ]]; then pass "docs/ is in scope"; else fail "docs/math.md not scanned"; fi
assert_present "issue-owned charter scanned" STD-MATH-BARE-VAR "$LIVEDIR/charter.md"
if [[ "$(target_count "$DONEDIR/note.md")" -eq 0 ]]; then pass "Done issue document exempt"; else fail "Done issue document scanned"; fi
assert_present "Archived issue record scanned" STD-CRIT-UNMARKED "$ARCHIVED"
if [[ "$(target_count "dev/notes/old.md")" -eq 0 ]]; then pass "markdown outside the scope not scanned"; else fail "dev/notes scanned"; fi

# Determinism: a second run is byte-identical.
"$SCANNER" "$FIX" > "$FINDINGS2" 2> /dev/null
if diff -q "$FINDINGS" "$FINDINGS2" > /dev/null; then pass "two runs are byte-identical"; else fail "runs differ"; fi

# A configured root supersedes the default issue-document root.
printf '\n[documentation]\nroot = "project-notes"\n' >> "$FIX/.jit/config.toml"
CUSTOMDIR="$(cd "$FIX" && jit doc dir "$GOOD" --json | jq -r '.directory')"
mkdir -p "$FIX/$CUSTOMDIR"
printf '# Charter\n\nThe variable x belongs in math mode.\n' > "$FIX/$CUSTOMDIR/charter.md"
"$SCANNER" "$FIX" > "$FINDINGS" 2> /dev/null
assert_present "configured issue-document root scanned" STD-MATH-BARE-VAR "$CUSTOMDIR/charter.md"
assert_absent "superseded default root excluded" STD-MATH-BARE-VAR "$LIVEDIR/charter.md"

# --- Separate roots: code root and store (REQ-01..REQ-05) ------------------
SPLIT_ID="$(build_split "$FIX.split")"
PLAIN_ID="$(build_plain "$FIX.plain")"
# shellcheck disable=SC2329  # invoked via trap
cleanup_roots() { rm -rf "$FIX.empty" "$FIX.split" "$FIX.split-wt" "$FIX.plain" "$FIX.plain-store"; }
trap 'cleanup; cleanup_roots' EXIT
has_finding() { # file rule target
    jq -e --arg r "$2" --arg t "$3" 'select(.rule==$r and .target==$t)' "$1" > /dev/null 2>&1
}

# REQ-03 / REQ-01: from a linked worktree with no .jit, defaults resolve the
# worktree as code root and the shared store.
if [[ ! -e "$FIX.split-wt/.jit" ]]; then pass "fixture worktree carries no .jit"; else fail "fixture worktree has a .jit"; fi
(cd "$FIX.split-wt" && "$SCANNER" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]]; then pass "REQ-03: scan from a linked worktree exits 0"; else fail "REQ-03: scan from a linked worktree failed"; fi
if has_finding "$FINDINGS" STD-MATH-BARE-VAR docs/wt-note.md; then pass "REQ-03: scan reports the worktree's own document"; else fail "REQ-03: worktree document not scanned"; fi
if has_finding "$FINDINGS" STD-CRIT-UNMARKED "$SPLIT_ID"; then pass "REQ-03: scan reports the shared store's issue"; else fail "REQ-03: shared store issue not scanned"; fi

SPLIT_DOC="$(cd "$FIX.split-wt" && jit doc dir "$SPLIT_ID" --json | jq -r '.directory')/charter.md"
if has_finding "$FINDINGS" STD-MATH-BARE-VAR "$SPLIT_DOC"; then pass "shared store issue directory scanned from linked checkout"; else fail "shared issue directory missed"; fi

# REQ-01: explicit code root and store, from an unrelated invocation directory.
(cd "$FIX" && "$SCANNER" "$FIX.split-wt" --store "$FIX.split/.jit" > "$FINDINGS2" 2> /dev/null)
if diff -q "$FINDINGS" "$FINDINGS2" > /dev/null; then pass "REQ-01: explicit code root and store match the defaults"; else fail "REQ-01: explicit inputs differ from defaults"; fi

# REQ-01 / REQ-02: the primary checkout scans its own documents, not the worktree's.
(cd "$FIX.split" && "$SCANNER" > "$FINDINGS2" 2> /dev/null)
if ! has_finding "$FINDINGS2" STD-MATH-BARE-VAR docs/wt-note.md; then pass "REQ-01: omitted code root follows the invocation directory"; else fail "REQ-01: primary scanned the worktree document"; fi

# REQ-02 / REQ-05: outside Git, a code root with only a decoy .jit and a store elsewhere.
mkdir -p "$FIX.plain/.jit"
(cd "$FIX" && "$SCANNER" "$FIX.plain" --store "$FIX.plain-store" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]]; then pass "REQ-05: scan outside Git exits 0"; else fail "REQ-05: scan outside Git failed"; fi
if has_finding "$FINDINGS" STD-MATH-BARE-VAR docs/plain-note.md; then pass "REQ-02: documents resolve under the code root"; else fail "REQ-02: code root document not scanned"; fi
if has_finding "$FINDINGS" STD-CRIT-UNMARKED "$PLAIN_ID"; then pass "REQ-02: configuration and issues come from the store"; else fail "REQ-02: store issue not scanned"; fi
PLAIN_DOC="$(cd "$FIX.plain" && JIT_DATA_DIR="$FIX.plain-store" jit doc dir "$PLAIN_ID" --json | jq -r '.directory')/charter.md"
if has_finding "$FINDINGS" STD-MATH-BARE-VAR "$PLAIN_DOC"; then pass "configured issue directory scanned with separate store"; else fail "configured issue directory missed"; fi
rmdir "$FIX.plain/.jit"

# REQ-01: outside Git with the store pinned by discovery, no flags.
(cd "$FIX.plain" && JIT_DATA_DIR="$FIX.plain-store" "$SCANNER" > "$FINDINGS" 2> /dev/null)
if has_finding "$FINDINGS" STD-CRIT-UNMARKED "$PLAIN_ID"; then pass "REQ-01: omitted store defaults to the resolved data root"; else fail "REQ-01: default store not used"; fi

# REQ-05: a Git checkout with no commit.
NOCOMMIT="$FIX.nocommit"
mkdir -p "$NOCOMMIT" && (cd "$NOCOMMIT" && git init -q && jit init > /dev/null 2>&1 && jit issue create "Uncommitted store issue" -d "$BAD_ISSUE_DESC" --force > /dev/null 2>&1)
(cd "$NOCOMMIT" && "$SCANNER" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]] && [[ -s "$FINDINGS" ]]; then pass "REQ-05: scan in a checkout with no commit reports findings"; else fail "REQ-05: scan with no commit failed"; fi
rm -rf "$NOCOMMIT"

# REQ-04: an unresolvable store exits 2 naming the path tried.
ERR="$("$SCANNER" "$FIX.plain" --store "$FIX/missing-store" 2>&1 > /dev/null)"; RC=$?
if [[ "$RC" -eq 2 && "$ERR" == *"$FIX/missing-store"* ]]; then pass "REQ-04: explicit missing store exits 2 naming the path"; else fail "REQ-04: rc=$RC err=$ERR"; fi
EMPTY="$FIX.empty"; mkdir -p "$EMPTY"
ERR="$(cd "$EMPTY" && "$SCANNER" 2>&1 > /dev/null)"; RC=$?
if [[ "$RC" -eq 2 && "$ERR" == *"$EMPTY"* ]]; then pass "REQ-04: unresolvable default store exits 2 naming the path"; else fail "REQ-04: rc=$RC err=$ERR"; fi

# REQ-01: --store alone from a directory outside every checkout.
(cd "$FIX.empty" && "$SCANNER" --store "$FIX.plain-store" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]] && has_finding "$FINDINGS" STD-CRIT-UNMARKED "$PLAIN_ID"; then pass "REQ-01: --store alone defaults the code root under that store"; else fail "REQ-01: --store alone rc=$RC"; fi

# REQ-01: a relative JIT_DATA_DIR means the invocation directory's path.
(cd "$(dirname "$FIX.plain-store")" && JIT_DATA_DIR="$(basename "$FIX.plain-store")" "$SCANNER" "$FIX.plain" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]] && has_finding "$FINDINGS" STD-CRIT-UNMARKED "$PLAIN_ID"; then pass "REQ-01: relative JIT_DATA_DIR resolves against the invocation directory"; else fail "REQ-01: relative JIT_DATA_DIR rc=$RC"; fi

# REQ-01: a relative JIT_WORKTREE_ROOT is relative to the selected data root.
REL="../$(basename "$FIX.plain")"
(cd "$FIX.empty" && JIT_DATA_DIR="$FIX.plain-store" JIT_WORKTREE_ROOT="$REL" "$SCANNER" > "$FINDINGS" 2> /dev/null)
RC=$?
if [[ "$RC" -eq 0 ]] && has_finding "$FINDINGS" STD-MATH-BARE-VAR docs/plain-note.md; then pass "REQ-01: relative JIT_WORKTREE_ROOT resolves against the data root"; else fail "REQ-01: relative JIT_WORKTREE_ROOT rc=$RC"; fi

# REQ-06: the usage text documents both inputs.
if grep -q -- '<code-root>' "$SCANNER" && grep -q -- '--store <store>' "$SCANNER"; then pass "REQ-06: usage documents code root and store"; else fail "REQ-06: usage text incomplete"; fi

# --- Summary --------------------------------------------------------------
echo
echo "========================================"
echo -e "${GREEN}Passed: $PASS${NC}"
if [[ "$FAIL" -gt 0 ]]; then
    echo -e "${RED}Failed: $FAIL${NC}"
    exit 1
fi
echo -e "${GREEN}All tests passed!${NC}"
exit 0
