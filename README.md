# VintageCoder

Deutsch | [English](README.en.md)

Entwicklungsumgebung für Retro-Rechner mit 6502-Prozessor: Programme in Assembler oder BASIC schreiben, den Build starten, im Emulator oder auf echter Hardware starten und debuggen – dazu Editoren für Sprites, Zeichensätze, Bildschirme, Paletten und Musik.

> **Hinweis.** VintageCoder ist in Entwicklung und enthält mit Sicherheit noch Fehler. Sichere deine Arbeit regelmäßig. Es gibt keine Gewähr, auch nicht für Datenverlust (siehe [Lizenz](#lizenz)).

![VintageCoder im Debug-Modus](docs/handbuch/bilder/ui-modus-debug.png)

## Unterstützte Systeme

| System | Sprachen | Emulator / Hardware |
|---|---|---|
| Commodore 64 | Assembler, BASIC V2 | VICE, Ultimate 64 / II+ |
| Commodore 128 | Assembler, BASIC 7.0 | VICE |
| Commodore 16 / Plus/4 | Assembler, BASIC 3.5 | VICE |
| Commodore VC-20 | Assembler, BASIC V2 | VICE |
| Commodore PET | Assembler, BASIC | VICE |
| Atari 8-Bit (800, XL, XE) | Assembler, Atari BASIC, Turbo BASIC XL | atari800, Altirra (Windows) |
| MEGA65 | Assembler (45GS02), BASIC 65 | Xemu, MEGA65-Hardware |

**MEGA65 am Gerät:** Welche Verbindung du wofür brauchst (am Gerät geprüft, Disketten bisher nur mit einer Zweitkarte):

> **USB braucht einen JTAG-Adapter.** Für die Anbindung per USB muss im MEGA65 ein JTAG-Adapter verbaut sein (z. B. Trenz TE0790-03). Es gelten die gleichen Voraussetzungen wie bei den offiziellen mega65-tools.

| Aufgabe am echten MEGA65 | USB | Ethernet |
|---|---|---|
| Programm laden und starten (F5) | ja | ja (ohne die 16-Byte-Blöcke des USB-Monitors) |
| Debuggen (F6), Haltepunkte, Register, Einzelschritt | ja | nein |
| Diskette auf die SD-Karte kopieren und einhängen | nein | ja |

Beides zusammen geht auch: Starten und Disketten über Ethernet, Debuggen über USB. Einzelheiten stehen in der Hilfe „MEGA65 am Gerät“.

**In den Paketen des nächsten Releases sind C64, Plus/4 (und C16), Commodore 128, VC-20, Atari 8 Bit und MEGA65 enthalten.** PET (Stand Spike: erst Daten, Vorlagen und BASIC-Beispiele) ist im Quelltext vorhanden, aber in der Release-Auswahl ([FEATURES.md](FEATURES.md)) abgewählt und in den Paketen ausgeblendet. Neu dabei ist der Anschluss eines echten MEGA65 über USB oder Ethernet; er ist als experimentell gekennzeichnet. In einem Build aus dem Quelltext ist alles sichtbar (es gibt keine `data/release.json`); die Auswahl steht in [docs/release-auswahl.md](docs/release-auswahl.md). Wie weit die Funktionen geprüft sind, steht in [STATUS.md](STATUS.md). Die Hardware-Beschreibungen (Prozessoren, Chips, Speicherkarten) liegen als JSON-Dateien in `data/`. Neue Systeme lassen sich damit ergänzen, ohne die Programme zu ändern.

## Was VintageCoder kann

- **Editor** mit Syntaxfarben, Vervollständigung, Code-Faltung, Live-Fehlern und Hilfe zum Wort am Cursor (F1).
- **Assembler** mit Makros, Scopes, bedingter Übersetzung, Zyklenzählung und Zyklenbudgets, Segmenten und Bänken. Ausgabe als PRG, BIN, XEX sowie Steckmodule (CRT, CAR).
- **BASIC im Originaldialekt** des Zielsystems, auf Wunsch ohne Zeilennummern (mit Sprungmarken und langen Variablennamen) und mit Umwandlung nach Assembler.
- **Debugger** mit Haltepunkten (auch bedingt), Datenhaltepunkten, Registern, Speicher, Disassembler und Memory Map.
- **Automatische Tests** für Assembler-Projekte: statische Prüfungen und Unterprogramm-Tests im Emulator.
- **Grafik- und Musik-Editoren:** Sprites (auch Atari-PMG), Zeichensätze, Textbildschirme, Tilemaps, Paletten, Tracker für SID und POKEY, PLAY-Tracker für den MEGA65. Export als Assembler, Konstanten, Binärdatei, PRG oder BASIC-DATA.
- **Disk-Editor** für D64, D71, D81 und ATR, auch bootbare Atari-Disketten.
- **Kommandozeile `vcc`** für Build, Tests, Disk-Images und Medien, geeignet für Skripte und CI.
- **Language Server** (`vc-lsp`) für andere Editoren ([Anleitung](docs/sprachserver.md)).
- **Projektassistent** mit Vorlagen und geführter Ersteinrichtung.

Eine bebilderte Anleitung steht im [Handbuch](docs/handbuch/kapitel/) (auch in der Anwendung unter *Hilfe*). Die Funktionsübersicht steht in [FEATURES.md](FEATURES.md), der Entwicklungsstand in [STATUS.md](STATUS.md), die Änderungen im [CHANGELOG](CHANGELOG.md). Wer im Quelltext sucht, beginnt bei [docs/architektur.md](docs/architektur.md).

## Installation

### Fertige Pakete

Die Pakete für Version 0.5.0 gibt es unter [GitHub ▸ Releases](https://github.com/CDrueeke/VintageCoder/releases) (Tag `v0.5.0`) und auf der [Webseite des Projekts](https://vintagecoder.drueeke.de/). Zu jedem Release gehört eine Datei `SHA256SUMS` zum Prüfen der Downloads.

| System | Paket | Voraussetzung |
|---|---|---|
| macOS | `.dmg` | Apple-Chip (arm64) |
| Windows | `Setup.exe` | 64 Bit (x86_64); getestet unter Windows 11 |
| Debian, Ubuntu | zwei `.deb` (Kommandozeile und Oberfläche) | Debian 13 oder neuer, Ubuntu 24.04 oder neuer, x86_64 |
| Fedora, openSUSE | zwei `.rpm` | Fedora 45 oder neuer, openSUSE Tumbleweed, x86_64 |
| andere Linux-Systeme | `.tar.gz` | x86_64, glibc 2.39 oder neuer |

**Nicht unterstützt:** Intel-Macs sowie ARM-Rechner unter Windows und Linux. Dafür gibt es keine Pakete; ein Build aus dem Quelltext ist dort ungeprüft.

> **Die Pakete sind nicht signiert.** Windows und macOS warnen deshalb beim ersten Start:
> - **macOS:** im Ordner „Programme“ mit der rechten Maustaste auf VintageCoder klicken, **Öffnen** wählen und im Dialog noch einmal **Öffnen** (neuere macOS-Versionen: *Systemeinstellungen ▸ Datenschutz & Sicherheit ▸ Trotzdem öffnen*).
> - **Windows (SmartScreen):** **Weitere Informationen ▸ Trotzdem ausführen**.
> - **Linux:** die `.deb`- und `.rpm`-Pakete sind ebenfalls nicht signiert; `zypper` fragt oder braucht `--allow-unsigned-rpm`.
>
> Prüfe Downloads mit `SHA256SUMS` und lade nur aus dem offiziellen Release oder von der Website. Weitere Schritte und die Installation je System stehen im Handbuch, Kapitel [Installation und Ersteinrichtung](docs/handbuch/kapitel/00-installation.md). Der Stand der Prüfung: Die Linux-Pakete wurden in frischen Containern und auf einer Ubuntu-24.04-Testmaschine mit Desktop geprüft (Ton und Wayland nicht); das Windows-Setup ist unter Windows 11 geprüft; das macOS-Paket ist nur teilweise geprüft (siehe [STATUS.md](STATUS.md)).

### Build aus dem Quelltext

Nötig sind die [Rust](https://rustup.rs)-Toolchain, und zwar in Version **1.95 oder neuer** (die höchste Mindestversion der Abhängigkeiten laut `cargo metadata`; Build und Tests laufen mit der jeweils aktuellen stabilen Version), sowie `git`.

```bash
git clone https://github.com/CDrueeke/VintageCoder.git
cd VintageCoder
cargo build --release
cargo run --release -p vc-gui -- examples/c64/hello     # Oberfläche mit einem Beispielprojekt (die Datei heißt `target/release/vintagecoder`)
./target/release/vcc asm examples/c64/hello/hello.asm -o hello.prg   # Kommandozeile
```

- **macOS:** die Kommandozeilenwerkzeuge von Apple (das Terminal bietet sie beim ersten Aufruf von `git` oder `cc` zur Installation an), sonst nichts Besonderes.
- **Windows:** Rust mit der MSVC-Toolchain (die Build-Tools von Microsoft mit der Arbeitslast „Desktopentwicklung mit C++“). Unter Windows heißen die Programme `vintagecoder.exe` und `vcc.exe` in `target\release\`.
- **Linux (Debian, Ubuntu, Fedora, openSUSE; X11 und Wayland):** zusätzlich ein C-Compiler, `pkg-config` und einige Entwicklungsbibliotheken (ALSA, xkbcommon, Wayland, X11, OpenGL/EGL); die Paketnamen je Distribution stehen in der [Linux-Hilfe](crates/vc-ide/help/linux.md).

Die Installationspakete selbst werden mit `python3 tools/release.py` zusammengestellt (siehe [docs/release-auswahl.md](docs/release-auswahl.md)); für Endanwender ist das nicht nötig.

### Emulatoren und ROMs

Zum Starten und Debuggen braucht man einen Emulator, der unter *Einstellungen ▸ Zielsysteme* eingetragen wird: [VICE](https://vice-emu.sourceforge.io) (für den Debugger unter Windows ab Version 3.10), [atari800](https://atari800.github.io), [Altirra](https://www.virtualdub.org/altirra.html) oder [Xemu](https://github.com/lgblgblgb/xemu). Die Pakete enthalten keine Emulatoren.

**ROMs:** VintageCoder liefert keine Original-ROMs mit und lädt keine herunter. Wer sie braucht (zum Beispiel für Emulatoren oder Original-Zeichensätze), legt eigene Abbilder in den ROM-Ordner, ein Assistent hilft dabei.

## Kommandozeile und Sprachserver

`vcc` bietet Build, Tests, Disk-Images und Medien für Skripte und CI; alle Befehle stehen in [docs/cli.md](docs/cli.md). Der Sprachserver `vc-lsp` liefert Editor-Funktionen (Fehler, Vervollständigung, Hover, Gehe zu Definition) über das Language Server Protocol; Einbinden in andere Editoren: [docs/sprachserver.md](docs/sprachserver.md).

## Mitwirken und Fehler melden

Fehler und Wünsche gern als [Issue](https://github.com/CDrueeke/VintageCoder/issues) oder per E-Mail an <vintagecoder@drueeke.de>; in der Anwendung bereitet *Hilfe ▸ Feedback senden …* (oder `vcc feedback`) eine Mail mit Version und Systemangaben vor, abgeschickt wird sie nur von dir. Pull Requests sind willkommen, aber nicht garantiert angenommen: siehe [CONTRIBUTING.md](CONTRIBUTING.md). Sicherheitslücken bitte nicht öffentlich melden: [SECURITY.md](SECURITY.md).

Die frühere Entwicklungsgeschichte ist nicht Teil dieses Repositorys; es enthält Releasestände.

## Beispiele

Unter [`examples/`](examples/) liegen lauffähige Projekte für alle Systeme, etwa Rasterbalken, Sprites, Musik, Steckmodule und BASIC-Programme. Jedes ist ein eigener Ordner mit `.vcprj` und lässt sich direkt öffnen.

## Entstehung

VintageCoder entsteht mit starker KI-Unterstützung: Der Quelltext wird weitgehend von einer KI geschrieben, Konzept, Entscheidungen, Tests und Freigaben liegen beim Projektinhaber.

## Lizenz

VintageCoder steht unter der **GNU General Public License, Version 3 oder später** ([LICENSE](LICENSE)), ohne Gewährleistung. Was du mit VintageCoder, mit der Sprache VCASM und mit den erzeugten Dateien tun darfst, steht in [LICENSING.md](LICENSING.md). Systemdateien (`data/sys/`), Vorlagen (`data/templates/`) und Beispielprojekte (`examples/`) stehen unter der **MIT-No-Attribution-Lizenz (MIT-0)** ([LICENSES/MIT-0.txt](LICENSES/MIT-0.txt)). Das Logo (`branding/`) und der Name „VintageCoder“ sind von der GPL ausgenommen (Einzelheiten in [LICENSING.md](LICENSING.md)).

## Danksagungen

VintageCoder enthält Teile anderer Projekte, unter anderem:

- **Raster Music Tracker (RMT-Player)** in den Atari-Beispielen: Radek Štěrba / Raster / C.P.U. 2002–2009, weitergeführt von Vin Samuel und Peter Dell, GPL v3, [Quelle](https://github.com/raster-atari-org/RASTER-Music-Tracker).
- **JetBrains Mono** ([Schrift](https://github.com/JetBrains/JetBrainsMono)), **CodeMirror** ([Editor](https://codemirror.net)), **Project Fluent** ([Texte](https://projectfluent.org)), **Tauri** ([Anwendungsrahmen](https://tauri.app)) und die Rust-Bibliotheken.
- Die Emulatoren, die VintageCoder startet und die der Anwender selbst installiert: [VICE](https://vice-emu.sourceforge.io), [atari800](https://atari800.github.io), [Altirra](https://www.virtualdub.org/altirra.html), [Fujisan](https://github.com/pedgarcia/fujisan) und [Xemu](https://github.com/lgblgblgb/xemu); dazu **MEGA65 core** als Quelle technischer Daten.

Die vollständige Liste mit Urhebern und Lizenzen steht in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Website: <https://vintagecoder.drueeke.de>
