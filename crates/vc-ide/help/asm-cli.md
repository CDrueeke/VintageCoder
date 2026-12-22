# Assembler: Kommandozeile

Der Assembler steckt im Programm `vcc`. Zwei Befehle sind wichtig: `vcc asm` übersetzt **eine** Quelldatei, `vcc build` baut ein **ganzes Projekt**.

## Eine Datei übersetzen: vcc asm

```text
vcc asm <datei.asm> [optionen]
```

| Option | Wirkung |
|---|---|
| `-o datei` | Ausgabedatei (sonst der Quelltextname mit der Endung des Formats) |
| `--target system` | Zielsystem; sonst die erste `.target`-Zeile, sonst `c64` |
| `--cpu cpu` | Befehlssatz, wenn er vom Ziel abweicht: `6510`, `7501`, `8502`, `45gs02`, `nmos6502`, `sally` |
| `--format f` | `prg`, `bin`, `xex`, `crt`, `car`, `rom`, `d64`, `d71`, `d81`, `vic20cart`, `a0`, `20`, `40`, `60` |
| `--memory wert`, `--cart wert` | Speicherausbau und Modultyp (siehe [Module](help:cartridges)) |
| `--illegals deny` / `warn` / `allow` | Voreinstellung für undokumentierte Befehle (Standard `warn`) |
| `-I ordner` | zusätzlicher Include-Ordner (`data/sys` wird immer zuletzt durchsucht) |
| `-D NAME[=zahl]` | Konstante vorbelegen, für `.ifdef` und `.if`; ohne `=zahl` gilt 1 |
| `--labels datei` | Labels für VICE schreiben |
| `--export-symbols datei` | Symbole als `.const`-Zeilen schreiben (ohne lokale Labels) |
| `--listing datei` | Listing schreiben: Adresse, Bytes, Zeilennummer, Quelltext |
| `--debug datei` | Debug-Informationen schreiben |
| `--no-warn W218,W219` | Warnungen abschalten; Fehler lassen sich nicht abschalten |
| `--warn-deprecated` | veraltete Direktivennamen melden (**W222**) |
| `--data-dir ordner` | Datenordner (auch über `VC_DATA`) |
| `--lang de` / `en` | Sprache der Meldungen (auch über `VC_LANG`) |

Steht `.cartridge` im Quelltext und fehlt `--format`, entsteht ein Modul. Die vollständige Liste zeigt `vcc help asm`.

```sh
vcc asm main.asm -o main.prg --listing main.lst -D PAL=1
```

Gelingt der Build, meldet `vcc` die Größe und die Zahl der Symbole und Warnungen, etwa `main.prg: 5 Bytes, 0 Symbole, 0 Warnung(en)`.

## Build eines Projekts: vcc build

```text
vcc build [projekt] [optionen]
```

Ohne Argument baut `vcc` das Projekt im aktuellen Ordner. Angeben kannst du den Ordner (es zählt die erste `.vcprj`-Datei) oder die Projektdatei selbst. Die Ergebnisse stehen im Ordner `build/`: Programm, aufgelöster Quelltext (`.expanded.asm`), Listing (`.lst`), Speicherbelegung (`.map.txt`), Symbole (`.sym.txt`), Debug-Informationen (`.vcdbg`) und VICE-Labels (`.vs`).

Wichtige Optionen: `--strict`, `--json`, `--no-warn`, `--warn-deprecated`, `--license-report`, `--deny-license`, `--main`, `--data-dir`. Siehe `vcc help build` und [Build und Starten](help:build).

## Rückgabewerte

| Wert | `vcc asm` | `vcc build` |
|---|---|---|
| 0 | übersetzt, Warnungen sind möglich | alle Programme und Disketten gebaut |
| 1 | Fehler im Quelltext, Fehler beim Schreiben, ungültiger Wert einer Option, Quelldatei fehlt | ein Quelltext oder eine Diskette ist gescheitert, oder es gibt keine Projektdatei |
| 2 | Aufruf falsch: keine Datei, unbekannte Option oder unbekanntes Zielsystem | Aufruf falsch |

In einem Skript genügt es also, auf einen Wert ungleich 0 zu prüfen:

```sh
vcc asm main.asm -o main.prg || exit 1
```

## Umgebungsvariablen

| Variable | Bedeutung |
|---|---|
| `VC_DATA` | Ordner mit den Daten des Assemblers (CPU-Tabellen, Ziele, Systembibliothek) |
| `VC_LANG` | Sprache der Meldungen |

Siehe auch: [Fehler und Warnungen](help:asm-errors), [Konventionen](help:asm-conventions).
