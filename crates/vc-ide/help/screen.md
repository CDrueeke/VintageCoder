# Bildschirm-Editor

Textbildschirm; die Größe kommt aus dem Profil: 40×25 mit Farb-RAM (C64), 22×23 (VC-20), 40×24 (Plus/4, Atari ANTIC 2).

- Werkzeuge: Zeichen setzen, Text tippen, Füllen, Rahmen, Pipette, Löschen.
- Links den **Zeichencode** aus dem Zeichensatz wählen und die **Farbe** (C64: Farbe je Zelle).
- Als Zeichenquelle dient der verknüpfte Zeichensatz; ohne ihn der Systemzeichensatz.
- Export: `<name>_chars` (und `<name>_attrs` mit Farbwerten beim C64) plus Konstanten `_width`, `_height`, `_border`, `_bg`.
- Laden: `gfx_load_screen` (Assembler) / `gosub @gfx_screen` (BASIC).

## Aufbau
Der Editor hat drei Bereiche nebeneinander (in schmalen Fenstern rutscht der rechte nach unten).

![Der Bildschirm-Editor im Bereich Grafik mit der Datei title.vcscreen: links die Zeichenauswahl und die Liste der Bildschirm-Dateien, in der Mitte die 40 mal 25 große Textbildschirm-Fläche mit dem Titelbild „Hugo & Gumbo“ auf türkisem Grund, rechts die Karten „ZEICHENFARBE“, „BILDSCHIRM“ mit den Systemfarben und dem Zeichensatz und „AUSGABE“.](bild:bildschirm-editor "Der Bildschirm-Editor mit Zeichenauswahl, Bildschirm-Fläche und Einstellungen.")

- **Links** die **Zeichentafel** mit dem Namen des Zeichensatzes (Pfeiltasten wählen ein Zeichen) und, wo es Farb-RAM gibt (C64), die **Zeichenfarbe**; bei mehreren Bildschirm-Dateien im Projekt darunter die **Bildschirm-Dateien**.
- **In der Mitte** die Werkzeugleiste (Zeichen setzen **D**, Rahmen **R**, Füllen **F**, Text tippen **T**, Pipette **I**, Löschen **E**, Rückgängig, Wiederholen, **In Tiles zerlegen …**, **Exportieren …**, **Speichern**), eine Hinweiszeile zum gewählten Werkzeug und der Bildschirm. Klick oder Ziehen wendet das Werkzeug an, die rechte Maustaste löscht; Pfeiltasten bewegen den Cursor, **Enter** wendet das Werkzeug an der Cursorzelle an.
- **Rechts** der Abschnitt **Bildschirm**: Größe, **Farben des Systems** (Rahmen, Hintergrund, Zeichen), **Zeichensatz** (Auswahl oder **Ohne Zeichensatz**, dann gilt der Systemzeichensatz), die Videonorm (Projekt, PAL, NTSC) und **Ausgabe** mit **Exportieren …**. Das öffnet den [Export-Dialog](help:export).

Die Rastergröße kommt aus dem Profil des Zielsystems. Einen neuen Bildschirm legt der Dialog **Neue Datei** in dieser Version noch nicht an.

## Screen-Banken mit Tiles
Eine `.vcscreen`-Datei mit `screens` ist eine **Screen-Bank**: ein oder mehrere Screens, die aus Tiles eines [Tilesets](help:tiles) aufgebaut sind. Sie bearbeitest du im **Map-Editor** (Grafik ▸ Maps, siehe [Bildschirm- und Tile-Editor](kapitel:bildschirm-kacheln)). Eine Bank lässt sich wie jeder Bildschirm exportieren; die Bank liefert je Screen `<name>_map<i>`, die Patch-Listen und den gemeinsamen Zielzeichensatz.

Ein Screen darf bis zu 4096 Zeichenzellen breit oder hoch sein (zusammen höchstens 1048576). Maps, die größer sind als der Bildschirm, zeigt am C64 die [Scrollbibliothek](help:asm-library).

## Große Maps
Ist eine Map größer als das Sichtfenster (Vorgabe: ein Bildschirm), zeigt der Map-Editor einen Ausschnitt und rollt.

- **Übersicht** über der Map (bei hohen Maps rechts daneben): die ganze Map klein. Der durchgezogene Rahmen ist das Sichtfenster, der gestrichelte der gezeigte Teil. Klick oder Ziehen springt, Pfeiltasten verschieben (mit Umschalt um ein Fenster), **Pos1** und **Ende** gehen an Anfang und Ende.
- **Sichtfenster:** der Rahmen auf der Map, außerhalb abgedunkelt. Du verschiebst ihn an seinem Griff (beschriftet zum Beispiel „40 × 25“) oder über die Übersicht; Zeichnen verschiebt ihn nie. Der Schalter **Sichtfenster** in der Werkzeugleiste blendet ihn aus.
- **Rollen:** Mausrad (ohne senkrechten Rollweg waagerecht), Ziehen an den Rand beim Zeichnen oder die Cursortasten (**Pos1**/**Ende**, **Bild auf**/**Bild ab**).
- **Größe** rechts in Zellen oder Bildschirmen. **Anbauen …** hängt links, rechts, oben oder unten Platz an und füllt ihn mit einem Tile; der vorhandene Inhalt bleibt an seinem Platz.
- **Scrollen** (nur C64, steht in der Datei): Richtung, Rundumlauf, Farbe im Programm (eine Farbe oder je Tile), Größe des Sichtfensters und eine Grenze für den Speicher. Export und Bibliothek lesen diese Angaben nicht; sie dienen der Prüfung.
- **Speicher** und **Prüfung:** Byte für Map, alle Maps und Tileset (ohne Zeichensatz), Hinweise mit **Stelle zeigen** (Ränder beim Rundumlauf, freie Zellen) und **Markieren** (Tiles, deren Farbe bei „eine Farbe“ nicht zum Fenster passt). Den Rundumlauf kann die Scrollbibliothek noch nicht.

### In Tiles zerlegen
Im Bildschirm-Editor (Textbildschirm) wandelt der Knopf **In Tiles zerlegen …** in der Werkzeugleiste einen Zeichen-Screen um (Dialog „In Tiles zerlegen“): **Tile-Größe** wählen (2 × 2, 3 × 3 oder 4 × 4), die Vorschau nennt das Ergebnis. **Zerlegen** legt `<name>_tiles.vctiles` und `<name>_bank.vcscreen` neben den alten Screen und öffnet das neue Tileset; der alte Screen bleibt.
