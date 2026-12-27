#!/usr/bin/env bash
# Only run in the disposable CachyOS CI container.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv ]]
# Docker cannot create nested network namespaces for pacman's package hooks.
# Use a temporary config only in this container. Package signatures stay required.
sed '/^\[options\]/a DisableSandboxNetwork' /etc/pacman.conf > /tmp/ci-pacman.conf
pacman --config /tmp/ci-pacman.conf -Syu --noconfirm --needed kwin libkscreen pipewire pipewire-pulse wireplumber libpulse \
    dbus vulkan-swrast vulkan-tools mesa libxkbcommon-x11 xorg-xrandr xorg-server-xvfb \
    xorg-xauth ttf-dejavu xdotool desktop-file-utils python base-devel
pacman -Q cachyos-keyring libkscreen kwin pipewire-pulse wireplumber
# KWin carries CAP_SYS_NICE on Arch, outside Docker's capability bounding set.
# Drop it in this disposable image instead of granting the container privileges.
if [[ -n $(getcap /usr/bin/kwin_wayland) ]]; then setcap -r /usr/bin/kwin_wayland; fi
useradd -m -s /bin/bash consolemode
cd /package
sha256sum -c SHA256SUMS
version=$(cat VERSION)
digest=$(sha256sum consolemode-linux-x86_64.tar.gz | cut -d' ' -f1)
[[ $version =~ ^[0-9][a-zA-Z0-9.]+$ ]]
cd /home/consolemode
install -m644 -o consolemode -g consolemode /scripts/PKGBUILD /package/consolemode-linux-x86_64.tar.gz .
runuser -u consolemode -- env CM_VERSION="$version" CM_SHA256="$digest" makepkg --noconfirm
pkg="consolemode-preview-$version-1-x86_64.pkg.tar.zst"
test -f "$pkg"
pacman --config /tmp/ci-pacman.conf -U --noconfirm "$pkg"
pacman -Qkk consolemode-preview
test -x /usr/bin/consolemode
ldd /usr/bin/consolemode | tee /tmp/consolemode-libraries.txt
if grep -Fq 'not found' /tmp/consolemode-libraries.txt; then exit 1; fi
runuser -u consolemode -- /usr/bin/consolemode --version
desktop-file-validate /usr/share/applications/io.github.lippdev.ConsoleMode.desktop
runtime=/run/user/$(id -u consolemode)
install -d -o consolemode -g consolemode -m 0700 "$runtime"
runuser -u consolemode -- env GITHUB_ACTIONS=true XDG_RUNTIME_DIR="$runtime" \
    dbus-run-session -- bash /scripts/ci-cachyos.sh
printf '%s\n' '{"unknownFutureSetting":42}' > /tmp/preserved-profile.json
install -d -o consolemode -g consolemode .config/consolemode
install -m600 -o consolemode -g consolemode /tmp/preserved-profile.json .config/consolemode/settings.json
pacman --config /tmp/ci-pacman.conf -U --noconfirm "$pkg"
cmp /tmp/preserved-profile.json .config/consolemode/settings.json
pacman --config /tmp/ci-pacman.conf -R --noconfirm consolemode-preview
test ! -e /usr/bin/consolemode
test ! -e /usr/share/applications/io.github.lippdev.ConsoleMode.desktop
cmp /tmp/preserved-profile.json .config/consolemode/settings.json
install -m644 "$pkg" /out/
(cd /out && sha256sum "$pkg" > SHA256SUMS && sha256sum -c SHA256SUMS)
