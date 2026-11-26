#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
tool="$root/scripts/breakdown_manifest.py"
fixtures="$root/evals/fixtures"
config="$fixtures/hierarchy.toml"
conformance="$root/../../../crates/jit/tests/fixtures/batch-structural-conformance.json"
tmp_plan="$(mktemp)"
tmp_result="$(mktemp)"
tmp_root="$(mktemp -d)"
trap 'rm -f "$tmp_plan" "$tmp_result"; rm -rf "$tmp_root"' EXIT

for required_tool in git jit; do
  command -v "$required_tool" >/dev/null 2>&1 || {
    echo "missing required tool: $required_tool" >&2
    exit 2
  }
done

# A linked checkout with no local .jit must use the config in the primary
# checkout's nested store repository.
primary="$tmp_root/primary"
linked="$tmp_root/linked"
mkdir -p "$primary"
git init -q -b main "$primary"
git -C "$primary" config user.name Test
git -C "$primary" config user.email test@example.com
printf '.jit/\n' > "$primary/.gitignore"
(cd "$primary" && jit init >/dev/null)
cp "$config" "$primary/.jit/config.toml"
git -C "$primary/.jit" init -q -b main
git -C "$primary/.jit" config user.name Test
git -C "$primary/.jit" config user.email test@example.com
git -C "$primary/.jit" add -A
git -C "$primary/.jit" -c commit.gpgsign=false commit -qm 'store fixture'
git -C "$primary" add .gitignore
git -C "$primary" -c commit.gpgsign=false commit -qm 'code fixture'
git -C "$primary" worktree add -q -b linked "$linked"
resolved_store="$(cd "$linked" && jit worktree info --field data_root)"
[[ "$resolved_store" == "$primary/.jit" ]]
(cd "$linked" && "$tool" validate "$fixtures/manifest-valid.json" --known-source REQ-01 --required-source REQ-01 --required-criterion 0a1b2c3d/REQ-01 --plan "$fixtures/plan-stale.md" --deny-warnings >/dev/null)
echo "PASS: default config follows jit's store from a linked worktree"

# A fresh non-Git jit init with no commit also resolves its config by data root.
no_git="$tmp_root/no-git"
mkdir -p "$no_git"
(cd "$no_git" && jit init >/dev/null)
resolved_store="$(cd "$no_git" && jit worktree info --field data_root)"
cp "$config" "$resolved_store/config.toml"
(cd "$no_git" && "$tool" validate "$fixtures/manifest-valid.json" --known-source REQ-01 --required-source REQ-01 --required-criterion 0a1b2c3d/REQ-01 --plan "$fixtures/plan-stale.md" --deny-warnings >/dev/null)
echo "PASS: default config works after non-Git jit init without a commit"

assert_rejects() {
  local expected="$1"
  shift
  local output status
  set +e
  output="$("$@" 2>&1)"
  status=$?
  set -e
  if ((status == 0)) || [[ "$output" != *"$expected"* ]]; then
    echo "expected rejection containing: $expected" >&2
    echo "$output" >&2
    return 1
  fi
}

"$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --required-source REQ-01 --required-criterion 0a1b2c3d/REQ-01 --plan "$fixtures/plan-stale.md" --deny-warnings
# A credit scoped to another container leaves the required criterion uncovered.
assert_rejects "satisfies coverage missing: 99999999/REQ-01" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --required-criterion 99999999/REQ-01 --plan "$fixtures/plan-stale.md"
assert_rejects "must be qualified" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --required-criterion REQ-01 --plan "$fixtures/plan-stale.md"
sed 's#satisfies:0a1b2c3d/REQ-01#satisfies:REQ-01#' "$fixtures/manifest-valid.json" > "$tmp_result"
assert_rejects "unqualified label 'satisfies:REQ-01'" "$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md"
sed 's#satisfies:0a1b2c3d/REQ-01#satisfies:{define-contract.short_id}/REQ-01#' "$fixtures/manifest-valid.json" > "$tmp_result"
"$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --required-criterion '{define-contract.short_id}/REQ-01' --plan "$fixtures/plan-stale.md" > /dev/null
sed 's#satisfies:0a1b2c3d/REQ-01#satisfies:{ghost.short_id}/REQ-01#' "$fixtures/manifest-valid.json" > "$tmp_result"
assert_rejects "references unknown key 'ghost'" "$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md"
"$tool" validate "$fixtures/manifest-landing-group.json" --config "$config" --known-source REQ-02 --required-source REQ-02 --plan "$fixtures/plan-stale.md" --deny-warnings --json > "$tmp_result"
python3 -c 'import json,sys; result=json.load(open(sys.argv[1])); assert result["valid"] and result["advisories"]' "$tmp_result"
! "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --required-source REQ-99 --plan "$fixtures/plan-stale.md"
! "$tool" validate "$fixtures/manifest-malformed.json" --config "$config" --known-source REQ-01
! "$tool" validate "$fixtures/manifest-malformed-types.json" --config "$config" --known-source REQ-01 --json > "$tmp_result"
python3 -c 'import json,sys; result=json.load(open(sys.argv[1])); assert result["errors"]' "$tmp_result"
! "$tool" validate "$fixtures/manifest-cyclic.json" --config "$config" --known-source REQ-01
assert_rejects "already implies" "$tool" validate "$fixtures/manifest-redundant-edge.json" --config "$config" --known-source REQ-01
# A cyclic graph reports the cycle alone; reachability would otherwise imply nearly every edge.
assert_rejects "contains a cycle" "$tool" validate "$fixtures/manifest-cyclic.json" --config "$config" --known-source REQ-01
# An entry may name its document directory with a lowercase-kebab slug.
python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); m[0]["slug"]=sys.argv[3]; json.dump(m, open(sys.argv[2], "w"))' "$fixtures/manifest-valid.json" "$tmp_result" manifest-contract
"$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md" > /dev/null
python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); m[0]["slug"]=sys.argv[3]; json.dump(m, open(sys.argv[2], "w"))' "$fixtures/manifest-valid.json" "$tmp_result" Manifest_Contract
assert_rejects "slug must be lowercase-kebab" "$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md"

# Adversarial bypass class: no mandatory dimension may silently go unchecked.
assert_rejects "cannot resolve terminal types" "$tool" validate "$fixtures/manifest-valid.json" --config "$fixtures/dropped-config.toml" --known-source REQ-01 --plan "$fixtures/plan-stale.md"
assert_rejects "unknown source refs: INVENTED-99" "$tool" validate "$fixtures/manifest-invent-source.json" --config "$config" --known-source REQ-08
assert_rejects "strictly finer in-manifest descendant" "$tool" validate "$fixtures/manifest-relabel-tier.json" --config "$config" --known-source REQ-07
cp "$fixtures/plan-stale.md" "$tmp_plan"
"$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --plan "$tmp_plan"
assert_rejects "contract ids must be unique" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-mislabel-contract-mode.md"
assert_rejects "malformed shared contract heading" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-mislabel-contract-mode.md"
assert_rejects "contract-like heading appears outside" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-mislabel-contract-mode.md"
"$tool" validate "$fixtures/manifest-contract-produced-valid.json" --config "$config" --known-source REQ-09 --plan "$fixtures/plan-contract-modes.md" --deny-warnings
assert_rejects "without depending on producer" "$tool" validate "$fixtures/manifest-contract-produced-unreachable.json" --config "$config" --known-source REQ-10 --plan "$fixtures/plan-contract-modes.md"
assert_rejects "must have exactly one producer" "$tool" validate "$fixtures/manifest-contract-invalid-producers.json" --config "$config" --known-source REQ-11 --plan "$fixtures/plan-contract-modes.md"
assert_rejects "cannot produce plan-fixed contract" "$tool" validate "$fixtures/manifest-contract-invalid-producers.json" --config "$config" --known-source REQ-11 --plan "$fixtures/plan-contract-modes.md"
assert_rejects "non-empty footprint" "$tool" validate "$fixtures/manifest-missing-footprint.json" --config "$config" --known-source REQ-12
# Sizing cuts both ways: an in-module chain link and an over-budget manifest both fail.
assert_rejects "chain-link" "$tool" validate "$fixtures/manifest-chain-link.json" --config "$config" --known-source REQ-13 --deny-warnings
# A terminal declares only its footprint.
python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); m[0]["planning"]["terminal"]["worker_sized_reason"]="x"; json.dump(m, open(sys.argv[2], "w"))' "$fixtures/manifest-valid.json" "$tmp_result"
assert_rejects "must contain exactly a non-empty footprint" "$tool" validate "$tmp_result" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md"
"$tool" validate "$fixtures/manifest-form-lifecycle.json" --config "$config" --known-source REQ-14 --deny-warnings
python3 -c 'import json,sys; base=json.load(open(sys.argv[1]))[0]; json.dump([dict(base, key=f"chunk-{chr(97 + i // 26)}{chr(97 + i % 26)}") for i in range(51)], open(sys.argv[2], "w"))' "$fixtures/manifest-form-lifecycle.json" "$tmp_result"
assert_rejects "over the budget of 50" "$tool" validate "$tmp_result" --config "$config" --known-source REQ-14
"$tool" validate "$tmp_result" --config "$config" --known-source REQ-14 --max-issues 51 > /dev/null
assert_rejects "over the budget of 0" "$tool" validate "$fixtures/manifest-valid.json" --config "$config" --known-source REQ-01 --plan "$fixtures/plan-stale.md" --max-issues 0
# The container and plan supply the source universe; no per-source flags.
items="$tmp_root/items"
mkdir -p "$items"
(cd "$items" && jit init >/dev/null)
items_store="$(cd "$items" && jit worktree info --field data_root)"
cp "$fixtures/items.toml" "$items_store/config.toml"
container="$(cd "$items" && jit issue create "Container" --type epic --description $'Body.\n\n## Success Criteria\n\n- [hard] REQ-01: covered\n- [aspirational] REQ-02: optional\n\n## Decisions\n\n- D-01: one choice' --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"][:8])')"
python3 - "$fixtures/manifest-valid.json" "$tmp_result" "$container" <<'PY'
import json, sys
manifest = json.load(open(sys.argv[1]))
manifest[0]["labels"] = [f"satisfies:{sys.argv[3]}/REQ-01"]
manifest[0]["planning"]["source_refs"] = [f"{sys.argv[3]}/REQ-01", "D-01", "INV-1"]
json.dump(manifest, open(sys.argv[2], "w"))
PY
printf '\n## Investigation sources\n\n- `INV-1`: the investigation.\n' | cat "$fixtures/plan-stale.md" - > "$tmp_plan"
(cd "$items" && "$tool" validate "$tmp_result" --container "$container" --plan "$tmp_plan" > /dev/null)
echo "PASS: container hard criteria, decisions and plan sources form the universe"
python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); m[0]["labels"].append(f"satisfies:{sys.argv[2]}/REQ-02"); m[0]["planning"]["source_refs"].append(f"{sys.argv[2]}/REQ-02"); json.dump(m, open(sys.argv[1], "w"))' "$tmp_result" "$container"
(cd "$items" && "$tool" validate "$tmp_result" --container "$container" --plan "$tmp_plan" > /dev/null)
echo "PASS: an aspirational criterion may be credited without being required"
python3 -c 'import json,sys; m=json.load(open(sys.argv[1])); m[0]["planning"]["source_refs"].remove("D-01"); json.dump(m, open(sys.argv[1], "w"))' "$tmp_result"
(cd "$items" && assert_rejects "source coverage missing: D-01" "$tool" validate "$tmp_result" --container "$container" --plan "$tmp_plan")
python3 -c 'import sys; open(sys.argv[1], "a").write("x" * 200)' "$tmp_plan"
(cd "$items" && assert_rejects "over the bound of 100" "$tool" validate "$tmp_result" --container "$container" --plan "$tmp_plan" --max-plan-chars 100)

# Instantiation creates, wires the spine and re-homes, then verifies fidelity.
breakdown="$(cd "$items" && jit issue create "Breakdown" --type story --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"][:8])')"
upstream="$(cd "$items" && jit issue create "Upstream" --type task --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"][:8])')"
(cd "$items" && jit dep add "$container" "$breakdown" >/dev/null)
python3 - "$tmp_result" <<'PY'
import json, sys
def entry(key, deps, **extra):
    return {"key": key, "title": key.title(), "description": f"{key}\n\n## Success Criteria\n\n- done", "type": "task",
            "priority": "normal", "labels": [], "gates": [], "depends_on": deps,
            "planning": {"outcome": key, "contract_refs": [], "source_refs": ["X"], "terminal": {"footprint": {"touches": [f"{key}.rs"]}}}, **extra}
json.dump([entry("first-step", [], slug="first-step"), entry("second-step", ["first-step"])], open(sys.argv[1], "w"))
PY
map="$tmp_root/key-map.json"
(cd "$items" && assert_rejects "no passed gate run" "$tool" instantiate "$tmp_result" --container "$container" --breakdown "$breakdown" --planning "$breakdown" --map "$map")
(cd "$items" && "$tool" instantiate "$tmp_result" --container "$container" --breakdown "$breakdown" --rehome "$upstream=second-step" --map "$map" | grep -qx faithful)
echo "PASS: instantiate wires the bracket spine and re-homes faithfully"
second="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["ids"]["second-step"])' "$map")"
(cd "$items" && jit issue update "$second" --title "Drifted" >/dev/null)
(cd "$items" && assert_rejects "second-step.title" "$tool" verify "$tmp_result" --map "$map")
echo "PASS: verify reports drift from the manifest"
"$tool" digest "$tmp_result" | grep -Eq '^manifest-sha256: [0-9a-f]{64}$'
cp "$fixtures/plan-stale.md" "$tmp_plan"

! "$tool" render "$fixtures/manifest-valid.json" "$tmp_plan" --check
"$tool" render "$fixtures/manifest-valid.json" "$tmp_plan" --write
"$tool" render "$fixtures/manifest-valid.json" "$tmp_plan" --check
"$tool" conformance "$conformance"
