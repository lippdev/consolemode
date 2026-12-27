#!/usr/bin/env bash
# Run via dbus-run-session and xvfb-run. Never take over an existing desktop.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted && $EUID != 0 ]]
[[ $# == 1 && $1 == /* && -x $1 && -n ${DISPLAY:-} && -n ${DBUS_SESSION_BUS_ADDRESS:-} ]]
[[ $DISPLAY =~ ^:[0-9]+$ && $(xrandr --listmonitors) == *screen* ]]
export HOME="$(mktemp -d)" XDG_RUNTIME_DIR="$(mktemp -d)" XDG_SESSION_TYPE=x11
export XDG_CONFIG_HOME="$HOME/.config" XDG_STATE_HOME="$HOME/.local/state" XDG_DATA_HOME="$HOME/.local/share"
export CM_SCREENSHOTS="$PWD/ci-screenshots" LIBGL_ALWAYS_SOFTWARE=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET XDG_CURRENT_DESKTOP PULSE_SERVER
mkdir -p "$XDG_CONFIG_HOME" "$XDG_STATE_HOME" "$XDG_DATA_HOME" "$CM_SCREENSHOTS"
pulseaudio --start --exit-idle-time=-1
trap 'pulseaudio -k || true' EXIT
pactl info
vulkaninfo --summary
failed=0
for scenario in launchers displays gui; do
    echo "::group::X11 $scenario"
    # The UI's FileChooser fixture must never replace a running desktop portal.
    timeout --kill-after=15s 200s dbus-run-session -- bash "build/linux/ci-$scenario.sh" "$1" || failed=1
    echo "::endgroup::"
done
exit "$failed"
