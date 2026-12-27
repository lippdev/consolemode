#!/usr/bin/env bash
# Only run in the disposable CachyOS CI container.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv ]]
pacman -Syu --noconfirm --needed kwin libkscreen pipewire pipewire-pulse wireplumber libpulse \
    dbus vulkan-swrast vulkan-tools mesa libxkbcommon-x11 xorg-xrandr xorg-server-xvfb \
    xorg-xauth ttf-dejavu xdotool desktop-file-utils python
pacman -Q cachyos-keyring libkscreen kwin pipewire-pulse wireplumber
kwin_wayland --help
