# Glossar Deutsch ↔ Englisch (Oberfläche)

Stand: 2026-11-24 (Begriffe der neuen Oberfläche nachgeführt). Maßgeblich für `crates/vc-i18n/catalog/en/*.ftl`; Entscheidungen zu Zweifelsfällen stehen unten und sind dem Inhaber gemeldet. Korrekturen aus dem Prüfblock fließen hierher zurück.

**Stil (Englisch):** einfache Sätze, „you“, Imperativ in Anleitungen, keine Redewendungen. Knöpfe und Menüeinträge im Imperativ („Save“, „Open file …“), Titel in Satzschreibweise („Color scheme“). Eigennamen und feste Begriffe bleiben unübersetzt (Liste: `tools/i18n_names.txt`, unten).

## Feste Regeln

| Deutsch | Englisch | Hinweis |
|---|---|---|
| Zeropage | zero page | Deutsch nie „Nullseite“; Englisch „zero page“, in Zusammensetzungen „zero-page addressing“ (E4) |
| Stack, Stackpointer | stack, stack pointer | Deutsch nicht übersetzen: nie „Stapel“ oder „Stackzeiger“ |
| Carry | carry | Deutsch nicht übersetzen: nie „Übertrag“ |
| Overflow (Flag V) | overflow | Deutsch nicht übersetzen: nie „Überlauf“ |
| Build | build | Deutsch nicht übersetzen: nie „Bau“, „bauen“, „gebaut“ im Sinn von Build. Der Build (Genitiv „des Builds“), „Build starten“, „Build läuft“, „Build fertig“, Zusammensetzungen mit Bindestrich („Build-Ordner“, „Build-Ergebnis“, „Prüf-Build“); das Verb „builden“ wird vermieden. „bauen“ im Sinn von entwickeln/erstellen bleibt erlaubt. Suchbegriff „bauen“ der Befehlspalette bleibt (`cmd-bauen-suche`); `tools/check_schreibweise.py` prüft es |
| Tile, Tileset, Tilemap | tile, tile set, tile map | Deutsch nicht übersetzen: nie „Kachel“, „Kachelsatz“, „Kachelkarte“ im Sinn von Tile (Entscheidung des Inhabers 2026-12-12). Das Tile (Artikel „das“), „des Tiles“, Mehrzahl „die Tiles“; Tileset (das Tileset), Tilemap (die Tilemap); Zusammensetzungen mit Bindestrich („Tile-Editor“, „Tile-Raster“, „Tile-Größe“, „Tile-Modus“). „Kachel“ bleibt allein der Baustein der Oberfläche (Startseite, „Ersatzkachel“, Zeichenübersicht). Suchbegriffe „kachel kacheln kachelsatz“ des Orts Grafik ▸ Tiles in der Befehlspalette bleiben (`nav-grafik-kacheln-suche`); „Karte“ (Tile-Karte) folgt in einem eigenen Schritt; `tools/check_schreibweise.py` prüft es |
| Map, Maps | map, maps | Deutsch nicht übersetzen: nie „Karte“ im Sinn der Tile-/Screen-Karte (Entscheidung des Inhabers 2026-12-12). Die Map (Artikel „die“, bleibt weiblich), „der Map“, Mehrzahl „die Maps“; Zusammensetzungen mit Bindestrich („Map-Editor“, „Map-Zeilen“, „Map-Kopie“); „Tilemap“ ist der Dateityp der alten Kachelkarte. Der Ort heißt Grafik ▸ Maps. Suchbegriffe „karte karten“ in der Befehlspalette bleiben (`nav-grafik-karten-suche`). Unverändert bleiben „Karte“ als Baustein der Oberfläche (Einstellungs-, Hover-, Tour-, Beispielkarten), die SD-Karte, die Speicherkarte und die Belegungskarte (eigene Einträge, noch nicht entschieden) und Spielwelt-Wörter („Weltkarte“, „Levelkarte“); `tools/check_schreibweise.py` prüft nur die eindeutigen Wörter („Karten-Editor“, „Grafik ▸ Karten“; „Kartenzeilen“ ist auch die Zeile einer Hover-Karte und wird nicht geprüft) |
| Program Counter | program counter | Deutsch nicht übersetzen: nie „Programmzähler“ |
| Nibble | nibble | Deutsch nicht übersetzen: nie „Halbbyte“ |
| Display List | display list | Deutsch nicht übersetzen: nie „Anzeigeliste“ |
| Interrupt | interrupt | Deutsch nicht übersetzen: nie „Unterbrechung“ |
| Label | label | Deutsch nicht übersetzen: nie „Sprungmarke“ und nie „Marke“ im Sinn von Label (Issue #57); andere Bedeutungen („Markierung“, „Lesezeichen“, Randmarken, Art-Marken im Dateibaum) bleiben; `tools/check_schreibweise.py` meldet „Marke“/„Marken“ |
| Loader | loader | Deutsch nicht übersetzen, nie „Lader“: das kleine BASIC-Stück, das der Build hinter dem Programm erzeugt und das den Maschinencode (`#asm`) an seine Adresse schreibt; wird beim ersten Auftreten erklärt (Beispiele `asm_block`, `asm_im_basic`) |
| Snapshot | snapshot | Deutsch nicht übersetzen: nie „Momentaufnahme“ |
| Onion Skin | Onion Skin | **nie übersetzen**, in beiden Sprachen so geschrieben |
| Zusatzfunktion | additional feature | das Wort mit „Kil…ler“ nie verwenden |
| VC-20 | VIC-20 | Entscheidung des Inhabers 2026-11-21: Deutsch „VC-20“, Englisch „VIC-20“ (Chip „VIC“ und „VIC-II“ sind etwas anderes); `tools/check_schreibweise.py` meldet die falsche Schreibweise je Sprache |

## Begriffe

| Deutsch | Englisch | Hinweis |
|---|---|---|
| Befehlspalette | command palette | |
| Ablage unter dem Editor (früher Schublade) | tray below the editor (short: tray) | Bereich unten: Probleme, Ausgabe, Tests, Suche, Gliederung; das Wort „drawer“ entfällt |
| Seitenleiste (früher Linke Spalte) | sidebar | Projektbaum; „left column“ entfällt |
| Panel Maschine (früher Rechtes Panel) | machine panel (title „Machine“) | Startziel, Zustand, Ergebnis des Builds; „right panel“ entfällt |
| Hauptbereiche | main sections | Project, Code, Graphics, Music, Data, Debug (Projekt, Code, Grafik, Musik, Daten, Debug) |
| Startseite (früher Startbild) | start page | |
| Dokumentenfeld | document area | |
| Lexik (Handbuch) | lexical rules | |
| Adressierungsart | addressing mode | |
| Durchlauf (Assembler) | pass | |
| Vorwärtsreferenz | forward reference | |
| Mediendatei | media file | |
| Rückgabewert | exit code | Rückgabe eines Programms auf der Kommandozeile |
| ~~Studio~~ (entfällt) | ~~studio~~ | Entscheidung 2026-11-20: Wort kollidiert mit „C64 Studio“. Deutsch „Sprite-Editor“, „Musik-Editor“, „Zeichensatz-Editor“, „Tile-Editor“ usw.; in der Navigation nur „Sprites“, „Tracker“, „Zeichensatz“, „Disk“, „Speicher“; Code-Bereich „Code“. Englisch „Sprite editor“, „Music editor“ usw. Quelltextnamen (`bankstudio.rs`) bleiben vorerst. Die Katalogtexte sind noch nicht umgestellt (siehe Bericht). |
| Zeichensatz | character set | kurz „charset“ nur in Bezeichnern |
| Haltepunkt | breakpoint | |
| Neuplatzierung (`.relocate`) | relocation | Code für eine andere Laufzeitadresse übersetzen; die Direktivennamen selbst werden nie übersetzt |
| Rücksprungadresse (`.retaddr`) | return address | Adresse minus 1 für RTS-Sprungtabellen |
| Adresstabelle aus Low- und High-Bytes (`.lohitable`) | table of low and high bytes | erst alle Low-Bytes, dann alle High-Bytes |
| Füllbyte | fill byte | `.align n, $ea` |
| Startvektor | start vector | Atari: RUNAD; W205–W207 |
| Build starten (Befehl) / Build der aktiven Datei | Build project / Build active file | F7; alte Schreibweise „Bauen / Projekt bauen“ entfällt (Suchwort „bauen“ bleibt) |
| Starten (Startprogramm starten) | run (Run start program) | „run“, nicht „start“, damit Knopf und Befehl gleich heißen |
| Debuggen | debug | |
| Schritt über / hinein / hinaus | step over / into / out | |
| Anhalten | pause | im Debugger |
| Ausgabe (früher Protokoll) | output | Reiter der Ablage |
| Probleme | problems | Reiter der Ablage |
| Gliederung | outline | Panel-Reiter |
| Karte (Speicherkarte) | memory map | Panel-Reiter, zeigt die Speicherbelegung |
| Dateibaum / Projektbaum | file tree | in beiden Fällen „file tree“ |
| Zielsystem | target system | |
| Einrichtung / Konfigurationsassistent | setup / setup assistant | |
| Ersteinrichtung | first-run setup | |
| Startseite | start page | |
| Steckmodul | cartridge | |
| Diskettenabbild | disk image | |
| Rasterzeile | raster line | |
| Bank | bank | |
| Oberfläche (Größe der Oberfläche) | UI size | Einstellung für die Größe: „UI size“; im Fließtext „user interface“ |
| Farbschema (Dunkel, Hell, System, Hoher Kontrast) | color scheme (Dark, Light, System, High contrast) | amerikanische Schreibung „color“ |
| Zeilenumbruch (Editor) | word wrap | |
| Reiter | tab | |
| Papierkorb | trash | |
| Zen-Modus | Zen mode | |
| Zahlenwerkzeuge | number tools | |
| Register-Designer | register designer | Werkzeug für Hardwareregister (Etappe 3 von 0.5.0); Registertexte stehen in `data/i18n/en/chips` |
| Feld (Bitfeld eines Registers) | field (bit field) | in Tabellen „Feld / Bits / Wert / Bedeutung“ = Field / Bits / Value / Meaning |
| Standardwert (nach dem Start) | default value (after start) | Quelle KERNAL oder Reset; nie erfunden: ohne Quelle fehlt die Angabe |
| Takte (Zyklen der CPU) | cycles | im erzeugten Code: „8 Bytes, 10 Takte“ = “8 bytes, 10 cycles” |
| Hüllkurve, Attack, Decay, Sustain, Release | envelope, attack, decay, sustain, release | Attack, Decay, Sustain, Release auch im Deutschen nicht übersetzen |
| One-Shot, Toggle | one-shot, toggle | Deutsch nicht übersetzen (Timer-Betriebsarten der CIA) |
| Schreibweise „Strg“ | Ctrl | Tastennamen in Kürzeln: Strg → Ctrl, Umschalt → Shift, Links/Rechts → Left/Right |

## Zweifelsfälle und Entscheidungen (vom Inhaber bestätigt, 2026-11-19)

1. **„Starten“ → „Run“** statt „Start“: Knopf „▶ Run“, Befehl „Run start program“ (das „Startprogramm“ der Projektdatei heißt „start program“).
2. **„Karte“ → „Memory map“** (Entscheidung des Inhabers; Breite des Panel-Reiters mit xx prüfen): die Seite zeigt, wo das Programm im Speicher liegt („Nothing built yet: after building, the map shows …“; deutsch: „Noch kein Build: Nach dem Build zeigt die Karte …“).
3. **„Oberfläche“ → „UI size“** (Entscheidung des Inhabers) (Einstellung für die Größe; im Plural „user interface“ nur im Fließtext).
4. **„Gliederung“ → „Outline“** (wie in anderen Editoren).
5. **„Hinein / Hinaus“ → „Step into / Step out“**: die deutschen Knöpfe sind verkürzt, englisch steht das Verb davor.
6. **„Anhalten“ → „Pause“** (Debuggen), „Beenden“ → „Stop“.
7. **Kapitälchen-Überschriften (bestätigt)** („REGISTER“, „SPEICHER“, „BEOBACHTEN“ …) bleiben Großbuchstaben: REGISTERS, MEMORY, WATCH.

## Eigennamen und Begriffe, die in beiden Sprachen gleich bleiben

VintageCoder, VCASM, Onion Skin, BASIC, Assembler (bleibt „Assembler“), Markdown, Tracker, Sprite, MEGA65, C64, Atari, VICE, Xemu, PAL/NTSC, PRG/D64/CRT (Dateiformate).

## Schreibweise (2026-11-24)

Amerikanisches Englisch: „color“, nicht „colour“ (Katalog, Handbuch, Datenüberlagerungen angeglichen).
