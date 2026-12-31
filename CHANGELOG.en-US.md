# Changelog

English (US) release notes, mirroring CHANGELOG.md (Brazilian Portuguese). Before publishing a version, add a `## [VERSION]` section to **both** files: the workflow publishes the section matching the tag from each one and fails if either is missing.

## [Unreleased]

## [2.0.0-beta.5]

- Fixed a crash when opening Ko-fi, the GitHub feedback form or other external links on Windows. If the browser fails to open, the invitation or your draft stays available.
- In **System → Appearance → Window and theme**, choose **Windowed**, **Maximized** or **Borderless fullscreen**. **F11** toggles fullscreen. Console Mode remembers your choice and restores the previous mode when you leave fullscreen. Closing the session menu now keeps a previously hidden window hidden. (#248)
- A nine-step tour introduces the app on first use. If you’re upgrading from an earlier 2.0 beta, a seven-step tour walks you through the new features and fixes in Beta 5. Press **X** to switch between the tour and the illustrated summary, or **Y** to go to the featured setting. Revisit the changes in **System → Updates → See what's new**.
- Window controls now stay clear of the clock and tabs in small windows at high display scales.
- The 2.0 Beta 5 preview adds Japanese, Korean, Simplified Chinese and Traditional Chinese to the Windows app and installer. Switch immediately in **System → Language**. Updates keep your existing language preference.
- In **System → Feedback and support**, pick one of 12 common problems with a controller or describe what happened in the app. You can also suggest an improvement, star the project on GitHub or support it on [Ko-fi](https://ko-fi.com/lippdev). Optionally include up to five recent events in the draft for review on GitHub. Full diagnostics are still available for local export in **System → About**.
- Each profile, including existing beta profiles, sees an optional Ko-fi invitation once, right after startup and before the tour or release notes. Scan the QR code, open the link or continue without donating. Settings now keep the selected option above the footer when resizing the window.
- Fixed handling of malformed Steam cache data when listing games on Home.

- Beta 5 can offer the stable release. The app checks that the installer and its SHA-256 belong to the same release and defers installation if a session starts during the download.
- Unreadable profiles are protected against overwrites. Editing one game option preserves other imported settings. Log rotation now handles multibyte characters, and diagnostic reports hide URLs.
- The Home background preference now works. You can require picture confirmation every session. Confirmation is remembered only when you reply in time and the requested mode is active. We removed inactive vibration and scaling controls and clarified that the previous audio output is restored.
- Choose the default launcher for WakeOn, the 1 Click shortcut and `consolemode://start` in the launcher menu. Optionally return to the tray after a successful restore. If display restoration fails alongside audio, HDR or VRR, unfinished steps remain available for recovery. If the FPS limit or desktop icon visibility cannot be restored, the app keeps a backup and shows a warning. (#242)

## Earlier 2.0 previews

- In 2.0 Beta 4, an incomplete display restore no longer blocks new sessions when a primary display is active. Console Mode keeps the backup, retries the selected display mode within the projector timeout, and honors “Close the launcher too” for Playnite windows it opened. (#242)

- In 2.0 Beta 3, System → TV → Automation can trigger webhooks or local files at session start and after desktop restoration. The app can wait up to 120 seconds for the display. The main installation accepts 1.7.1 local commands again, including those from WakeOn. (#242)

- In 2.0, you can select HDMI audio while the TV display is inactive. Session settings refresh the list and the app waits for the output when the TV wakes up. (#240)

- 2.0 Beta 1 replaces an installed 1.7.1 when you accept the preview update and introduces the changes on first launch. Updating Alpha 2 keeps its separate installation.

- In the session menu, press A on Windows to enter the grid. Use the D-pad to choose a window, A to switch to it, X to request closing it, and B to return to the menu bar.

- The 2.0 alpha keeps the Home row steady when opening card options, opens Licenses in Notepad, and removes the two tour shortcuts from About. Only controller navigation plays button sounds.

- Alpha 2.0.0-alpha.1 launches apps from the desktop. Experimental Windows Home integration is deferred. Earlier installations can restore their previous Home in System → Startup.

- The 2.0 alpha plays the Console Mode startup sound with every opening animation.

- The 2.0 welcome screen shows recent Steam games when enabled, a display and audio summary, and a shortcut to test your controller. The launcher row is unchanged.

- In 2.0 Alpha, Steam Big Picture, Playnite and custom apps can use the experimental Windows Full Screen Experience. Under System → Startup, you can register Console Mode, select it as Home and restore your previous Home. The button shows progress during each operation.

- The 2.0 interface uses Source Sans 3.

- Settings lists in 2.0 scroll above the footer and follow controller and keyboard selection.

- In 2.0, the focus highlight glides between settings options in the direction of selection.

- On Windows 11, Console Mode 2.0 Alpha can be registered as the Xbox mode home app.

- In 2.0, the minimize, maximize, restore and close buttons are integrated into the top of the app window.

## [1.7.0]
### What's new
- **One interface, made like a console's**: Console Mode now has only the Console interface, which also works with the mouse and the keyboard. Home shows your launchers in a row, with their official logos, over your game art; the font is Inter, the default background is Aurora and the title bar follows. The first time you open it, a guided tour walks through everything and moves on by itself. If you prefer the old interface, there is **Legacy**, at the end of this list. (#162, #164, #165, #169, #182, #184, #194)
- **Your apps on Home**: any `.exe` (RetroArch, another launcher…) becomes a tile through **+**, with the program's icon and name and optional arguments; if it is only a launcher that starts the real program and quits, the session follows that program. **☰** (OPTIONS on PlayStation) or a right click on the tile takes the app off Home. (#161, #185, #198)
- **Per-game profiles**: each Steam game remembers its own resolution, HDR, FPS limit and audio output, saved from the session menu while the game runs. (#170)
- **Session menu outside console mode**: with Console Mode open (even only in the tray), the menu shortcut opens the Session menu without starting any launcher or game, to use the PC from the couch: open windows, volume, screen, audio, ControlFS, JoyChromium and the mouse through the controller. Turn it off in System → Controller. (#185)
- **Task View shortcut**: a controller shortcut that does what Win + Tab does, already on with **Select + X**. With an Xbox controller Windows moves the selection; with a PlayStation controller, Console Mode does. (#188)
- **Browser (JoyChromium)** in the session menu, right below ControlFS: it opens over the game, is driven with the controller and installs from there if missing. (#175, #181)
- **The desk comes back whole**: the desktop icons return to their places after the session, the mouse pointer gets out of the way when the launcher shows up and goes back to where it was, and if the app closes or the PC shuts down mid-session, the next start restores screens, audio and the rest. (#167, #177, #178)
- **Wake the PC with the controller**: System → Controller shows whether the Xbox Wireless Adapter, Bluetooth or a wired controller can wake the PC from sleep, and **Turn on** enables it for them. Together with **Enter when a controller connects**, the center button wakes the PC straight into console mode. (#168)
- **Opening and sounds**: when it opens, the Console Mode logo "powers on" with an entrance sound (now and then, as a surprise, an opening inspired by the Xbox 360 or the PS4); moving, confirming, going back and switching tabs have new sounds. System → App picks the style and turns the opening or the sounds off. (#183, #184)
- **Console scale**: the interface and the Session menu always take the same share of the screen, with Windows at 100 %, 150 % or 200 % and at 1080p, 1440p or 4K. (#185)
- Notices on the game screen slide in from the right, show how long is left and leave the same way; option lists fade at the edges when there is more that way and show where you are. (#185)
- Controller battery in the session menu and in the top bar, and a diagnostics report to copy in System. (#159, #160)
- The update notice shows the version's highlight in the app's language, when there is a changelog in it. (#158)
- **Console Mode Legacy**, for those who prefer the old interface: in the same release, `ConsoleModeLegacy-Setup-x64.exe` and `ConsoleModeLegacy-Portable-x64.exe` are Console Mode 1.6.2 as it was, with the Desktop and Console interfaces and TV control. It opens with the settings you already have and keeps the ones only this version uses, so you can go back and forth without losing anything. It is frozen: no new features, no fixes, and it never offers an update. To come back, install the current version over it. (#200, #202)
### Changes
- Home: clicking a launcher (or pressing A on it) only picks what will open; **Play now** is what starts. (#193)
- The Desktop interface leaves the app: everything it did is in the System tab. It lives on in **Legacy**. (#184)
- TV control (Google TV / Android TV over the network) stays out of 1.7: the **TV** category leaves the System tab and sessions no longer turn the TV on or put it in standby. The settings of anyone who set it up are kept, and in **Legacy** it keeps working. (#195)
### Fixes
- Playnite: starting a game no longer ends the session when Playnite hides its own window ("Minimize after game startup", which the Selene theme turns on). (#191)
- Screens: when Windows renames the screens during a session, the chosen resolution goes to the TV and going back to the PC turns the right screens on and off. (#191)
- System and Session: after picking an option from a list, or closing it with B, the focus stays on the same row. (#196)
- Audio output **The one that shows up when connecting**: it also works when the TV's output was already on before the session. (#180)
- Controllers: a stick that reads off-center from the start no longer leaves the menu "scrolling up by itself". (#180)
- Settings: `config.json` keeps the settings this version doesn't know instead of dropping them on save; it is what lets you switch between this version and Legacy without losing anything on either side. (#201)

## [1.7.0-beta.4]
### What's new
- Home: the apps you added with **+** leave Home from their own tile. With the focus on it, **☰** (OPTIONS on PlayStation) or a right click opens a menu with **Remove from Home**. Before, only the System tab could do it. Steam, Playnite and Xbox mode have no such menu, and anywhere else on Home **☰** still starts playing. (#198)

## [1.7.0-beta.3]
### Changes
- Home: clicking a launcher (or pressing A on it) only picks what will open; **Play now** is what starts. Before, the click went straight into console mode, so picking looked like opening. With a controller or the keyboard, the focus moves down to **Play now** after the pick, so a second A plays. (#193)
- Guided tour: each stop moves on by itself once there has been time to read it (7 to 16 s), with a bar under the card showing how long is left, and the last one closes the tour. Nobody is stuck on a stop if the controller doesn't answer (reported with a PS5 controller). **A** goes on at once and **B** skips, as before. (#194)
- TV control (Google TV / Android TV over the network) is out of 1.7: the **TV** category leaves the System tab and sessions no longer turn the TV on or put it in standby on the way back. The settings of anyone who set it up are kept for when it returns. (#195)
### Fixes
- System and Session: picking an option from a list (resolution, audio output, how to turn the other screens off...) or closing it with B leaves the focus on the same row. Before, it went back to the category or the first screen, and you had to scroll down all over again. (#196)

## [1.7.0-beta.2]
### Fixes
- Playnite: starting a game no longer ends the session. With "Minimize after game startup" on (the Selene theme turns it on), Playnite hides its window while the game runs, and after 20 s Console Mode took it as closed and brought the desk screens back mid-game. The session now lasts until Playnite really closes. (#191)
- Screens: when Windows renames the screens during a session (the TV goes in as `DISPLAY3` and comes out as `DISPLAY1`), the chosen resolution goes to the TV and going back to the PC turns the right screens on and off; before, it could turn off a desk monitor taking it for the TV. Going back also no longer spends 10 s trying to detach the TV while it is still the main screen. (#191)

## [1.7.0-beta.1]
### What's new
- **Task View shortcut**: a controller shortcut that does what Win + Tab does, opening Windows' Task View with all your windows, in a session or not. While it is open, the D-pad or the stick picks a window, A opens it and B closes it: Windows itself does that with an Xbox controller, and Console Mode with a PlayStation one (option **Move around Task View with a PlayStation controller**, on by default). It comes on as **Select + X** (change it or turn it off in System → Controller; the Xbox button alone, held, works too). The first three times, a notice slides into the corner with the buttons and the view opens right after, since nothing shows on top of it. (#188)
### Fixes
- Guided tour: the **Skip tutorial** and **Back** buttons no longer cut off the bottom of the letters, and they are as tall as **Next**. (#187)

## [1.7.0-alpha.3]
### What's new
- **One interface, with a guided tour**: Console Mode now has only the Console interface, which also works with the mouse and the keyboard (click the tabs, Page Up / Page Down, Enter and Esc). The Desktop interface and the Interface option are gone; what only it had moved to the System tab: the FPS counter (style, size, position, colour and items), the custom app's arguments and process to watch, the diagnostics report and the app's version. Under the list, the System tab shows what the setting in focus does. On the Session tab, the screens are drawn again like in Windows' display settings: each one where it sits on the desk and at its real proportions (a screen standing up shows standing up), the ones that are off dashed. The first time you open it, a tour highlights the tabs, the launchers, the play button, the screens, the quick settings, the settings and the controller shortcuts (A goes on, B skips); to see it again, System → App → Tutorial. (#184)
- Desktop icons go back where they were after a session: changing the main display could make Windows reshuffle them. Console Mode saves their positions before touching the screens and puts them back a few seconds after the desk is restored. Toggle it in Settings → **Put desktop icons back in place** (on by default); it does nothing while **Auto arrange icons** is on. (#167)
- **Wake the PC with the controller**: in Settings (and in the Console System tab → Controller), Console Mode shows whether the Xbox Wireless Adapter, Bluetooth or a wired controller can wake the PC from sleep, and **Turn on** enables it for them (Windows asks for administrator permission). Together with **Enter when a controller connects**, pressing the controller's center button wakes the PC straight into console mode. It doesn't work when the PC is shut down or hibernating. (#168)
- Console interface: the Home tiles show the official Steam, Playnite and Xbox logos, read from the installed apps, and Custom app shows its `.exe` icon. When an app isn't installed, its tile keeps the generic icon. (#169)
- **Per-game profiles**: each Steam game can have its own resolution, HDR, FPS limit and audio output. With the game running, open the session menu and pick **Game profile → Save the current settings**; next time it starts in console mode, the profile is applied by itself and undone when the game closes. Also works for Steam games opened from Playnite or the Xbox app. Profiles are listed in Settings → **Per-game profiles**, where you can delete them. (#170)
- **Browser (JoyChromium)** in the session menu, pinned right under ControlFS and working the same way: [JoyChromium](https://github.com/lippdev/joychromium) (the TV browser you drive with the controller) opens full screen over the game and, if it isn't installed, the first press downloads its newest release, checks its SHA-256 and installs it. Going back to the PC while it's open takes it out of full screen and leaves it as a window, tabs and all. (#175, #181)
- **Move the mouse pointer out of the way** (issue #172): when the launcher shows up on the TV, the pointer goes to the bottom-right corner of the game screen (twice, since Steam recenters it while opening) and goes back where it was when you return to the PC. On by default; turn it off in Settings or under System → When entering console mode. Based on @JarJarShinks' version in #173. (#177)
- Redesigned title bar: on the Console interface the background runs up to the top edge of the window (no grey strip) and the minimize, maximize and close buttons are white, with the same soft highlight as the interface's own buttons; on the Desktop interface the icon and name are larger and the buttons fill the bar's height. (#182)
- Console interface: new sounds. Move, confirm and back use glass and "minimize" sounds from Kenney's Interface Sounds pack (CC0), and switching tabs (LB / RB) gets its own sound, a crystal tick made by the Selene theme's sound script (MIT). The sounds play only with the controller (and the keyboard): mouse clicks, in the Console interface or the session menu, no longer make a sound. (#183)
- **Opening**: when it opens, the Console Mode logo "powers on" in the dark: the power light on the base comes on and pulses, the screen draws itself and lights up green, the >_ is typed with a blinking cursor and the name appears, with an entrance sound, while the app loads (about 3 s); then it fades into the interface. Any button, click or key skips it. The official opening is Console Mode's own, but now and then (about 1 in 8) the app opens with one inspired by the Xbox 360 (green ribbons spinning into an orb of light) or the PS4 (waves of light over blue) as a surprise, each with that console's startup sound. System → App picks the **opening style** (picking any, Console Mode's own included, keeps it and ends the surprises), plays the opening right away, picks **None** for the app to open straight away with no opening, or turns just the sound off. It doesn't show when the app starts hidden (with Windows or in the tray). (#184)
- Notices on the game screen (how to open the session menu, low battery): they slide in from the screen's right edge, show a thin bar with the time left and slide back out the same way; their size follows the screen, like the rest of the interface. (#185)
- **Session menu outside console mode**: with Console Mode open (even just in the tray), the menu shortcut opens the Session menu without starting any launcher or game, to use the PC from the couch: open windows, volume, screen, audio, HDR, ControlFS, JoyChromium and, now outside a session too, hiding the pointer and driving the mouse with the controller. It is no longer a preview; turn it off in System → Controller → **Session menu outside console mode** (on by default). (#185)
- Console scale: the interface and the Session menu are laid out for a screen 1080 tall and always take the same share of the screen, like a console. With Windows at 125 %, 150 % or 200 %, or on a 4K TV, they look the same as on a 1080p monitor at 100 %, nothing oversized or cut off. (#185)
- Home: the apps' icons on the tiles (Steam, Playnite, Xbox, custom apps) no longer have jagged edges; Console Mode shrinks each icon to the screen's exact size with smooth edges, also on screens scaled to 125 % or 150 % and on the focused tile. (#185)
- System and the session menu: the list of options fades into the background at the top and bottom edges while there are more rows that way, instead of ending in a hard cut, and a thin bar on the right shows where you are when the list is longer than the screen. Opening the tab or switching categories shows the edge already faded, never the cut first. (#185)
- System → More apps from the developer now lists ControlFS (alpha), Tako Launcher (closed alpha) and JoyChromium (beta) as cards, like the games on a console: the app's art on top, its name, its stage and a line on what it is; WakeOn and Next Boost are off the list. (#185)
- **Several custom apps**: every `.exe` you add becomes a tile on Home, with the program's icon and name; the **+ Add app** tile at the end of the row (or System → When entering console mode → Add a custom app) picks the file. System changes the selected app's `.exe`, arguments and process to watch, or removes it. The custom app you already had becomes the first in the list. (#185)
- Custom app: when the `.exe` you open is only a launcher that starts the real program and quits (common with emulators and launchers), Console Mode follows the program it started by itself, takes its window to the game screen and ends the session when it closes. **Process to watch** is no longer needed for those; when filled in, it still decides. (#185)
### Fixes
- Custom app: Console Mode moves only the program's largest window to the game screen, instead of every window Windows reports as its main one; a tooltip is no longer stretched over the TV. (#175)
- If the app closes or the PC shuts down in the middle of a session, the next time Console Mode opens it restores everything the session changed (displays, audio, RTSS, desktop icons and pointer) and says so. Before, the displays stayed as the session left them until you fixed them by hand. (#178)
- Audio output **The one that shows up when connecting**: when the TV's own output was already on before the session (so it never "showed up"), the audio stayed on the desk; now, if no new output shows up within about 10 s, Console Mode uses the game screen's output that was already on. A soundbar or receiver that wakes up later still wins. (issue #149, #180)
- Controllers: a stick that reads off-centre from the start (an axis that isn't really a stick, or a misread report) no longer makes the menu "keep going up". The stick only counts once it has been seen centred; the D-pad and buttons keep working. (issue #149, #180)
- Console interface, Session tab: the quick setting captions wrap onto two lines instead of being cut with an ellipsis ("Resolución y frecuencia…" in Spanish, for example). (#180)

## [1.7.0-alpha.2]
### What's new
- Console interface: a new default background, **Aurora**, with soft green and blue glows and thin arcs over a deep blue-black. The Steam covers are still there under System → Background → Steam covers (if you used the default background, you now get Aurora). (#165)

### Fixes
- Console settings: the System tab's option list no longer runs past the right edge of the screen and starts right next to the categories, and the background dims on that tab so the rows stay readable over any cover or picture. Clicking a category with the mouse now always opens it; before, once you had gone into the options, the click jumped back to the previous category. (#165)
- Console settings: category and option buttons no longer show the stock grey fill and dimmed text; hover and press now animate smoothly, and the chosen category lights up with a fade. (#165)

## [1.7.0-alpha.1]
### What's new
- A Console interface that looks like a home console: Home shows your launchers in a row at the top, over your games' art (a pill-shaped Play now right below, with the screen, audio, resolution and HDR on one line), the tabs sit on the left, and the System tab is now a list of categories on the left with only that category's options on the right. Tiles without hairlines, rounder corners and less repetition: the setup summary left Home (it is in Session). (#162)
- Console interface: a new font, Inter (shipped with the app), with the title and Play now in bold, easier to read from the couch. On Home, moving along the launcher row already picks what opens, like on a PS5: the picked one gets a ✓ badge and a green bar, the others fade back, and A on a tile opens it right away. (#164)
- **Custom app** mode: in Settings → When entering console mode, pick any `.exe` (RetroArch, another launcher…) with optional arguments. Console Mode sets up the TV, opens the app on the game screen and restores the desk by itself when it closes. For launchers that only start another program and exit, type the real program's process name in **Process to watch**. If it never shows up, the session stays until you end it (hold Start + Select). (#161)
- Controller battery: the session menu header and the Console interface top bar (next to the clock) show the controller's battery level, with the charging icon when it is on the cable. Works with wireless Xbox controllers, DualSense and DualShock 4 (USB and Bluetooth); when Windows only gives a rough level, the number gets a "~". With several controllers it shows the emptiest one, and wired controllers with no battery show nothing. During a session, a notice in the corner of the TV warns when the battery reaches 15 % and again at 5 %, without repeating. (#160)
- Diagnostics in Settings: a new card shows, read-only, the app's version and channel, Windows, the screens (resolution, HDR, which one is the game screen and which ones get hidden), the audio outputs, the connected controllers, whether Steam, Playnite, RTSS and ControlFS were found, and the end of the log. **Copy report** copies it all as text to paste into an issue, without your user name in paths and without keys. (#159)
- Update notice in Portuguese: the new version's highlight shows in the app's language when there is a changelog in it (today, Portuguese); other languages still see it in English. Applies to updates published after this version. (#158)

## [1.6.2]
### What's new
- Minimize to the system tray: with the new option in Settings (also in the Console interface, under System), minimizing the window takes Console Mode off the taskbar and leaves just its icon in the hidden icons; one click on the icon opens it again. Off by default. (#150)
- German (Deutsch) interface, translated by [u/Skinner99](https://www.reddit.com/user/Skinner99/) on Reddit, plus French (Français) and Russian (Русский). With Windows in one of these languages the app opens in it, and the installer offers them too. (#151)

## [1.6.1]
### What's new
- Guided tour of the session menu: the first time the menu opens, it offers an optional tour that highlights each option and explains what it does, including the difference between **Back to the PC** (restores the desk and the app stays in the tray) and **Exit Console Mode** (restores and closes the app). To see it again, press Y (△) or F1 in the menu, or use Settings → Session menu tour. (#144)
- Revamped FPS counter: the numbers sit on a dark rounded card (it can be turned off) in three sizes, Small, Medium and Large. You can pick the screen corner it shows in (or keep RTSS's position) and tune it all from the session menu itself: A on "FPS counter" opens the list with style, size, position, background, color and, in Custom, the items. New styles: FPS only, Compact (FPS plus CPU, GPU and RAM usage on one line) and Detailed (FPS, frame time and API, plus CPU clock, GPU clock and temperature, VRAM and RAM). In Custom, the PC items can be picked one by one too. The data comes from Windows and the graphics driver, nothing to install; anyone already on "Compact" keeps seeing just the FPS. (#146)
- The mouse pointer stays out of the way: the session menu's "Hide the mouse pointer" row hides it (handy for emulators that leave it in the middle of the TV) until you turn it off or go back to the PC; nothing happens by itself. And for games and emulators whose menus ignore the controller, the session menu's "Control the mouse with the controller" row makes the left stick move the pointer, the right stick scroll, A click, A twice right-click and A held drag. It lasts until the session ends. (#145)

### Changes
- The session menu no longer shows the "Record the last 30 s · coming soon" row, which never worked. (#147)

### Updating from 1.6.0
- The app shows the notice: click **Update now**. Your settings are kept; anyone on the "Compact" counter keeps seeing just the FPS (now named "FPS only").

## [1.6.0]
### What's new
- Redesigned Console interface, made to feel like a console: a top bar with three tabs (Home, Session and System) you switch with LB/RB (L1/R1 on PlayStation), screen tiles that show what will happen to each monitor, quick settings with icons and a focus that grows as you move over it. Home brings the Play now banner and a summary of the current setup (game screen, audio, launcher and HDR/VRR). (#117)
- Session menu redesigned like Steam's overlay (Shift + Tab): it covers the whole screen, the game dims and blurs behind it, a side panel gathers the options (volume with a gauge, resolution, audio, FPS, HDR) and the **open windows** sit in the middle, an in-menu Alt + Tab: the D-pad picks, A brings the window to the front, X closes it (after a confirmation) and B goes back to the game. The cards show each program's icon. Outside a session it opens as a preview. (#120, #127, #133, #135)
- File explorer in the session menu: the "File explorer (ControlFS)" row opens ControlFS, the team's open-source, controller-first file manager, full screen on the session screen. If it isn't installed, A downloads and installs it right there, with the installer checked (SHA-256) before it runs. (#122, #136, #137)
- FPS counter over the game, through RivaTuner (RTSS): pick it in Settings or cycle it with A on the "FPS counter" row of the session menu. Styles: Afterburner (default; changes nothing), Off, Compact (FPS only), Detailed (API, FPS and frame time) and Custom, where you pick the items, whether they share one line and the number color. Except on "Afterburner", MSI Afterburner's OSD is hidden during the session and comes back by itself when you go back to the PC. (#138, #139)
- Controller shortcuts of your choice: the button that opens Console Mode, the session menu's and the one that goes back to the PC are set in Settings (hold the buttons you want and let go). None is on by default: the first time you open the app it shows the setup, with a suggestion for each action (Home, Select + Y and Start + Select). One button can't serve two actions. (#116)
- Settings → TV: console mode turns a Google TV / Android TV on over the network and switches to the PC's HDMI input; it can also put the TV in standby when you go back to the PC. (#126)
- Console interface background: by default, a collage of the covers of your installed Steam games under a dark gradient (the app only reads images Steam already downloaded). You can switch to just the gradient or to a picture of your own, in System → Background. (#117)
- Sounds in the Console interface when you move the focus, pick and go back, made by the app itself. Turn them off in Settings → Interface sounds. (#117)
- Console interface: the System tab reaches the desktop settings (Playnite, TV, FPS counter, Steam, the tutorial and the data folder), with grouped controller options, a button layout choice (Automatic, Xbox or PlayStation) with a preview, and a shortcut editor with cards and larger buttons. (#128, #131)

### Changes
- Displays and audio are now controlled through Windows' own APIs. The app no longer bundles NirSoft's MultiMonitorTool or SoundVolumeView: the package holds only the project's code and rtss-cli (MIT), which paves the way for a signed executable and fewer antivirus false positives. Saved screens, the chosen audio output and the desk backup keep working. (#91, #97, #98, #99, #110, #119)
- Steam: when you go back to the PC, Big Picture is closed and Steam's window goes to the tray, with the client still running. The request only goes to Steam's own windows, so games and other windows are left alone, and nothing happens while a game is running. Turn it off in Settings → "Send Steam to the tray when going back to the PC". (#121, #131, #140)
- Publishing a stable release also opens the update PR on winget (`winget install lippdev.ConsoleMode`). (#106)

### Fixes
- Displays: going back to the PC restores the exact layout from before (the second monitor no longer slides aside) and keeps the TV off. The result is checked against the backup and redone if needed. (#134)
- Displays: a monitor turned to portrait comes back in portrait when the desk is restored; before, the rotation was not saved. (#108)
- Displays: the primary screen comes from Windows' own flag, so cloned screens are no longer ambiguous. (#110)
- Playnite: a slow start no longer sends you back to the PC after a few seconds; the desk is only restored once Playnite actually closes. (#83)
- Audio: if switching the output fails, the session goes on instead of being rolled back after the screens were already switched. (#109)
- Controllers: a DualSense (PS5) over Bluetooth and a DualShock are read directly over HID by the shortcuts, the Console interface and the session menu. (#130, #132)
- Controllers: a controller that sends impossible readings (many buttons down at once, a stuck D-pad) is ignored. (#115)
- Console interface: controller navigation no longer gets stuck; up and down work across columns and, when you switch tabs, the focus lands on the first item of the new one. (#117)
- Session menu: the notice that shows the shortcut when a session starts no longer gets stuck on screen. (#114)

### Updating from 1.5.1
- The app shows the notice: click **Update now**. Your settings, saved screens and audio output are kept.
- Controller shortcuts have to be chosen again: if you used the Home button or Start + Select, confirm (or change) them in the setup the app shows the first time it opens.
- The old MultiMonitorTool and SoundVolumeView files stay in the `tools` folder until you delete them by hand; the app no longer uses them.

## [1.6.0-beta.8]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- FPS counter: the style saved in Settings now applies as soon as the session starts. Before, the counter only showed up after cycling the "FPS counter" row in the session menu. (#139)
- Back to the PC: the request to close Big Picture now only goes to Steam's own windows. Before, a full-screen game (SDL ones, like Valve's and many indies) could get it and close. (#140)

## [1.6.0-beta.7]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### What's new
- FPS counter over the game, through RivaTuner (RTSS), in Console Mode's style: pick it in Settings or cycle it with A on the new "FPS counter" row of the session menu. Styles: Afterburner (default; changes nothing), Off (nothing on screen), Compact (FPS only), Detailed (API, FPS and frame time) and Custom, where you pick the items, whether they share one line and the number color. Except on "Afterburner", MSI Afterburner's OSD is hidden during the session and comes back by itself when you go back to the PC; Afterburner's settings are not changed. (#138)

## [1.6.0-beta.6]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- Session menu: after installing ControlFS from the "File explorer" row, the menu stays in front and the row says "Installed · press to open"; ControlFS opens on the next A. Before, it opened by itself behind the game and the menu went away. (#137)

## [1.6.0-beta.5]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### What's new
- Session menu: without ControlFS installed, pressing A on "File explorer (ControlFS)" now downloads and installs ControlFS right there, without leaving the controller: the row shows the progress, the installer is checked (SHA-256) before it runs and, when done, ControlFS opens full screen. If it can't (no internet, for example), the row says so and the next A opens the download page. (#136)

## [1.6.0-beta.4]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- Session menu: the window cards are all the same size and show each program's right icon (Microsoft Store apps too), sharp on the TV; the close-window confirmation is now its own card with the window's icon and title, and clear "Cancel" and "Close window" buttons. (#135)

## [1.6.0-beta.3]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- Returning from Big Picture now closes only Steam's client window to the tray, keeping Steam running; games and other windows are preserved. (#131)
- Console interface settings: grouped controller options, a saved Automatic/Xbox/PlayStation button layout with a preview, and shortcut editing with cards and larger buttons. (#131)

## [1.6.0-beta.2]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha/beta. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- Session menu: ← and → move across the open-window cards by position without failing; nothing moves past the last card of a row. (#133)
- Controllers: a DualSense (PS5) over Bluetooth is read again by the shortcuts and the session menu; the log records the first report format of each Sony pad. (#132)

## [1.6.0-beta.1]
### Heads-up: beta version, not the stable one
- This is a test version of 1.6. The stable version is still 1.5.1, and people on it don't get this update automatically: only those who turned on Settings → "Receive test versions (alpha and beta)" or are already on an alpha. If something breaks, go back to 1.5.1 and report it with the feedback button (attach `consolemode.log`).

### Fixes
- Displays: going back to the PC restores the exact layout from before (the second monitor no longer slides aside) and keeps the TV off. Only the screens that were on come back, the TV is detached before the positions, and the result is checked against the backup and redone if needed. (#134)

## [1.6.0-alpha.5]

### Fixes
- Console screen: read DualShock input directly over HID; overlay: navigate from the sidebar to windows, remove the cards' X button and display the ControlFS logo. (#130)


## [1.6.0-alpha.4]
### What's new
- Settings → TV: console mode turns a Google TV / Android TV on over the network and switches to the PC's HDMI input; it can also put the TV in standby on restore. (#126)

### Fixes
- Console interface: the System tab now supports custom controller shortcuts and desktop settings, including Playnite, Android TV, custom FPS, closing Steam, the tutorial and the data folder. (#128)
- Session menu: closing a window through the internal Alt+Tab now asks for confirmation; Cancel keeps the window open and restores focus to its card. (#127)

## [1.6.0-alpha.3]
### What's new
- Session menu: a pinned panel at the top of the side column with the **File explorer (ControlFS)**, the team's open-source, controller-first file manager. One press opens ControlFS on top, always full screen on the session screen (or brings it to the front if already open); if it isn't installed, its download page opens. Console Mode only calls it through its own `--start` flag, never closes it, and never sends F11 to another window if Windows denies focus. (#122)
- Session menu (the controller shortcut, Select + Y in the suggestion) redesigned like Steam's overlay (Shift + Tab): it covers the whole screen, the game dims and blurs behind it, a side panel gathers the options (volume with a gauge, resolution, audio, FPS, HDR) and the **open windows** are always visible in the middle, an in-menu Alt + Tab: the D-pad picks, A brings the window to the front, X closes it and B goes back to the game (switching windows does not end the session). The frosted glass only shows when Windows' transparency effects are on (otherwise the panel is dark and solid, and it changes live if you flip the setting), and in high contrast it uses the system colours. It has a focus that grows, sounds and animations (the panel slides in, the rows follow one after another and closing fades it out). In this alpha it also opens **outside a session**, as a preview with a badge on top, so it can be tried without turning on console mode (in it the FPS limit is hidden and "Back to the PC" becomes "Close menu"). (#120)
- Redesigned Console interface, made to feel like a console: a top bar with three tabs (Home, Session and System) you switch with LB/RB (L1/R1 on PlayStation) with a slide animation, screen tiles that show what will happen to each monitor, quick settings with icons and a focus that grows as you move over it. Home brings the Play now banner and a summary of the current setup (game screen, audio, launcher and HDR/VRR), each opening its choices. (#117)
- Console background: by default, a collage of the covers of your installed Steam games under a dark gradient (the app only reads images Steam already downloaded; nothing is bundled). You can switch to just the gradient or to a picture of your own, in System → Background. (#117)
- Sounds in the Console interface when you move the focus, pick and go back (made by the app itself, at a low volume). Turn them off in Settings → Interface sounds. (#117)
- Controller shortcuts of your choice: the button that opens Console Mode, the session menu's and the one that goes back to the PC are now set in Settings (hold the buttons you want and let go on the same controller). Capture never combines buttons from different controllers. None is on by default: the first time you open this version the app shows the setup, with a suggestion for each action (Home, Select + Y and Start + Select). One button can't serve two actions. If you used the Home button or Start + Select before, choose them again. (#116)
- Settings → "Receive test versions (alpha and beta)": anyone can join the tests of upcoming versions from the app. Off by default; turning it on shows a warning that test versions can have bugs.

### Fixes
- Session menu: if Windows cannot activate the selected window, the menu stays open so you can try again. (#120)
- Steam: when you go back to the PC (button, menu, shortcut, `stop` link or leaving Big Picture) Big Picture is always closed and Steam is asked to quit the normal way, its own Exit, without killing the process. Before, it stayed open and was often left glitchy. It does not close Steam if a game is running, and you can turn it off in Settings → "Close Steam when going back to the PC". (#121)
- Session menu: the notice that shows the shortcut when a session starts no longer gets stuck on screen; it goes away by itself after a few seconds. (#114)
- Controllers: a controller that sends impossible readings through the generic HID driver (many buttons down at once, a stuck D-pad) is now ignored even when Windows also exposes it through Windows.Gaming.Input. The log says so, and reopening the app tries again. (#115)
- Console interface: controller navigation no longer gets stuck. Up (and down) also works when the target card is not in the same column, the focus no longer lands on invisible containers and, when you switch tabs, it lands on the first item of the new one. (#117)
- Displays: a monitor turned to portrait (rotated) keeps its rotation in the layout backup, so restoring the desk puts it back in portrait. Before, the rotation was never saved or restored. (#108)
- Playnite: a slow start no longer sends you back to the PC after a few seconds. When Playnite swaps its loading window for the main one, Console Mode now follows the new window and only restores the desk once Playnite actually closes. (#83)
- Audio: if switching the output fails, the session goes on instead of being rolled back after the screens were already switched. (#109)
- Displays: the primary screen comes from Windows' own flag, so cloned screens are no longer ambiguous. (#110)

### Behind the scenes
- Publishing a stable release now also opens the update PR on winget (`winget install lippdev.ConsoleMode`). Test versions are skipped. (#106)
- The code no longer mentions MultiMonitorTool or SoundVolumeView, and the cleanup of their old files in the `tools` folder is gone: anyone updating straight from 1.5 keeps those two files until they delete them by hand. (#119)
- The package embeds only rtss-cli; leftover MultiMonitorTool/SoundVolumeView files no longer end up in the executable. (#110)

## [1.6.0-alpha.2]
### Changes
- 1.6 is all the project's own code: the option to go back to MultiMonitorTool / SoundVolumeView is gone too, and their old files in the `tools` folder are deleted when the app opens. (#91)
- Displays and audio are controlled through Windows' own APIs since 1.6.0-alpha.1; see its notes below. (#97, #98, #99)

### Heads-up: alpha release
- Not verified on many monitor and TV setups yet. If something fails, go back to 1.5.0 and tell us with the feedback button (attach `consolemode.log`). People on the stable 1.5.0 don't get this release automatically.

## [1.6.0-alpha.1]
### What's new
- Displays and audio are now controlled through Windows' own APIs. The app no longer bundles NirSoft's MultiMonitorTool or SoundVolumeView: the package holds only the project's code and rtss-cli (MIT), which paves the way for a signed executable and fewer antivirus false positives. (#91, #97, #98, #99)
- Saved screens, the chosen audio output and the desk backup keep working: the identifiers are the same as before.

### Heads-up: alpha release
- This release is not verified on many monitor and TV setups yet. If turning the TV on, turning the other screens off or restoring the desk fails, go back to 1.5.0 and tell us what happened with the feedback button (attach `consolemode.log`).
- People on the stable 1.5.0 don't get this release automatically.

## [1.5.1]
### What's new
- Settings → "Receive test versions (alpha and beta)": join the 1.6 tests from the app. 1.6 controls displays and audio with its own code, without the NirSoft tools. Off by default; turning it on warns that test versions can have bugs.

## [1.5.0]
### What's new
- Console interface: a full-screen, controller-first home and Settings, driven by the D-pad/stick and A/B with Xbox and PlayStation pads. Automatic mode picks it whenever a controller is connected. (#41, #42, #47)
- Session menu over the game: hold Select + Y (Create + △ on PlayStation) for volume, resolution, audio output, FPS limit, HDR, "Back to the PC" and "Exit Console Mode", in a horizontal tile layout. A corner toast reminds you of the combo when the game starts. (#46, #64)
- Couch shortcuts: hold the Home button with the app in the tray to enter console mode, and Start + Select during a session to go back to the PC. They also work with DualSense and DualShock 4 over HID, without Steam Input. (#61)
- Automation: `consolemode://start`, `stop`, `show` and `menu` links, `ConsoleMode.exe --stop`, and a local control API over the named pipe `\.\pipe\ConsoleMode.Control`. By @nextestudios. (#23, #24)
- Settings → "Test controller" shows live what Windows reads from each pad and copies a diagnostic; "Enter when a controller connects"; a manual Playnite folder for portable installs; "More apps from the developer" (WakeOn, Next Boost). (#63)
- Feedback button that opens a prefilled GitHub issue, release notes in the interface language, and a Spanish interface. The installer asks for the language.

### Fixes
- Updates: the download no longer times out on slow connections, and the console interface can install an update, not just find it. (#49, #58)
- Controller navigation in the console Settings no longer skips rows or draws the focus ring in the wrong place, and the update banner buttons have a visible (black) focus ring. (#60, #73)
- Controllers: one failing pad no longer silences the others, and pads Windows lists late (PlayStation, Bluetooth) are picked up.
- Tray menu items work again, the app waits for the game screen before turning the others off, and the regular Steam window is no longer mistaken for Big Picture.

### Updating from 1.4.0
- The app shows the notice: click **Update now**. Your settings are kept.
- If the update from 1.4.0 fails with "HttpClient.Timeout of 15 seconds elapsing" (slow connection), download the installer below once. That bug is in 1.4.0's updater and is fixed from 1.5.0 on.

## [1.5.0-beta.11]
### What's new
- Session menu (Select + Y) has a horizontal layout: tiles side by side, with "Back to the PC" / "Exit Console Mode" below. On volume, A enters adjust mode (◀ ▶ changes it, □/X mutes, A or B leaves). (#64)
- A toast in the corner of the game screen a few seconds in says which combo opens the menu (Select + Y, or Create + △ on PlayStation). It never takes the focus from the game. (#64)
- Settings → "More apps from the developer": WakeOn (Wake-on-LAN automation) and Next Boost (Windows optimization). (#63)

### Fixes
- Session menu: with a PlayStation pad, the menu opened but the controller did nothing in it. The menu now reads the pad directly over HID, even while the game has the foreground. (#64)

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept. On beta.8 and seeing a timeout when updating? Download the installer below once.

## [1.5.0-beta.10]
### Fixes
- Select + Y (in-game menu) and Start + Back (back to the desk) now work with PlayStation pads (DualSense and DualShock 4, USB or Bluetooth) without Steam Input: the app reads the pad directly over HID. On a Sony pad: Create/Share + Triangle opens the menu; Options + Share goes back to the desk; the PS button counts as Home. (#61)
- These shortcuts also stopped working when "Open with the controller's Home button" was off. (#61)
- Settings in the console interface: moving with the controller skipped "How to turn off the other screens" and drew the focus ring in the wrong place. (#60)

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept. On beta.8 and seeing a timeout when updating? Download the installer below once.

## [1.5.0-beta.9]
### Fixes
- Updates: the download no longer fails with "HttpClient.Timeout of 15 seconds elapsing" on slow connections. It is now cancelled only after 30 s with no data. If you are on beta.8 and hit this error, download the installer below once; later updates from the app work. (#58)
- Desktop home screen: "Controller detected" is now a toast shown for a few seconds when a pad connects, instead of a permanent chip in the header. (#58)

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept.

## [1.5.0-beta.8]
### Fixes
- Desktop home screen: the "press A for console mode" hint is capped in width with an ellipsis and shows the full text on hover; long translations no longer stretch the header. (#56)

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept.

## [1.5.0-beta.7]
### What's new
- Settings → "Test controller": shows live what Windows delivers from each pad (source, buttons by index, D-pad, sticks) and copies a diagnostic for the issue. The startup log lists the pads. For when a pad shows up but does nothing (DualSense with Steam running, for example).
- Local control API: while the app runs, the named pipe `\\.\pipe\ConsoleMode.Control` takes one JSON line (`status`, `start`, `stop`, `show`) and replies with the state (active, restoring, mode, version). Only the signed-in user and LocalSystem can connect. By @nextestudios. (#24)
- `ConsoleMode.exe --stop` restores the desk from the command line, like `consolemode://stop`. By @nextestudios. (#23)

### Fixes
- Controller: a device that fails to read no longer silences the others; pads Windows exposes as a Gamepad with no XInput slot answering are now read (they used to be skipped); DualSense/DualShock over HID take the same path when XInput is empty.
- Console interface: the update notice now has a way to install, not just find. Before, the "Update now" button only existed on the Desktop screen; on Console, "Check now" would find the new version with no way to act on it. (#49)

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept.

## [1.5.0-beta.6]
### What's new
- Session menu: while the game is open, hold Select + Y for a menu over the game with volume, resolution, audio output, FPS limit, HDR, "Back to the PC" and "Exit Console Mode". Also via `consolemode://menu`. (#46)
- Desktop interface navigable with the controller: D-pad/stick move, A activates (lists, switches, cards), B closes a list or leaves Settings, Start toggles Settings, Y goes to the console interface; in the tour, A advances and B skips. Based on PR #17 by @nextestudios. (#47)

### Fixes
- The controller went dead for good if a pad disconnected mid-read; the read now just skips that sample. Also from PR #17. (#47)
- Controller navigation: the first press only reveals the focus ring; in scrolled lists focus falls back to tab order when the spatial search finds nothing; D-pad diagonals count as vertical; reads only count while the window is in the foreground (checked per window, not per event). (#47)

### Beta release
- Pre-release: people on any 1.5.0 beta get the notice in the app. People on 1.4.0 don't; to try it, download the files below.

## [1.5.0-beta.5]
### What's new
- Console interface: list settings (launcher, audio, resolution, FPS, hide strategy, language, interface) open a picker with every option, focused on the current one; A picks, B goes back. Before, you had to keep pressing A to cycle. (#42)
- In the desktop interface, with a controller detected, a "press A for console mode" hint appears; A or Start switch the interface. (#41)
- Spanish interface. With no saved choice, the app follows the Windows language (Portuguese, Spanish or English). Adding a language is now just a `Strings.<code>.json` file. (#40)

### Fixes
- Automatic mode missed controllers that Windows lists late (PlayStation, Bluetooth) and opened in Desktop. The app now re-detects when a controller appears and also 1.5 s and 4 s after opening.
- In the console interface the controller sometimes didn't respond until you changed screens: the listener didn't start the first time.

### Beta release
- This beta is the main download. People on 1.4.0 or an earlier beta get the notice in the app: just click **Update now**. Your settings are kept.

## [1.5.0-beta.4]
### What's new
- "Enter when a controller connects" option (off by default): with the app in the tray, turning on or plugging in a controller enters console mode. Ignores the first 15 s after opening and 30 s after restoring.

### Beta release
- Pre-release: people on any 1.5.0 beta get the notice in the app. People on 1.4.0 don't; to try it, download the files below.

## [1.5.0-beta.3]
### What's new
- Settings → "Playnite folder": pick Playnite.FullscreenApp.exe by hand for portable installs, which auto-detection can't find.

### Fixes
- The language chosen in the installer now applies to the app. With no saved choice, the app follows the Windows language (Portuguese → pt-BR; anything else → English) instead of always opening in Portuguese.

### Beta release
- Pre-release: people on 1.5.0-beta.1 or beta.2 get the notice in the app. People on 1.4.0 don't; to try it, download the files below.

## [1.5.0-beta.2]
### What's new
- Holding the controller's Xbox button for 1 second while the app is in the tray enters console mode without touching the PC. During a session, holding Start + Select for 1 second goes back to the PC. Xbox (XInput) controllers only; it can be turned off in Settings.
- "Short press of the Xbox button" option: the app turns off the controller shortcut for Game Bar and warns when Steam is also using the button.
- Console interface: big full-screen cards driven by the controller (D-pad or stick, A, B, Start, Y) or the keyboard, with quick settings that cycle on A. Settings → Interface picks Automatic (Console whenever a controller is connected), Desktop or Console; an on-screen button switches right away.
- `consolemode://start`, `consolemode://stop` and `consolemode://show` links for automation (Stream Deck, launchers, scripts).

### Beta release
- Pre-release: people on 1.5.0-beta.1 get the notice in the app. People on 1.4.0 don't; to try it, download the files below.

## [1.5.0-beta.1]
### What's new
- Feedback button on the home screen: it opens a GitHub issue prefilled with the app and Windows version, to send suggestions and report bugs.
- The new-version notice shows the release notes in the interface language.
- The installer asks for the language, preselecting the Windows one. Updates made from the app keep the previous choice.

### Fixes
- The tray icon menu items work again.
- The app waits for the game screen to turn on before turning the others off.
- The regular Steam window is no longer mistaken for Big Picture.
- The summary details on the home screen wrap instead of being clipped.
- The one-click shortcut is now named "Console Mode 1 Click".

### Beta release
- This beta is the main download. People on 1.4.0 get the notice in the app: just click **Update now**. Your settings are kept.
- After updating, the app also notifies you about the next betas, in addition to the final 1.5.0.

## [1.4.0]
### What's new
- English (United States) interface, in addition to Brazilian Portuguese. Pick the language in Settings; it switches right away, without restarting the app.

### Fixes
- Resolution names ("Don't change", "(cached)", "(estimated)") and the On/Off buttons now follow the chosen language.
- Cached resolutions no longer lose their "(cached)" label when listed alongside estimated ones.
- The new-version notice shows the first item of the release notes instead of the "What's new" heading.

### How to update
- If you use 1.3.0, you get the notice inside the app: just click **Update now**. The installed version updates itself, and the portable one replaces its own file and reopens.
- Your settings are kept. The language stays Portuguese until you pick **English** in Settings.

## [1.3.0]
### What's new
- Native interface to choose which display to play on and what to do with the others.
- Displays are arranged by their actual position on the desktop.
- Controller navigation, a first-run tutorial, and a confirmation step to help avoid ending up with no picture.
- Settings for resolution, refresh rate, audio, HDR, VRR, and frame rate limit.
- Per-user installer that doesn't require administrator rights, plus a portable version.
- New-version notices from GitHub, with updates for both the installed and portable versions.
