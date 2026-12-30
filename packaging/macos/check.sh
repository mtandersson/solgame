#!/bin/bash
# Opens the packages that build.sh made on an actual Mac.
set -euo pipefail
work=$(mktemp -d)
detach() {
    hdiutil detach "$work/mnt" || { sleep 5; hdiutil detach -force "$work/mnt"; }
}
trap 'detach >/dev/null 2>&1; rm -rf "$work"' EXIT
mkdir "$work"/{mnt,dmg,zip}
hdiutil attach -readonly -nobrowse -mountpoint "$work/mnt" dist/Solgame-macOS-ARM64.dmg
if [[ ! -L "$work/mnt/Applications" ]]; then
    echo "The DMG has no Applications shortcut" >&2
    exit 1
fi
ditto "$work/mnt/Solgame.app" "$work/dmg/Solgame.app"
ditto -x -k dist/Solgame-macOS-ARM64.zip "$work/zip"
for app in "$work"/{zip,dmg}/Solgame.app; do
    codesign --verify --deep --strict --verbose=2 "$app"
    python3 - "$app/Contents/MacOS/Solgame" <<'PY'
import subprocess, sys
subprocess.run([sys.argv[1], '--test-updater'], check=True, timeout=60)
PY
done
