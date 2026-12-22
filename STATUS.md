# VintageCoder: Entwicklungsstand

Stand: 2026-12-21 · Version im Quelltext: **0.5.0** (noch nicht veröffentlicht; veröffentlicht ist 0.4.0 seit 2026-12-11). Entwicklungszweig: `claude/0.5.0`. Die Oberfläche ist die Tauri-Oberfläche (`ui/` und `crates/vc-shell`, seit 0.3.0), Deutsch und Englisch.

Was in ein Release kommt, wird **nur in `FEATURES.md`** angehakt. Diese Datei hat keine Häkchen: sie führt die Stände der wählbaren und der festen Bestandteile, die Release-Kriterien und die bekannten Lücken. Die Versionsnummer vergibt ausschließlich der Projektinhaber; Änderungen folgen dem Entwicklungsstand (`CHANGELOG.md`, Abschnitt „Unveröffentlicht“).

## Stand der nächsten Version (0.5.0, noch nicht veröffentlicht)

**Neu gegenüber 0.4.0** (Einzelheiten im `CHANGELOG.md`, Abschnitt „0.5.0“): Rahmen der Oberfläche und Lauf-Gruppe in der Kopfzeile; Debugger-Umbau (Lesbarkeit, Bild, Takte, Rückblick, Rasterzeilen-Haltepunkt, Zeitlupe mit aktueller Zeile); BASIC-Debugger (Schnitt A, experimentell); Register-Designer; geführte Tour; scrollende Karten mit Map-Editor und Beispiel Münzpfad; abdockbare Fenster (Hilfe, Code-Editoren, Hex, Speicherkarte, Register-Designer, Debugger); Denise als C64-Emulator; ToDo-Anmerkungen und frei wählbare Syntaxfarben; DATA-Loader (**experimentell**); Systemreferenzen C64, MEGA65 und Atari 8-Bit; Beispiele als Arbeitskopie.

**Handprüfung am Mac (Inhaber, 2026-12-21):** Fenster-Liste (ohne zweiten Monitor, kleinen Bildschirm, Windows, Mint), Rahmen und Lauf-Gruppe (alle Schritte), Debugger-Umbau (ohne die Schritte für VICE vor 3.10), Denise (alle Schritte), DATA-Loader nur für den C64.

**Noch ungeprüft:** zweiter Monitor, kleiner Bildschirm, Windows und Mint (X11 und Wayland) für die neuen Fenster; DATA-Loader für C128, MEGA65, Plus/4, C16, VC-20, PET und Atari; Debugger mit VICE vor 3.10; MEGA65 und Ultimate am Gerät (nur auf Wort des Inhabers); Windows- und macOS-Pakete sowie Linux-Pakete aus dem Endstand (werden erst zum Release gebaut).

**Pakete:** Windows und Linux x86_64, macOS arm64, alle unsigniert; Intel-Macs sowie ARM unter Windows und Linux werden nicht unterstützt. Linux-Pakete nur aus `git archive` bauen (Zeilenenden); Prüfung mit `tools/linux-package-test.sh`, Mint in X11 und Wayland.

**Ablauftests:** Mac: alle bis auf `e2e-kopf` unter Linux (ein Schritt „Fokus zurück am ⋯-Knopf“ bei 1440×900, Zoom 1; bekannte Linux-Einschränkung, Mac 286/0). Windows-Sitzung (Docker, Linux) am Stand 740918c5: alle Skripte grün außer dieser einen.

**Bekannte Einschränkungen:** keine Signierung und Beglaubigung (Windows SmartScreen und macOS Gatekeeper warnen). Die MEGA65-Hardware und der BASIC-Debugger bleiben experimentell; USB-Disketten sind bis zur Geräteabnahme gesperrt. Das Debuggen mit Xemu geht unter macOS nicht (Absturz in Xemu). `#asm` läuft am MEGA65 mit den Open ROMs nicht.

## Entwicklungsstände

| Stand | Bedeutung |
|---|---|
| **Stabil** | Umgesetzt, durch Tests abgedeckt und praktisch geprüft (Emulator oder Gerät). Für ein Release geeignet. |
| **Beta** | Umgesetzt und getestet, aber nur teilweise praktisch geprüft oder mit bekannten Lücken. Release mit Hinweis möglich. |
| **In Arbeit** | Teilweise umgesetzt oder auf einem Entwicklungszweig, noch nicht im Hauptzweig vollständig. |
| **Spike** | Machbarkeitsversuch, nicht für Anwender gedacht. |
| **Konzept** | Nur geplant (Idee oder Entwurf), noch keine Umsetzung. |
| **Zurückgestellt / verworfen** | Bewusst nicht verfolgt. |

Wo „geprüft“ steht, ist gemeint, was in der Entwicklung wirklich ausprobiert wurde. Alles andere ist nur durch automatische Tests abgedeckt.

**Hinweis zur Einstufung:** Die Stände beruhen auf den Berichten der Entwicklung, den Tests und dem Quellstand. Sie sind keine vollständige manuelle Abnahme jeder Funktion. Der Projektinhaber korrigiert sie, wo sein eigener Eindruck abweicht. Die Spalte „Stand“ in `FEATURES.md` ist maßgeblich für die Prüfung durch `tools/release.py`.

## Release-Kriterien

| # | Kriterium | Geprüft von |
|---|---|---|
| 1 | `cargo build --workspace` ohne Fehler und ohne Warnungen, `cargo test --workspace` grün. | CI, von Hand |
| 2 | Feature hat eine Hilfeseite oder einen Abschnitt in der Hilfe und einen Eintrag im `CHANGELOG.md`. | von Hand |
| 3 | Mindestens ein Beispielprojekt oder Test zeigt das Feature. | `release.py check` (warnt, wenn ein Zielsystem ohne Beispiel gewählt ist) |
| 4 | Stand mindestens **Beta**; gewählte Zeilen unter Beta werden nicht ausgeliefert (Ausnahme: `--allow-unfinished`, im Bericht markiert). | `release.py check` und `stage` |
| 5 | Installer/Paket für das Betriebssystem (Windows: Inno Setup, macOS: Programmpaket (`.dmg`), Linux: Archiv `tar.gz`, `.deb`, `.rpm`). | `release.py stage` und Installer |

## So wird ein Release zusammengestellt

1. Stände prüfen und in `FEATURES.md` aktualisieren; in der Spalte „Release“ anhaken.
2. `python3 tools/release.py check` (Fehler beheben), `plan` ansehen.
3. `python3 tools/release.py stage --os <system> --out build/stage-<system> --build`; der Installer packt nur noch dieses Staging ein (`installer/vintagecoder.iss`, `installer/build-macos.sh`, `installer/linux/`).
4. `release-report.md` im Staging lesen: Warnungen und „Hinweise für die Release-Notizen“ gehören in die Release-Notiz (zusammen mit `CHANGELOG.md`).
5. Installer je Betriebssystem einmal von Hand starten (Prüfschritt, den das Skript nicht ersetzt). Versionsnummer und Tag legt der Projektinhaber fest.

## Hinweise zu den wählbaren Bestandteilen

Die Stände dazu stehen in `FEATURES.md`.

| Kennung | Hinweise |
|---|---|
| `IDE-APP` | Fasst die früheren Bestandteile `IDE-*` zusammen (siehe unten). |
| `SYS-C64` | Referenzsystem, am längsten in Arbeit. Hugo & Gumbo läuft. Enthält Assembler, BASIC V2, VICE, Ultimate 64, Editoren, Beispiele. |
| `SYS-ATARI` | 400/800/XL/XE, PAL/NTSC: Assembler (`xex`), Atari BASIC, Turbo-BASIC XL, ANTIC/GTIA/POKEY, Player/Missile, RMT. atari800 und Altirra (Altirra-Katalog 32 Parameter, nur 5 praktisch geprüft); Debugging nur mit atari800 und eingeschränkt (ein Haltepunkt). |
| `SYS-MEGA65` | Assembler (45GS02), BASIC 65, Xemu, Zeichensätze, Hugo & Gumbo (VIC-II-Modus). Echte Hardware experimentell (siehe `HW-MEGA65`). VIC-IV-Vollfarb-Modus im Beispielspiel nicht begonnen. |
| `SYS-PLUS4` | TED, BASIC 3.5, `xplus4`. Hugo & Gumbo in `xplus4` geprüft. Zeichen-Sprites farblich ungenau. |
| `SYS-C128` | BASIC 7.0, VDC-Zeichensätze, `x128`. Beispiele `hello`, `hello_basic`, `figur`, `prallball`, `prallball_vdc`. Weniger praktisch geprüft als der C64. |
| `SYS-VC20` | Wählbarer Speicherausbau, BASIC V2, `xvic`. Tabellen laut Zieldaten „aus der Doku übernommen, unverifiziert“. |
| `SYS-PET` | Zieldaten, Vorlagen und BASIC-Beispiele; **nicht gewählt**, in den Paketen ausgeblendet. |
| `STU-SPRITE` | Import: SPD-Format, Rohdaten. |
| `STU-TILES` | Tiles und Screen-Bank. |
| `STU-TRACKER` | Tracker-Knistern noch nicht abschließend geprüft; TED-Export nicht umgesetzt. Chips: SID, POKEY, 4× SID MEGA65. |
| `STU-DISK` | D64, D71, D81 (Abgleich mit `c1541`), ATR mit DOS 2.0S, DOS 2.5 und MyDOS. |
| `STU-EXTRACT` | Geplant, noch nicht umgesetzt. |
| `EMU-VICE` | VICE vollständig (Debugger, Datenhaltepunkte); auf macOS geprüft. |
| `EMU-ATARI800` | Debugging eingeschränkt. |
| `EMU-ALTIRRA` | Parameterkatalog nur teilweise gegen das Programm geprüft. |
| `EMU-XEMU` | Parameterkatalog; ROM-Schalter nicht überall praktisch geprüft. |
| `HW-ULTIMATE` | Am echten Gerät geprüft (Ultimate 64 II, Firmware 3.14d); ohne Register/Einzelschritt/Haltepunkte. Datenströme (früher `BLD-STREAMS`, In Arbeit): Grundlage umgesetzt; Windows-Firewall-Abfrage beim UDP-Empfang noch offen. |
| `HW-MEGA65` | Experimentell. Am Gerät geprüft (R6, Core 0.97, ROM 920413): Starten und Debuggen über USB und Starten über Ethernet von Windows und macOS, beide Wege zusammen von Windows, Disketten auf einer SD-Zweitkarte von macOS. Offen: Linux. USB braucht einen JTAG-Adapter im Gerät. |
| `EX-JUMPRUN` | C64, Atari, Plus/4 und MEGA65. |
| `EX-DEMOS` | `figur`, `musik`, `programmtest`, `asm_block`, `asm_im_basic`. |

## Bestandteile ohne Auswahl (immer dabei)

Diese Bestandteile gehören zur IDE oder zur Kommandozeile und sind nicht wählbar. Das Betriebssystem ist keine Auswahl: es ergibt sich aus `stage --os`.

| Kennung | Bestandteil | Stand | Hinweise |
|---|---|---|---|
| `IDE-EDITOR` | Quelltext-Editor: Syntaxfarben, Falten, Vervollständigung, Hover, Live-Fehler (`vc-lsp`), Gehe zu Definition | Stabil | Assembler und BASIC. |
| `IDE-LAYOUT` | Bereiche der Arbeitsfläche mit Ziehen, Einklappen, Maximieren und Zen-Modus; Layout wird gemerkt | Stabil | Siehe „Oberfläche“ unten. |
| `IDE-WINDOWS` | Fenstersteuerung; Hilfe, Code-Editoren, Hex, Speicherkarte, Register-Designer und Debugger lassen sich in eigene Fenster lösen | Beta | Am Mac von Hand geprüft; zweiter Monitor, kleiner Bildschirm, Windows und Linux offen. |
| `IDE-DESIGN` | Designsystem (dunkel, hell, hoher Kontrast), eingebettete Schriften Inter und JetBrains Mono; Beschreibung in `DESIGN.md` | Stabil | Kennung unverändert. |
| `IDE-WELCOME` | Startseite, Dialog „Neues Projekt“, Befehlspalette, Bereich Projekt | Stabil | |
| `IDE-SETTINGS` | Einstellungen: Ziele und Hardware, ROMs, Aussehen, Editor, Toolchain, Sicherung, Update | Stabil | |
| `IDE-ARGS` | Kommandozeilen-Parameter der Emulatoren als Schalter/Auswahl mit Platzhaltern (englische Namen) | Beta | Katalog `data/args/`; Altirra nur teilweise gegen das Programm geprüft. Kommt mit jeder gewählten Emulator-Anbindung. |
| `IDE-ABOUT` | Seite „Über VintageCoder“ (Version, Lizenz, Danksagung) | Beta | In der IDE vorhanden (Hilfe ▸ Über VintageCoder), nicht auf allen Systemen praktisch geprüft. |
| `IDE-WIZARD2` | Willkommensfenster und Konfigurationsassistent (Schnell- und Vollweg, Wiederaufruf) | Beta | Unter Linux und Windows noch nicht ausgiebig praktisch geprüft. |
| `IDE-MAC` | macOS: native Menüleiste, eigene Titelleiste | Stabil | |
| `IDE-WIN` | Windows: Installer, `%APPDATA%`-Einstellungen, Pfade | Beta | Tastenkürzel, Projekte mit Umlauten und Start in den Emulatoren in Entwicklungsbauten geprüft; das 0.4.0-Paket noch nicht. |
| `IDE-LINUX` | Linux (Debian, Ubuntu, Fedora, openSUSE; X11 und Wayland) | Beta | Pakete `.deb`, `.rpm` und `tar.gz` (x86_64); Stand der Prüfung siehe oben. Ton und MEGA65-Hardware nicht geprüft. |
| `ASM-CORE` | Eigener Assembler `vc-asm` (VCASM 1.0): Mehrpass, Scopes, Makros, `.if`, `.repeat`, `.include`, Pseudo-PC, Listing, Illegals | Stabil | Beispiele der Hilfe werden beim Testen übersetzt. |
| `ASM-CYCLES` | `.cycles` (statische Zyklenzählung), Zyklenbudget mit Warnung | Stabil | Messung im Emulator nur C64 (PAL). |
| `ASM-BASICSTUB` | `.basicstub` mit Startadresse des Zielsystems ohne `.org` | Stabil | W204, E218. |
| `ASM-45GS02` | 45GS02-Befehle (MEGA65) | Beta | Hinweis für die Release-Notizen. |
| `ASM-CART` | Module/Cartridges: C64 Normal, Ocean, Magic Desk, EasyFlash u. a.; Atari-Module; VC-20 | Beta | Mehrere Typen, wenig auf echter Hardware geprüft. Hinweis für die Release-Notizen. |
| `BAS-NATIVE` | Natives BASIC `.bas` ohne Zeilennummern: Labels `@name`, `#include`, `#asm`, Dialekte CBM V2, 3.5, 7.0, 65, Atari BASIC, Turbo BASIC XL | Stabil | Tokenizer byte-identisch mit `petcat`; Atari BASIC am ROM abgeglichen. |
| `BAS-LONGNAMES` | Lange Variablennamen (automatische Kürzung je Dialekt, `#longnames` erzwingt sie) | Beta | Der Debugger nutzt die Zuordnung noch nicht. |
| `BAS-B2A` | `basic2asm`: BASIC in Assembler übersetzen | In Arbeit | C64, C128, Plus/4, Atari; MEGA65 ohne Fließkomma. Kommandozeile und Bauoption `convert`, kein Befehl in der Oberfläche. Hinweis für die Release-Notizen. |
| `BAS-SBAS` | Strukturiertes BASIC `.sbas` | Zurückgestellt / verworfen | Build abgeschaltet. |
| `STU-TILELIB` | Assembler-Bibliothek für Tiles: `tile_put`, `tile_draw`, `screen_select`, `screen_draw` (C64, Atari, Plus/4, VC-20, C128, MEGA65) | Beta | Liegt unter `data/sys/`, gehört zur Kommandozeile. Tests statisch und VICE/atari800; MEGA65 ohne Emulatorlauf. |
| `STU-ROMS` | ROM-Verzeichnis und -Oberfläche: Suche, Erkennung, Import aus VICE, Assistent, Ersatzschrift | Beta | Folgt den Emulator-Anbindungen. VICE auf macOS geprüft; Xemu/Altirra/atari800 mit ROM-Schaltern nicht überall praktisch geprüft; Oberfläche optisch teils noch zu korrigieren. |
| `BLD-BUILD` | Projektbau (`.vcprj`): Quellen, Export, Disk-Image, Fehlerliste, Speicherkarte | Stabil | |
| `BLD-DEBUG` | Debugger: Register, Flags, Disassembler, Speicher, Haltepunkte (bedingt, Treffer zählen), Datenhaltepunkte (VICE) | Stabil | Fähigkeit der Emulator-Anbindungen: VICE vollständig; atari800 eingeschränkt. |
| `BLD-TEST` | `vcc test`: statische Prüfungen (Größe, Zeropage, Überlappung, Zyklen), Emulator-/Trap-Tests | Beta | Emulator-Tests nur mit VICE für C64. |
| `DOC-HELP` | Hilfe in der IDE (F1, Suche) und zwei Handbücher (Anwenderhandbuch, VCASM-Entwicklerhandbuch), Deutsch und Englisch | Stabil | |
| `DOC-WEB` | Website `vintagecoder.drueeke.de` mit Doku und Screenshots | Stabil | Live. Außerhalb des Pakets. |

## Oberfläche

Die Oberfläche `vintagecoder` kommt aus `ui/` (Svelte) und `crates/vc-shell` (Tauri). Hauptbereiche: Startseite, Projekt, Code, Grafik, Musik, Daten und Debug. Offene Punkte stehen in `docs/befehle-ohne-funktion.md`; der Vergleich mit der früheren Oberfläche in `docs/paritaetsmatrix-0.3.0.md` (Stand 0.3.0).

Die frühere Iced-Oberfläche (`crates/vc-gui` mit `vc-gui-ui` und `vc-gui-editor`) ist eingefroren: Sie liegt noch im Quelltext, wird aber nicht ausgeliefert. Die noch ältere egui-Oberfläche `vc-app` ist entfernt (nur Git-Historie).

## Ausblick und Verworfenes

| Kennung | Thema | Stand | Hinweise |
|---|---|---|---|
| `SYS-OTHER` | Weitere 8-Bit-Systeme (Atari 2600/5200/7800, NES, BBC Micro, Apple II …) | Konzept | Geplant, gestaffelt, noch nicht entschieden. `data/sys/vcs2600` wird nie ausgeliefert (Regel `never` in der Registry). |
| – | Z80-Systeme, Amiga, Atari ST | Zurückgestellt / verworfen | Entscheidung des Projektinhabers. |

## Release-Auswahl: Stand der Umsetzung

Bedienung: IDE-Hilfe „Release-Auswahl“ und `docs/release-auswahl.md`; Vorlage für die Release-Notiz: `release/notes-template.md`.

Umgesetzt (Stand 2026-11-12):

- `FEATURES.md` als Auswahl, `release/registry.json`, `tools/release.py` (`check`, `plan`, `stage`, `bootstrap`, `package`); die Installer packen das Staging.
- Editoren und Anbindungen werden zur Laufzeit ausgeblendet (`vc_ide::features`, `data/release.json`, `VC_RELEASE`), der Emulator-Katalog ersetzt feste Abfragen.
- Zielsysteme sind robust gegen fehlende Targets; Tests und CI prüfen je Testauswahl ein Staging (`tools/ci_staging.py`).
- Hilfeseite, `docs/release-auswahl.md` und Vorlage für die Release-Notiz; Linux-Pakete `.deb` und `.rpm` (zusätzlich `tar.gz`), gebaut und in Containern getestet.

Die Auswahl wirkt in `vintagecoder` und `vcc` gleichermaßen. Nicht gewählt heißt: nicht erreichbar, aber nicht aus der Programmdatei entfernt.

## Bekannte Lücken und offene Punkte

- Die macOS-, Windows- und Linux-Pakete von 0.5.0 sind noch nicht gebaut oder geprüft.
- Linux: Ton und MEGA65-Hardware nicht geprüft; das `tar.gz` ohne dokumentierte Prüfung.
- Keine Signierung (Windows, macOS), keine Pakete für Intel-Macs sowie ARM unter Windows und Linux, kein AppImage, keine Paketquellen.
- MEGA65: Hardware experimentell (siehe `HW-MEGA65`).
- Debugger der Ultimate 64 / II+ am Gerät nicht geprüft.
- BASIC-Debugger experimentell: nur C64, BASIC V2, VICE 3.10 unter macOS.
- Doppelklick auf `.vcpack` noch nicht mit installierten Paketen geprüft.
- Altirra-Katalog nur teilweise gegen das Programm geprüft.
- `data` hinter `#asm` gibt es auf C128, Plus/4, C16 und VC-20 noch nicht.
- DATA-Loader: experimentell; von Hand nur für den C64 geprüft.
- Unter Linux schlägt ein Schritt von `e2e-kopf` fehl.
- „BASIC in Assembler umwandeln“ gibt es nicht als Befehl der Oberfläche.
- Geplant, ohne Umsetzung: Extraktor, weitere 8-Bit-Systeme.
- Release-Auswahl: Abgewähltes ist ausgeblendet, nicht aus dem Programm entfernt (`VC_RELEASE=all` oder das Löschen von `data/release.json` bringt es zurück); geteilte Datendateien nennen auch nicht gewählte Systeme.

## Linux-Pakete

Je Distribution zwei Pakete (`vintagecoder-cli` für die Kommandozeile und `vintagecoder` für die Oberfläche) und dazu ein `tar.gz`: Debian 13, Ubuntu 24.04, Fedora 45 und openSUSE Tumbleweed (x86_64). Der Stand der Prüfung steht oben unter „Stand der nächsten Version“. Die Dateien werden zum Herunterladen angeboten.
