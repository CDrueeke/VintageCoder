# Testauswahl voll (erzeugt fuer tools/test_release.py, keine Release-Voreinstellung)

| Kennung | Inhalt | Stand | Release |
|---|---|---|---|
| `IDE-APP` | **Entwicklungsumgebung** `vintagecoder` (Editor, Projektbaum, Debugger, Einstellungen). Ohne sie entsteht ein reines Kommandozeilenpaket. | Stabil | [x] |
| `IDE-UPDATE` | **Update-Prüfung**: sucht auf Wunsch nach einer neuen Version, zeigt die Änderungen und einen Link zur Releaseseite (Einstellungen ▸ Updates, `vcc update`). Kein Laden, kein Installieren. Ohne sie enthält das Paket keinerlei Update-Funktion und baut nie eine solche Verbindung auf. | Beta | [x] |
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
| `EMU-VICE` | VICE (`x64sc`, `x128`, `xplus4`, `xvic`, `xpet`) | Stabil | [x] |
| `EMU-ATARI800` | atari800 | Stabil | [x] |
| `EMU-ALTIRRA` | Altirra | Beta | [x] |
| `EMU-DENISE` | Denise (C64, nur Starten) | Beta | [x] |
| `EMU-FUJISAN` | Fujisan | Beta | [x] |
| `EMU-XEMU` | Xemu (MEGA65) | Beta | [x] |
| `HW-ULTIMATE` | Ultimate 64/II+ (REST, Datenströme) | Beta | [x] |
| `HW-MEGA65` | MEGA65 echtes Gerät (serieller Monitor) und Netz | In Arbeit | [ ] |
| `SYS-C64` | Commodore 64 | Stabil | [x] |
| `SYS-ATARI` | Atari 8 Bit | Stabil | [x] |
| `SYS-MEGA65` | MEGA65 | Beta | [x] |
| `SYS-PLUS4` | Commodore Plus/4 und C16 | Beta | [x] |
| `SYS-C128` | Commodore 128 | Beta | [x] |
| `SYS-VC20` | VC-20 | Beta | [x] |
| `SYS-PET` | PET/CBM (BASIC) | Spike | [ ] |
| `EX-HELLO` | Kleinstbeispiele je System (`hello`, `basic_hello`, `basic_native`, `border` …) | Stabil | [x] |
| `EX-JUMPRUN` | Hugo & Gumbo | Stabil | [x] |
| `EX-PRALLBALL` | Prallball für alle sechs Systeme | Stabil | [x] |
| `EX-TROXX` | Troxx für VC-20, C64, Plus/4 und Atari | Stabil | [x] |
| `EX-MUENZPFAD` | Münzpfad für C64 | Stabil | [ ] |
| `EX-DEMOS` | Rasterbalken, Sprites, Musik, Kacheln, Module, Tests | Stabil | [x] |
