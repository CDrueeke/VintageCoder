# SPDX-License-Identifier: GPL-3.0-or-later
# Map-Editor (E10): Bank-Datei mit Tileset und mehreren Maps („Screens“)
karten-leer-titel = Map-Editor
karten-leer-kein-projekt = Öffne zuerst ein Projekt, dann kannst du hier die Maps (Screens) einer Bank-Datei bearbeiten.
karten-leer-text = Wähle eine Bank-Datei (.vcscreen mit Tileset und Maps) aus dem Projekt oder öffne eine andere.
karten-dateien = Bank-Dateien
karten-keine-dateien = Das Projekt enthält noch keine Bank-Datei.
karten-datei-oeffnen = Bank-Datei öffnen …
karten-kacheln = Tiles
karten-zeichen = Zeichen
karten-zeichensatz = Zeichensatz
karten-kachelliste = Tileset mit { $n ->
    [one] 1 Tile
   *[other] { $n } Tiles
 }; Tab wechselt den Modus
karten-kachel-ansage = Tile { $n }: { $name }
karten-tafel-label = Zeichentafel mit { $n } Zeichen; Pfeiltasten wählen ein Zeichen
karten-zeichen-ansage = Zeichen { $n }, { $hex }
karten-zeichenfarbe = Farbe der Zeichen
karten-ebenen = Ebenen
karten-ebene-kacheln = Tile-Ebene
karten-ebene-zellen = Zellenebene
karten-eigenschaften-zeigen = Eigenschaften zeigen
karten-eigenschaft = Eigenschaft
karten-werkzeuge = Werkzeuge der Map
karten-modus = Modus
karten-modus-kacheln = Tiles
karten-modus-zellen = Zellen
karten-gefuellt = Rechteck gefüllt
karten-auswahl-stempel = Als Stempel merken
karten-auswahl-kachel = Als Tile anlegen …
karten-auswahl-leeren = Auswahl leeren
karten-groesse-chip = { $w } × { $h }
karten-ursprung-chip = Ursprung { $x }, { $y }
karten-flaeche-label = Map
karten-flaeche-aria = Map, { $w } × { $h } Zellen; Pfeiltasten bewegen den Cursor, Enter wendet das Werkzeug an, Tab wechselt den Modus
karten-ansage-kachel = Spalte { $x }, Zeile { $y }: Tile { $n } ({ $name })
karten-ansage-zelle = Spalte { $x }, Zeile { $y }
karten-ansage-aussen = Spalte { $x }, Zeile { $y }: außerhalb des Tile-Rasters
karten-levels-label = Screens der Bank
karten-neues-level = Neuer Screen
karten-level-dupl = Screen kopieren
karten-level-loeschen = Screen löschen
karten-level-vor = Nach vorn
karten-level-zurueck = Nach hinten
karten-fuss = Screen { $n } von { $m }
karten-karte-titel = Map
karten-kasten-werkzeug = Auswahl und Ebenen
karten-kasten-speicher = Speicher
karten-auswahl = Auswahl
karten-name = Name
karten-kachelsatz = Tileset
karten-groesse = Größe
karten-breite = Breite
karten-hoehe = Höhe
karten-ursprung = Ursprung
karten-ursprung-x = Ursprung, Spalte
karten-ursprung-y = Ursprung, Zeile
karten-farben = Farben
karten-farbe-hintergrund = Hintergrund
karten-farbe-rand = Rand
karten-farbe-zeichen = Zeichen
karten-bank-levels = { $n ->
    [one] 1 Screen
   *[other] { $n } Screens
 } teilen sich Tileset und Zeichensatz
karten-pruefung = Prüfung
karten-pruefung-satz-ok = Das Tileset ist geladen
karten-pruefung-patches = { $n ->
    [one] 1 freie Zelle liegt über den Tiles
   *[other] { $n } freie Zellen liegen über den Tiles
 }
karten-neue-kachel-titel = Auswahl als Tile anlegen
karten-neue-kachel-name = Name des neuen Tiles
karten-neue-kachel-dup = Diese Zellen gibt es schon als Tile { $n }; es wird benutzt.
karten-neue-kachel-ersetzen = Auswahl auf der Map durch das Tile ersetzen
karten-neue-kachel-nicht-ausgerichtet = Die Auswahl liegt nicht auf dem Tile-Raster; das Tile wird angelegt, die Map bleibt unverändert.
karten-neue-kachel-ok = Anlegen
karten-frage-titel = Ungespeicherte Änderungen
karten-bit7 = Zeichenbit 7 (invers)
karten-zoom-aus = Verkleinern
karten-zoom-ein = Vergrößern
karten-einpassen = Einpassen
karten-gitter = Zellgitter zeigen
karten-kachelgrenzen = Tile-Grenzen zeigen
karten-ansicht = Ansicht
karten-alles-auswaehlen = Alles auswählen
# Scrollende Maps: Sichtfenster, Übersicht, Größe, Anbauen, Scrollen, Speicherbedarf und Prüfung
karten-fenster = Sichtfenster
karten-fenster-lage = Fenster ab Spalte { $x }, Zeile { $y }
karten-fenster-lage-kurz = Fenster { $x }, { $y }
karten-fenster-griff = Sichtfenster { $w } × { $h } verschieben: ziehen oder Pfeiltasten, mit Umschalt um ein ganzes Fenster
karten-uebersicht-aria = Übersicht der Map, { $w } × { $h } Zellen; Pfeiltasten verschieben das Sichtfenster
karten-einheit = Einheit
karten-einheit-zellen = Zellen
karten-einheit-bildschirme = Bildschirme
karten-breite-bildschirme = Breite in Bildschirmen
karten-hoehe-bildschirme = Höhe in Bildschirmen
karten-anbauen = Anbauen …
karten-anbauen-titel = An die Map anbauen
karten-anbauen-seite = Seite
karten-seite-left = links
karten-seite-right = rechts
karten-seite-top = oben
karten-seite-bottom = unten
karten-anbauen-wieviel = Wie viel
karten-anbauen-fuellen = Füllen mit
karten-anbauen-neu = Neu: { $w } × { $h } Zellen. Der vorhandene Inhalt bleibt an seinem Platz.
karten-anbauen-zu-gross = Zu groß: höchstens 4096 Zellen je Richtung und { $n } Zellen zusammen.
karten-anbauen-ok = Anbauen
karten-scroll-titel = Scrollen
karten-scroll-richtung = Richtung
karten-scroll-x = waagerecht
karten-scroll-y = senkrecht
karten-scroll-xy = beides
karten-scroll-rundum = Rundumlauf
karten-scroll-farbe = Farbe im Programm
karten-scroll-farbe-fest = eine Farbe
karten-scroll-farbe-kachel = je Tile
karten-scroll-fensterfarbe = Farbe des Fensters
karten-scroll-markieren = Abweichende markieren
karten-scroll-nur-c64 = Die Scrollbibliothek gibt es bisher nur für den C64.
karten-scroll-fenster = Sichtfenster in Zellen
karten-scroll-fenster-b = Breite des Sichtfensters
karten-scroll-fenster-h = Höhe des Sichtfensters
karten-scroll-grenze = Speichergrenze in KB
karten-speicher-map = Diese Map
karten-speicher-maps = Alle Maps
karten-speicher-satz = Tileset
karten-speicher-summe = Zusammen
karten-byte = { $n } Byte
karten-speicher-grenze = Grenze { $n } KB
karten-speicher-ohne = Exportierte Tabellen ohne Zeichensatz
karten-stelle-zeigen = Stelle zeigen
karten-markieren = Markieren
karten-tile-abweichend = Tile { $n }: { $name }, andere Farbe als das Fenster
karten-hinweise = { $n ->
    [one] 1 Hinweis
   *[other] { $n } Hinweise
 }
karten-hinweis-speicher = Maps und Tileset belegen { $bytes } Byte, mehr als die Grenze von { $limit } Byte.
karten-hinweis-kleiner = Die Map ist kleiner als das Sichtfenster ({ $w } × { $h } Zellen).
karten-hinweis-rundum = Rundumlauf kann die Scrollbibliothek noch nicht: Sie hält am Rand der Map an.
karten-hinweis-rand-x = { $zellen ->
    [one] Beim Rundumlauf stößt die letzte Spalte an die erste: In einer Zeile unterscheiden sich die Zellen (Zeile { $liste }).
   *[other] Beim Rundumlauf stößt die letzte Spalte an die erste: In { $zellen } Zeilen unterscheiden sich die Zellen (Zeilen { $liste }).
 }
karten-hinweis-rand-y = { $zellen ->
    [one] Beim Rundumlauf stößt die unterste Zeile an die oberste: In einer Spalte unterscheiden sich die Zellen (Spalte { $liste }).
   *[other] Beim Rundumlauf stößt die unterste Zeile an die oberste: In { $zellen } Spalten unterscheiden sich die Zellen (Spalten { $liste }).
 }
karten-hinweis-farbe = { $n ->
    [one] 1 benutztes Tile hat eine andere Farbe als das Fenster und erscheint im Programm in der Fensterfarbe.
   *[other] { $n } benutzte Tiles haben eine andere Farbe als das Fenster und erscheinen im Programm in der Fensterfarbe.
 }
karten-hinweis-hoehe18 = Farbe je Tile geht mit senkrechtem Scrollen nur bis 18 Zeilen; das Sichtfenster hat { $h }.
karten-hinweis-layout = Die Scrollbibliothek liest nur zeilenweise Maps mit 8-Bit-Index; diese Datei ist anders angelegt.
karten-hinweis-zellen = { $n ->
    [one] 1 freie Zelle wird beim Scrollen nicht angezeigt.
   *[other] { $n } freie Zellen werden beim Scrollen nicht angezeigt.
 }
