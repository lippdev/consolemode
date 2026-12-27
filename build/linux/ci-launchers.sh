#!/usr/bin/env bash
# Exercise the real CLI, session watchdog, Xvfb and disposable PulseAudio sinks.
# Steam, Flatpak, the game library and the launcher binaries are test fixtures.
set -euo pipefail
if [[ ${GITHUB_ACTIONS:-} != true || $EUID == 0 || $# != 1 || $1 != /* || ! -x $1 ]]; then
  echo 'Run only in GitHub Actions under an unprivileged user with an absolute binary path.' >&2
  exit 2
fi

exec python3 -I -u - "$1" <<'PY'
import contextlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

binary = sys.argv[1]
desktop, tv = (f"cm_{name}_{os.getpid()}" for name in ("desktop", "tv"))


def run(*args, check=True):
    result = subprocess.run(args, env=env, text=True, capture_output=True, timeout=20)
    if check and result.returncode:
        raise RuntimeError(f"{args} exited {result.returncode}\n{result.stdout}\n{result.stderr}")
    return result.stdout.strip()


def wait_for(check, label, seconds=15):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.1)
    raise TimeoutError(label)


def default_is(sink, seconds=10):
    wait_for(lambda: run("pactl", "get-default-sink") == sink, f"expected default sink {sink}", seconds)


@contextlib.contextmanager
def session(*args):
    trace.unlink(missing_ok=True)
    log = home / "console.log"
    with log.open("wb") as output:
        proc = subprocess.Popen([binary, *args], env=env, stdout=output, stderr=output,
                                stdin=subprocess.DEVNULL, start_new_session=True)
    try:
        wait_for(lambda: proc.poll() is not None or b"CM_EVENT running" in log.read_bytes(), "launch")
        assert proc.poll() is None, f"early exit {proc.returncode}"
        yield proc
        if proc.returncode != -9:
            assert proc.wait(timeout=20) == 0, f"session exit {proc.returncode}"
            assert b"CM_EVENT restoring" in log.read_bytes(), "missing restoration event"
    except BaseException:
        print(f"Failed session {args}\n{log.read_text(errors='replace')}")
        if proc.poll() is None:
            try:
                run(binary, "--stop", check=False)
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)
        raise


def fixture(name):
    # Restrict PATH to these fixtures and the real display/audio clients.
    path = tools / name
    path.write_text(f"#!{sys.executable}\n" + """
import json, os, sys, time
from pathlib import Path
if sys.argv[1:] == ['list', '--app', '--columns=application']:
    if 'CM_WAIT_FOR_DISCOVERY' in os.environ:
        signal = Path(os.environ['CM_WAIT_FOR_DISCOVERY'])
        signal.touch()
        for _ in range(100):
            if signal.with_suffix('.release').exists():
                break
            time.sleep(0.05)
    print('com.valvesoftware.Steam')
    print('com.heroicgameslauncher.hgl')
    print('net.lutris.Lutris')
else:
    with open(os.environ['CM_TRACE'], 'a') as stream:
        print(json.dumps([os.path.basename(sys.argv[0]), *sys.argv[1:]]), file=stream)
    if 'CM_HOLD_CLIENT' in os.environ:
        marker = Path(os.environ['CM_HOLD_CLIENT'])
        marker.write_text(f'{os.getpid()} {os.getpgrp()}')
        for _ in range(200):
            if marker.with_suffix('.release').exists():
                marker.with_suffix('.done').touch()
                break
            time.sleep(0.05)
""")
    path.chmod(0o755)


def expect_args(*expected):
    wait_for(lambda: trace.exists() and trace.read_bytes().endswith(b"\n"), "launcher invocation")
    calls = [json.loads(line) for line in trace.read_text().splitlines()]
    assert calls == [list(expected)], calls


def check_wireplumber():
    # No pactl on this PATH. Reuse the old desktop ID for an unrelated device
    # after launch. Restoration must use the new ID of the original sink.
    directory = home / "wireplumber"
    directory.mkdir()
    state = directory / "state.json"
    state.write_text(json.dumps(dict(default="wp_desktop", nodes={"32": "wp_desktop", "47": "wp_tv"}, calls=[])))
    dump = directory / "pw-dump"
    dump.write_text(f"#!{sys.executable}\n" + """
import json, sys
from pathlib import Path
command = Path(sys.argv[0])
state = command.parent / 'state.json'
data = json.loads(state.read_text())
if command.name == 'pw-dump' and len(sys.argv) == 1:
    graph = [{'type': 'PipeWire:Interface:Metadata', 'props': {'metadata.name': 'default'},
              'metadata': [{'subject': 0, 'key': 'default.audio.sink', 'value': {'name': data['default']}}]}]
    for number, name in data['nodes'].items():
        graph.append({'type': 'PipeWire:Interface:Node', 'id': int(number),
                      'info': {'props': {'media.class': 'Audio/Sink', 'node.name': name}}})
    print(json.dumps(graph))
elif command.name == 'wpctl' and len(sys.argv) == 3 and sys.argv[1] == 'set-default':
    data['default'] = data['nodes'][sys.argv[2]]
    data['calls'].append(sys.argv[2])
    state.write_text(json.dumps(data))
else:
    sys.exit(1)
""")
    dump.chmod(0o755)
    (directory / "wpctl").symlink_to(dump)
    env["PATH"] = str(directory)
    try:
        with session("--audio", "wp_tv", "--run", "/usr/bin/sleep", "60"):
            data = json.loads(state.read_text())
            assert data["default"] == "wp_tv", data
            data["nodes"].update({"32": "unrelated", "91": "wp_desktop"})
            state.write_text(json.dumps(data))
            run(binary, "--stop")
        data = json.loads(state.read_text())
        assert data["default"] == "wp_desktop" and data["calls"] == ["47", "91"], data
        print("Simulated WirePlumber fallback and node ID reassignment passed")
    finally:
        env["PATH"] = str(tools)


def cancel_flatpak_discovery():
    # Hold the real launcher's Flatpak probe until cancellation has been delivered.
    marker = home / "query"
    trace.unlink(missing_ok=True)
    with subprocess.Popen([binary, "--start"], env=dict(env, CM_WAIT_FOR_DISCOVERY=str(marker)),
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) as proc:
        try:
            wait_for(marker.exists, "Flatpak discovery", 5)
            run(binary, "--stop")
            marker.with_suffix(".release").touch()
            result, _ = proc.communicate(timeout=10)
            assert proc.returncode == 0 and "CM_EVENT running" not in result, result
            assert not trace.exists(), "canceled session still dispatched Steam"
        finally:
            if proc.poll() is None:
                proc.kill()
    print("Cancellation while discovering Flatpak prevented the Steam URI")


@contextlib.contextmanager
def held_client(name):
    # The fixture stays alive until released, which happens after the session has
    # exited. A SIGTERM from Console Mode would prevent its final acknowledgement.
    marker = home / f"{name}-client"
    env["CM_HOLD_CLIENT"] = str(marker)
    try:
        yield marker
    finally:
        del env["CM_HOLD_CLIENT"]
        marker.with_suffix(".release").touch()
    wait_for(lambda: marker.with_suffix(".done").exists(), f"session blocked on or killed {name}", 3)


def check_shared_clients():
    heroic = [str(tools / "heroic")]
    lutris = [str(tools / "flatpak"), "run", "net.lutris.Lutris"]
    for command in (heroic, lutris):
        name = Path(command[0]).name
        # An immediate exit 0 is what a handoff to a running instance looks like.
        with session("--audio", tv, "--run", *command) as proc:
            expect_args(name, *command[1:])
            time.sleep(1)
            assert proc.poll() is None, f"{name} handoff ended the session"
            default_is(tv)
            run(binary, "--stop")
        default_is(desktop)
        with held_client(name) as marker:
            with session("--run", *command):
                expect_args(name, *command[1:])
                wait_for(lambda: marker.exists() and marker.stat().st_size, f"{name} client")
                run(binary, "--stop")
    print("Heroic and Lutris handoffs kept the session, and stopping left the client running")


def check_steam(flavor, root, prefix):
    library = home / f"{flavor} library with spaces"
    (library / "steamapps").mkdir(parents=True)
    apps = root / "steamapps"
    apps.mkdir(parents=True)
    (apps / "libraryfolders.vdf").write_text(f'"path"\t"{library}"\n')
    game = f"{flavor} game"
    for path, appid, name in [(library / "steamapps", 42, game), (apps, 900, "Proton 9.0")]:
        (path / f"appmanifest_{appid}.acf").write_text(
            f'"AppState"\n{{\n"appid" "{appid}"\n"name" "{name}"\n'
            '"StateFlags" "4"\n"LastPlayed" "1767225600"\n}\n')
    log = root / "logs/gameprocess_log.txt"
    log.parent.mkdir()
    log.write_text("[old] AppID 42 adding PID 11\n[old] Remove 42 from running list\n")

    listing = json.loads(run(binary, "--list"))
    names = [card["name"] for card in listing["cards"]]
    games = [(c["app_id"], c["name"]) for c in listing["cards"] if c["app_id"] is not None]
    assert games == [(42, game)] and "Proton 9.0" not in names, listing["cards"]
    assert names.count("Heroic Games Launcher") == 1 and names.count("Lutris") == 1, names
    assert not trace.exists(), "discovery invoked a launcher"
    if flavor == "Native":
        # Simulate a long-lived client. It must still be able to acknowledge
        # our release after the Console Mode session has completely exited.
        with held_client("steam") as marker:
            with session("--start") as proc:
                expect_args(*prefix, "steam://open/bigpicture")
                wait_for(lambda: marker.exists() and marker.stat().st_size, "Steam client")
                pid, group = map(int, marker.read_text().split())
                assert pid == group and group != proc.pid, "Steam shared the terminal process group"
                run(binary, "--stop")
    else:
        with session("--start"):
            expect_args(*prefix, "steam://open/bigpicture")
            run(binary, "--stop")
    with session("--game", "42") as proc:
        expect_args(*prefix, "steam://rungameid/42")
        with log.open("a") as stream:
            stream.write("[now] AppID 42 adding PID 22 as a tracked process\n")
            stream.write("[now] Remove 420 from running list\n")
            stream.flush()
            time.sleep(1)
            assert proc.poll() is None, "another game's log ended our session"
            stream.write("[now] Remove 42 from running list\n")
        # No --stop here. The game log alone must trigger restoration.
    if flavor == "Native":
        log.unlink()  # no gameprocess log until first startup
    with session("--game", "42"):
        expect_args(*prefix, "steam://rungameid/42")
        if flavor == "Flatpak":
            log.rename(log.with_suffix(".old"))
        log.write_text("[new] AppID 42 adding PID 88\n[new] Remove 42 from running list\n")
    print(f"{flavor} discovery, URI handoff and automatic game end with a new or rotated log passed")


with tempfile.TemporaryDirectory(prefix="cm-launchers-") as directory:
    home = Path(directory)
    tools = home / "test bin"
    tools.mkdir()
    for name in ("pactl", "xrandr"):
        (tools / name).symlink_to(shutil.which(name))
    trace = home / "calls.jsonl"
    # Some runners resolve the server through a symlink under the original HOME.
    env = dict(os.environ, LC_ALL="C")
    if not env.get("PULSE_SERVER"):
        for line in run("pactl", "info").splitlines():
            if line.startswith("Server String: "):
                env["PULSE_SERVER"] = line.partition(": ")[2]
                break
    env.update(HOME=directory, PATH=str(tools), CM_TRACE=str(trace))
    env.setdefault("XAUTHORITY", str(Path.home() / ".Xauthority"))
    config = Path(os.getenv("XDG_CONFIG_HOME", Path.home() / ".config"))
    cookie = config / "pulse/cookie"
    if cookie.is_file():
        env.setdefault("PULSE_COOKIE", str(cookie))
    for key in ("CACHE", "CONFIG", "DATA", "STATE"):
        env[f"XDG_{key}_HOME"] = str(home / key.lower())
    journal = home / "state/consolemode/session.json"
    fixture("steam")
    fixture("heroic")
    fixture("flatpak")
    fixture("custom app")
    custom = tools / "custom app"
    before = custom.read_bytes()
    run(binary, "--add", custom)
    run(binary, "--add", custom)
    alias = tools / "Steam client"
    alias.symlink_to(tools / "steam")
    heroic_alias = tools / "Heroic client"
    heroic_alias.symlink_to(tools / "heroic")
    # Flatpak's export wrappers name Steam and the detected (Flatpak) Lutris again.
    exports = home / "flatpak/exports/bin"
    exports.mkdir(parents=True)
    wrappers = [exports / app for app in ("com.valvesoftware.Steam", "net.lutris.Lutris")]
    for wrapper in wrappers:
        wrapper.write_text("#!/bin/sh\nexit 1\n")
        wrapper.chmod(0o755)
    for launcher in (tools / "steam", alias, tools / "heroic", heroic_alias, *wrappers):
        run(binary, "--add", launcher)
    assert json.loads((home / "config/consolemode/applications.json").read_text()) == {"paths": [str(custom)]}
    listing = json.loads(run(binary, "--list"))
    assert [c["name"] for c in listing["cards"] if c["custom"]] == ["custom app"]
    for locale, expected in [("pt_BR", "pt-BR"), ("en_GB", "en-US"), ("es_MX", "es-ES"),
                             ("de_AT", "de-DE"), ("fr_CA", "fr-FR"), ("ru_RU", "ru-RU"), ("C", "en-US")]:
        translated = subprocess.run([binary, "--list"], env=dict(env, LC_ALL=locale + ".UTF-8"),
                                    capture_output=True, text=True, check=True, timeout=15)
        assert json.loads(translated.stdout)["language"] == expected, locale
    print("Language resolution passed for all six catalogs and the fallback locale")
    assert not trace.exists(), "registering an application launched it"
    run(binary, "--remove", custom)
    assert custom.read_bytes() == before and not trace.exists()
    assert not any(c["custom"] for c in json.loads(run(binary, "--list"))["cards"])
    print("Custom application registration, deduplication and safe removal passed")
    literals = ["My Game", "$HOME", "--stop", "a;b", ""]
    run(binary, "--run", str(tools / "custom app"), *literals)
    expect_args("custom app", *literals)
    trace.unlink()
    print("Custom executable, spaced path and literal arguments passed")
    original = run("pactl", "get-default-sink")
    modules = []
    try:
        for sink in (desktop, tv):
            modules.append(run("pactl", "load-module", "module-null-sink", f"sink_name={sink}"))
        run("pactl", "set-default-sink", desktop)
        default_is(desktop)
        listing = json.loads(run(binary, "--list"))
        assert {desktop, tv} <= {sink["id"] for sink in listing["sinks"]}, listing
        with session("--audio", tv, "--run", "/usr/bin/sleep", "60"):
            default_is(tv)
            assert json.loads(journal.read_text())["sink"] == desktop
            run(binary, "--stop")
        default_is(desktop)
        assert not journal.exists(), "recovery still pending after manual stop"
        print("Audio selection and manual restoration passed")

        with session("--audio", desktop, "--run", "/usr/bin/sleep", "60"):
            assert not journal.exists(), "unchanged audio should not be journaled"
            other = subprocess.run([binary, "--run", "/usr/bin/touch", str(trace)],
                                   env=dict(env, XDG_STATE_HOME=str(home / "another-profile")),
                                   capture_output=True, text=True, timeout=5)
            assert other.returncode == 1 and not trace.exists(), "a second profile took over the socket"
            run("pactl", "set-default-sink", tv)
            default_is(tv)
            run(binary, "--stop")
        default_is(tv)
        run("pactl", "set-default-sink", desktop)
        default_is(desktop)
        print("No-op audio preserved external changes and kept the original session in control")

        failed = subprocess.run([binary, "--audio", tv, "--run", "/usr/bin/false"],
                                env=env, capture_output=True, text=True, timeout=20)
        assert failed.returncode > 0 and "CM_EVENT restoring" in failed.stderr, failed
        default_is(desktop)
        assert not journal.exists(), "recovery still pending after launch failure"
        print("Audio restoration on failed launch passed")

        check_shared_clients()
        check_wireplumber()
        check_steam("Native", home / ".local/share/Steam", ["steam"])
        (tools / "steam").unlink()
        trace.unlink()
        check_steam("Flatpak", home / ".var/app/com.valvesoftware.Steam/.local/share/Steam",
                    ["flatpak", "run", "com.valvesoftware.Steam"])
        cancel_flatpak_discovery()

        with session("--audio", tv, "--start") as proc:
            expect_args("flatpak", "run", "com.valvesoftware.Steam", "steam://open/bigpicture")
            default_is(tv)
            proc.kill()
            assert proc.wait(timeout=5) == -9
            # Only pactl may observe recovery. Invoking the app could recover on startup.
            default_is(desktop, seconds=30)
            wait_for(lambda: not journal.exists(), "watchdog did not clear the journal")
        print("Watchdog audio recovery after SIGKILL passed")
    finally:
        for module in reversed(modules):
            run("pactl", "unload-module", module, check=False)
        if original:
            run("pactl", "set-default-sink", original, check=False)
PY
