#!/usr/bin/env bash
set -euo pipefail

# install-jit — install the `jit` CLI and `jit-server` from this checkout.
#
# `cargo install --path` for crates/jit and crates/server, resolved relative to
# this script rather than the caller's working directory, so it works from
# anywhere inside the repository. The web UI is built first, because
# `jit-server` embeds `web/dist/` as compiled; that step needs npm.
#
# Usage:
#   scripts/install-jit.sh [extra cargo install args]
# e.g.
#   scripts/install-jit.sh              # install both binaries to ~/.cargo/bin
#   scripts/install-jit.sh --force      # forwarded to each cargo install

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/.." && pwd)"

command -v npm >/dev/null || { echo "install-jit: npm is required to build the web UI" >&2; exit 1; }
(cd "$repo_root/web" && npm ci && npm run build)

cargo install --path "$repo_root/crates/jit" "$@"
cargo install --path "$repo_root/crates/server" "$@"
