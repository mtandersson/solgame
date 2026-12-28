#!/usr/bin/env bash
# Check the graph as well as running the terminal. Unused dependencies can
# disappear from the linked executable but still run build scripts.
set -euo pipefail
cd "$(dirname "$0")/.."
args=(--locked -p solgame-app --no-default-features --features tui)
tree=$(cargo tree "${args[@]}" --target all --edges normal,build --prefix none)
if grep -E '^(macroquad|miniquad) ' <<< "$tree"; then
    echo "The terminal-only build depends on a window library." >&2
    exit 1
fi
cargo test "${args[@]}"
