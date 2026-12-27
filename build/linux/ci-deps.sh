#!/usr/bin/env bash
# Packages for the GitHub-hosted Ubuntu runner. The app does not install packages.
set -euo pipefail
sudo apt-get -q update
sudo apt-get install -y --no-install-recommends build-essential cmake clang lld pkg-config \
  libasound2-dev libdbus-1-dev libudev-dev libx11-dev libx11-xcb-dev libxcb1-dev \
  libxcb-xkb-dev libxcb-randr0-dev libxkbcommon-dev libxkbcommon-x11-dev libxrandr-dev \
  libxi-dev libxfixes-dev libxcursor-dev libxext-dev libxinerama-dev libxss-dev libxtst-dev \
  libxrender-dev libxkbfile-dev libwayland-dev wayland-protocols libdecor-0-dev \
  libfontconfig1-dev libfreetype6-dev libssl-dev libegl1-mesa-dev libgl1-mesa-dev \
  libvulkan-dev mesa-vulkan-drivers vulkan-tools xvfb xauth x11-xserver-utils xdotool \
  dbus-x11 pulseaudio pulseaudio-utils desktop-file-utils fonts-dejavu-core imagemagick \
  python3-dbus python3-gi gir1.2-glib-2.0
rustc -Vv
df -h .
