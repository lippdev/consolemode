# ![Console Mode](assets/console-mode-cover.svg)

English · [Português (Brasil)](README.pt-BR.md) · [Español](README.es-ES.md) · [Deutsch](README.de-DE.md) · [Français](README.fr-FR.md) · [Русский](README.ru-RU.md)

**Play on your TV. Get your desktop back when you quit.** Console Mode switches displays and audio, opens your launcher and restores your setup when you finish.

[**↓ Stable 1.7.1**](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)　·　[**Try Beta 5**](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.5)　·　[Official website](https://filipemoreira.dev/console-mode)

![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-263745?style=flat-square)
[![GitHub Stars](https://img.shields.io/github/stars/lippdev/consolemode?style=flat-square&color=62efbb&label=Stars)](https://github.com/lippdev/consolemode/stargazers)
[![AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-263745?style=flat-square)](LICENSE)
[![Support the project on Ko-fi](assets/ko-fi-badge.svg)](https://ko-fi.com/lippdev)

[![Console Mode 2.0 · Watch the demo](assets/console-mode-2-preview.webp)](assets/console-mode-2.mp4?raw=true)

[▶ Watch the demo · 1:26 · 1440p](assets/console-mode-2.mp4?raw=true)

## What's new in the Windows beta

Beta 5 adds **borderless fullscreen**. Press **F11** or choose **System → Appearance → Window and theme → Display mode**. Console Mode remembers your choice. The update also adds Japanese, Korean, Simplified Chinese and Traditional Chinese, guided tours and an in-app feedback form.

Pin recent Steam games to Home, switch windows with the D-pad and choose your TV’s HDMI audio output even while the display is disabled in Windows.

> The main installer **replaces 1.7.1**. If you use the main 2.0 beta, update from **System → Updates**. If you installed a separate preview alongside 1.7.1, keep it to retain both versions.

### Idle memory

Development builds used about 60 MB at idle with Rust and GPUI, down from around 200 MB with C#. These earlier measurements vary by setup.

![Idle memory · C# ≈ 200 MB · Rust + GPUI ≈ 60 MB](assets/idle-ram.svg)

### Linux plans

Windows is the first release target. We plan to explore KDE Plasma on Wayland, starting with CachyOS. Tell us which display setup and controller you use in [#74](https://github.com/lippdev/consolemode/issues/74).

## Download

Get **[1.7.1](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)**, the latest stable version:

- **`ConsoleMode-Setup-x64.exe`** (recommended): per-user install, no admin, updates itself.
- **`ConsoleMode-Portable-x64.exe`**: a single exe that keeps its data next to it.
- Or with winget: `winget install lippdev.ConsoleMode`

On 1.6? The app offers the update and keeps your settings. Prefer the old interface, with its Desktop mode? Download **Console Mode Legacy** (`ConsoleModeLegacy-Setup-x64.exe` or `ConsoleModeLegacy-Portable-x64.exe`) from the [1.7.0 release](https://github.com/lippdev/consolemode/releases/tag/v1.7.0). Legacy is based on 1.6.2 and shares your settings with the current version. It no longer receives fixes or updates.

Want to try what comes next before everyone else? Turn on System → App → "Receive test versions (beta)".

Windows 10 or 11, plus [Steam](https://store.steampowered.com/) (Big Picture), [Playnite](https://playnite.link/) or the Xbox app. [RTSS](https://www.guru3d.com/files-details/rtss-rivatuner-statistics-server-download.html) is optional, for the FPS limit and the FPS counter.

## How it works

1. Open the app and pick the screen you play on. The others turn off.
2. Press **Play now**, or use the one-click desktop shortcut. The first time on a new screen, the TV asks "Can you see this screen?" and reverts on its own if nobody answers.
3. Quit Big Picture or Playnite and everything goes back: screens, audio, resolution.

Prefer the couch? With the app in the tray, hold your controller shortcut and it starts from there.

You pick the controller shortcuts yourself: none is on at first, the tour the app opens with shows where to set them (System → Controller). No button can serve two actions.

| Controller shortcut | Does | Suggested |
|---|---|---|
| Hold your **open** shortcut | Enter console mode from the tray | **Home** (Xbox / PS) |
| Hold your **menu** shortcut | Menu over the game: open windows, file explorer, volume, resolution, audio, FPS, HDR, exit | **Select + Y** (Create + △) |
| Hold your **back to the PC** shortcut | Back to the PC | **Start + Select** (Options + Create) |

## Features

- Hide the other screens by **disconnecting** them, **black overlays** or **DDC/CI**, all with Windows' own APIs: no third-party display or audio tool is bundled
- Per-screen **resolution and refresh rate**, **HDR**, **VRR** and an **FPS limit** (RTSS) while you play
- **FPS counter** over the game (RTSS) on a card in three sizes: FPS only, compact (CPU, GPU and RAM usage), detailed (clocks, GPU temperature and memory) or your own layout
- Audio goes to the TV (or any output) and comes back afterwards
- [Turns the TV on and switches it to the PC's input](docs/GUIDE.md#tv-control) (Google TV / Android TV over the network), and can run a command before putting it in standby when you return to the PC
- Hides the **desktop icons** during a session if you enable the option and restores their previous visibility when you return to the PC
- Launches **Steam Big Picture**, **Playnite fullscreen** or **Xbox** mode, and sends Steam to the tray when you go back to the PC
- **Session menu** over the game: switch or close the open windows, change volume, resolution, audio, FPS and HDR, hide the mouse pointer or drive it with the controller, and browse your files with [ControlFS](https://github.com/nextestudios/ControlFS) and the web with [JoyChromium](https://github.com/lippdev/joychromium)
- A console-style interface made for the TV that also works with the mouse and the keyboard (full screen, Xbox and PlayStation pads, LB/RB tabs, its own wallpaper or your Steam covers as the background), with a guided tour the first time you open it
- **Your own apps** as launchers: any `.exe` (RetroArch, another launcher…) becomes a tile on Home
- **Per-game profiles** for Steam games (resolution, HDR, FPS limit and audio) and the controller's battery on screen
- Puts the **desktop icons** and the **mouse pointer** back where they were, can let the controller **wake the PC**, and restores the desk on the next start if a session was cut short
- Automation with `consolemode://start` / `stop` / `menu` links (Stream Deck, scripts) and a [local control API](docs/GUIDE.md#local-control-api)
- English, Portuguese, Spanish, German, French and Russian

## What's new in 1.7.1

- **Google TV and Android TV control is back:** turn on the TV and switch to the PC input when a session starts, then optionally run a command before standby when you return.
- **Hide desktop icons during a session:** the app restores their previous visibility when you return to the PC.
- **Controller improvements:** Windows battery readings for Bluetooth controllers when available, support for HID centre buttons, and more details in **Test controller**.
- **Session fixes:** launcher selection survives tab changes, controller connect-to-start works again from the tray, and TV modes at 59 and 59.94 Hz are handled correctly.
- The in-app test channel offers betas only.

<details>
<summary>1.7.0 · 1.6</summary>

## What's new in 1.7.0

- **One interface, made like a console's:** your launchers in a row with their official logos, the Inter font, the Aurora background, an opening with sound and a guided tour the first time. It works with the controller, the mouse and the keyboard; the Desktop interface lives on in Legacy
- **Your apps on Home:** add any `.exe` with **+**, as many as you like, and take one off from its own tile
- **Per-game profiles:** each Steam game remembers its resolution, HDR, FPS limit and audio, saved from the session menu
- **Session menu anywhere:** the menu shortcut opens it without starting a session, to use the PC from the couch, and a new shortcut opens Windows' Task View
- **JoyChromium in the session menu:** the TV browser you drive with the controller opens over the game and installs from there if it is missing
- **The desk comes back whole:** desktop icons and the mouse pointer return to their places, and if the app or the PC goes down mid-session, the next start restores everything
- **Wake the PC with the controller**, the controller's battery on screen and the same look at any Windows scale, from 1080p to 4K
- **Console Mode Legacy** debuted with 1.7.0 for those who prefer the old interface

## What's new in 1.6

- **Console interface, redesigned:** Home, Session and System tabs on LB/RB, screen tiles, your Steam covers as the background and interface sounds
- **Session menu like Steam's overlay:** full screen over the game, with the open windows in the middle (an Alt + Tab for the controller)
- **File explorer built in:** ControlFS opens from the session menu, and installs from there if it is missing
- **FPS counter** over the game through RTSS, with Compact, Detailed and Custom styles
- **Your shortcuts, your buttons:** pick the controller buttons that open Console Mode, the session menu and the way back to the PC
- **All the project's own code:** displays and audio through Windows' APIs, without the NirSoft tools
- Steam goes to the tray when you go back to the PC, the desk layout comes back exactly as it was (portrait monitors too), and slow Playnite starts no longer end the session

All the details in the [release notes](https://github.com/lippdev/consolemode/releases/tag/v1.7.1) and the [changelog](CHANGELOG.en-US.md) · [notas em português](CHANGELOG.md).

</details>

## More

- [Guide](docs/GUIDE.md): modes and restore, control API, HDR/VRR/FPS, troubleshooting, building from source
- **Feedback:** System → Shortcut, help, and data → Send feedback in the app, or [this form](https://github.com/lippdev/consolemode/issues/new?template=feedback.yml). A ⭐ helps other couch gamers find the project.
- **Translations:** fix a line or add your language with the [translation guide](docs/TRANSLATING.md); no Windows needed.
- The releases are not code-signed yet, so Windows SmartScreen or an antivirus may warn about the download; the source is all here.

[GNU Affero General Public License v3.0 only](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Code signing policy](docs/CODE_SIGNING.md)

## Support the project

Console Mode is free. If it’s made gaming on your TV easier and you’d like to buy me a coffee, visit [ko-fi.com/lippdev](https://ko-fi.com/lippdev). Your support helps cover the AI tools I use to develop the app.

[![Scan to support the project on Ko-fi](assets/ko-fi-qr.svg)](https://ko-fi.com/lippdev)

## Star history

[![Star history](https://api.star-history.com/svg?repos=lippdev/consolemode&type=Date)](https://www.star-history.com/#lippdev/consolemode&Date)
