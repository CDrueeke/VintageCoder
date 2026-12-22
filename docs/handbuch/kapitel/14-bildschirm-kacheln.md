---
id: bildschirm-kacheln
titel: Bildschirm- und Tile-Editor
reihenfolge: 14
stufe: Einsteiger
zeit: 35 Minuten
siehe_auch: [zeichensatz, sprites, paletten]
referenz: [screen, tiles, export]
teil: Teil IV: Grafik und Klang
---

# Bildschirm- und Tile-Editor

**Ziel:** Du gestaltest einen Textbildschirm (zum Beispiel ein Titelbild), baust daraus mit **Tiles** ein Spielfeld und zeigst beides in deinem Programm an.

## Das brauchst du

- einen Zeichensatz aus [Zeichensatz-Editor](kapitel:zeichensatz) (oder die Schrift deines Systems),
- ein C64-, VC-20-, Plus/4-, Atari- oder MEGA65-Projekt. Die Beispiele laufen auf dem C64.

## Überblick

### Wofür sind die Editoren gedacht?

Zwei Editoren arbeiten hier zusammen, ein dritter kommt später:

- Der **Bildschirm-Editor** gestaltet **einen** Textbildschirm: Titelbilder, Menüs, Anzeigen, Textabenteuer-Seiten.
- Der **Tile-Editor** baut **Bausteine** (Tiles) aus mehreren Zeichen: Mauer, Gras, Kiste, Leiter.
- Der **Map-Editor** (die Screen-Bank) setzt Tiles zu **Spielfeldern** zusammen: Level, Räume, Weltkarten.

Typische Einsätze aus echten Retro-Projekten:

- **Ein Titelbild** aus Text und Farben, das beim Start erscheint.
- **Ein Plattformspiel:** wenige Tiles, viele Level; jeder Level ist eine kleine Map.
- **Ein Rollenspiel mit Weltkarte:** Räume als Screens einer Bank; das Programm wählt den Raum per Nummer.
- **Ein Menüsystem:** mehrere Bildschirme für Hauptmenü, Einstellungen, Highscores.

Im fertigen Programm sind das Datentabellen (Zeichencodes, Farben, Map-Zeilen) plus ein Zeichensatz, den dein Programm in den Speicher kopiert und dem Grafikchip meldet.

### Grundbegriffe ohne Vorwissen

- **Zelle:** ein Platz auf dem Textbildschirm (ein Zeichen groß).
- **Zeichen:** das Bildmuster einer Zelle, aus dem [Zeichensatz](kapitel:zeichensatz).
- **Farb-RAM:** der Speicherbereich, der die Farbe jeder Zelle enthält (C64).
- **Tile:** ein Baustein aus Zellen, zum Beispiel 2×2.
- **Tileset:** alle Tiles eines Projekts, gleich groß.
- **Map / Screen:** ein Spielfeld aus Tiles; **Bank:** Datei mit mehreren Screens.
- **Eigenschaft:** ein frei benanntes Merkmal eines Tiles („solide“, „Leiter“), das dein Programm abfragen kann.
- **Zielzeichensatz:** der Zeichensatz, den der Export aus allen benutzten Zeichen der Tiles baut.
- **Videonorm:** PAL (Europa, 50 Hz) oder NTSC (USA, 60 Hz); beeinflusst Farben und Takt.

### Weitere Begriffe

- Ein **Textbildschirm** ist ein Raster aus **Zellen**. Beim C64 sind es 40×25, beim VC-20 22×23 und beim Atari (ANTIC 2) 40×24; die Größe steht im Profil des Zielsystems. Jede Zelle enthält ein Zeichen aus dem Zeichensatz. Beim C64 bekommt jede Zelle außerdem eine Farbe aus dem **Farb-RAM**.
- Ein **Tile** ist ein Baustein aus mehreren Zellen, zum Beispiel 2×2 Zeichen, die zusammen eine Mauer ergeben. Ein **Tileset** (`.vctiles`) enthält viele gleich große Tiles.
- Eine **Screen-Bank** (`.vcscreen`) ist eine Datei mit einem oder mehreren **Screens**, die aus Tiles eines Tilesets aufgebaut sind. Sie ist die **Map**: Sie sagt, welches Tile wo steht.

Warum Tiles? Ein ganzer Bildschirm sind 1000 Bytes. Eine Map aus 2×2-Tiles (20×12 = 240 Bytes) ist viel kleiner. Du zeichnest wenige Bausteine einmal und setzt sie beliebig oft ein. Das ist die klassische Art, Spielfelder zu bauen.

## Mein erster Bildschirm (am Beispiel `jumprun`)

1. **Beispiel öffnen:** Öffne auf der Startseite aus den Beispielprojekten `examples/c64/jumprun` (zum Ändern nimmst du **Kopieren**). *Erwartet:* Im Projektbaum liegen `graphics/title.vcscreen`, `hg.vctiles`, `levels.vcscreen` und `chars.vcchar`.
2. **Bildschirm öffnen:** Wähle oben den Hauptbereich **Grafik** und im Menü des Knopfs **Bildschirm**. Ist noch nichts offen, zeigt der Editor die **Bildschirm-Dateien** als Knöpfe; klicke auf `graphics/title.vcscreen`. Ein Doppelklick im Projektbaum geht genauso. *Erwartet:* Links die Zeichentafel (und beim C64 die Zeichenfarbe), in der Mitte das Titelbild als 40×25-Raster, rechts der Abschnitt **Bildschirm**.
3. **Zeichen ändern:** Werkzeug **Zeichen setzen** (Taste **D**), in der Zeichentafel ein Zeichen wählen, in die Fläche klicken. *Erwartet:* Das Zeichen steht in der Zelle, **●** erscheint in der Fußzeile.
4. **Text tippen:** Werkzeug **Text tippen** (**T**), eine Zelle anklicken und schreiben. *Erwartet:* Deine Buchstaben erscheinen Zelle für Zelle.
5. **Speichern, Build, Start:** **Cmd/Strg+S**, **F7**, **F5** *Erwartet:* Das geänderte Titelbild im Emulator.

## Aufbau der Oberfläche

Beide Editoren haben drei Bereiche nebeneinander. In schmalen Fenstern rutscht der rechte Bereich unter die beiden anderen.

| Bereich | Bildschirm-Editor | Tile-Editor |
|---|---|---|
| Links | **Zeichen**: die Zeichentafel mit dem Namen des Zeichensatzes, beim C64 darunter die **Zeichenfarbe**; bei mehreren Bildschirmen die **Bildschirm-Dateien** | das **Tileset**: alle Tiles als Miniaturen mit Name und Zahl der Verwendungen, **Neues Tile** (Plus); bei mehreren Sätzen die **Tilesets** |
| Mitte | Werkzeugleiste, Hinweiszeile, der Bildschirm, Fußzeile | Werkzeugleiste, das große Tile mit der Zeichentafel daneben, Fußzeile |
| Rechts | Karte **Bildschirm**: Größe, Farben des Systems (Rahmen, Hintergrund, Zeichen), Zeichensatz, Ausgabe | Karte **Tile**: Name, Farbe, Hintergrundfarbe, Eigenschaften, Größe der Tiles, Zielzeichensatz, Tile-Aktionen |

**Tasten im Bildschirm-Editor:** **D** Zeichen setzen, **R** Rahmen, **F** Füllen, **T** Text tippen, **I** Pipette, **E** Löschen. Im Fenster gelten außerdem **Cmd/Strg+Z** (rückgängig), **Cmd/Strg+Umschalt+Z** (wiederholen) und **Cmd/Strg+S** (speichern). Alle Aktionen findest du auch in der Befehlspalette (**Cmd/Strg+K**). Die Einzeltasten lassen sich in den Einstellungen abschalten („Einzeltasten der Editoren“).

## Schritt für Schritt: einen Textbildschirm gestalten

1. Öffne einen Bildschirm (siehe oben). Einen neuen Bildschirm legt der Dialog **Neue Datei** in dieser Version noch nicht an; bearbeite einen vorhandenen oder lege dir eine Kopie des Beispiels an.
2. In der **Mitte** liegt der Bildschirm. **Links** wählst du das Zeichen aus der **Zeichentafel** (Pfeiltasten gehen von Zeichen zu Zeichen) und beim C64 die **Zeichenfarbe**. **Rechts** stellst du in **Farben des Systems** **Rahmen**, **Hintergrund** und **Zeichen** ein (unter dem Zeichensatz wählst du außerdem die Videonorm: Projekt, PAL oder NTSC).
3. Die Werkzeuge: **Zeichen setzen** (Klick setzt das gewählte Zeichen, die rechte Maustaste löscht, **Enter** setzt es an der Cursorzelle), **Rahmen** (ziehen, oder mit **Enter** Ecke und Gegenecke setzen, **Esc** bricht ab), **Füllen**, **Text tippen** (Zelle anklicken, dann schreiben; Pfeiltasten bewegen den Cursor, **Esc** beendet), **Pipette** und **Löschen**.
4. Soll der Bildschirm **deinen** Zeichensatz benutzen, wählst du ihn rechts unter **Zeichensatz**. Mit **Ohne Zeichensatz** erscheint der Systemzeichensatz (oder, ohne ROM, der eigene Satz von VintageCoder).
5. **Cmd/Strg+S** speichert.

![Der Bildschirm-Editor im Bereich Grafik mit der Datei title.vcscreen: links die Zeichenauswahl und die Liste der Bildschirm-Dateien, in der Mitte die 40 mal 25 große Textbildschirm-Fläche mit dem Titelbild „Hugo & Gumbo“ auf türkisem Grund, rechts die Karten „ZEICHENFARBE“, „BILDSCHIRM“ mit den Systemfarben und dem Zeichensatz und „AUSGABE“.](bild:bildschirm-editor "Der Bildschirm-Editor mit Zeichenauswahl, Bildschirm-Fläche und Einstellungen.")

Das Beispielprojekt `examples/c64/jumprun` hat so einen Bildschirm (`graphics/title.vcscreen`, mit dem Zeichensatz `graphics/chars.vcchar`). Wie du ihn anzeigst, steht schon in [Zeichensatz-Editor](kapitel:zeichensatz).

## Schritt für Schritt: Tiles zeichnen

1. Wähle **Grafik** ▸ **Tiles**. Ist noch nichts offen, zeigt der Editor die **Tilesets** des Projekts als Knöpfe; im Beispiel `jumprun` ist es `graphics/hg.vctiles`. Ein neues Tileset legt der Dialog **Neue Datei** in dieser Version noch nicht an.
2. Der Satz braucht mindestens einen **Zeichensatz**. Rechts unter **Zielzeichensatz** wählst du einen aus der Liste und klickst auf **Hinzufügen**. Ohne Zeichensatz gibt es nichts, womit du Tiles bauen könntest. Hat der Satz mehrere Zeichensätze, wählst du über der Zeichentafel den Reiter.
3. Links steht das **Tileset**: Miniatur, Name und wie oft das Tile in Screen-Bänken vorkommt („0×“, wenn nie). Ein **=** meldet, dass ein Tile gleich einem früheren ist. **Neues Tile** (Plus über der Liste) legt eins an. Rechts in der Karte **Tile** stehen **Duplizieren**, **Zusammenführen** (bei gleichen Tiles) und **Löschen**. Wird das Tile in Screen-Bänken benutzt, fragt der Editor vor dem Löschen.
4. In der **Mitte** ist das große Tile. **Linke Maustaste** (auch ziehen) setzt das gewählte Zeichen in die Zelle, die **rechte Maustaste** (oder **Alt**+Klick) nimmt das Zeichen einer Zelle als Pinsel auf. Mit den Pfeiltasten wanderst du von Zelle zu Zelle, **Enter** setzt das Zeichen, **I** nimmt es auf. Das Zeichen wählst du in der **Zeichentafel** neben dem Tile.
5. In der Werkzeugleiste stehen **Spiegeln** (waagerecht, senkrecht), **Tile drehen** (**90°**, nur bei quadratischen Tiles), **Zellen rollen** (vier Pfeile), **Leeren**, **Kopieren** und **Einfügen**. Die **Größe** des ganzen Satzes stellst du rechts unter **Größe der Tiles** ein (**Breite** und **Höhe**, 1 bis 16 Zeichen je Seite, dann **Übernehmen**; beim Verkleinern gehen Zellen verloren, der Editor fragt vorher).
6. Die **Farbe** stellst du für den ganzen Satz rechts unter **Farbe** ein: **Je Tile** (ein Farbwert für das ganze Tile, am kompaktesten), **Je Zelle** (jede Zelle eine eigene Farbe; dann wählst du über dem Tile, ob ein Klick **Zeichen und Farbe**, **Nur Zeichen** oder **Nur Farbe** setzt) oder **Ohne**. Dazu kommt die **Hintergrundfarbe**.

![Der Tile-Editor im Bereich Grafik mit der Datei hg.vctiles: links die Tiles (ziegel markiert, dazu leer, gras, erde und weitere), in der Mitte das große 2 mal 2 Tile, rechts die Karten „ZEICHEN UND FARBE“ mit dem Zeichenwähler, „TILESET“ mit dem Tile-Namen und „Farbe gilt: Je Tile, Je Zelle, Ohne“ sowie „EIGENSCHAFTEN“.](bild:kachel-editor "Der Tile-Editor mit Tileset, Tile-Fläche und Zeichenwähler.")

### Eigenschaften und Füllstand

Rechts unter **Eigenschaften** vergibst du frei benannte Merkmale, zum Beispiel „solide“ oder „Leiter“ (höchstens acht je Satz): Name in **Neue Eigenschaft** eintippen, **Hinzufügen**. Pro Tile setzt du den Schalter. Ein Spiel kann später abfragen, ob man auf einem Tile stehen darf. Der Export schreibt sie als Tabelle `<name>_props` und als Konstanten `<name>_p_<eigenschaft>`.

Alle benutzten Zeichen aller Tiles ergeben beim Export **einen** gemeinsamen **Zielzeichensatz**. Gleiche Bilder zählen nur einmal. Der Balken unter **Zielzeichensatz** zeigt, wie voll er ist (zum Beispiel „187 von 256 Zeichen belegt“) und meldet einen Überlauf. Beim C64, Atari und MEGA65 gibt es den Schalter **Zeichenbit 7 setzen (Farbwahl des Zeichens)**.

## Die Map: Screen-Bank und Map-Editor

Öffnest du eine Screen-Bank (zum Beispiel `graphics/levels.vcscreen` aus `jumprun`), erscheint der Map-Editor automatisch.

- **Screens unten:** Unter der Map liegt die Leiste mit allen Maps (Screens) der Bank, jede mit Vorschaubild und Name. Ein Klick wählt sie; **Neuer Screen** hängt eine leere Map an, **Screen kopieren**, **Screen löschen** (Rückgängig stellt ihn wieder her) und **Nach vorn/Nach hinten** ordnen die Reihenfolge; die Reihenfolge ändern kannst du auch, indem du einen Screen in der Leiste an eine andere Stelle ziehst (ein Rückgängig-Schritt). Die Nummer („Screen 2 von 4“) ist die Auswahlnummer, mit der dein Programm die Map wählt.
- **Tile-Modus:** Links liegt das **Tile-Raster** des Tilesets. Ein Klick wählt den Pinsel. Werkzeuge (Tasten in Klammern): Stift (**D**), Linie (**L**), Rechteck (**R**, gefüllt oder als Rahmen), Füllen (**F**), Pipette (**I**, auch rechte Maustaste), Auswahl (**A**), Stempel (**S**), Löschen (**E**, setzt Tile 0). Beim Ziehen leuchten die berührten Zellen sofort auf; ein ganzer Zug ist **ein** Rückgängig-Schritt.
- **Auswahl:** Ziehe mit dem Auswahl-Werkzeug ein Rechteck. Dann kannst du es **als Stempel merken** (das Stempel-Werkzeug setzt es überall wieder ein), **leeren** (Entf), mit **Alt+Pfeiltasten** verschieben oder **als Tile anlegen …** (ein Dialog fragt nach dem Namen und ob die Auswahl auf der Map durch das neue Tile ersetzt werden soll; gibt es die Zellen schon als Tile, wird es benutzt).
- **Zellenmodus:** Mit der Taste **Tab** (oder dem Schalter **Tiles | Zellen**) wechselst du auf die **Zellebene**: Links erscheint die Zeichentafel; du setzt einzelne Zeichen **über** die Tiles (höchstens 255 solche Ausnahmen je Map). Das Werkzeug **Löschen** lässt das Tile darunter wieder durchscheinen; das Text-Werkzeug (**T**) setzt getippte Zeichen ab dem Cursor.
- **Ebenen:** Links schaltest du **Tile-Ebene** und **Zellenebene** einzeln ein und aus und lässt mit **Eigenschaften zeigen** eine gewählte Eigenschaft (zum Beispiel „solid“) farbig einblenden.
- Rechts stellst du **Name**, **Tileset**, **Größe** und **Ursprung** des Tile-Rasters ein und wählst die Farben der Map. Was nicht aufgeht, zum Beispiel die 25. Zeile beim C64 mit 2×2-Tiles, bleibt Restzelle (nur der Zellebene vorbehalten). Die Ansicht lässt sich auf **PAL** oder **NTSC** stellen.
- **Ansicht:** In der Werkzeugleiste zoomst du (**−**, **+**, „Einpassen“) und zeigst **Zellgitter** und **Tile-Grenzen**. Mit den Pfeiltasten bewegst du den Cursor über die Map; die Fußzeile nennt Spalte, Zeile und Tile.

![Der Bereich „Grafik“ mit dem Reiter „Maps“ im Projekt jumprun. Links die Tiles des Tilesets und die Schalter für Ebenen, in der Mitte die Map „lv1“ mit Boden, Plattformen, Leitern und Münzen, rechts die Felder zu Name, Größe, Farben und Ausgabe. Unter der Map stehen die vier Screens.](bild:kachel-karte "Der Map-Editor mit Tileset, Map und den Einstellungen zur Map.")

### Aus einem Textbildschirm wird eine Map

Hast du einen Textbildschirm gemalt, der sich wiederholende Blöcke enthält, wandelt **In Tiles zerlegen …** (Werkzeugleiste des Bildschirm-Editors) ihn um. Im Dialog **In Tiles zerlegen** wählst du die **Tile-Größe** (2 × 2, 3 × 3 oder 4 × 4); die Vorschau nennt das Ergebnis vorher. **Zerlegen** legt `<name>_tiles.vctiles` und `<name>_bank.vcscreen` neben den alten Screen; der alte bleibt bestehen. Danach öffnet der Tile-Editor das neue Tileset.

## Export

Wie überall: Werkzeugleiste ▸ **Exportieren …** (oder **Cmd/Strg+Umschalt+E**) oder automatisch beim Build. Ergebnis:

- **Bildschirm:** `<name>_chars` (Zeichencodes) und `<name>_attrs` (Farben, C64) sowie die Konstanten `_width`, `_height`, `_border` und `_bg`.
- **Tileset:** Tabellen `<name>_c0 …` (eine je Zelle des Tiles; Index = Tile-Nummer), `<name>_col`, `<name>_props` und den Zielzeichensatz `<name>_chars`; dazu die Konstanten `_tw`, `_th`, `_count`, `_glyphs`.
- **Screen-Bank:** pro Screen eine Map `<name>_map<i>` und die Zeigertabellen `<name>_screens_lo/hi`.

## Beispiel: Spielfeld aus Tiles

Im Projekt `examples/c64/jumprun` gehören zusammen: `graphics/hg.vctiles` (Tiles 2×2), `graphics/levels.vcscreen` (die Screen-Bank mit den Maps `lv1` bis `lv4`) und `graphics/chars.vcchar`. Dieses Programm zeichnet die erste Map:

```asm
.target c64
.cpu 6510 { illegals = deny }

.org $0801
.basicstub start

#include <c64/tiles.asm>

start:  sei
        ldx #0
copy:   .for p = 0, p <= 7, p += 1
        lda hg_chars+p*256,x        ; Zielzeichensatz des Tilesets nach $2800
        sta $2800+p*256,x
        .endfor
        inx
        bne copy
        lda #$1a                    ; Bildschirm bei $0400, Zeichensatz bei $2800
        sta $d018
        lda #$d8                    ; Multicolor-Zeichen einschalten
        sta $d016
        lda #9
        sta $d022
        lda #8
        sta $d023
        lda #levels_lv1_bg
        sta $d020
        sta $d021
        tiles_use hg_c0, hg_col, hg_props, hg_tw, hg_th, hg_count, levels_screens_lo, levels_screens_hi, levels_lv1_tiles_w, levels_lv1_tiles_h
        screen_draw levels_lv1_id   ; Screen "lv1" der Bank zeichnen
done:   jmp done

        tiles_runtime
.include "graphics/hg.vctiles"
.include "graphics/levels.vcscreen"
```

- `#include <c64/tiles.asm>` bindet die Tile-Bibliothek ein, die mit VintageCoder geliefert wird.
- Zuerst kommt der **Zielzeichensatz** des Tilesets (`hg_chars`) in den Speicher, denn die Tiles bestehen aus **seinen** Zeichen.
- `tiles_use` verbindet das Tileset mit der Bank. Die langen Namen sind Labels aus den beiden Exportdateien. Es ist die Zeile, die man am häufigsten abschreibt.
- `screen_draw` zeichnet den gewählten Screen (hier `levels_lv1_id`, die Nummer 0) in den Bildschirmspeicher und das Farb-RAM.
- `tiles_runtime` legt die Unterprogramme ab. Es steht **hinter** dem Hauptprogramm.

1. Kopiere `examples/c64/jumprun` und ersetze in der Kopie `jumprun.asm` durch das Programm oben.
2. Build mit **F7**, starten mit **F5**. Du siehst das erste Spielfeld mit Boden, Plattformen, Leitern und Münzen.
3. Öffne `graphics/hg.vctiles`, ändere im Tile-Editor ein Tile, speichere, starte den Build und das Programm neu. Die Map zeigt das geänderte Tile überall dort, wo es steht.

Wie ein ganzes Spiel die Tiles, ihre Eigenschaften und vier Maps nutzt, zeigt das unveränderte `examples/c64/jumprun`.

## Maps, die größer sind als der Bildschirm

Ein Screen darf bis zu 4096 Zeichenzellen breit oder hoch sein, zusammen höchstens 1048576.

### Große Maps im Map-Editor

Sobald die Map größer als das **Sichtfenster** ist (Vorgabe: ein Bildschirm), rollt die Arbeitsfläche, und darüber erscheint die **Übersicht** mit der ganzen Map (bei hohen Maps steht sie rechts daneben).

- **Springen:** Klicke oder ziehe in der Übersicht. Mit den Pfeiltasten verschiebst du dort das Fenster, mit Umschalt um ein ganzes Fenster.
- **Sichtfenster:** Der Rahmen auf der Map zeigt, was das Programm auf einmal sieht. Du verschiebst ihn an seinem Griff (beschriftet zum Beispiel „40 × 25“); Zeichnen verschiebt ihn nie. Ausschalten kannst du ihn mit **Sichtfenster** in der Werkzeugleiste.
- **Größe:** Rechts unter **Größe** in **Zellen** oder **Bildschirmen**. **Anbauen …** hängt an einer der vier Seiten Platz an, gefüllt mit einem Tile deiner Wahl; der vorhandene Inhalt bleibt an seinem Platz.
- **Scrollen** (nur C64): **Richtung**, **Rundumlauf**, **Farbe im Programm**, das **Sichtfenster in Zellen** und die **Speichergrenze**. Diese Angaben stehen in der Datei; sie ändern weder Export noch Programm, sondern dienen der Prüfung.
- **Speicher und Prüfung:** Du siehst, wie viele Byte Map, alle Maps und Tileset als Tabellen brauchen (ohne Zeichensatz). Hinweise nennen Probleme und springen mit **Stelle zeigen** hin. Bei **eine Farbe** markierst du mit **Markieren** die Tiles, die eine andere Farbe haben.

Den **Rundumlauf** kann die Scrollbibliothek noch nicht; sie hält am Rand der Map an. Der Editor zeigt trotzdem, ob die gegenüberliegenden Ränder zusammenpassen.

### Im Programm: die Scrollbibliothek

Am C64 zeigt die **Scrollbibliothek** `<c64/scroll.asm>` davon einen Ausschnitt und verschiebt ihn punktweise, waagerecht, senkrecht oder in beide Richtungen. Sie steht neben der Tile-Bibliothek und nutzt dieselbe Screen-Bank.

Dieses Programm läuft ohne Mediendateien: Es baut sich eine Karte von drei Bildschirmbreiten selbst und schiebt sie nach rechts.

```asm
.target c64
.basicstub start

.const VIEW_COLOR = 7

#include <c64/tiles.asm>
#include <c64/scroll.asm>

start:  lda #0
        sta $d020
        sta $d021
        tiles_use zeichen, farben, merkmale, 1, 1, 2, karte_lo, karte_hi, 120, 25
        screen_select 0
        view_init 0, 0, 40, 25          ; Fenster: Bildzeile 0, Spalte 0, 40 x 25 Zeichen
        view_set 0, 0                   ; an den Anfang der Karte
schleife:
        jsr view_wait
        lda #1
        jsr scroll_x                    ; 1 Punkt nach rechts; Carry = 1: Kartenrand
        jsr view_update
        jmp schleife

zeichen:  .byte 32, 160                 ; Tile 0: leer, Tile 1: Block
farben:   .byte 7, 7
merkmale: .byte 0, 1
karte_lo: .byte <karte
karte_hi: .byte >karte
karte:    .for z = 0, z < 25, z += 1    ; 120 x 25 Tiles: drei Bildschirme breit
          .for s = 0, s < 120, s += 1
          .byte (s + z) % 9 == 0
          .endfor
          .endfor

        tiles_runtime
        scroll_runtime
```

- `view_init` legt das Fenster fest, `view_set` springt an eine Stelle der Karte.
- In der Schleife wartet `view_wait` auf den richtigen Moment, `scroll_x` verschiebt um die Punkte in A, `view_update` bringt das auf den Bildschirm.
- Deine Spiellogik gehört **hinter** `view_update`.

Alle Aufrufe, Schalter und Grenzen beschreibt die Hilfe unter **Assembler: Systembibliothek**, Abschnitt „Scrollende Karten“. Ein ganzes Spiel zeigt `examples/c64/muenzpfad`: eine Map mit 8 Bildschirmbreiten, ein fester Münzzähler darüber, Stege, Leitern und Münzen aus den Eigenschaften der Tiles.

![Der Map-Editor mit der Datei level.vcscreen (160 mal 10 Zellen): oben der Überblicksstreifen der ganzen Karte mit dem Sichtfenster, darunter der Ausschnitt mit der Markierung „40 × 20“, links die Tiles, rechts die Karten „AUSWAHL UND EBENEN“, „KARTE“ mit Name, Tileset und Größe 320 mal 20 Zellen sowie die Farben. Unten ist der Abschnitt „Scrollen“ zu sehen.](bild:scroll-karte "Eine große Karte im Map-Editor: der Überblicksstreifen oben zeigt die ganze Karte, das Sichtfenster markiert, was der Bildschirm zeigt.")

### Farbe je Tile in voller Höhe

Hat jedes Tile seine eigene Farbe (`SCROLL_COLOR = SCROLL_KACHEL`), muss beim Grobschritt auch der Farbspeicher kopiert werden. Zusammen mit dem Bildschirm ist das mehr Arbeit, als in ein Bild passt: ohne weitere Vorkehrung scrollt das Fenster senkrecht nur bis 18 Zeilen. Mit einem zweiten Bildschirmspeicher (`SCROLL_BUFFER`) geht es in voller Höhe: Die Bibliothek baut den nächsten Bildschirm schon vorab unsichtbar auf und kopiert beim Grobschritt nur noch die Farbe.

```asm
.target c64
.basicstub start
* = $1000                               ; darunter liegt der zweite Bildschirm

.const SCROLL_Y = 1
.const SCROLL_COLOR = SCROLL_KACHEL
.const SCROLL_BUFFER = $0c00

#include <c64/tiles.asm>
#include <c64/scroll.asm>

start:  lda #0
        sta $d020
        sta $d021
        tiles_use zeichen, farben, merkmale, 1, 1, 2, karte_lo, karte_hi, 120, 60
        screen_select 0
        view_init 0, 0, 40, 25
        view_set 0, 0
schleife:
        jsr view_wait                   ; baut hier auch den nächsten Bildschirm auf
        lda #2
        jsr scroll_x
        lda #2
        jsr scroll_y
        jsr view_update
        jmp schleife

zeichen:  .byte 160, 160                ; beide Tiles: ein voller Block
farben:   .byte 6, 7                    ; Tile 0 blau, Tile 1 gelb
merkmale: .byte 0, 1
karte_lo: .byte <karte
karte_hi: .byte >karte
karte:    .for z = 0, z < 60, z += 1
          .for s = 0, s < 120, s += 1
          .byte (s + z) % 7 == 0
          .endfor
          .endfor

        tiles_runtime
        scroll_runtime
```

Das kostet Speicher und Zeit: mit allen Richtungen rund 12 KB Code und 1 KB für den zweiten Bildschirm, je Grobschritt rund 12000 Takte für den Aufbau und 12000 für die Farbe. Bis 4 Punkte je Bild läuft es flüssig, mit Ausnahmen bei schräger Fahrt (vor allem mit NTSC). Die Tabelle dazu steht in der Hilfe.

## Hardware-Besonderheiten und Grenzen

| System | Bildschirm | Zeichen / Farbe | Besonderheit |
|---|---|---|---|
| C64 | 40×25 Zellen, 1000 Bytes + 1000 Farben | 256 Zeichen, 16 Farben | Farb-RAM `$D800`; Bildschirmspeicher und Zeichensatz müssen in derselben 16-KB-Bank des VIC liegen |
| VC-20 | 22×23 | 256 Zeichen | wenig Speicher; der Speicherausbau bestimmt die Adressen |
| Plus/4 | 40×25 | 256 Zeichen, 121 Farben (TED) | TED-Palette im Editor noch nicht vollständig (Hinweis „TED-Palette fehlt“) |
| Atari (ANTIC 2) | 40×24 | 128 Zeichen | Inversdarstellung über Bit 7 |
| MEGA65 | Zeilen und Spalten je nach Profil | wie C64, zusätzlich Vollfarbzeichen | 256-Farben-Palette |

Grenzen der Tiles: höchstens **16** Zeichen je Tile-Seite, höchstens **255** Zellausnahmen je Screen, Tileset bis zu 256 Zeichenbildern im Zielzeichensatz. Reichen 256 Zeichen nicht, gleichst du Zeichen zusammen oder nutzt weniger verschiedene Bausteine.

## Vom Editor ins Programm

- **Assembler:** `.include "graphics/<name>.vctiles"` bzw. `.vcscreen` hinter dem Hauptprogramm, für Tilemaps `#include <c64/tiles.asm>` (`tiles_use`, `screen_draw`), siehe die Programme in diesem Kapitel.
- **BASIC:** Export im Format **BASIC DATA**, mit `#include` einbinden und mit `READ`/`POKE` in den Bildschirmspeicher kopieren.
- **Rohdaten:** Format **Binär** für `.incbin` oder zum Laden von Diskette.
- **Atari und MEGA65:** gleiche Dateien, andere Zieladressen; für den Atari zeigt `examples/atari/jumprun` den Weg.

## Fehlerfälle

- **Map zeigt Unsinn:** Der Zielzeichensatz wurde nicht geladen oder liegt nicht auf einer 2-KB-Grenze. Er muss in `$d018` eingestellt sein.
- **Die Map wird nicht gezeichnet:** `tiles_use` fehlt oder nennt falsche Labels, oder `tiles_runtime` fehlt hinter dem Programm.
- **„Überlauf“ im Zielzeichensatz:** Du benutzt mehr als 256 verschiedene Zeichenbilder. Lösche Tiles oder gleiche Zeichen zusammen (**Zusammenführen** bei gleichen Tiles).
- **Im Tile-Editor lässt sich nichts zeichnen:** Dem Satz fehlt ein Zeichensatz. Rechts unter **Zielzeichensatz** erst einen hinzufügen.

## Wie geht es weiter?

- Zeichen malst du im [Zeichensatz-Editor](kapitel:zeichensatz), Farben wählst du aus der [Palette](kapitel:paletten), bewegliche Figuren sind [Sprites](kapitel:sprites).
- Begriffe: Glossar am Ende des Anwenderhandbuchs: Tile, Map, Bank, Zelle, Farb-RAM.

Wenn du eigene Farben bestimmen willst (MEGA65), geht es im nächsten Kapitel um [Paletten](kapitel:paletten). Nachschlagen: [Bildschirm-Editor](hilfe:screen), [Tile-Editor](hilfe:tiles), [Export](hilfe:export).
