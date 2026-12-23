#!/usr/bin/env bash
# From the repository root, run
# nix shell nixpkgs#librsvg nixpkgs#imagemagick -c scripts/build-english-pattern.sh
set -euo pipefail
cd "$(dirname "$0")/.."
assets=crates/solgame-app/assets
src=artwork/english-pattern
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# Hide the felt on a temporary copy. Keep the two original SVGs intact.
sed '/id="layer1"/,+2s/display:inline/display:none/' \
    "$src/English_pattern_playing_cards_deck_PLUS_CC0.svg" > "$tmp/deck.svg"
rsvg-convert "$tmp/deck.svg" -o "$tmp/deck.png"
rsvg-convert -w 480 "$src/Back09.svg" -o "$tmp/back.png"

# Four rows of faces followed by the eight populated cells in the last row.
magick "$tmp/deck.png" -crop 5070x2280+24+15 +repage -crop 390x570 +repage \
    -trim +repage "$tmp/%02d.png"
magick "$tmp/deck.png" -crop 3120x570+24+2295 +repage -crop 390x570 +repage \
    -trim +repage "$tmp/extra-%d.png"

magick montage "$tmp"/{00..25}.png -background none -tile 13x2 \
    -geometry '120x167!+2+2' -strip "$tmp/english-sh.png"
magick montage "$tmp"/{26..51}.png -background none -tile 13x2 \
    -geometry '120x167!+2+2' -strip "$tmp/english-dc.png"
magick montage "$tmp"/extra-{4,5,6,7,0}.png "$tmp/back.png" -background none \
    -tile 6x1 -geometry '180x251!+2+2' -strip "$tmp/commons.png"
magick mogrify -depth 8 -strip "$tmp"/english-*.png "$tmp/commons.png"

install -m 644 "$tmp"/english-*.png "$assets/cards/"
install -m 644 "$tmp/commons.png" "$assets/backs/"
