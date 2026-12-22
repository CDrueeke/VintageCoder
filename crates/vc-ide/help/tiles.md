# Tile-Editor

Ein **Tileset** (`.vctiles`, Art `tileset`) besteht aus Tiles gleicher Größe **B×H** (1 bis 16 Zeichen je Seite). Jede Zelle eines Tiles nennt ein
Zeichen und den Zeichensatz, aus dem es stammt; ein Satz darf mehrere Zeichensätze benutzen. Die Map (welches Tile wo steht) liegt nicht im Satz,
sondern in einer Screen-Bank (`.vcscreen`), die den Satz in `tilesets` nennt.

## Aufbau
Der Editor hat drei Bereiche nebeneinander (in schmalen Fenstern rutscht der rechte nach unten).

![Der Tile-Editor im Bereich Grafik mit der Datei hg.vctiles: links die Tiles (ziegel markiert, dazu leer, gras, erde und weitere), in der Mitte das große 2 mal 2 Tile, rechts die Karten „ZEICHEN UND FARBE“ mit dem Zeichenwähler, „TILESET“ mit dem Tile-Namen und „Farbe gilt: Je Tile, Je Zelle, Ohne“ sowie „EIGENSCHAFTEN“.](bild:kachel-editor "Der Tile-Editor mit Tileset, Tile-Fläche und Zeichenwähler.")

- **Links** das **Tileset**: Miniatur, Name und wie oft das Tile in den Screen-Bänken des Projekts benutzt wird („0×“ heißt unbenutzt); ein **=** zeigt ein Tile an, das gleich einem früheren ist. **Neues Tile** (Plus) legt eins an. Bei mehreren Tilesets im Projekt stehen darunter die **Tilesets**.
- **In der Mitte** die Werkzeugleiste (Rückgängig, Wiederholen, Spiegeln waagerecht und senkrecht, **Tile drehen** 90° nur bei quadratischen Tiles, Zellen rollen in vier Richtungen, **Leeren**, **Kopieren**, **Einfügen**, **Exportieren …**, **Speichern**) und das große Tile. Linke Taste (auch ziehen) setzt das gewählte Zeichen in die Zelle, rechte Taste oder Alt+Klick nimmt das Zeichen der Zelle als Pinsel auf, Pfeiltasten wandern, **Enter** setzt das Zeichen, **I** nimmt es auf. Daneben die **Zeichentafel** (bei mehreren Zeichensätzen mit Reitern).
- **Rechts** der Abschnitt **Tile**: Name, **Farbe**, **Hintergrundfarbe**, **Eigenschaften**, **Größe der Tiles** (Breite und Höhe, 1 bis 16, dann **Übernehmen**; beim Verkleinern geht Belegtes verloren, der Editor fragt vorher), **Zielzeichensatz** und die Tile-Aktionen **Duplizieren**, **Zusammenführen** (bei einem Tile, das gleich einem früheren ist: das Tile entfällt, die Bänke zeigen danach auf die frühere) und **Löschen**. Gibt es Screen-Bänke, die den Satz benutzen, fragt der Editor vor dem Löschen: Verweise auf das gelöschte Tile werden zu Tile 0, höhere Nummern rücken nach, der Satz wird gespeichert.

Ein neues Tileset legt der Dialog **Neue Datei** in dieser Version noch nicht an.

## Farbe
Die Farbart gilt für den ganzen Satz (Abschnitt **Tile**, **Farbe gilt**): *Je Tile* (ein Farbbyte je Tile, am kompaktesten), *Je Zelle* (jede Zelle hat eine eigene Farbe; über dem Tile wählst du, ob ein Klick Zeichen und Farbe, nur das Zeichen oder nur die Farbe setzt) oder *Ohne*.
Beim Atari setzt der Schalter „Zeichenbit 7 setzen (Farbwahl des Zeichens)“ das Zeichenbit 7 (zweite Farbgruppe, Zielzeichensatz höchstens 128 Zeichen).

## Zeichensätze und Füllstand
Die Reiter über der Zeichentafel zeigen die Zeichensätze des Satzes. Unter **Zielzeichensatz** fügt **Hinzufügen** einen aus dem Projekt hinzu (nur mit gleichem Profil wie der erste), **`<Name>` entfernen** nimmt einen unbenutzten wieder heraus. Beim Export entsteht aus allen benutzten Glyphen **ein** Zielzeichensatz; gleiche Bilder zählen einmal. Der Balken zeigt, wie voll er wird (z. B. „187 von 256 Zeichen belegt“) und meldet einen Überlauf.

## Eigenschaften
Frei benannte Merkmale wie „solide“ oder „Leiter“ (höchstens acht je Satz): Name bei **Neue Eigenschaft** eintippen, **Hinzufügen**, dann je Tile den Schalter setzen. Der Export schreibt sie als Byte-Tabelle `<name>_props` und die Konstanten `<name>_p_<eigenschaft>`.

## Export
**Exportieren …** in der Werkzeugleiste öffnet den [Export-Dialog](help:export) wie in den anderen Editoren. Ergebnis: je Zelle eine Tabelle `<name>_c0 …` (Index = Tile-Nummer), `<name>_col` (je Tile) oder `<name>_col0 …` (je Zelle),
`<name>_props`, der zusammengeführte Zeichensatz `<name>_chars` und die Konstanten `_tw`, `_th`, `_count`, `_glyphs`. Der Satz braucht mindestens einen Zeichensatz.

## Beispiele
- `examples/c64/jumprun`: ein Tileset `hg` (21 Tiles zu 2×2, Eigenschaften „solid“ und „ladder“) und eine Screen-Bank `levels` mit den vier Bildern; Zeichnen, Map-Kopie ins RAM und Eigenschaften kommen aus der Bibliothek (`#include <c64/tiles.asm>`). Alle 256 Zeichen des Zeichensatzes sind angepinnt, der Zielzeichensatz `hg_chars` ist deshalb der Spielzeichensatz. Prüfung der Bilder im Emulator: `python3 tools/check_jumprun_c64.py`.

## Alte Tilemaps
Dateien der früheren Art `tilemap` (Tiles und Map in einer Datei) wandelt `vcc` auf der Kommandozeile um: `vcc media migrate-tiles` macht aus allen alten Maps des Projekts je Ordner ein Tileset und eine Screen-Bank (ein Screen je Map); mit `--keep` bleiben die alten Dateien.
