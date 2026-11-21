#!/usr/bin/env bash
# Regenerates the raw outputs behind the README's batch-create, issue-delete and G10 figures.
# Usage: tools/measure.sh JIT_BINARY [OUT_DIR]
# Writes into OUT_DIR (default: the record directory): host.txt, g10-edges.txt, batch-create/, g8-grid/, g8-profile.*.
# Needs perf with perf_event_paranoid <= 2 (user-mode counting and sampling).
set -euo pipefail

bin=$(realpath "$1")
tools=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
out=$(realpath -m -- "${2:-$(dirname -- "$tools")}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
py() { python3 -B -I "$@"; }
export HOME=$work/home GIT_AUTHOR_NAME=bench GIT_AUTHOR_EMAIL=bench@example.invalid
export GIT_COMMITTER_NAME=bench GIT_COMMITTER_EMAIL=bench@example.invalid JIT_AGENT_ID=agent:cost-slope
mkdir -p "$HOME" "$out/batch-create" "$out/g8-grid"

# A fresh `git init` plus `jit init` repository, as the harness builds every fixture.
fresh_repo() {
  rm -rf "$1" && mkdir -p "$1"
  (cd "$1" && git init -q -b main . && git commit -q --allow-empty -m fixture && "$bin" init -q)
}
# Trailing padding and the empty srcline columns are stripped.
report() {
  perf report -i "$1" --no-children --sort dso,symbol -n --stdio 2>/dev/null |
    sed -E 's/[[:space:]]+$//; s/[[:space:]]+-[[:space:]]+-$//; s/[[:space:]]+$//'
}

{ echo "binary_sha256 $(sha256sum "$bin" | cut -d' ' -f1)"; echo "start $(date -Is) $(cat /proc/loadavg)"; } >"$out/host.txt"

for n in 20 200; do py "$tools/fixture.py" edges bipartite-sqrt "$n"; done >"$out/g10-edges.txt"

# batch-create over the harness's layered shape: counted once, then sampled on a second fresh repository.
for n in 300 3000 10000; do
  py "$tools/fixture.py" manifest layered "$n" >"$work/bc-$n.json"
  fresh_repo "$work/bc-$n"
  (cd "$work/bc-$n" && perf stat -e instructions:u,task-clock -o "$out/batch-create/$n.perf-stat.txt" \
    "$bin" issue batch-create --from-json "$work/bc-$n.json" --json >/dev/null)
  fresh_repo "$work/bc-$n"
  (cd "$work/bc-$n" && perf record -q -e cycles:u -F 9999 -o "$work/bc-$n.data" \
    "$bin" issue batch-create --from-json "$work/bc-$n.json" --json >/dev/null)
  report "$work/bc-$n.data" >"$out/batch-create/$n.perf-report.txt"
  py "$tools/group.py" "$out/batch-create/$n.perf-report.txt" >"$out/batch-create/$n.groups.txt"
done

# issue-delete grid: N layered issues; the target is the hub with K spokes, or k0 when K = 0.
printf 'n\tk\ttarget\tdependents\n' >"$out/g8-grid/cells.tsv"
for cell in "300 0" "300 30" "300 300" "3000 0" "3000 30" "3000 300" "3000 1000" "3000 3000"; do
  read -r n k <<<"$cell"
  key=$([[ $k == 0 ]] && echo k0 || echo hub)
  py "$tools/fixture.py" manifest layered "$n" "$k" >"$work/d-$n-$k.json"
  fresh_repo "$work/d-$n-$k.pristine"
  (cd "$work/d-$n-$k.pristine" && "$bin" issue batch-create --from-json "$work/d-$n-$k.json" --json) >"$work/ids.json"
  target=$(py -c 'import json, sys; print(json.load(open(sys.argv[1]))["ids"][sys.argv[2]])' "$work/ids.json" "$key")
  printf '%s\t%s\t%s\t%s\n' "$n" "$k" "$key" "$(py "$tools/fixture.py" dependents "$work/d-$n-$k.json" "$key")" \
    >>"$out/g8-grid/cells.tsv"
  for r in 1 2; do
    rm -rf "$work/run" && cp -a "$work/d-$n-$k.pristine" "$work/run"
    (cd "$work/run" && JIT_ALLOW_DELETION=1 perf stat -e instructions:u -o "$out/g8-grid/$n-$k.r$r.perf-stat.txt" \
      "$bin" issue delete "$target" >/dev/null)
  done
  if [[ $cell == "3000 3000" ]]; then
    rm -rf "$work/run" && cp -a "$work/d-$n-$k.pristine" "$work/run"
    (cd "$work/run" && JIT_ALLOW_DELETION=1 perf record -q -e instructions:u -c 1000000 -o "$work/g8.data" \
      "$bin" issue delete "$target" >/dev/null)
    report "$work/g8.data" >"$out/g8-profile.perf-report.txt"
    py "$tools/group.py" "$out/g8-profile.perf-report.txt" >"$out/g8-profile.groups.txt"
  fi
done

echo "end $(date -Is) $(cat /proc/loadavg)" >>"$out/host.txt"
