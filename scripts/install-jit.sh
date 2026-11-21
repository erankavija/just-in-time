#!/usr/bin/env bash
set -euo pipefail

# install-jit — install the `jit` CLI and `jit-server` from this checkout.
#
# `cargo install --path` for crates/jit and crates/server, resolved relative to
# this script rather than the caller's working directory, so it works from
# anywhere inside the repository. `jit-server` embeds `web/dist/` as compiled;
# build the web UI first when the bundle should be current.
#
# Usage:
#   scripts/install-jit.sh [extra cargo install args]
# e.g.
#   scripts/install-jit.sh              # install both binaries to ~/.cargo/bin
#   scripts/install-jit.sh --force      # forwarded to each cargo install

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/.." && pwd)"

cargo install --path "$repo_root/crates/jit" "$@"
cargo install --path "$repo_root/crates/server" "$@"
