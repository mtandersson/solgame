#!/usr/bin/env bash
# Pack a built Solgame as an x86-64 AppImage: appimage.sh PROGRAM OUTPUT
# Like the program itself, it uses the graphics, sound and Pango of the system.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Solgame.AppDir"
bash packaging/install.sh "$1" "$app/usr"
ln -s usr/bin/solgame "$app/AppRun"
ln -s usr/share/applications/Solgame.desktop "$app/Solgame.desktop"
rsvg-convert -w 256 -h 256 artwork/icon/solgame.svg -o "$app/solgame.png"
ln -s solgame.png "$app/.DirIcon"

curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 -o "$work/runtime"
echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $work/runtime" | sha256sum -c -
curl -fsSL --retry 3 https://raw.githubusercontent.com/AppImage/type2-runtime/dd6cebedcbddde9c82f89b011e8e1d40b6e43868/LICENSE \
    -o "$app/usr/share/doc/solgame/appimage-runtime.txt"
mksquashfs "$app" "$work/files" -noappend -all-root -comp gzip -quiet
cat "$work/runtime" "$work/files" > "$2"
chmod +x "$2"
