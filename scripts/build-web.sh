#!/usr/bin/env bash
# Build the browser version into target/web. With --serve, also serve it locally.
set -euo pipefail
cd "$(dirname "$0")/.."
target=wasm32-unknown-unknown
revision=""
# Not when this folder lies inside the repository of something else.
if prefix=$(git rev-parse --show-prefix 2>/dev/null) && [[ -z "$prefix" ]] &&
    changes=$(git status --porcelain) && [[ -z "$changes" ]]; then
    revision=$(git rev-parse HEAD)
fi
cargo build --locked --release --target "$target" -p solgame-app --bin solgame \
    --no-default-features --features window
# The page script must match the Miniquad version in Cargo.lock.
metadata=$(cargo metadata --locked --format-version 1 --filter-platform "$target")
miniquad=$(python3 -c '
import json, os, sys
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "miniquad"))' <<< "$metadata")
out=${SOLGAME_WEB_OUT:-target/web}
rm -rf "$out"
mkdir -p "$out/licenses"
cp web/index.html "$miniquad/js/gl.js" "${CARGO_TARGET_DIR:-target}/$target/release/solgame.wasm" "$out/"
cp artwork/icon/solgame.svg "$out/icon.svg"
bash scripts/install-licenses.sh "$out/licenses" "$revision" <<< "$metadata"
echo "Built $out"
if [[ "${1:-}" == --serve ]]; then
    port=${2:-8000}
    echo "Open http://localhost:$port/ (Ctrl+C stops)"
    exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$out"
fi
