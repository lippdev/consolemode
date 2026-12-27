#!/usr/bin/env bash
# Stage the Linux application, desktop entry, licenses and build provenance.
# Usage from the workspace root: bash build/linux/package.sh target/release/ConsoleMode2 dist/linux
set -euo pipefail
[[ $(uname -sm) == "Linux x86_64" && $# == 2 && -x $1 ]]
umask 022
mkdir -p -- "$2"
out=$(realpath "$2")
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
id=io.github.lippdev.ConsoleMode
share="$stage/usr/share"
licenses="$share/licenses/consolemode-preview"
install -Dm755 "$1" "$stage/usr/bin/consolemode"
install -Dm644 "build/linux/$id.desktop" "$share/applications/$id.desktop"
install -Dm644 src/ConsoleMode/Assets/Intro/logo.png "$share/pixmaps/$id.png"
desktop-file-validate "$share/applications/$id.desktop"
install -d "$licenses"
install -m644 LICENSE vendor/gpui_windows/LICENSE-APACHE crates/cm-ui/assets/fonts/*-OFL.txt "$licenses/"
version=$(cargo metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-gnu |
    python3 -I build/linux/notices.py "$licenses")
[[ $("$stage/usr/bin/consolemode" --version) == "Console Mode $version" ]]
commit=$(git rev-parse HEAD)
source_date=$(git log -1 --format=%ct)
printf '%s\n' "Console Mode $version" "https://github.com/lippdev/consolemode/tree/$commit" > "$licenses/SOURCE"
printf '%s.r%s.g%s\n' "${version//-/}" "$source_date" "${commit:0:10}" > "$out/VERSION"
name=consolemode-linux-x86_64.tar.gz
tar --numeric-owner --owner=0 --group=0 --mtime="@$source_date" --sort=name \
    -C "$stage" -czf "$out/$name" usr
(cd "$out" && sha256sum "$name" > SHA256SUMS && sha256sum -c SHA256SUMS)
