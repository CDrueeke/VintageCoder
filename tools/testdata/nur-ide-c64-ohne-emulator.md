# Testauswahl nur-ide-c64-ohne-emulator (erzeugt fuer tools/test_release.py, keine Release-Voreinstellung)

| Kennung | Inhalt | Stand | Release |
|---|---|---|---|
| `IDE-APP` | **Entwicklungsumgebung** `vintagecoder` (Editor, Projektbaum, Debugger, Einstellungen). Ohne sie entsteht ein reines Kommandozeilenpaket. | Stabil | [x] |
| `IDE-UPDATE` | **Update-Prüfung**: sucht auf Wunsch nach einer neuen Version, zeigt die Änderungen und einen Link zur Releaseseite (Einstellungen ▸ Updates, `vcc update`). Kein Laden, kein Installieren. Ohne sie enthält das Paket keinerlei Update-Funktion und baut nie eine solche Verbindung auf. | Beta | [x] |
| `STU-SPRITE` | Sprites und Player/Missile | Stabil | [x] |
| `STU-CHAR` | Zeichensätze | Stabil | [x] |
| `STU-SCREEN` | Bildschirme | Stabil | [x] |
| `STU-TILES` | Tiles und Screen-Bank | Beta | [ ] |
| `STU-PALETTE` | Paletten | Stabil | [x] |
| `STU-TRACKER` | Tracker (SID, POKEY) | Beta | [x] |
| `STU-PLAY` | PLAY-Tracker | Beta | [ ] |
| `STU-DISK` | Disk-Studio (D64, D71, D81, ATR) | Stabil | [ ] |
| `STU-MEMMAP` | Memory Map | Stabil | [ ] |
| `STU-EXTRACT` | Extraktor (PRG/XEX/Speicherabbild → Zeichensätze, Bildschirme) | Konzept | [ ] |
| `EMU-VICE` | VICE (`x64sc`, `x128`, `xplus4`, `xvic`, `xpet`) | Stabil | [ ] |
| `EMU-ATARI800` | atari800 | Stabil | [ ] |
| `EMU-ALTIRRA` | Altirra | Beta | [ ] |
| `EMU-DENISE` | Denise (C64, nur Starten) | Beta | [ ] |
| `EMU-FUJISAN` | Fujisan | Beta | [ ] |
| `EMU-XEMU` | Xemu (MEGA65) | Beta | [ ] |
| `HW-ULTIMATE` | Ultimate 64/II+ (REST, Datenströme) | Beta | [ ] |
| `HW-MEGA65` | MEGA65 echtes Gerät (serieller Monitor) und Netz | In Arbeit | [ ] |
| `SYS-C64` | Commodore 64 | Stabil | [x] |
| `SYS-ATARI` | Atari 8 Bit | Stabil | [ ] |
| `SYS-MEGA65` | MEGA65 | Beta | [ ] |
| `SYS-PLUS4` | Commodore Plus/4 und C16 | Beta | [ ] |
| `SYS-C128` | Commodore 128 | Beta | [ ] |
| `SYS-VC20` | VC-20 | Beta | [ ] |
| `SYS-PET` | PET/CBM (BASIC) | Spike | [ ] |
| `EX-HELLO` | Kleinstbeispiele je System (`hello`, `basic_hello`, `basic_native`, `border` …) | Stabil | [x] |
| `EX-JUMPRUN` | Hugo & Gumbo | Stabil | [ ] |
| `EX-PRALLBALL` | Prallball für alle sechs Systeme | Stabil | [ ] |
| `EX-TROXX` | Troxx für VC-20, C64, Plus/4 und Atari | Stabil | [ ] |
| `EX-MUENZPFAD` | Münzpfad für C64 | Stabil | [ ] |
| `EX-DEMOS` | Rasterbalken, Sprites, Musik, Kacheln, Module, Tests | Stabil | [ ] |
