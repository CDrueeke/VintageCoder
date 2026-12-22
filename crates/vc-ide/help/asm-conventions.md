# Assembler: Konventionen und Aufbau

Diese Seite erklärt, wie das [Assembler-Handbuch](help:assembler) aufgebaut ist und wie seine Schreibweisen zu lesen sind. Beschrieben ist die Sprache **VCASM 1.0**. Welche Version dein Assembler spricht, zeigt `vcc --version` in der zweiten Zeile.

**Hinweis zur Genauigkeit und Lizenz.** Diese Dokumentation ist nach bestem Wissen zusammengestellt. Sie kann trotzdem Fehler enthalten; es gilt der Haftungsausschluss der Lizenz. Der Text steht unter CC BY 4.0, die Codebeispiele unter MIT-0 (Einzelheiten in `LICENSING.md`).

## Aufbau

| Du willst … | Lies |
|---|---|
| das erste Programm schreiben | [Assembler](help:assembler) |
| wissen, was in einer Zeile stehen darf | [Quelltext und Lexik](help:asm-lexis) |
| rechnen, Tabellen erzeugen, eigene Funktionen | [Ausdrücke und Funktionen](help:asm-expr) |
| eine Direktive nachschlagen | [Direktiven](help:asm-directives) |
| Text ausgeben | [Texte und Zeichensätze](help:asm-text) |
| Labels, Makros, Scopes, Strukturen | [Labels, Makros, Scopes](help:asm-macros) |
| Segmente, Bänke, Module, Dateiformate | [Segmente, Bänke, Module](help:cartridges) |
| fertige Routinen nutzen | [Systembibliothek](help:asm-library) |
| Sprites, Zeichensätze, Bildschirme, Songs einbinden | [Mediendateien](help:asm-media) |
| auf der Kommandozeile arbeiten | [Kommandozeile](help:asm-cli) |
| die CPU kennenlernen und Befehle nachschlagen | [Grundlagen der CPU](help:asm-cpu-basics), [Befehle](help:asm-op-6502) |
| eine Meldung verstehen | [Fehler und Warnungen](help:asm-errors) |
| schnell etwas finden | [Spickzettel](help:asm-index) |

## Schreibweisen im Text

| Schreibweise | Bedeutung |
|---|---|
| `lda`, `.byte` | Quelltext, so wie du ihn tippst |
| `datei.asm`, `name` | Platzhalter in Beschreibungen: hier steht dein eigener Name |
| `[…]` in Syntaxzeilen | wahlweise; die Klammern tippst du nicht (außer bei Listen und `[zp],z`) |
| Auswahl mit senkrechtem Strich, etwa `deny` / `warn` / `allow` | eines davon |
| `$d020` | hexadezimal; `%1010` binär; ohne Vorzeichen dezimal |
| `E203`, `W202` | Nummer einer Meldung: **E** ist ein Fehler (es entsteht kein Programm), **W** eine Warnung |

Befehle und Direktiven stehen klein. Groß geschrieben bedeuten sie dasselbe (`LDA`, `.BYTE`).

## Beispiele

Ein Kasten zeigt Quelltext. Wo keine Adresse vorkommt, denke dir `*= $c000` davor: ohne Adresse übersetzt der Assembler keinen Code.

Zeilen, die mit `;=` beginnen, sind gewöhnliche Kommentare. Sie nennen die Bytes, die der Assembler aus dem Beispiel erzeugt, in Hexadezimalschreibweise. `;=*` nennt nur den Anfang der Ausgabe.

```asm
        lda #2
        sta $d020
        rts
;= a9 02 8d 20 d0 60
```

Ein Beispiel, das absichtlich scheitert, steht mit seiner Meldung darunter:

```asm fehler
 lda #256
```

```text
error[E203]: Wert 256 außerhalb -128..255
```

Alle Beispiele der Sprachseiten werden beim Prüfen von VintageCoder mit dem Assembler übersetzt.

## Zielsysteme und CPUs

Die Sprache ist für alle Ziele dieselbe. Verschieden sind die CPU, die Chip-Symbole, die Systembibliothek, die Kodierung von Texten und das Standardformat der Ausgabe.

| Ziel (`--target`) | Rechner | CPU |
|---|---|---|
| `c64` | Commodore 64 | 6510 |
| `c128` | Commodore 128 (C128-Modus) | 8502 |
| `plus4` (auch `c16`, mit 16 KB) | Plus/4 und C16 | 7501 |
| `vic20` | Commodore VC-20 | NMOS 6502 |
| `pet` | Commodore PET / CBM | NMOS 6502 |
| `mega65` | MEGA65 | 45GS02 |
| `atari8` | Atari 8-Bit (400/800/XL/XE) | Sally |

Das Ziel legst du im Quelltext mit `.target`, auf der Kommandozeile mit `--target` oder im Projekt fest. Was eine CPU über den 6502 hinaus kann, steht bei den [Befehlen](help:asm-op-6502); wo eine Angabe nur für eine CPU gilt, ist sie genannt.

## Versionen der Sprache

Die Versionsnummer von VCASM ist unabhängig von der Programmversion von VintageCoder.

| VCASM | VintageCoder | Stand |
|---|---|---|
| 1.0 | ab 0.3.1 | Grundlage der Zählung |
| 1.0 | ab 0.4.0 | einige ältere Direktivennamen wie `.pseudopc`, `.rta` oder `.screen` gelten als veraltet. Sie bleiben gültig und erzeugen dieselben Bytes; `--warn-deprecated` meldet sie mit **W222** |

Siehe auch: [Quelltext und Lexik](help:asm-lexis).
