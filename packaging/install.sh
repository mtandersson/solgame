#!/usr/bin/env bash
# Install a built Solgame with its notices, desktop entry and icon under a prefix.
# A third argument names the desktop entry and icon, as Flatpak wants its app id.
set -euo pipefail
cd "$(dirname "$0")/.."
program=$1
prefix=$2
id=${3:-solgame}
target=$(rustc -vV | sed -n 's/^host: //p')
install -Dm755 "$program" "$prefix/bin/solgame"
install -Dm644 artwork/icon/solgame.svg "$prefix/share/icons/hicolor/scalable/apps/$id.svg"
entry="$prefix/share/applications/$id.desktop"
[[ $id != solgame ]] || entry="$prefix/share/applications/Solgame.desktop"
install -Dm644 linux/Solgame.desktop "$entry"
sed -i "s/^Icon=.*/Icon=$id/" "$entry"
cargo metadata --locked --format-version 1 --filter-platform "$target" |
    bash scripts/install-licenses.sh "$prefix/share/doc/solgame" "$(bash packaging/revision.sh)"
