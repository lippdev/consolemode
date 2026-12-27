#!/usr/bin/env bash
# GitHub Actions only. Run in a disposable Xvfb instance with -noreset so the
# server keeps the primary output between individual xrandr connections.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && $EUID != 0 && $# == 1 && $1 == /* && -x $1 ]]
[[ ${XDG_SESSION_TYPE:-} == x11 && ${DISPLAY:-} =~ ^:[0-9]+(\.0)?$ ]]
[[ -O ${XDG_RUNTIME_DIR:-} && -d ${XDG_RUNTIME_DIR:-} && -O ${HOME:-} ]]
unset WAYLAND_DISPLAY WAYLAND_SOCKET
umask 077

exec python3 -I -u - "$1" <<'PY'
import contextlib
import json
import os
from pathlib import Path
import re
import select
import shutil
import signal
import subprocess as sp
import sys
import tempfile
import time

binary = sys.argv[1]
xrandr = shutil.which("xrandr")
display = os.environ["DISPLAY"].split(".")[0]
server_pid = int(Path(f"/tmp/.X{display[1:]}-lock").read_text())
server = Path(f"/proc/{server_pid}")
argv = (server / "cmdline").read_bytes().decode().split("\0")
if (server.stat().st_uid != os.getuid() or Path(argv[0]).name != "Xvfb"
        or not {display, "-noreset", "1600x900x24"} <= set(argv)):
    raise RuntimeError("Expected the CI user's private 1600x900 Xvfb server")


def run(*args, code=0, fault=False):
    result = sp.run(args, env=fault_env if fault else env, text=True, capture_output=True, timeout=20)
    if result.returncode != code:
        raise RuntimeError(f"{args} exited {result.returncode}\n{result.stdout}\n{result.stderr}")
    return result.stdout.strip()


def primary():
    query = run(xrandr, "--query")
    lines = re.findall(r"^\S+ connected .*$", query, re.M)
    match = re.match(r"^screen connected (primary )?1600x900\+0\+0(?:\s|$)", lines[0]) if len(lines) == 1 else None
    if not match:
        raise RuntimeError(f"Unexpected virtual display layout:\n{query}")
    return bool(match[1])


def wait_for(probe, label, timeout=12):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if probe():
            return
        time.sleep(0.05)
    raise TimeoutError(label)


def event(proc, name):
    marker = f"CM_EVENT {name}"
    wait_for(lambda: proc.poll() is not None or marker in log.read_text(), marker)
    assert proc.poll() is None, f"session exited {proc.returncode} before {name}"


def pending():
    state = json.loads(journal.read_text())
    assert state["display"] and state["sink"] == sink, state
    return state


def clean():
    assert not primary(), "unexpected X11 primary"
    assert not journal.exists(), "recovery journal still present"
    assert run("pactl", "get-default-sink") == sink, "changed the default audio sink"


def finish(proc, code=0, timeout=15):
    assert proc.wait(timeout=timeout) == code, f"session exited {proc.returncode}"
    assert "CM_EVENT restoring" in log.read_text()


def crash(proc):
    proc.kill()
    assert proc.wait(timeout=5) == -signal.SIGKILL


@contextlib.contextmanager
def session(*, sleep=False, fault=False, audio=None):
    # touch would complete immediately, leaving durable evidence of an
    # erroneously launched game even if Console Mode itself failed later.
    target = ["/usr/bin/sleep", "60"] if sleep else ["/usr/bin/touch", str(launched)]
    output = ["--audio", audio] if audio else []
    args = [binary, "--display", "screen", "--exclusive", *output, "--run", *target]
    with log.open("w") as stream:
        proc = sp.Popen(args, env=fault_env if fault else env, stdout=stream, stderr=sp.STDOUT,
                        stdin=sp.DEVNULL, start_new_session=True)
    try:
        yield proc
        assert proc.poll() is not None, "session did not terminate"
        assert not launched.exists(), "an unconfirmed or concurrent command ran"
        if not sleep:
            assert "CM_EVENT running" not in log.read_text()
    except BaseException:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=12)
            except sp.TimeoutExpired:
                crash(proc)
        print("Console Mode log:", log.read_text(errors="replace"))
        print("RandR state:", run(xrandr, "--query", "--verbose"))
        if journal.exists():
            print("Recovery state:", journal.read_text(errors="replace"))
        raise


def confirm_and_stop():
    with session(sleep=True) as proc:
        event(proc, "confirm")
        assert primary()
        saved = pending()
        run(binary, "--recover", code=1)
        run(binary, "--run", "/usr/bin/touch", str(launched), code=1)
        assert primary() and pending() == saved
        run(binary, "--confirm")
        event(proc, "running")
        assert primary()
        run(binary, "--stop")
        finish(proc)
    clean()
    print("X11 promotion, concurrent recovery/launch exclusion, confirmation and stop passed")


def cancel_and_timeout():
    with session() as proc:
        event(proc, "confirm")
        assert primary()
        run(binary, "--stop")
        finish(proc)
    clean()
    with session() as proc:
        event(proc, "confirm")
        assert primary()
        started = time.monotonic()
        finish(proc, code=1, timeout=30)
        assert time.monotonic() - started > 12, "confirmation expired prematurely"
    clean()
    print("X11 cancellation and confirmation timeout prevented launch and restored the desktop")


def crash_recovery():
    with session() as proc:
        event(proc, "confirm")
        assert primary()
        pending()
        crash(proc)
        # No restart and no --recover. The independent guard must do the work.
        wait_for(lambda: not journal.exists(), "automatic recovery", 30)
    clean()
    print("X11 automatic recovery after SIGKILL passed")


def injected_failures():
    # Only these clients get a PATH shim. Normal queries and changes are
    # forwarded verbatim. All assertions use /usr/bin/xrandr independently.
    shim = tools / "xrandr"
    shim.write_text(f"#!{sys.executable}\n" + """
import os, subprocess, sys, time
from pathlib import Path
base = Path(__file__).parent
args = sys.argv[1:]
real = os.environ["CM_REAL_XRANDR"]
if "--query" in args and (base / "drift").exists():
    seen = base / "captured"
    if seen.exists():
        (base / "drift").unlink()
        subprocess.run([real, "--output", "screen", "--primary"], check=True)
    else:
        seen.touch()
if "--primary" in args and (base / "hold").exists():
    (base / "pid").write_text(str(os.getpid()))
    time.sleep(6)
    (base / "late").touch()
    sys.exit(97)
if "--noprimary" in args and (base / "offline").exists():
    sys.exit(98)
os.execv(real, [real, *args])
""")
    shim.chmod(0o700)

    # Another client moves the primary between capture and preflight. A stale
    # launch must fail without "restoring" over the other client's choice.
    (tools / "drift").touch()
    with session(fault=True) as proc:
        finish(proc, code=1)
        assert primary() and not journal.exists()
        assert "CM_EVENT confirm" not in log.read_text()
    run(xrandr, "--noprimary")
    clean()
    print("Stale X11 preflight preserved the external change and prevented launch")

    hold = tools / "hold"
    hold.touch()
    with session(fault=True) as proc:
        pid = tools / "pid"
        wait_for(lambda: pid.exists() and pid.read_text().isdigit(), "blocked RandR helper")
        pending()
        assert not primary()
        # A pidfd tracks this exact helper, including after reparenting or PID reuse.
        fd = os.pidfd_open(int(pid.read_text()))
        try:
            crash(proc)
            assert select.select([fd], [], [], 3)[0], "RandR helper outlived its parent"
        finally:
            os.close(fd)
        wait_for(lambda: not journal.exists(), "automatic recovery during RandR command", 30)
        assert not (tools / "late").exists(), "delayed command reached its mutation"
    hold.unlink()
    clean()
    print("SIGKILL during a pending X11 mutation canceled the helper and cleared the journal")

    offline = tools / "offline"
    with session(fault=True) as proc:
        event(proc, "confirm")
        saved = pending()
        offline.touch()
        run(binary, "--stop")
        finish(proc, code=1)
        assert primary() and pending() == saved
    run(binary, "--recover", code=1, fault=True)
    run(binary, "--run", "/usr/bin/touch", str(launched), code=1, fault=True)
    assert primary() and pending() == saved and not launched.exists()
    offline.unlink()
    run(binary, "--recover")
    run(binary, "--recover")
    clean()
    print("X11 failed restoration retained both devices, blocked launch and recovered on retry")


def drift_during_audio():
    # Simulate an HDMI negotiation moving the primary after confirmation but
    # before launch. All device calls other than the timing hook remain real.
    # Load two explicit null sinks because PulseAudio's module-always-sink
    # unloads auto_null as soon as any real sink exists.
    desk = f"cm_displays_desk_{os.getpid()}"
    name = f"cm_displays_{os.getpid()}"
    desk_module = run("pactl", "load-module", "module-null-sink", f"sink_name={desk}")
    module = run("pactl", "load-module", "module-null-sink", f"sink_name={name}")
    shim = tools / "pactl"
    try:
        run("pactl", "set-default-sink", desk)
        fault_env.update(CM_REAL_PACTL=shutil.which("pactl"), CM_TEST_SINK=name)
        shim.write_text(f"#!{sys.executable}\n" + """
import os, subprocess, sys
args = sys.argv[1:]
if args == ["set-default-sink", os.environ["CM_TEST_SINK"]]:
    subprocess.run([os.environ["CM_REAL_XRANDR"], "--noprimary"], check=True)
real = os.environ["CM_REAL_PACTL"]
os.execv(real, [real, *args])
""")
        shim.chmod(0o700)
        with session(fault=True, audio=name) as proc:
            event(proc, "confirm")
            assert primary()
            run(binary, "--confirm")
            finish(proc, code=1)
            # An unrelated failure also exits 1. Require the layout recheck.
            assert "Console Mode (Display)" in log.read_text(), "did not fail on display drift"
        assert not primary(), "unexpected X11 primary"
        assert not journal.exists(), "recovery journal still present"
        assert run("pactl", "get-default-sink") == desk, "did not restore desktop audio sink"
        print("Display drift during HDMI audio negotiation blocked the game and restored sound")
    finally:
        shim.unlink(missing_ok=True)
        run("pactl", "unload-module", module)
        run("pactl", "unload-module", desk_module)
        wait_for(lambda: run("pactl", "get-default-sink") == sink, "original sink", 5)


def untouched_layout():
    run(xrandr, "--output", "screen", "--primary")
    with session() as proc:
        event(proc, "confirm")
        assert primary() and not journal.exists(), "unchanged layout should not be journaled"
        run(xrandr, "--noprimary")
        run(binary, "--stop")
        finish(proc)
    clean()
    print("No-op session preserved the user's subsequent display change")


with tempfile.TemporaryDirectory(prefix="cm-x11-") as root:
    base = Path(root)
    tools = base / "helpers"
    tools.mkdir()
    env = dict(os.environ, LC_ALL="C", XDG_STATE_HOME=str(base / "state"))
    fault_env = dict(env, CM_REAL_XRANDR=xrandr, PATH=f"{tools}:{env['PATH']}")
    journal = base / "state/consolemode/session.json"
    launched = base / "should-not-run"
    log = base / "session.log"
    sink = run("pactl", "get-default-sink")
    original = primary()
    print(run(xrandr, "--query", "--verbose"))
    try:
        run(xrandr, "--noprimary")
        clean()
        inventory = json.loads(run(binary, "--list"))
        assert inventory["backend"] == "xrandr", inventory
        assert [screen["id"] for screen in inventory["screens"]] == ["screen"], inventory
        assert inventory["screens"][0]["label"].strip()
        confirm_and_stop()
        cancel_and_timeout()
        crash_recovery()
        injected_failures()
        drift_during_audio()
        untouched_layout()
    finally:
        if original:
            run(xrandr, "--output", "screen", "--primary")
        else:
            run(xrandr, "--noprimary")
PY
