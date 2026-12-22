# SPDX-License-Identifier: GPL-3.0-or-later
# Map editor (E10): bank file with a tile set and several maps ("screens")
karten-leer-titel = Map editor
karten-leer-kein-projekt = Open a project first, then you can edit the maps (screens) of a bank file here.
karten-leer-text = Choose a bank file (.vcscreen with tile set and maps) from the project or open another one.
karten-dateien = Bank files
karten-keine-dateien = The project does not contain a bank file yet.
karten-datei-oeffnen = Open bank file …
karten-kacheln = Tiles
karten-zeichen = Characters
karten-zeichensatz = Character set
karten-kachelliste = Tile set with { $n ->
    [one] 1 tile
   *[other] { $n } tiles
 }; Tab switches the mode
karten-kachel-ansage = Tile { $n }: { $name }
karten-tafel-label = Character table with { $n } characters; arrow keys choose a character
karten-zeichen-ansage = Character { $n }, { $hex }
karten-zeichenfarbe = Color of the characters
karten-ebenen = Layers
karten-ebene-kacheln = Tile layer
karten-ebene-zellen = Cell layer
karten-eigenschaften-zeigen = Show properties
karten-eigenschaft = Property
karten-werkzeuge = Map tools
karten-modus = Mode
karten-modus-kacheln = Tiles
karten-modus-zellen = Cells
karten-gefuellt = Filled rectangle
karten-auswahl-stempel = Keep as stamp
karten-auswahl-kachel = Create as tile …
karten-auswahl-leeren = Clear selection
karten-groesse-chip = { $w } × { $h }
karten-ursprung-chip = Origin { $x }, { $y }
karten-flaeche-label = Map
karten-flaeche-aria = Map, { $w } × { $h } cells; arrow keys move the cursor, Enter applies the tool, Tab switches the mode
karten-ansage-kachel = Column { $x }, row { $y }: tile { $n } ({ $name })
karten-ansage-zelle = Column { $x }, row { $y }
karten-ansage-aussen = Column { $x }, row { $y }: outside the tile grid
karten-levels-label = Screens of the bank
karten-neues-level = New screen
karten-level-dupl = Copy screen
karten-level-loeschen = Delete screen
karten-level-vor = Move forward
karten-level-zurueck = Move back
karten-fuss = Screen { $n } of { $m }
karten-karte-titel = Map
karten-kasten-werkzeug = Selection and layers
karten-kasten-speicher = Memory
karten-auswahl = Selection
karten-name = Name
karten-kachelsatz = Tile set
karten-groesse = Size
karten-breite = Width
karten-hoehe = Height
karten-ursprung = Origin
karten-ursprung-x = Origin, column
karten-ursprung-y = Origin, row
karten-farben = Colors
karten-farbe-hintergrund = Background
karten-farbe-rand = Border
karten-farbe-zeichen = Characters
karten-bank-levels = { $n ->
    [one] 1 screen
   *[other] { $n } screens
 } share the tile set and the character set
karten-pruefung = Check
karten-pruefung-satz-ok = The tile set is loaded
karten-pruefung-patches = { $n ->
    [one] 1 free cell lies over the tiles
   *[other] { $n } free cells lie over the tiles
 }
karten-neue-kachel-titel = Create selection as tile
karten-neue-kachel-name = Name of the new tile
karten-neue-kachel-dup = These cells already exist as tile { $n }; it will be used.
karten-neue-kachel-ersetzen = Replace the selection on the map with the tile
karten-neue-kachel-nicht-ausgerichtet = The selection is not on the tile grid; the tile is created, the map stays unchanged.
karten-neue-kachel-ok = Create
karten-frage-titel = Unsaved changes
karten-bit7 = Character bit 7 (inverse)
karten-zoom-aus = Zoom out
karten-zoom-ein = Zoom in
karten-einpassen = Fit
karten-gitter = Show cell grid
karten-kachelgrenzen = Show tile borders
karten-ansicht = View
karten-alles-auswaehlen = Select all
# Scrolling maps: viewport, overview, size, extending, scrolling, memory and checks
karten-fenster = Viewport
karten-fenster-lage = Viewport from column { $x }, row { $y }
karten-fenster-lage-kurz = Viewport { $x }, { $y }
karten-fenster-griff = Move the { $w } × { $h } viewport: drag or use the arrow keys, with Shift by a whole viewport
karten-uebersicht-aria = Overview of the map, { $w } × { $h } cells; arrow keys move the viewport
karten-einheit = Unit
karten-einheit-zellen = Cells
karten-einheit-bildschirme = Screenfuls
karten-breite-bildschirme = Width in screenfuls
karten-hoehe-bildschirme = Height in screenfuls
karten-anbauen = Extend …
karten-anbauen-titel = Extend the map
karten-anbauen-seite = Side
karten-seite-left = left
karten-seite-right = right
karten-seite-top = top
karten-seite-bottom = bottom
karten-anbauen-wieviel = Amount
karten-anbauen-fuellen = Fill with
karten-anbauen-neu = New size: { $w } × { $h } cells. The existing content stays where it is.
karten-anbauen-zu-gross = Too large: at most 4096 cells in each direction and { $n } cells in total.
karten-anbauen-ok = Extend
karten-scroll-titel = Scrolling
karten-scroll-richtung = Direction
karten-scroll-x = horizontal
karten-scroll-y = vertical
karten-scroll-xy = both
karten-scroll-rundum = Wrap around
karten-scroll-farbe = Colour in the program
karten-scroll-farbe-fest = one colour
karten-scroll-farbe-kachel = per tile
karten-scroll-fensterfarbe = Viewport colour
karten-scroll-markieren = Mark deviating tiles
karten-scroll-nur-c64 = The scrolling library exists for the C64 only so far.
karten-scroll-fenster = Viewport in cells
karten-scroll-fenster-b = Viewport width
karten-scroll-fenster-h = Viewport height
karten-scroll-grenze = Memory limit in KB
karten-speicher-map = This map
karten-speicher-maps = All maps
karten-speicher-satz = Tile set
karten-speicher-summe = Total
karten-byte = { $n } bytes
karten-speicher-grenze = Limit { $n } KB
karten-speicher-ohne = Exported tables without the character set
karten-stelle-zeigen = Show place
karten-markieren = Mark
karten-tile-abweichend = Tile { $n }: { $name }, different colour than the viewport
karten-hinweise = { $n ->
    [one] 1 note
   *[other] { $n } notes
 }
karten-hinweis-speicher = Maps and tile set take { $bytes } bytes, more than the limit of { $limit } bytes.
karten-hinweis-kleiner = The map is smaller than the viewport ({ $w } × { $h } cells).
karten-hinweis-rundum = The scrolling library cannot wrap around yet: it stops at the edge of the map.
karten-hinweis-rand-x = { $zellen ->
    [one] When wrapping around, the last column meets the first: the cells differ in one row (row { $liste }).
   *[other] When wrapping around, the last column meets the first: the cells differ in { $zellen } rows (rows { $liste }).
 }
karten-hinweis-rand-y = { $zellen ->
    [one] When wrapping around, the bottom row meets the top row: the cells differ in one column (column { $liste }).
   *[other] When wrapping around, the bottom row meets the top row: the cells differ in { $zellen } columns (columns { $liste }).
 }
karten-hinweis-farbe = { $n ->
    [one] 1 tile in use has a different colour than the viewport and shows in the viewport colour in the program.
   *[other] { $n } tiles in use have a different colour than the viewport and show in the viewport colour in the program.
 }
karten-hinweis-hoehe18 = Colour per tile with vertical scrolling works up to 18 rows only; the viewport has { $h }.
karten-hinweis-layout = The scrolling library reads row-wise maps with an 8-bit index only; this file is laid out differently.
karten-hinweis-zellen = { $n ->
    [one] 1 free cell is not shown while scrolling.
   *[other] { $n } free cells are not shown while scrolling.
 }
