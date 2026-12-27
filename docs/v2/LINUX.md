# Console Mode on CachyOS

English · [Português (Brasil)](LINUX.pt-BR.md)

This experimental x86_64 Linux build targets KDE Plasma 6 on Wayland. It uses Rust, GPUI and SDL3. Preview packages are validation artifacts from the `feat/v2-linux-cachyos` branch. Linux packages have their own installation path, separate from the Windows update channel.

## Install

1. Open the [branch history in GitHub Actions](https://github.com/lippdev/consolemode/actions?query=branch%3Afeat%2Fv2-linux-cachyos). Choose a **Console Mode 2 Linux** run with every job green and check the commit.
2. Sign in to GitHub, download **ConsoleMode-CachyOS-x86_64-…** and extract the ZIP into an empty directory. The artifact expires after 14 days. `Linux-staging` and `Linux-UI` are intermediate validation artifacts.
3. In that directory, verify the checksum and install the unsigned local preview package.

```bash
sha256sum -c SHA256SUMS && sudo pacman -U ./consolemode-preview-*.pkg.tar.zst
```

Open **Console Mode** from the Plasma menu or run `consolemode` as your regular user. Use `consolemode --fullscreen`, or the menu entry’s **Open in full screen** action, to start full screen. Install a later preview with the same command in its new directory. To uninstall, end your session and run `sudo pacman -R consolemode-preview`. Your user profile stays in place.

| Feature | Requirement |
|---|---|
| Window and interface | A graphical session and a working Vulkan driver. CI uses software rendering. |
| Plasma 6 Wayland displays | `kscreen-doctor` from `libkscreen`. |
| Native X11 displays | `xorg-xrandr`. Console Mode refuses to manage physical displays through XWayland. |
| Audio | `pactl` from `libpulse` with PipeWire Pulse or PulseAudio. The fallback uses `pw-dump` and `wpctl` from PipeWire and WirePlumber. |
| Add an app through the file picker | A desktop file portal. On Plasma, install `xdg-desktop-portal` and `xdg-desktop-portal-kde`. |
| Games | Native or Flatpak Steam, already set up. Heroic and Lutris appear when detected. |

## First session

1. Run `consolemode --list` to inspect display connectors, mode IDs and audio sink names. This command does not open games or change your desktop.
2. From **Welcome**, open session settings. Start with **Don’t change** for display and audio. Save and try an app. On the **Add app** tile, choose an executable or an AppImage that has execute permission. It runs only after you choose **Play**. Removing a tile keeps the file.
3. In **Session**, select the TV. To use only the TV, turn off the other displays for the session. This enables **Picture** and lists the resolutions and refresh rates reported by the system. The automatic choice uses the current mode or the preferred mode of an inactive display. Ambiguous modes are omitted.
4. Select audio and save. Console Mode changes the default output for new playback. Audio already playing in other applications may stay on the original device.
5. When you play with a display selected, confirm the picture within **15 seconds**. If you do not confirm, the app rolls back its changes and skips the launch. It verifies the layout again before opening the game.
6. End a Big Picture session in Console Mode, with the controller shortcut or with `consolemode --stop`. Steam stays open. When launching a game directly, Console Mode can detect its exit in the Steam log. End the session manually if Steam omits that event. A custom executable is tracked until the process exits. A launcher that spawns another process and quits can end the session early. Heroic and Lutris are shared clients, so their process does not tell when you finish playing. End that session manually. The launcher stays open.

| Action | Keyboard | Controller |
|---|---|---|
| Navigate and change settings | Arrows | D-pad or left stick |
| Confirm and go back | Enter and Esc | A and B or ✕ and ○ |
| Switch Home and Session | Tab, Page Up or Page Down | LB/RB or L1/R1 |
| Refresh devices | F5 | X or □ |
| Full screen | F11 | Y or △ |
| Remove a custom app | Delete and confirm | Tap View/Select and confirm |
| End the session | Return to the window and press Esc | Hold View + Menu or Create + Options for 1 s |

Mouse users can browse cards and change settings. `Ctrl+Q` requests a window close. During play the app requests restoration before quitting.

## Command line and recovery

Replace the sample identifiers with the exact values from `--list`. Everything after the `--run` path is passed as literal program arguments. Explicit device options replace saved preferences for that launch only. Without device options, a launch uses the saved profile.

```bash
consolemode --list
consolemode --add "/home/games/Emulator.AppImage"
consolemode --remove "/home/games/Emulator.AppImage"
consolemode --start
consolemode --game 620
consolemode --display HDMI-A-1 --exclusive --mode 1920x1080@59.94 --audio SINK_NAME --run /usr/bin/sleep 30
consolemode --recover
consolemode --recover --discard
```

A command-line session runs in the foreground. Use a second terminal in the same graphical session to run `consolemode --confirm` after checking the picture or `consolemode --stop` to cancel. For a custom program, a manual stop requests termination of its direct child only.

- Settings and apps live in `$XDG_CONFIG_HOME/consolemode/`, usually `~/.config/consolemode/`. The interface follows the desktop language.
- Before changing devices, Console Mode writes `$XDG_STATE_HOME/consolemode/session.json`, usually under `~/.local/state/consolemode/`. A lock prevents simultaneous sessions. The private control socket lives under `$XDG_RUNTIME_DIR/consolemode/` or the state directory if necessary.
- A helper process attempts recovery if the app exits unexpectedly. If the whole graphical session ends, the app retries on its next start. Reconnect the original devices and run `consolemode --recover` in the same desktop environment. Keep the recovery file if a step remains pending. It protects the original layout and blocks another change until restoration succeeds.
- Restoration may no longer be possible, for example after a saved display was removed for good or after switching between Wayland and X11. Try `consolemode --recover` first, then run `consolemode --recover --discard`. It deletes the stale recovery file and gives up the saved layout and audio output, so check both in system settings.
- On unsupported Wayland desktops, leave the display unchanged. Mirroring, custom RandR transforms, HDR, VRR, TV automation, RTSS, FSE, Windows window management and the Windows session overlay are outside this preview. The compositor controls window position and focus.

## Build and validate

Use stable Rust, CMake, a C/C++ toolchain, Python 3, pkg-config and development libraries for Wayland, X11, Vulkan, fonts and audio. See the [runner dependencies](../../build/linux/ci-deps.sh) and [CachyOS environment](../../build/linux/ci-cachyos-deps.sh). CI scripts modify a disposable container. Keep them off your desktop.

```bash
cargo test --release --locked --workspace
cargo build --release --locked -p cm-app --bin ConsoleMode2
./target/release/ConsoleMode2 --list
bash build/linux/package.sh target/release/ConsoleMode2 dist/linux
```

The [workflow](../../.github/workflows/v2-linux.yml) exercises the same binary on Xvfb and in a CachyOS container with virtual KWin outputs and PipeWire. Steam, Flatpak and file chooser responses are simulated in integration tests. The [hardware checklist](../TESTING.md) covers the remaining cases.
