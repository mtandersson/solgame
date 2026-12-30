#!/usr/bin/env bash
# Make Solgame.icns from the drawing, on Apple's grid: the rounded square fills
# 824 of 1024 pixels, with a soft shadow. Needs librsvg, ImageMagick and libicns
# (librsvg2-bin, imagemagick and icnsutils on Debian and Ubuntu).
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
magick=$(command -v magick || command -v convert)
rsvg-convert -w 824 -h 824 artwork/icon/solgame.svg -o "$work/art.png"
"$magick" "$work/art.png" -background none -gravity center -extent 1024x1024 "$work/body.png"
"$magick" -size 1024x1024 xc:none \( "$work/body.png" -background black -shadow 30x14+0+12 \) \
    "$work/body.png" -background none -layers flatten "PNG32:$work/1024.png"
for size in 16 32 128 256 512; do
    "$magick" "$work/1024.png" -filter Lanczos -resize "${size}x$size" "PNG32:$work/$size.png"
done
png2icns packaging/macos/Solgame.icns "$work"/{16,32,128,256,512,1024}.png
