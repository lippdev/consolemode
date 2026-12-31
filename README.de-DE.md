# ![Console Mode](assets/console-mode-cover.svg)

[English](README.md) · [Português (Brasil)](README.pt-BR.md) · [Español](README.es-ES.md) · Deutsch · [Français](README.fr-FR.md) · [Русский](README.ru-RU.md)

**Auf dem Fernseher spielen und danach zum gewohnten Desktop zurückkehren.** Mach deinen Windows-PC mit einem Klick zur **Spielkonsole**: Der Fernseher wird zum Hauptbildschirm, die anderen Bildschirme gehen aus, der Ton wechselt und deine Spieleoberfläche startet. Beende das Spiel und dein Schreibtisch-Setup kommt von selbst zurück.

[**↓ Stabil 1.7.1**](https://github.com/lippdev/consolemode/releases/tag/v1.7.1)　·　[**Beta 5 testen**](https://github.com/lippdev/consolemode/releases/tag/v2.0.0-beta.5)　·　[Offizielle Website](https://filipemoreira.dev/console-mode)

![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%2F%2011-263745?style=flat-square)
[![GitHub Stars](https://img.shields.io/github/stars/lippdev/consolemode?style=flat-square&color=62efbb&label=Stars)](https://github.com/lippdev/consolemode/stargazers)
[![AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-263745?style=flat-square)](LICENSE)
[![Das Projekt auf Ko-fi unterstützen](assets/ko-fi-badge.svg)](https://ko-fi.com/lippdev)

[![Console Mode 2.0 · Demo ansehen](assets/console-mode-2-preview.webp)](assets/console-mode-2.mp4?raw=true)

[▶ Demo ansehen · 1:26 · 1440p](assets/console-mode-2.mp4?raw=true)

## Neu in der Windows-Beta

Mit **F11** schaltest du in Beta 5 das **rahmenlose Vollbild** ein und aus. Unter **System → Darstellung** kannst du den Anzeigemodus wählen. Die App merkt sich deine Auswahl. Neu sind außerdem Japanisch, Koreanisch, vereinfachtes und traditionelles Chinesisch, geführte Touren und ein Feedbackformular.

Hefte aktuelle Steam-Spiele an die Startseite, wechsle mit dem Steuerkreuz zwischen Fenstern und wähle den HDMI-Tonausgang des Fernsehers auch bei deaktiviertem Bildschirm.

> Das Hauptinstallationsprogramm **ersetzt 1.7.1**. Die reguläre Beta von 2.0 kannst du in der App aktualisieren. Wenn du eine Vorschau parallel zu 1.7.1 installiert hast, behalte diese Installation bei, um beide Versionen weiter zu nutzen.

### RAM im Leerlauf

Bei Messungen während der Entwicklung sank der RAM-Bedarf im Leerlauf von rund 200 MB mit C# auf 60 MB mit Rust und GPUI. Die Werte hängen vom System ab.

![RAM im Leerlauf · C# ≈ 200 MB · Rust + GPUI ≈ 60 MB](assets/idle-ram.svg)

### Pläne für Linux

Zuerst kommt Windows. Für Linux wollen wir KDE Plasma mit Wayland auf CachyOS testen. Welche Bildschirme und Controller nutzt du? Schreib uns in [#74](https://github.com/lippdev/consolemode/issues/74).

## Download

Hol dir die neueste stabile Version unter **[Releases](https://github.com/lippdev/consolemode/releases/latest)**:

- **`ConsoleMode-Setup-x64.exe`** (empfohlen): Installation pro Benutzer, ohne Administratorrechte, aktualisiert sich selbst.
- **`ConsoleMode-Portable-x64.exe`**: eine einzelne EXE, die ihre Daten direkt daneben speichert.
- Oder mit winget: `winget install lippdev.ConsoleMode`

Du willst Neues vor allen anderen ausprobieren? Schalte unter System → App „Testversionen erhalten (Beta)“ ein.

Windows 10 oder 11, dazu [Steam](https://store.steampowered.com/) (Big Picture), [Playnite](https://playnite.link/) oder die Xbox-App. [RTSS](https://www.guru3d.com/files-details/rtss-rivatuner-statistics-server-download.html) ist optional, für die FPS-Begrenzung und die FPS-Anzeige.

## So funktioniert es

1. Öffne die App und wähle den Bildschirm, auf dem du spielst. Die anderen gehen aus.
2. Drücke **Jetzt spielen** oder nutze die Desktop-Verknüpfung mit einem Klick. Beim ersten Mal auf einem neuen Bildschirm fragt der Fernseher „Kannst du diesen Bildschirm sehen?“ und setzt alles von selbst zurück, wenn niemand antwortet.
3. Beende Big Picture oder Playnite und alles kehrt zurück: Bildschirme, Ton, Auflösung.

Lieber vom Sofa aus? Wenn die App im Infobereich läuft, halte deine Controller-Tastenkombination gedrückt und es geht von dort los.

Die Controller-Tastenkombinationen wählst du selbst: Anfangs ist keine aktiv, die Tour beim ersten Öffnen zeigt dir, wo du sie festlegst (System → Controller). Keine Taste kann zwei Aktionen auslösen.

| Controller-Tastenkombination | Funktion | Vorschlag |
|---|---|---|
| Deine Kombination zum **Öffnen** halten | Konsolenmodus aus dem Infobereich starten | **Home** (Xbox / PS) |
| Deine Kombination für das **Menü** halten | Menü über dem Spiel: geöffnete Fenster, Dateimanager, Lautstärke, Auflösung, Audio, FPS, HDR, Beenden | **Select + Y** (Create + △) |
| Deine Kombination für **Zurück zum PC** halten | Zurück zum PC | **Start + Select** (Options + Create) |

## Funktionen

- Andere Bildschirme ausblenden durch **Trennen**, **schwarze Bildschirme** oder **DDC/CI**, alles mit den Windows-eigenen APIs: Es werden keine Bildschirm- oder Audio-Tools von Drittanbietern mitgeliefert
- **Auflösung und Bildwiederholrate** pro Bildschirm, **HDR**, **VRR** und eine **FPS-Begrenzung** (RTSS) während du spielst
- **FPS-Anzeige** über dem Spiel (RTSS) als Kachel in drei Größen: Nur FPS, Kompakt (CPU-, GPU- und RAM-Auslastung), Detailliert (Taktraten, GPU-Temperatur und Speicher) oder dein eigenes Layout
- Der Ton geht an den Fernseher (oder einen beliebigen Ausgang) und kommt danach zurück
- [Schaltet den Fernseher ein und wechselt auf den Eingang des PCs](docs/GUIDE.de-DE.md#fernsehersteuerung) (Google TV / Android TV über das Netzwerk) und kann bei der Rückkehr zum PC einen Befehl ausführen, bevor er in den Standby wechselt
- Blendet auf Wunsch die **Desktopsymbole** während der Sitzung aus und stellt bei der Rückkehr zum PC ihre vorherige Sichtbarkeit wieder her
- Startet **Steam Big Picture**, **Playnite im Vollbild** oder den **Xbox-Modus** und minimiert Steam in den Infobereich, wenn du zum PC zurückkehrst
- **Sitzungsmenü** über dem Spiel: geöffnete Fenster wechseln oder schließen, Lautstärke, Auflösung, Audio, FPS und HDR ändern, den Mauszeiger ausblenden oder mit dem Controller steuern und deine Dateien mit [ControlFS](https://github.com/nextestudios/ControlFS) und das Web mit [JoyChromium](https://github.com/lippdev/joychromium) durchsuchen
- Eine Oberfläche im Stil einer Konsole, gemacht für den Fernseher, die auch mit Maus und Tastatur funktioniert (Vollbild, Xbox- und PlayStation-Controller, Registerkarten mit LB/RB, ein eigenes Hintergrundbild oder deine Steam-Cover als Hintergrund), mit einer geführten Tour beim ersten Öffnen
- Automatisierung mit den Links `consolemode://start` / `stop` / `menu` (Stream Deck, Skripte) und einer [lokalen Steuerungs-API](docs/GUIDE.de-DE.md#lokale-steuerungs-api)
- Englisch, Portugiesisch, Spanisch, Deutsch, Französisch und Russisch

Was in jeder Version neu ist, steht im [CHANGELOG.en-US.md](CHANGELOG.en-US.md) (auf Englisch).

## Mehr

- [Anleitung](docs/GUIDE.de-DE.md): Modi und Wiederherstellung, Steuerungs-API, HDR/VRR/FPS, Fehlerbehebung
- **Feedback:** die Schaltfläche „Feedback senden“ neben den Einstellungen in der App oder [dieses Formular](https://github.com/lippdev/consolemode/issues/new?template=feedback.yml). Ein ⭐ hilft anderen Sofa-Spielern, das Projekt zu finden.
- Die Releases sind noch nicht code-signiert, daher warnen Windows SmartScreen oder ein Virenscanner eventuell beim Download; der Quellcode liegt komplett hier.
- **Beim Übersetzen helfen:** siehe [docs/TRANSLATING.md](docs/TRANSLATING.md).
- Die deutsche Oberfläche wurde von [u/Skinner99](https://www.reddit.com/user/Skinner99/) auf Reddit übersetzt.

[Nur GNU Affero General Public License v3.0](LICENSE) · [Hinweise zu Drittanbietern](THIRD_PARTY_NOTICES.md) · [Richtlinie zur Codesignierung](docs/CODE_SIGNING.md)

*Diese Seite ist eine Übersetzung des englischen README. Wenn etwas abweicht, gilt die englische Version als aktuell.*

## Das Projekt unterstützen

Console Mode ist kostenlos. Wenn dir das Spielen am Fernseher damit leichter fällt und du mir einen Kaffee spendieren möchtest, besuche [ko-fi.com/lippdev](https://ko-fi.com/lippdev). Deine Unterstützung hilft mir, die KI-Tools für die Entwicklung der App zu bezahlen.

[![QR-Code zur Unterstützung des Projekts auf Ko-fi](assets/ko-fi-qr.svg)](https://ko-fi.com/lippdev)

## Sterne auf GitHub

[![Sterne auf GitHub](https://api.star-history.com/svg?repos=lippdev/consolemode&type=Date)](https://www.star-history.com/#lippdev/consolemode&Date)
