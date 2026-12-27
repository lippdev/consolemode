#!/usr/bin/env bash
# Use only the private audio server in the CachyOS Actions container.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv && $EUID != 0 && $(id -un) == consolemode ]]
[[ -n ${DBUS_SESSION_BUS_ADDRESS:-} && -d ${XDG_RUNTIME_DIR:-} && -O ${XDG_RUNTIME_DIR:-} ]]
[[ $# == 1 && $1 == /* && -x $1 ]]
umask 077
exec python -I -u - "$1" <<'PY'
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile
import time

app = sys.argv[1]
desktop, tv = (f"cm_{role}_{os.getpid()}" for role in ("desktop", "tv"))


def run(*args, check=True, env=None):
    return sp.run(args, text=True, stdout=sp.PIPE, check=check, env=env, timeout=8).stdout.strip()


def wait_for(check, description):
    end = time.monotonic() + 15
    while time.monotonic() < end:
        try:
            if check():
                return
        except sp.CalledProcessError:
            pass  # The server or the new nodes may still be starting.
        time.sleep(0.2)
    raise TimeoutError(description)


def selected(sink):
    # Observe the real server through both clients, outside the app's restricted PATH.
    return (run("pactl", "get-default-sink") == sink and
            f'node.name = "{sink}"' in run("wpctl", "inspect", "@DEFAULT_AUDIO_SINK@"))


def exercise(commands):
    with tempfile.TemporaryDirectory(prefix="cm-pw-") as directory:
        root = Path(directory)
        for command in commands:
            (root / command).symlink_to(shutil.which(command))
        env = dict(os.environ, PATH=directory, XDG_STATE_HOME=str(root / "state"),
                   XDG_CONFIG_HOME=str(root / "config"))
        log = root / "session.log"
        with log.open("wb") as stderr:
            proc = sp.Popen([app, "--audio", tv, "--run", "/usr/bin/sleep", "60"],
                            env=env, stdin=sp.DEVNULL, stderr=stderr)
        try:
            wait_for(lambda: proc.poll() is not None or b"CM_EVENT running" in log.read_bytes(), "launch")
            assert proc.poll() is None, f"unexpected exit {proc.returncode}"
            wait_for(lambda: selected(tv), "TV was not selected")
            run(app, "--stop", env=env)
            assert proc.wait(timeout=20) == 0 and b"CM_EVENT restoring" in log.read_bytes()
            wait_for(lambda: selected(desktop), "desktop was not restored")
            print(f"PipeWire audio round trip passed via {commands}")
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=15)
                except sp.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=5)
            print(log.read_text(errors="replace"))


wait_for(lambda: "PipeWire" in run("pactl", "info") and run("wpctl", "status"), "audio services")
original = run("pactl", "get-default-sink", check=False)
modules = []
try:
    for sink in (desktop, tv):
        modules.append(run("pactl", "load-module", "module-null-sink", f"sink_name={sink}", "channels=2"))
    wait_for(lambda: tv in run("pactl", "list", "short", "sinks"), "virtual sinks")
    run("pactl", "set-default-sink", desktop)
    wait_for(lambda: selected(desktop), "initial default")
    exercise(["pactl"])
    exercise(["pw-dump", "wpctl"])
finally:
    for module in reversed(modules):
        run("pactl", "unload-module", module, check=False)
    if original and not original.startswith("@"):
        run("pactl", "set-default-sink", original, check=False)
PY
