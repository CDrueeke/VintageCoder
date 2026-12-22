# C128 und Plus/4

Zwei weitere Commodore-Targets, beide mit eigenem BASIC-Dialekt und Emulator (VICE).

## Commodore 128 (`c128`)
- **C128-Modus**, CPU `8502` (6502-Befehlssatz wie 6510, Prozessorport `$00/$01`). Der C64-Modus bleibt Target `c64`.
- BASIC 7.0 (Dialekt `basic7`), Programme ab `$1C01`; `.basicstub` erzeugt `SYS 7181` bei `.org $1c01`.
- Chips: `vic2`, `vic2e` (`$D02F` Tastatur, `$D030` 2-MHz-Modus), `sid`, `cia1`, `cia2`, `mmu128` (`$D500`), `mmu128cfg` (`$FF00`–`$FF04`), `vdc` (80 Spalten, `$D600/$D601`).
- Grafik und Klang: VIC-II- und SID-Profile des C64 (Sprites, Zeichensätze, Bildschirme, Tiles, Tracker) sind auch im C128-Projekt verfügbar.
- F5 startet `x128 -autostart`; der Debugger spricht den Binär-Monitor von VICE.

## Plus/4 / C16 (`plus4`)
Ein Ziel für die ganze 264er-Reihe: Plus/4, C16 und C116. Sie haben denselben Prozessor, denselben TED und dieselbe Speicherbelegung; sie unterscheiden sich vor allem im Speicher.

- CPU `7501` (6502-Befehlssatz, Port `$00/$01`), Chip **TED** (`ted.*`: Farben, Raster `ted.raster_lo`, Timer, zwei Tonstimmen), `acia6551`, `plus4io`.
- BASIC 3.5 (Dialekt `basic35`), Programme ab `$1001`; `.basicstub` erzeugt `SYS 4109` bei `.org $1001`.
- Der TED hat keine Sprites und keinen SID. Zeichensätze, Bildschirme, Tiles und Songs gibt es für alle Speichergrößen.
- **Speicher:** 16, 32 oder 64 KB (Vorgabe 64 KB). Du wählst ihn unter **Projekt → Einstellungen** im Feld **Speicher**; im Dialog **Neues Projekt erstellen** steht dasselbe Feld. In der Projektdatei ist es `"memory": "16k"` beim Ziel, auf der Kommandozeile `--memory 16k`.

| Speicher | Rechner | frei für BASIC | RAM bis | Start in VICE |
|---|---|---|---|---|
| 16 KB | C16, C116 | 12277 Byte | `$3FFF` | `xplus4 -model c16 -ramsize 16` |
| 32 KB | aufgerüsteter C16 | 28661 Byte | `$7FFF` | `xplus4 -model c16 -ramsize 32` |
| 64 KB | Plus/4 | 60671 Byte | `$FCFF` | `xplus4 -model plus4 -ramsize 64` |

- Bei der Videonorm NTSC hängt am Modell `ntsc` (`c16ntsc`, `plus4ntsc`). F5, Debugger, Tests und Projektvorschau starten den Emulator gleich. Ein eigenes `-model` in den Startparametern überschreibt die Projekteinstellung.
- **C16 und C116** haben keinen Benutzerport.
- **`c16` bleibt gültig** als Alias für `plus4` mit 16 KB: in `.target c16`, `--target c16`, `vcc new --target c16`, in Testdateien und in älteren Projektdateien. Steht in der Projektdatei ein anderer Speicher, gilt die Projektdatei; das Build-Protokoll nennt dann den Speicher.
- **BASIC:** Mit 16 KB gilt `SYSTEM_C16` (und `{system}` ist `c16`), sonst `SYSTEM_PLUS4`. `basic2asm` gibt es nur mit 64 KB.
- Ein Programm, das in 16 KB passt, läuft auch auf dem Plus/4 (Beispiel `examples/plus4/hello`, mit 16 KB eingestellt).

## Hinweise
- Registerlisten stammen aus den Handbüchern, nicht aus einem Emulator-Dump; Programme der Vorlagen laufen im VICE (Haltepunkt-Test mit `x128` und `xplus4`).
- Dialog **Neues Projekt erstellen** in der Oberfläche oder auf der Kommandozeile: `vcc new proj --target c128,plus4 --template asm-hello`.
- Nicht enthalten: Z80-Modus, VDC-Grafik, Bank-Umschaltung (MMU) als Assembler-Hilfe, Kassetten-/Modulformate dieser Rechner.
