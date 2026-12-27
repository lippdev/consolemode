#!/usr/bin/env bash
# Run only via runuser + dbus-run-session inside the disposable CachyOS job.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && -f /.dockerenv && $EUID != 0 && $(id -un) == consolemode ]]
[[ -n ${DBUS_SESSION_BUS_ADDRESS:-} && -d ${XDG_RUNTIME_DIR:-} && -O ${XDG_RUNTIME_DIR:-} ]]
umask 077
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET QT_QPA_PLATFORM KSCREEN_BACKEND
export XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland KDE_SESSION_VERSION=6
export LIBGL_ALWAYS_SOFTWARE=1 QT_QUICK_BACKEND=software

# Keep the job's private runtime dir for PipeWire. Give the compositor and client
# a new home, Wayland socket, config, cache and session journal on every run.
exec python -I -u - <<'PY'
import json
import os
from pathlib import Path
import signal
import subprocess as sp
import tempfile
import time

app = "/usr/bin/consolemode"


def run(*args, timeout=12):
    result = sp.run(args, capture_output=True, text=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f"{args} exited {result.returncode}\n{result.stdout}\n{result.stderr}")
    return result


def wait_for(description, probe, child, timeout):
    deadline = time.monotonic() + timeout
    last = None
    while time.monotonic() < deadline:
        if child.poll() is not None:
            raise RuntimeError(f"Process {child.args} exited {child.returncode} before {description}")
        try:
            last = probe()
            if last:
                return last
        except (RuntimeError, ValueError, KeyError, sp.TimeoutExpired) as error:
            last = str(error)
        time.sleep(0.15)
    raise TimeoutError(f"Waiting for {description}, last result {last!r}")


def topology():
    # Mode IDs can change. Compare the actual timings, scale, orientation,
    # priority and position independently of Console Mode's own display APIs.
    outputs = json.loads(run("kscreen-doctor", "-j", timeout=4).stdout)["outputs"]
    active = {}
    for out in outputs:
        if not out["connected"] or not out.get("enabled", True):
            continue
        modes = {str(mode["id"]): mode for mode in out["modes"]}
        mode = modes[str(out["currentModeId"])]
        active[out["name"]] = dict(
            priority=out["priority"], x=out["pos"]["x"], y=out["pos"]["y"],
            size=mode["size"], millihz=round(mode["refreshRate"] * 1000),
            scale=out["scale"], rotation=out["rotation"],
        )
    # Fresh KWin layouts can rank outputs from 0. The doctor writes ranks from
    # 1. Check the same primary and ordering across both representations.
    if sorted(out["priority"] for out in active.values()) == list(range(len(active))):
        for out in active.values():
            out["priority"] += 1
    return active


def initial_layout():
    active = topology()
    if sorted(out["priority"] for out in active.values()) != [1, 2]:
        raise RuntimeError(f"Unexpected initial KWin outputs: {active}")
    return active


def check_layout(expected, timeout=8):
    def probe():
        actual = topology()
        if actual != expected:
            raise RuntimeError(f"Expected {expected}, saw {actual}")
        return actual

    print("KScreen:", wait_for("KWin topology", probe, kwin, timeout))


def diagnostic():
    # The dependency probe runs before the packaged binary exists.
    run("kscreen-doctor", f"output.{primary}.disable",
        f"output.{target}.position.0,0", f"output.{target}.priority.1")
    check_layout(exclusive)
    args = [f"output.{primary}.enable"]
    for name in (primary, target):
        out = desktop[name]
        args += [f"output.{name}.position.{out['x']},{out['y']}",
                 f"output.{name}.priority.{out['priority']}"]
    run("kscreen-doctor", *args)
    check_layout(desktop)
    print("KWin virtual outputs and KScreen round trip passed (diagnostic only)")


def session(label, before, during, mode=None, *, keep=False, crash=None, audio=None):
    # crash names the last CM_EVENT seen before SIGKILL: "confirm" or "running".
    path = home / f"{label}.log"
    journal = home / "state/consolemode/session.json"
    args = [app, "--display", target]
    if not keep:
        args.append("--exclusive")
    if audio:
        previous, selected = audio
        args += ["--audio", selected]
    if mode:
        args += ["--mode", mode]
    with path.open("w") as log:
        client = sp.Popen([*args, "--run", "/usr/bin/sleep", "60"], stderr=log)

    def event(name):
        marker = f"CM_EVENT {name}"
        wait_for(marker, lambda: marker in path.read_text(errors="replace"), client, 20)
        print(marker)

    def kill():
        # Kill only this client. No restart or explicit recovery command may
        # help the independent watchdog.
        client.kill()
        if client.wait(timeout=5) != -signal.SIGKILL:
            raise RuntimeError("Client escaped SIGKILL")
        check_layout(before, timeout=30)

    try:
        event("confirm")
        check_layout(during)
        if audio:
            assert json.loads(journal.read_text())["sink"] == previous, "missing original audio route"
        if crash == "confirm":
            kill()
        else:
            run(app, "--confirm")
            event("running")
            check_layout(during)
            if audio:
                assert run("pactl", "get-default-sink").stdout.strip() == selected
        if crash == "running":
            # Both the display layout and the audio route have changed by now.
            assert journal.exists(), "nothing left for the watchdog to restore"
            kill()
        elif not crash:
            run(app, "--stop")
            if client.wait(timeout=20) != 0:
                raise RuntimeError(f"Session exited {client.returncode}")
            check_layout(before)
        wait_for("guard completion", lambda: not journal.exists(), kwin, 30)
        if audio:
            assert run("pactl", "get-default-sink").stdout.strip() == previous
        print(label, "passed")
    finally:
        if client.poll() is None:
            client.kill()
            client.wait(timeout=5)


def discard_stale_recovery():
    # A monitor which will never return leaves a journal only --discard can end.
    journal = home / "state/consolemode/session.json"
    head = dict(name="GONE-1", active=True, priority=1, x=0, y=0, rotation="Normal", scale=1.0,
                mode=dict(id="1", width=1280, height=720, millihz=60000))
    journal.write_text(json.dumps(
        dict(version=1, display=dict(backend="KScreen", heads=[head], framebuffer=None), sink=None)))
    result = sp.run([app, "--recover"], capture_output=True, text=True, timeout=30)
    assert result.returncode == 1 and "GONE-1" in result.stderr, result.stderr
    assert journal.exists(), "failed recovery dropped its journal"
    check_layout(desktop)
    run(app, "--recover", "--discard")
    assert not journal.exists(), "discarded journal still present"
    run(app, "--recover")
    check_layout(desktop)
    print("Discarding a stale recovery journal passed")


def check_app():
    screens = json.loads(run(app, "--list", timeout=30).stdout)["screens"]
    if sorted(screen["id"] for screen in screens) != sorted(desktop) or not all(
        screen["label"].strip() for screen in screens
    ):
        raise RuntimeError(f"Unexpected monitor list: {screens}")
    print("Console Mode:", screens)
    # KWin's virtual connectors expose one timing. Compare it to the display
    # server and exercise both explicit and automatic mode selection.
    keys = {}
    for screen in screens:
        output = desktop[screen["id"]]
        size = output["size"]
        hz = f"{output['millihz'] / 1000:.3f}".rstrip("0").rstrip(".")
        key = f"{size['width']}x{size['height']}@{hz}"
        matches = [item for item in screen["modes"] if item["id"] == key]
        if len(matches) != 1 or not matches[0]["label"].strip():
            raise RuntimeError(f"Missing or ambiguous display mode {key}: {screen}")
        keys[screen["id"]] = key
    ui = run(app, "--quit-after", "5", timeout=35)
    for marker in ("Linux: first render", "Linux: library ready"):
        if marker not in ui.stderr:
            raise RuntimeError(f"Missing {marker}\n{ui.stderr}")
        print(marker)
    original = run("pactl", "get-default-sink").stdout.strip()
    routes = ("cm_kwin_desk", "cm_kwin_tv")
    modules = []
    try:
        for name in routes:
            modules.append(run("pactl", "load-module", "module-null-sink", f"sink_name={name}").stdout.strip())
        wait_for("PipeWire TV output", lambda: routes[1] in run("pactl", "list", "short", "sinks").stdout, kwin, 10)
        run("pactl", "set-default-sink", routes[0])
        wait_for("desktop sound", lambda: run("pactl", "get-default-sink").stdout.strip() == routes[0], kwin, 10)
        session("exclusive-and-pipewire", desktop, exclusive, mode=keys[target], audio=routes)
        session("automatic-recovery-after-SIGKILL", desktop, exclusive, crash="confirm", audio=routes)
        session("recovery-after-SIGKILL-while-running", desktop, exclusive, mode=keys[target],
                crash="running", audio=routes)
        discard_stale_recovery()
        extended = {name: dict(out, priority=1 if name == target else 2) for name, out in desktop.items()}
        session("primary-while-keeping-both-displays", desktop, extended, keep=True)

        # The TV is connected but disabled when Console Mode starts.
        run("kscreen-doctor", f"output.{target}.disable", f"output.{primary}.priority.1")
        single = {primary: desktop[primary]}
        check_layout(single)
        session("inactive-TV-with-audio", single, exclusive, mode=keys[target], audio=routes)
    finally:
        for module in reversed(modules):
            run("pactl", "unload-module", module)
        if original and original != "@DEFAULT_SINK@" and original in run("pactl", "list", "short", "sinks").stdout:
            run("pactl", "set-default-sink", original)


with tempfile.TemporaryDirectory(prefix="cm-wayland-", dir="/tmp") as root:
    home = Path(root)
    os.environ["HOME"] = root
    for key in ("CONFIG", "DATA", "STATE", "CACHE"):
        directory = home / key.lower()
        directory.mkdir()
        os.environ[f"XDG_{key}_HOME"] = str(directory)
    socket = f"wayland-cm-{os.getpid()}"
    if (Path(os.environ["XDG_RUNTIME_DIR"]) / socket).exists():
        raise RuntimeError("A new Wayland socket is required")
    with (home / "kwin.log").open("w") as log:
        kwin = sp.Popen(["kwin_wayland", "--virtual", "--output-count", "2",
                         "--width", "1280", "--height", "720", "--socket", socket],
                        stdout=log, stderr=sp.STDOUT)
    try:
        os.environ.update(WAYLAND_DISPLAY=socket, QT_QPA_PLATFORM="wayland")
        desktop = wait_for("two active KWin virtual outputs", initial_layout, kwin, 35)
        print("Initial KScreen:", desktop)
        primary, target = sorted(desktop, key=lambda name: desktop[name]["priority"])
        exclusive = {target: dict(desktop[target], priority=1, x=0, y=0)}
        if Path(app).exists():
            check_app()
        else:
            diagnostic()
    except Exception:
        if kwin.poll() is None:
            try:
                print("KScreen probe:", run("kscreen-doctor", "-j", timeout=4).stdout[:8000])
            except (RuntimeError, sp.TimeoutExpired) as error:
                print("KScreen probe failed:", error)
        for path in sorted(home.glob("*.log")):
            print(path.name, path.read_text(errors="replace")[-8000:])
        raise
    finally:
        if kwin.poll() is None:
            kwin.terminate()
            try:
                kwin.wait(timeout=5)
            except sp.TimeoutExpired:
                kwin.kill()
                kwin.wait(timeout=5)
PY
