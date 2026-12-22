# VintageCoder: Release-Auswahl

Hier wird festgelegt, was ein Release enthält. **Häkchen setzen** (`[x]`), dann prüfen und bauen:

```
python3 tools/release.py check                         # Auswahl, Abhängigkeiten, Dateien prüfen
python3 tools/release.py plan                          # zeigt, was ausgeliefert würde
python3 tools/release.py stage --os windows|macos|linux --out build/stage-<os> --build
```

Die Kommandozeile `vcc` mit Assembler, BASIC, Build, Test und dem Sprachserver `vc-lsp` ist **immer** dabei. Entwicklungsstände, Release-Kriterien und Lücken stehen in `STATUS.md`; die Technik (Abhängigkeiten, Dateien je Zeile) in `release/registry.json`. Eine Auswahl gilt für alle drei Betriebssysteme. Die Versionsnummer vergibt nur der Projektinhaber (`CHANGELOG.md`).

**Stand 2026-12-07 (Auswahl für 0.4.0, mit dem Inhaber durchgegangen):** Gewählt (`[x]`) sind C64, Atari 8 Bit, MEGA65, Plus/4 mit C16/116, C128 und VC-20 mit Editoren, Anbindungen und Beispielen, neu auch der echte MEGA65 (in der Oberfläche als „experimentell“ gekennzeichnet; USB-Start vor dem Release am Gerät prüfen). Abgewählt bleiben PET/CBM, der Extraktor und Troxx (0.5.0). Vor dem Release Hugo & Gumbo auf Atari und MEGA65 ansehen. Die Stände sind keine vollständige manuelle Abnahme; was je Paket geprüft wurde, steht in `STATUS.md`. **Am 2026-12-10 erneut in vier Blöcken durchgegangen und unverändert bestätigt** (41 Beispiele; der echte MEGA65 bleibt „experimentell“).

Ausführlich: IDE-Hilfe „Release-Auswahl“ und `docs/release-auswahl.md`; Vorlage für die Release-Notiz: `release/notes-template.md`.

Wählbar sind nur die Zeilen der Tabellen unten (Kennung in Backticks, am Ende das Feld „Release“). Fehlt eine Abhängigkeit, bricht `check` ab und nennt, was anzukreuzen ist.

<!--
Muster einer Zeile (Kommentare werden vom Skript ignoriert):

| Kennung | Inhalt | Stand | Release |
|---|---|---|---|
| `STU-BEISPIEL` | Beschreibung in einer Zeile | Beta | [x] |

- Die Kennung steht in Backticks und genau einmal in dieser Datei und in release/registry.json.
- Angehakt gilt: [x] [X] [ x] [x ] [ X] [X ]. Nicht angehakt: [ ] oder leer.
- Stand: Stabil, Beta, In Arbeit, Spike, Konzept. Gewählte Zeilen unter Beta bricht das Skript ab (Option --allow-unfinished).
- Text außerhalb der Tabellen ist frei.
-->

## 1. Programm

| Kennung | Inhalt | Stand | Release |
|---|---|---|---|
| `IDE-APP` | **Entwicklungsumgebung** `vintagecoder` (Editor, Projektbaum, Debugger, Einstellungen). Ohne sie entsteht ein reines Kommandozeilenpaket. | Stabil | [x] |
| `IDE-UPDATE` | **Update-Prüfung**: sucht auf Wunsch nach einer neuen Version, zeigt die Änderungen und einen Link zur Releaseseite (Einstellungen ▸ Updates, `vcc update`). Kein Laden, kein Installieren. Ohne sie enthält das Paket keinerlei Update-Funktion und baut nie eine solche Verbindung auf. | Beta | [x] |

### Sprachen (immer dabei, nicht wählbar)

Diese Tabelle hat keine Kennungen und keine Häkchen: Beide Sprachen sind in jedem Paket enthalten.

| Sprache | Oberfläche und `vcc` | Hilfe und Handbücher | Beispielprojekte |
|---|---|---|---|
| Deutsch | vollständig | Original | Original |
| Englisch | vollständig | übersetzt, Handbuchbilder in Englisch | englische Fassung unter `examples/en` |

„Automatisch“ folgt der Sprache des Betriebssystems: bei Deutsch erscheint Deutsch, sonst Englisch. Umschalten lässt sich über das Sprachmenü, die Befehlspalette und die Einstellungen; die Umgebungsvariable `VC_LANG` (`de`, `en`) überstimmt die Wahl. Die Pseudo-Sprache zum Prüfen gibt es nur in Entwicklungsbauten, nicht im Menü der ausgelieferten Anwendung.

## 2. Studios (nur wirksam mit `IDE-APP`)

| Kennung | Studio | Stand | Release |
|---|---|---|---|
| `STU-SPRITE` | Sprites und Player/Missile | Stabil | [x] |
| `STU-CHAR` | Zeichensätze | Stabil | [x] |
| `STU-SCREEN` | Bildschirme | Stabil | [x] |
| `STU-TILES` | Tiles und Screen-Bank | Beta | [x] |
| `STU-PALETTE` | Paletten | Stabil | [x] |
| `STU-TRACKER` | Tracker (SID, POKEY) | Beta | [x] |
| `STU-PLAY` | PLAY-Tracker | Beta | [x] |
| `STU-DISK` | Disk-Studio (D64, D71, D81, ATR) | Stabil | [x] |
| `STU-MEMMAP` | Memory Map | Stabil | [x] |
| `STU-EXTRACT` | Extraktor (PRG/XEX/Speicherabbild → Zeichensätze, Bildschirme) | Konzept | [ ] |

## 3. Anbindungen (Emulatoren und echte Geräte)

Gemeint ist die **Anbindung im Programm** (Erkennung, Parameterkatalog, Einstellungen, Debugger/Test), nicht das Mitliefern der Emulatoren. Emulatoren und ROMs werden nie ausgeliefert.

| Kennung | Anbindung | Stand | Release |
|---|---|---|---|
| `EMU-VICE` | VICE (`x64sc`, `x128`, `xplus4`, `xvic`, `xpet`) | Stabil | [x] |
| `EMU-ATARI800` | atari800 | Stabil | [x] |
| `EMU-ALTIRRA` | Altirra | Beta | [x] |
| `EMU-FUJISAN` | Fujisan | Beta | [x] |
| `EMU-DENISE` | Denise (C64, nur Starten) | Beta | [x] |
| `EMU-XEMU` | Xemu (MEGA65) | Beta | [x] |
| `HW-ULTIMATE` | Ultimate 64/II+ (REST, Datenströme) | Beta | [x] |
| `HW-MEGA65` | MEGA65 echtes Gerät (serieller Monitor) und Netz | Beta | [x] |

## 4. Zielsysteme

| Kennung | Zielsystem | Stand | Release |
|---|---|---|---|
| `SYS-C64` | Commodore 64 | Stabil | [x] |
| `SYS-ATARI` | Atari 8 Bit | Stabil | [x] |
| `SYS-MEGA65` | MEGA65 | Beta | [x] |
| `SYS-PLUS4` | Plus/4 und C16 / 116 (16, 32 oder 64 KB) | Beta | [x] |
| `SYS-C128` | Commodore 128 | Beta | [x] |
| `SYS-VC20` | VC-20 | Beta | [x] |
| `SYS-PET` | PET/CBM (BASIC) | Spike | [ ] |

## 5. Beispielprojekte (je gewähltem Zielsystem)

Ein Beispiel wird nur ausgeliefert, wenn sein Paket **und** das Zielsystem seines Ordners gewählt sind.

| Kennung | Beispiele | Stand | Release |
|---|---|---|---|
| `EX-HELLO` | Hello ASM und Hello BASIC je System (`hello`, `hello_basic`) | Stabil | [x] |
| `EX-JUMPRUN` | Hugo & Gumbo | Stabil | [x] |
| `EX-PRALLBALL` | Prallball für alle sechs Systeme | Stabil | [x] |
| `EX-TROXX` | Troxx für VC-20, C64, Plus/4, Atari und MEGA65 (erst 0.5.0) | Stabil | [ ] |
| `EX-MUENZPFAD` | Münzpfad für C64, waagerecht scrollendes Spiel mit der Scrollbibliothek (erst 0.5.0) | Stabil | [x] |
| `EX-DEMOS` | Bewegbare Figur, Tracker-Musik, Programmtests, Assembler im BASIC, BASIC-Debugger (`figur`, `musik`, `programmtest`, `asm_block`, `asm_im_basic`, `basic_debug`) | Stabil | [x] |
