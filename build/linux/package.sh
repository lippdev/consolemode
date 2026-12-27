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
# Extra launcher metadata and a full-screen action in the Plasma menu. The source
# entry ends inside [Desktop Entry], so the first keys below belong to that group.
cat >> "$share/applications/$id.desktop" <<'EOF'
Comment=Use this PC like a console on the TV
Comment[pt_BR]=Use este PC como um console na TV
Comment[es]=Usa este PC como una consola en la TV
Comment[de]=Diesen PC wie eine Konsole am Fernseher nutzen
Comment[fr]=Utilisez ce PC comme une console sur la télé
Comment[ru]=Используйте этот ПК как консоль на телевизоре
Keywords=console;tv;couch;gaming;games;steam;big picture;heroic;lutris;
Actions=Fullscreen;

[Desktop Action Fullscreen]
Name=Open in full screen
Name[pt_BR]=Abrir em tela cheia
Name[es]=Abrir en pantalla completa
Name[de]=Im Vollbild öffnen
Name[fr]=Ouvrir en plein écran
Name[ru]=Открыть в полноэкранном режиме
Exec=consolemode --fullscreen
EOF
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
