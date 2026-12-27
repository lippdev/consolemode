#!/usr/bin/env bash
# No systemd, elevated capabilities or hardware access are needed in the CI image.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv && $EUID != 0 && $(id -un) == consolemode ]]
[[ -n ${DBUS_SESSION_BUS_ADDRESS:-} && -d ${XDG_RUNTIME_DIR:-} && -O ${XDG_RUNTIME_DIR:-} ]]
export LIBGL_ALWAYS_SOFTWARE=1 XDG_SESSION_TYPE=wayland
export XDG_CONFIG_HOME="$HOME/.config" XDG_STATE_HOME="$HOME/.local/state"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_STATE_HOME"
logs=$(mktemp -d)
pids=()
finish() {
    local status=$?
    if ((status != 0)); then tail -n 60 "$logs"/*.log || true; fi
    for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
    wait || true
}
trap finish EXIT
for service in pipewire wireplumber pipewire-pulse; do
    "$service" > "$logs/$service.log" 2>&1 &
    pids+=("$!")
    if [[ $service == pipewire ]]; then
        for _ in {1..80}; do [[ -S $XDG_RUNTIME_DIR/pipewire-0 ]] && break; sleep 0.1; done
        test -S "$XDG_RUNTIME_DIR/pipewire-0"
    fi
done
# Run both checks and retain diagnostics even if one fails.
failed=0
bash /scripts/ci-pipewire.sh /usr/bin/consolemode || failed=1
bash /scripts/ci-wayland.sh || failed=1
exit "$failed"
