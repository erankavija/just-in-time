#!/usr/bin/env bash
# Cost-slope harness: measures every scenario declared in dev/benchmarks/cost-slope/baseline.json at
# N and 10N and judges each ratio c(10N)/c(N) on deterministic counters
# (@/inv/history-independent-cost). dev/benchmarks/cost-slope/README.md records the method.
#
# Usage: benchmark-cost-slope.sh [--binary PATH] [--out FILE] [--write-baseline] [--gate-time]
#   --binary PATH      measure this jit binary; default: build `cargo build --release --locked -p jit`
#   --out FILE         write the verdict document here instead of stdout
#   --write-baseline   record this run as the baseline, enforcing every scenario within threshold;
#                      written only when every scenario enforced before still passes (needs the build)
#   --gate-time        also gate wall and CPU ratios (advisory by default)
#
# Exit: 0 every enforced scenario within threshold; 1 an enforced scenario over threshold, a fixture
# failing `jit validate`, a failing verdict self-check or a build error in the code; 2 usage;
# 75 the environment cannot measure or build (no python3, /proc/self/io, perf_event_open, git,
# rsync or cargo; out of disk space, network or a compiler wrapper that cannot run while building).
set -euo pipefail

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(dirname -- "$here")
usage() { sed -n '6,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }

# A build failure the compiler wrapper caused is the environment's: an empty crate that fails with the
# configured wrappers and builds without them (the probe of scripts/cargo-ci.sh) means no source error.
compiler_runs() {
  local probe ok=0
  probe=$(mktemp -d) || return 1
  mkdir "$probe/src" && : >"$probe/src/lib.rs"
  printf '[workspace]\n\n[package]\nname = "cost-slope-probe"\nversion = "0.0.0"\nedition = "2021"\n' >"$probe/Cargo.toml"
  local -a check=(cargo check --manifest-path "$probe/Cargo.toml" --target-dir "$probe/target")
  if ! CARGO_INCREMENTAL=0 "${check[@]}" >/dev/null 2>&1 &&
    RUSTC_WRAPPER='' RUSTC_WORKSPACE_WRAPPER='' CARGO_INCREMENTAL=0 "${check[@]}" >/dev/null 2>&1; then
    ok=1
  fi
  rm -rf "$probe"
  return "$ok"
}

binary="" helper_args=()
while (($#)); do
  case $1 in
    --binary) (($# > 1)) || { usage >&2; exit 2; }; binary=$2; shift 2 ;;
    --out) (($# > 1)) || { usage >&2; exit 2; }; helper_args+=(--out "$2"); shift 2 ;;
    --write-baseline | --gate-time) helper_args+=("$1"); shift ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
  esac
done

command -v python3 >/dev/null || { echo "cost-slope: python3 not found (exit 75)" >&2; exit 75; }

if [[ -n $binary ]]; then
  [[ " ${helper_args[*]-} " != *" --write-baseline "* ]] || {
    echo "cost-slope: --write-baseline records the commit it builds; drop --binary" >&2
    exit 2
  }
  [[ -x $binary ]] || { echo "cost-slope: $binary is not an executable" >&2; exit 2; }
else
  command -v cargo >/dev/null || { echo "cost-slope: cargo not found (exit 75)" >&2; exit 75; }
  log=$(mktemp) || { echo "cost-slope: mktemp failed (exit 75)" >&2; exit 75; }
  trap 'rm -f "$log"' EXIT
  started=$(date +%s.%N)
  if ! (cd "$root" && cargo build --release --locked -p jit) >"$log" 2>&1; then
    tail -n 30 "$log" >&2
    if grep -Eq 'No space left on device|os error 28|failed to download|Could not resolve host|spurious network error' "$log" ||
      ! compiler_runs; then
      echo "cost-slope: build failed for environment reasons (exit 75)" >&2
      exit 75
    fi
    echo "cost-slope: build failed" >&2
    exit 1
  fi
  rm -f "$log" # exec below skips the EXIT trap
  build_seconds=$(python3 -c "import sys; print(f'{float(sys.argv[2]) - float(sys.argv[1]):.1f}')" "$started" "$(date +%s.%N)")
  target=${CARGO_TARGET_DIR:-target}
  [[ $target == /* ]] || target=$root/$target
  binary=$target/release/jit
  helper_args+=(--build-seconds "$build_seconds")
  echo "cost-slope: build ${build_seconds} s" >&2
fi

exec python3 "$here/benchmark-cost-slope.py" --binary "$binary" --root "$root" "${helper_args[@]}"
