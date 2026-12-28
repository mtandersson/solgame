#!/usr/bin/env bash
# Run in the source root with target-filtered Cargo metadata on stdin.
set -euo pipefail
out=$1
revision=${2:-}
assets=crates/solgame-app/assets
mkdir -p "$out"
cp LICENSE "$out/solgame.txt"
python3 scripts/library-licenses.py > "$out/libraries.txt"
cp "$assets/fonts/LICENSE-DejaVu.txt" "$out/fonts.txt"
cp "$assets/fonts/LICENSE-ProggyClean.txt" "$out/proggyclean.txt"
cp "$assets/cards/LICENSE-CARDMEISTER.txt" "$out/cardmeister.txt"
cp "$assets/cards/README.md" "$out/cards.md"
cp -r "$assets/cards/provenance" "$out/"

source_note="Local build without a fixed source revision. Include the corresponding source when distributing this build."
if [[ -n "$revision" ]]; then
    [[ "$revision" =~ ^[0-9a-f]{40}$ ]] || { echo "Invalid source revision" >&2; exit 1; }
    source_note="<a href=\"https://github.com/mtandersson/solgame/archive/$revision.tar.gz\">Download the source for this build ($revision)</a>"
fi
sed "s|<!-- SOURCE -->|$source_note|" web/licenses.html > "$out/index.html"
