#!/usr/bin/env bash
# Pack a built Solgame as a Flatpak: flatpak.sh PROGRAM OUTPUT
set -euo pipefail
cd "$(dirname "$0")/.."
id=io.github.mtandersson.Solgame
arch=$(flatpak --default-arch)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/app"
bash packaging/install.sh "$1" "$app/files" "$id"
cat > "$app/metadata" <<META
[Application]
name=$id
runtime=org.freedesktop.Platform/$arch/25.08
sdk=org.freedesktop.Sdk/$arch/25.08
META
# The folders are where own pictures are looked for and backups are saved.
flatpak build-finish --command=solgame --socket=x11 --share=ipc --device=dri \
    --socket=pulseaudio --filesystem=xdg-pictures:ro --filesystem=xdg-download:create "$app"
flatpak build-export "$work/repo" "$app" stable
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "$2" "$id" stable
