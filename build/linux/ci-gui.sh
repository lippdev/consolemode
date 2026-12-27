#!/usr/bin/env bash
# Run under the dedicated Xvfb + PulseAudio session in GitHub Actions.
# No window manager or accessibility service is required.
set -euo pipefail
if [[ ${GITHUB_ACTIONS:-} != true || $EUID == 0 || $# != 1 || $1 != /* || ! -x $1 ||
      ${CM_SCREENSHOTS:-} != /* || ${XDG_RUNTIME_DIR:-} != /* || ${XDG_SESSION_TYPE:-} != x11 ]]; then
  echo 'Use an isolated, unprivileged X11 runner with absolute binary and screenshot paths.' >&2
  exit 2
fi

exec python3 -I -u - "$1" <<'PY'
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

binary = sys.argv[1]
screenshots = Path(os.environ["CM_SCREENSHOTS"])
screenshots.mkdir(parents=True, exist_ok=True)
socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "consolemode/session.sock"
assert not socket.exists(), "an existing session must not be disturbed"
desktop, tv = (f"cm_gui_{name}_{os.getpid()}" for name in ("desktop", "tv"))
proc = window = portal = None


def run(*args, env=None, check=True):
    child = subprocess.run(args, env=env, text=True, capture_output=True, timeout=12)
    if check and child.returncode:
        raise RuntimeError(f"{args}: exit {child.returncode}\n{child.stdout}\n{child.stderr}")
    return child.stdout.strip()


def wait_for(check, label, seconds=20):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if proc is not None and proc.poll() is not None:
            raise RuntimeError(f"GUI exited with {proc.returncode} while waiting for {label}")
        result = check()
        if result:
            return result
        time.sleep(0.12)
    raise TimeoutError(label)


def find_window():
    ids = run("xdotool", "search", "--onlyvisible", "--all", "--pid", str(proc.pid),
              "--name", "^Console Mode$", check=False)
    return ids.splitlines()[0] if ids else None


def key(*keys):
    # _NET_ACTIVE_WINDOW isn't available without a WM. Focus the actual X11
    # window and send XTEST events, rather than targeting it with XSendEvent.
    run("xdotool", "windowfocus", "--sync", window)
    assert run("xdotool", "getwindowfocus", "-f") == window, "Console Mode lost X11 focus"
    run("xdotool", "key", "--delay", "90", *keys)


def capture():
    run("import", "-silent", "-window", window, "-depth", "8", f"PNG24:{frame}")
    # Do not downsample fine text and two-pixel focus rings. The screenshot
    # uses the app's actual X11 client size, independent of Xvfb's root size.
    width, height = map(int, run("identify", "-format", "%w %h", str(frame)).split())
    rgb = subprocess.check_output(["convert", str(frame), "-depth", "8", "RGB:-"], timeout=10)
    assert len(rgb) == width * height * 3, "unexpected screenshot format"
    return width, height, rgb


def rendered(page, filename=None):
    # The header, carousel and settings panel occupy different parts of the
    # 16:9 window. Require light foreground pixels there, not just a gradient
    # or the "loading" screen. Wait for two matching frames after a transition.
    previous = None

    def ready():
        nonlocal previous
        width, height, rgb = capture()

        def bright(x0, y0, x1, y1):
            left, right = x0 * width // 320, x1 * width // 320
            top, bottom = y0 * height // 180, y1 * height // 180
            return sum(min(rgb[i:i+3]) > 145 for y in range(top, bottom)
                       for i in range((width*y+left)*3, (width*y+right)*3, 3))

        header = bright(15, 9, 105, 24) > 40
        tiles = bright(12, 28, 84, 68) > 150
        # The Home fixture leaves the top right empty even after adding a card. The first
        # two device controls fill it in Settings, next to the explanatory text.
        options = bright(170, 35, 307, 73) > 120
        expected = header and (tiles and not options if page == "home" else options)
        stable = expected and rgb == previous
        previous = rgb if expected else None
        return stable

    wait_for(ready, f"stable GPUI {page} pixels")
    width, height = map(int, run("identify", "-format", "%w %h", str(frame)).split())
    assert width >= 640 and height >= 360, (width, height)
    if filename:
        shutil.copyfile(frame, screenshots / filename)
    print(f"Rendered {page} at {width}x{height}")


with tempfile.TemporaryDirectory(prefix="cm-gui-") as directory:
    root = Path(directory)
    frame, log, trace = (root / name for name in ("frame.png", "console.log", "steam.args"))
    settings = root / "config/consolemode/settings.json"
    journal = root / "state/consolemode/session.json"
    # Steam and the XDG file chooser are fixtures. GPUI, X11, D-Bus, session
    # control, recovery journals, settings and audio switching are real.
    custom = root / "Couch App.AppImage"
    custom.write_text('#!/bin/sh\nprintf "%s" launched > "$CM_CUSTOM_TRACE"\n')
    custom.chmod(0o700)
    custom_trace = root / "app-launched"
    registry = root / "config/consolemode/applications.json"
    steam = root / "steam"
    steam.write_text('#!/bin/sh\nprintf "%s\\n" "$@" >> "$CM_GUI_TRACE"\n')
    steam.chmod(0o700)
    env = dict(os.environ, PATH=directory + os.pathsep + os.environ["PATH"],
               XDG_CONFIG_HOME=str(root / "config"), XDG_STATE_HOME=str(root / "state"),
               CM_GUI_TRACE=str(trace), CM_CUSTOM_TRACE=str(custom_trace))
    env.pop("WAYLAND_DISPLAY", None)
    cookie = Path(os.getenv("XDG_CONFIG_HOME", Path.home() / ".config")) / "pulse/cookie"
    if cookie.is_file():
        env.setdefault("PULSE_COOKIE", str(cookie))
    original = run("pactl", "get-default-sink")
    modules = []
    try:
        ready = root / "portal-ready"
        portal = subprocess.Popen(["/usr/bin/python3", "-I", "build/linux/ci-portal.py", custom, ready])
        wait_for(ready.is_file, "private test portal")
        for sink in (desktop, tv):
            modules.append(run("pactl", "load-module", "module-null-sink", f"sink_name={sink}"))
        run("pactl", "set-default-sink", desktop)
        wait_for(lambda: run("pactl", "get-default-sink") == desktop, "initial desktop audio")
        listing = json.loads(run(binary, "--list", env=env))
        assert listing["cards"][0]["name"] == "Steam Big Picture", listing["cards"]
        sinks = [s["id"] for s in listing["sinks"]]
        moves = sinks.index(tv) + 1  # The first choice is "leave unchanged".
        with log.open("wb") as output:
            proc = subprocess.Popen([binary, "--quit-after", "180"], stdin=subprocess.DEVNULL,
                                    stdout=output, stderr=output, env=env)
        wait_for(lambda: all(s in log.read_bytes() for s in
                 (b"Linux: first render", b"Linux: library ready")), "GPUI and inventory", 45)
        window = wait_for(find_window, "mapped Console Mode window")
        run("xdotool", "windowfocus", "--sync", window)
        rendered("home", "01-welcome.png")
        key(*(["Right"] * (len(listing["cards"]) + 1)), "Return")
        wait_for(lambda: registry.is_file() and log.read_bytes().count(b"Linux: library ready") >= 2,
                 "app registration through the XDG portal")
        assert json.loads(registry.read_text())["paths"] == [str(custom)]
        assert not custom_trace.exists(), "the picker should never execute the selected program"
        rendered("home", "03-custom.png")
        key("Return")
        wait_for(lambda: custom_trace.is_file() and custom_trace.read_text() == "launched"
                 and not socket.exists(), "direct app launch and automatic restoration")
        rendered("home")
        key("Delete", "Escape")
        assert json.loads(registry.read_text())["paths"] == [str(custom)] and custom.exists()
        key("Delete", "Return")
        wait_for(lambda: log.read_bytes().count(b"Linux: library ready") >= 3, "confirmed removal")
        assert json.loads(registry.read_text())["paths"] == [] and custom.is_file()
        rendered("home")
        print("GPUI + XDG picker fixture, explicit launch, cancel and safe removal passed")
        key("Return")
        rendered("settings", "02-session.png")
        # Right on Picture without an exclusive display must not select a mode.
        key("Down", "Down", "Right", "Down", *(["Right"] * moves), "Down", "Down", "Return")
        wait_for(settings.is_file, "settings saved by GPUI")
        saved = json.loads(settings.read_text())
        assert saved == {"display": "", "exclusive": False, "mode": "", "sink": tv}, saved
        assert run("pactl", "get-default-sink") == desktop, "saving changed desktop audio"
        rendered("home")
        key("Right", "Return")
        wait_for(lambda: socket.is_socket() and trace.exists() and trace.read_bytes().endswith(b"\n"),
                 "Big Picture URI and session control socket")
        assert trace.read_text().splitlines() == ["steam://open/bigpicture"]
        assert run("pactl", "get-default-sink") == tv, "GUI didn't apply the saved profile"
        assert json.loads(journal.read_text())["sink"] == desktop, "desktop audio wasn't journaled"
        run(binary, "--stop", env=env)
        wait_for(lambda: not socket.exists() and not journal.exists()
                 and run("pactl", "get-default-sink") == desktop, "desktop restoration")
        rendered("home")
        key("ctrl+q")
        assert proc.wait(timeout=15) == 0, "GUI did not shut down cleanly"
        print("GPUI keyboard navigation, persisted audio, simulated Steam, stop and restoration passed")
    except BaseException:
        if log.exists():
            print(log.read_text(errors="replace")[-8000:], file=sys.stderr)
        if frame.is_file():
            shutil.copyfile(frame, screenshots / "last-frame.png")
        raise
    finally:
        if portal is not None and portal.poll() is None:
            portal.terminate()
            portal.wait(timeout=5)
        if proc is not None and proc.poll() is None:
            if socket.is_socket():
                run(binary, "--stop", env=env, check=False)
                deadline = time.monotonic() + 8
                while socket.exists() and time.monotonic() < deadline:
                    time.sleep(0.1)
            proc.terminate()
            try:
                proc.wait(timeout=8)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)
        for module in reversed(modules):
            run("pactl", "unload-module", module, check=False)
        if original:
            run("pactl", "set-default-sink", original, check=False)
PY
