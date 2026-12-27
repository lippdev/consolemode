#!/usr/bin/env bash
# Only run in the disposable CachyOS CI container.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv ]]
# Docker cannot create nested network namespaces for pacman's package hooks.
# Use a temporary config only in this container. Package signatures stay required.
sed '/^\[options\]/a DisableSandboxNetwork' /etc/pacman.conf > /tmp/ci-pacman.conf
pacman --config /tmp/ci-pacman.conf -Syu --noconfirm --needed kwin libkscreen pipewire pipewire-pulse wireplumber libpulse \
    dbus vulkan-swrast vulkan-tools mesa libxkbcommon-x11 xorg-xrandr xorg-server-xvfb \
    xorg-xauth ttf-dejavu xdotool desktop-file-utils python
pacman -Q cachyos-keyring libkscreen kwin pipewire-pulse wireplumber
# KWin carries CAP_SYS_NICE on Arch, outside Docker's capability bounding set.
# Drop it in this disposable image instead of granting the container privileges.
if [[ -n $(getcap /usr/bin/kwin_wayland) ]]; then setcap -r /usr/bin/kwin_wayland; fi
useradd -m -s /bin/bash consolemode
runtime=/run/user/$(id -u consolemode)
install -d -o consolemode -g consolemode -m 0700 "$runtime"
cd /home/consolemode
runuser -u consolemode -- env GITHUB_ACTIONS=true XDG_RUNTIME_DIR="$runtime" \
    dbus-run-session -- bash /scripts/ci-wayland.sh
