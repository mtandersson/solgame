#!/usr/bin/env bash
# Build the browser version into target/web. With --serve, also serve it locally.
set -euo pipefail
cd "$(dirname "$0")/.."
target=wasm32-unknown-unknown
cargo build --locked --release --target "$target" -p solgame-app --bin solgame
# The page script must match the Miniquad version in Cargo.lock.
metadata=$(cargo metadata --locked --format-version 1 --filter-platform "$target")
miniquad=$(python3 -c '
import json, os, sys
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "miniquad"))' <<< "$metadata")
out=target/web
rm -rf "$out"
mkdir -p "$out/licenses"
cp web/index.html "$miniquad/js/gl.js" "${CARGO_TARGET_DIR:-target}/$target/release/solgame.wasm" "$out/"
cp artwork/icon/solgame.svg "$out/icon.svg"
cp LICENSE "$out/licenses/solgame.txt"
python3 scripts/library-licenses.py <<< "$metadata" > "$out/licenses/libraries.txt"
cp web/licenses.html "$out/licenses/index.html"
cp crates/solgame-app/assets/fonts/LICENSE-DejaVu.txt "$out/licenses/fonts.txt"
cp crates/solgame-app/assets/cards/LICENSE-CARDMEISTER.txt "$out/licenses/cardmeister.txt"
cp crates/solgame-app/assets/cards/README.md "$out/licenses/cards.md"
cp -r crates/solgame-app/assets/cards/provenance "$out/licenses/"
echo "Built $out"
if [[ "${1:-}" == --serve ]]; then
    port=${2:-8000}
    echo "Open http://localhost:$port/ (Ctrl+C stops)"
    exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$out"
fi
