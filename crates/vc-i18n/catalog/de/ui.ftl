# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der neuen Oberfläche (ui/): Navigation, Startansicht, Befehlspalette, Komponentenbibliothek, Messung (Etappe E0)

# Kontext: Bedienhilfe-Name der oberen Navigation
nav-main-label = Hauptbereiche

# Kontext: Bedienhilfe-Name der zweiten Reihe
nav-sub-label = Unterbereiche

# Kontext: Hauptbereich
nav-main-code = Code

# Kontext: Hauptbereich
nav-main-grafik = Grafik

# Kontext: Hauptbereich
nav-main-musik = Musik

# Kontext: Hauptbereich
nav-main-daten = Daten

# Kontext: Hauptbereich
nav-main-debug = Debug

# Kontext: zweite Reihe Grafik
nav-grafik-sprites = Sprites

# Kontext: zweite Reihe Grafik
nav-grafik-zeichensatz = Zeichensatz

# Kontext: zweite Reihe Grafik
nav-grafik-kacheln = Tiles
# Suchbegriffe der Befehlspalette (kein sichtbarer Text): das alte Wort kachel bleibt als Suchwort, auch wenn die Oberfläche „Tile“ sagt
nav-grafik-kacheln-suche = kachel kacheln kachelsatz

# Kontext: zweite Reihe Grafik
nav-grafik-bildschirm = Bildschirm

# Kontext: zweite Reihe Grafik
nav-grafik-karten = Maps
# Suchbegriffe der Befehlspalette (kein sichtbarer Text): das alte Wort karte bleibt als Suchwort, auch wenn die Oberfläche „Map“ sagt
nav-grafik-karten-suche = karte karten

# Kontext: zweite Reihe Grafik
nav-grafik-palette = Palette

# Kontext: zweite Reihe Daten
nav-daten-disk = Disk

# Kontext: zweite Reihe Daten
nav-daten-hex = Hex

# Kontext: zweite Reihe Daten
nav-daten-speicher = Speicher

# Kontext: Titel des Bereichs
view-title-code = Code-Editor

# Kontext: Titel des Bereichs
view-title-musik = Musik-Editor

# Kontext: Titel des Bereichs
view-title-debug = Debugger

# Kontext: Titel des Bereichs
view-title-sprites = Sprite-Editor

# Kontext: Titel des Bereichs
view-title-zeichensatz = Zeichensatz-Editor

# Kontext: Titel des Bereichs
view-title-kacheln = Tile-Editor

# Kontext: Titel des Bereichs
view-title-bildschirm = Bildschirm-Editor

# Kontext: Titel des Bereichs
view-title-karten = Map-Editor

# Kontext: Titel des Bereichs
view-title-palette = Palette

# Kontext: Titel des Bereichs
view-title-disk = Disk-Editor

# Kontext: Titel des Bereichs
view-title-hex = Hex-Ansicht

# Kontext: Titel des Bereichs
view-title-speicher = Speicherkarte

# Kontext: Kontext: stage = Etappenkennung, z. B. E3
view-placeholder-text = Dieser Bereich folgt in Etappe { $stage } der neuen Oberfläche.

# Kontext: Platzhalter
view-placeholder-hint = Bis dahin steht er in der bisherigen Oberfläche zur Verfügung.


# Kontext: Marke in der Zuletzt-Liste

# Kontext: Bedienhilfe-Name des Dateibaums
tree-label = Dateien

# Kontext: Überschrift über dem Dateibaum
tree-heading = Projekt

# Kontext: leerer Dateibaum
tree-empty = Dieses Projekt enthält noch keine Dateien.

# Kontext: Dateibaum ohne Projekt
tree-no-project = Kein Projekt geöffnet.

# Kontext: Titelleiste ohne Projekt
titlebar-no-project = Kein Projekt

# Kontext: Knopf und Menü für die Sprache
titlebar-language = Sprache

# Kontext: Knopf für Hell und Dunkel
titlebar-theme = Farbschema
titlebar-mehr = Weitere Funktionen

# Kontext: Sprachwahl: Systemsprache
lang-choice-auto = Automatisch

# Kontext: Sprachwahl xx
lang-choice-pseudo = Pseudo-Sprache (nur zum Prüfen)

# Kontext: Farbschema
theme-light = Hell

# Kontext: Farbschema
theme-dark = Dunkel

# Kontext: Farbschema
theme-system = System

# Kontext: Gruppe in der Befehlspalette
palette-group-commands = Befehle

# Kontext: Gruppe in der Befehlspalette
palette-group-places = Gehe zu

# Kontext: Befehlspalette ohne Treffer
palette-empty = Nichts gefunden.

# Kontext: Hinweiszeile der Befehlspalette
palette-hint = ↑ ↓ wählen, Eingabe führt aus, Esc schließt

# Kontext: Kontext: n = Zahl der Treffer (Ansage für Sprachausgabe)
palette-count = { $n ->
    [one] 1 Treffer
   *[other] { $n } Treffer
 }
export-routine-rem = Daten laden: GOSUB @{ $label }_load liest die DATA-Zeilen ab dem aktuellen Zeiger in den Speicher ab { $addr }
export-routine-rem-farben = Die Farben kommen ins Farb-RAM ab { $addr }

# Kontext: Statuszeile rechts, neben dem Kürzel der Befehlspalette
status-keys-hint = Alle Befehle
status-pfad-label = Projektpfad: { $pfad }

# Kontext: Kontext: name = Befehlsname; Befehl der neuen Oberfläche noch nicht umgesetzt
toast-not-yet = „{ $name }“ folgt in einer späteren Etappe.

# Kontext: Knopf einer Meldung
toast-close = Meldung schließen

# Kontext: Fehlercode projekt-fehlt
err-projekt-fehlt = Der Projektordner „{ $path }“ ist nicht vorhanden.

# Kontext: Fehlercode projekt-fehler
err-projekt-fehler = Das Projekt konnte nicht gelesen werden: { $detail }

# Kontext: Fehlercode menue-fehler
err-menue-fehler = Die Menüleiste konnte nicht aufgebaut werden: { $detail }

# Kontext: Fehlercode sprache-unbekannt
err-sprache-unbekannt = Unbekannte Sprache „{ $lang }“.

# Kontext: Fehlercode befehl-unbekannt (Programmfehler)
err-befehl-unbekannt = Unbekannter Befehl „{ $cmd }“.

# Kontext: Fehlercode arg-fehlt (Programmfehler)
err-arg-fehlt = Dem Befehl fehlt die Angabe „{ $name }“.

# Kontext: Fehlercode doc-unbekannt
err-doc-unbekannt = Das Dokument { $id } ist nicht geöffnet.

# Kontext: Rückfall für Fehlercodes ohne eigenen Text
err-unbekannt = Unbekannter Fehler ({ $code }).

# Kontext: Oberfläche läuft ohne Tauri und ohne Prüfbrücke
err-keine-verbindung = Keine Verbindung zum Programmkern.

# Kontext: Knopf
dialog-ok = OK

# Kontext: Tastenfang im Ruhezustand
keycapture-idle = Taste oder Kürzel drücken

# Kontext: Tastenfang wartet
keycapture-active = Drücke jetzt die Tasten …

# Kontext: Tastenfang: Kürzel entfernen
keycapture-clear = Zurücksetzen

# Kontext: Entwicklungsansicht
gallery-title = Komponentenbibliothek

# Kontext: Entwicklungsansicht
gallery-intro = Alle Bausteine der neuen Oberfläche an einem Ort: Karte, Segment, Schalter, Schieber, Tabelle, Dialog, Menü, Tooltip, Kürzelanzeige und Tastenfang.

# Kontext: Beispielkarte
gallery-card-title = Karte

# Kontext: Beispielkarte
gallery-card-body = Eine Karte fasst zusammengehörige Bedienelemente zusammen.

# Kontext: Beispiel Segment
gallery-segment-label = Zeichenmodus

# Kontext: Beispiel Segment
gallery-segment-a = Mehrfarbe

# Kontext: Beispiel Segment
gallery-segment-b = Einfarbig

# Kontext: Beispiel Schalter
gallery-switch-label = Raster anzeigen

# Kontext: Beispiel Schieber
gallery-slider-label = Zoom

# Kontext: Beispiel Tabelle
gallery-table-label = Beispieltabelle

# Kontext: Spalte der Beispieltabelle
gallery-table-col-name = Name

# Kontext: Spalte der Beispieltabelle
gallery-table-col-size = Größe

# Kontext: Spalte der Beispieltabelle
gallery-table-col-kind = Art

# Kontext: Beispiel Dialog
gallery-dialog-open = Dialog öffnen

# Kontext: Beispiel Dialog
gallery-dialog-title = Beispieldialog

# Kontext: Beispiel Dialog
gallery-dialog-body = Der Fokus bleibt im Dialog, Esc schließt ihn und gibt den Fokus zurück.

# Kontext: Beispiel Menü
gallery-menu-open = Menü öffnen

# Kontext: Beispiel Menü
gallery-menu-a = Erster Eintrag

# Kontext: Beispiel Menü
gallery-menu-b = Zweiter Eintrag

# Kontext: Beispiel Menü
gallery-menu-c = Deaktivierter Eintrag

# Kontext: Beispiel Tooltip
gallery-tooltip-target = Mit der Maus oder dem Fokus ein Tooltip

# Kontext: Beispiel Tooltip
gallery-tooltip-text = Tooltips erscheinen auch bei Tastaturfokus.

# Kontext: Beispiel Kürzel
gallery-kbd-label = Kürzelanzeige

# Kontext: Beispiel Tastenfang
gallery-keycapture-label = Tastenfang (nach physischen Tasten)

# Kontext: Beispiel Knopf
gallery-button-primary = Hauptaktion

# Kontext: Beispiel Knopf
gallery-button-plain = Nebenaktion

# Kontext: Beispielzeile
gallery-row-asm = Quelltext

# Kontext: Beispielzeile
gallery-row-song = Musikstück

# Kontext: Beispielzeile
gallery-row-sprite = Sprite

# Kontext: Entwicklungsansicht
measure-title = Messung (Prüfpunkt G1)

# Kontext: Entwicklungsansicht
measure-intro = Misst die Rundlaufzeit der Befehle und den Weg vom Zeigerereignis bis zum gezeichneten Bild.

# Kontext: Knopf
measure-run = Messung starten

# Kontext: Zustand
measure-running = Messung läuft …

# Kontext: Spalte
measure-col-test = Messung

# Kontext: Spalte
measure-col-median = Median

# Kontext: Spalte
measure-col-max = Höchstwert

# Kontext: Spalte
measure-col-n = Anzahl

# Kontext: Einheit Millisekunden
measure-unit-ms = ms

# Kontext: Messung
measure-ping-small = Befehl mit kleiner Nutzlast

# Kontext: Messung
measure-raster-delta = Befehl mit Pixelraster-Delta

# Kontext: Messung
measure-binary = Binärantwort (64 KiB)

# Kontext: Messung
measure-pointer-local = Zeigerereignis bis Bild (vsync), nur lokaler Vorschaustrich

# Kontext: Messung
measure-pointer-bundled = Zeigerereignis bis Bild (vsync), gebündelter Vorgang mit Rust

# Kontext: Bedienhilfe-Name der Zeichenfläche der Messung
measure-canvas-label = Messfläche (24 × 21 Pixel)

# Kontext: Überschrift
measure-env = Umgebung

# Kontext: name = Sprachname (Deutsch, English, Automatisch …); Eintrag der Befehlspalette
lang-entry = Sprache: { $name }

# Kontext: Spalte
measure-col-mean = Mittelwert

# Kontext: Messung
measure-pointer-local-sync = Zeigerereignis bis Strich, nur lokal (ohne Bildwechsel)

# Kontext: Messung
measure-pointer-bundled-sync = Zeigerereignis bis Strich, gebündelt mit Rundlauf zu Rust (ohne Bildwechsel)

# Kontext: Fehlercode kein-projekt
err-kein-projekt = Es ist kein Projekt geöffnet.

# Kontext: Fehlercode datei-fehler (Text kommt fertig aus der Dateiverwaltung)
err-datei-fehler = { $detail }

# Kontext: Fehlercode datei-kein-utf8
err-datei-kein-utf8 = „{ $rel }“ lässt sich nicht als Text öffnen (kein UTF-8 und kein Windows-1252).

# Kontext: Fehlercode pfad-ungueltig
err-pfad-ungueltig = Ungültiger Pfad: { $detail }

# Kontext: Beschriftung des Eingabefelds im Code-Editor
editor-aria = Quelltext „{ $name }“

# Kontext: Meldung beim Speichern
editor-eol-vereinheitlicht = „{ $name }“ hatte gemischte Zeilenenden; sie wurden beim Speichern auf Unix-Zeilenenden vereinheitlicht.

# Kontext: Hinweis, wenn kein Reiter offen ist
editor-leer = Wähle links eine Datei aus dem Projekt, um sie zu bearbeiten.

# Kontext: Statuszeile: Cursorposition
status-cursor = Zeile { $line }, Spalte { $col }

# Kontext: Statuszeile: Anzahl markierter Zeichen
status-selected = { $n } markiert

# Kontext: Beschriftung der Reiterleiste
tabs-label = Offene Dateien

# Kontext: Punkt am Reiter
tab-ungespeichert = Ungespeicherte Änderungen

# Kontext: Knopf am Reiter
tab-schliessen = „{ $name }“ schließen

# Kontext: Dialogtitel beim Schließen eines Reiters
close-title = Ungespeicherte Änderungen

# Kontext: Dialogtext
close-frage = „{ $name }“ hat ungespeicherte Änderungen. Speichern, bevor der Reiter geschlossen wird?

# Kontext: Knopf im Dialog Reiter schließen
close-speichern = Speichern

# Kontext: Knopf im Dialog Reiter schließen
close-verwerfen = Verwerfen

# Kontext: Knopf in Dialogen
dialog-abbrechen = Abbrechen

# Kontext: Knopf im Dialog Name eingeben
dialog-anlegen = Anlegen

# Kontext: Knopf im Dialog Name eingeben
dialog-umbenennen = Umbenennen

# Kontext: Knopf im Dialog Löschen
dialog-loeschen = Löschen

# Kontext: Knopf, Menü und Dialogtitel im Projektbaum
tree-neue-datei = Neue Datei

# Kontext: Knopf, Menü und Dialogtitel im Projektbaum
tree-neuer-ordner = Neuer Ordner

# Kontext: Beschriftung des Namensfelds
tree-name-label = Name (Pfad relativ zum gewählten Ordner)

# Kontext: Menü und Dialogtitel im Projektbaum
tree-umbenennen = Umbenennen

# Kontext: Menü und Dialogtitel im Projektbaum
tree-loeschen = Löschen

# Kontext: Nachfrage beim Löschen
tree-loeschen-frage = „{ $name }“ in den Papierkorb legen?

# Kontext: Menü im Projektbaum
tree-oeffnen = Öffnen

# Kontext: Beschriftung des Kontextmenüs im Projektbaum
tree-menu = Aktionen für die Auswahl

# Kontext: Fehler im Namensfeld
tree-name-leer = Der Name darf nicht leer sein.

# Kontext: Fehler im Namensfeld
tree-name-zeichen = Der Name enthält ein unzulässiges Zeichen (\ : * ? " < > |).

# Kontext: Meldung nach dem Löschen
tree-geloescht-papierkorb = „{ $name }“ liegt jetzt im Papierkorb.

# Kontext: Meldung nach dem Löschen
tree-geloescht-endgueltig = „{ $name }“ wurde endgültig gelöscht (kein Papierkorb verfügbar).

# Kontext: Suchleiste im Editor
cm-find = Suchen

# Kontext: Suchleiste im Editor
cm-replace = Ersetzen durch

# Kontext: Suchleiste im Editor
cm-next = Weiter

# Kontext: Suchleiste im Editor
cm-previous = Zurück

# Kontext: Suchleiste im Editor
cm-all = Alle

# Kontext: Suchleiste im Editor
cm-match-case = Groß/Klein

# Kontext: Suchleiste im Editor
cm-regexp = Regulärer Ausdruck

# Kontext: Suchleiste im Editor
cm-by-word = Ganzes Wort

# Kontext: Suchleiste im Editor
cm-replace-one = Ersetzen

# Kontext: Suchleiste im Editor
cm-replace-all = Alle ersetzen

# Kontext: Suchleiste im Editor
cm-close = Schließen

# Kontext: Suchleiste im Editor
cm-current-match = aktueller Treffer

# Kontext: Suchleiste im Editor
cm-on-line = in Zeile

# Kontext: Meldung der Suchleiste
cm-replaced-n = $ Treffer ersetzt

# Kontext: Meldung der Suchleiste
cm-replaced-one = Treffer in Zeile $ ersetzt

# Kontext: Leiste Gehe zu Zeile
cm-goto-line = Gehe zu Zeile

# Kontext: Leiste Gehe zu Zeile
cm-go = Los

# Kontext: Meldung beim Falten
cm-folded-lines = Zeilen gefaltet

# Kontext: Meldung beim Falten
cm-unfolded-lines = Zeilen entfaltet

# Kontext: Meldung beim Falten
cm-to = bis

# Kontext: Faltung
cm-folded-code = gefalteter Code

# Kontext: Faltung
cm-unfold = Entfalten

# Kontext: Faltung
cm-fold-line = Zeile falten

# Kontext: Faltung
cm-unfold-line = Zeile entfalten

# Kontext: Meldung des Editors
cm-selection-deleted = Auswahl gelöscht

# Kontext: Meldung des Editors
cm-control-char = Steuerzeichen

# Kontext: Dialogtitel
editor-goto-title = Gehe zu Zeile

# Kontext: Beschriftung im Dialog Gehe zu Zeile
editor-goto-label = Zeilennummer (1 bis { $max })

# Kontext: Knopf im Dialog Gehe zu Zeile
editor-goto-ok = Gehe zu

# Kontext: Fehler im Dialog Gehe zu Zeile
editor-goto-invalid = Bitte eine Zahl von 1 bis { $max } eingeben.

# Kontext: Dialogtitel beim Wechseln oder Beenden
leave-title = Ungespeicherte Änderungen

# Kontext: Dialogtext beim Projektwechsel oder Beenden

# Kontext: Knopf im Dialog Projektwechsel oder Beenden
leave-alle-speichern = Alle speichern

# Kontext: Fehlercode datei-nichttext
err-datei-nichttext = „{ $rel }“ ist keine Textdatei.

# Kontext: Fehlercode ordner-in-sich
err-ordner-in-sich = Ein Ordner lässt sich nicht in sich selbst verschieben.

# Kontext: Fehlercode nichts-zu-verschieben
err-nichts-zu-verschieben = „{ $rel }“: Es gibt nichts zu verschieben.

# Kontext: Fehlercode verschieben-braucht-projektdatei
err-verschieben-braucht-projektdatei = Verschieben braucht eine Projektdatei (.vcprj).

# Kontext: Fehlercode verschieben-fehlgeschlagen
err-verschieben-fehlgeschlagen = Verschieben fehlgeschlagen: { $detail }

# Kontext: Fehlercode nichts-rueckgaengig
err-nichts-rueckgaengig = Es gibt nichts rückgängig zu machen.

# Kontext: Fehlercode rueckgaengig-fehlgeschlagen (Text aus der Fachschicht)
err-rueckgaengig-fehlgeschlagen = { $detail }

# Kontext: Fehlercode extern-fehlgeschlagen
err-extern-fehlgeschlagen = Das Programm konnte nicht gestartet werden: { $detail }

# Kontext: Meldung beim Verschieben im Baum
tree-verschieben-erst-speichern = Verschieben: erst alle geänderten Dateien speichern.

# Kontext: Meldung nach dem Verschieben
tree-verschoben = { $n ->
    [one] „{ $name }“ verschoben (1 Pfad in Quelltexten angepasst).
   *[other] „{ $name }“ verschoben ({ $n } Pfade in Quelltexten angepasst).
 }

# Kontext: Meldung nach Rückgängig im Baum
tree-rueckgaengig-gemacht = { $n ->
    [one] Verschieben rückgängig gemacht (1 Datei).
   *[other] Verschieben rückgängig gemacht ({ $n } Dateien).
 }

# Kontext: Menü und Knopf im Projektbaum
tree-alle-zuklappen = Alle zuklappen

# Kontext: Menü und Knopf im Projektbaum
tree-neu-einlesen = Neu einlesen

# Kontext: Menü im Projektbaum und am Reiter
tree-als-include = Als Include einfügen
tree-mit-loader = Mit Loader einfügen …
tree-als-programm = Als Programm aufnehmen
tree-als-start-programm = Als Start-Programm
tree-ist-start-programm = Ist das Start-Programm
tree-marke-start = START
tree-marke-prg = PRG
tree-marke-inc = INC
tree-marke-off = AUS
tree-tip-start = Start-Programm: wird gebaut und mit F5 gestartet.
tree-tip-prg = Programm des Projekts: wird mitgebaut (Weitere Programme).
tree-tip-inc = Eingebunden: kein eigenes Programm, wird von einem Programm per #include geholt.
tree-tip-off = Nicht aktiv: kein Programm und nirgends eingebunden. Rechtsklick ▸ „Als Programm aufnehmen“.
tree-tip-off-inc = Nicht aktiv: nirgends eingebunden.
tree-nur-aktive = Nur aktive
tree-pfad-kopieren = Pfad kopieren

# Kontext: Menü im Projektbaum und am Reiter
tree-im-ordner-zeigen = Im Ordner zeigen

# Kontext: Meldung nach Pfad kopieren
tree-pfad-kopiert = Pfad kopiert: { $path }

# Kontext: Beschriftung des Filterfelds im Projektbaum
tree-filter-label = Dateien filtern

# Kontext: Hinweis im gefilterten Projektbaum
tree-filter-keine = Keine Treffer.

# Kontext: Menü im Projektbaum
tree-rueckgaengig = Verschieben rückgängig

# Kontext: Nachfrage beim Löschen ohne Papierkorb
tree-loeschen-endgueltig-frage = „{ $name }“ endgültig löschen? Auf diesem System gibt es keinen Papierkorb.

# Kontext: Menü und Dialogtitel im Projektbaum
tree-neue-notiz = Neue Notiz

# Kontext: Beschriftung der Auswahl im Dialog Neue Datei
tree-art-label = Art

# Kontext: Auswahl im Dialog Neue Datei
tree-art-asm = Assembler (.asm)

# Kontext: Auswahl im Dialog Neue Datei
tree-art-basic = BASIC (.bas)

# Kontext: Auswahl im Dialog Neue Datei
tree-art-text = Text (.txt)

# Kontext: Auswahl im Dialog Neue Datei
tree-art-notiz = Notiz (.md)

# Kontext: Meldung bei Änderung von außen
editor-extern-neu = „{ $name }“ wurde außerhalb geändert und neu eingelesen.

# Kontext: Meldung bei Änderung von außen
editor-extern-konflikt = „{ $name }“ wurde außerhalb geändert, hier gibt es ungespeicherte Änderungen. Beim Speichern wirst du gefragt, welche Fassung gilt.

# Kontext: Meldung bei Änderung von außen
editor-extern-geloescht = „{ $name }“ wurde außerhalb gelöscht.

# Kontext: Name eines neuen, noch nicht gespeicherten Reiters
editor-unbenannt = Unbenannt { $n }

# Kontext: Name einer neuen, noch nicht gespeicherten Notiz
editor-notiz = Notiz { $n }

# Kontext: Dialogtitel für unbenannte Reiter
editor-speichern-unter = Speichern unter

# Kontext: Titel des Dateidialogs
editor-datei-oeffnen = Datei öffnen

# Kontext: Meldung beim Öffnen einer Datei außerhalb
editor-draussen = „{ $path }“ liegt außerhalb des Projekts.

# Kontext: Meldung beim Öffnen von Nicht-Text
editor-nichttext-extern = „{ $name }“ ist keine Textdatei und wird im Standardprogramm geöffnet.
editor-kodierung-bom = „{ $name }“ hat eine UTF-8-Markierung (BOM); gespeichert wird ohne.
editor-kodierung-1252 = „{ $name }“ wurde als Windows-1252 gelesen; gespeichert wird als UTF-8.

# Kontext: Menü am Reiter
tab-andere-schliessen = Andere schließen

# Kontext: Menü am Reiter
tab-alle-schliessen = Alle schließen

# Kontext: Menü am Reiter
tab-nach-links = Nach links

# Kontext: Menü am Reiter
tab-nach-rechts = Nach rechts

# Kontext: Statuszeile: Art des Reiters
status-lang-asm = Assembler

# Kontext: Statuszeile: Art des Reiters
status-lang-basic = BASIC

# Kontext: Statuszeile: Art des Reiters
status-lang-plain = Text

# Kontext: Statuszeile: Art des Reiters
status-lang-markdown = Markdown

# Kontext: Gruppenüberschrift in der Befehlspalette
palette-dateien = Dateien

# Kontext: Fehlercode intern (Panik in einem Befehl)
err-intern = Interner Fehler im Befehl „{ $cmd }“. Details stehen im Panikprotokoll (vintagecoder-panik.log im Temp-Ordner).

# Kontext: Schweregrad einer Meldung der Sprachdienste (Karte beim Daraufzeigen, Liste Probleme)
diag-sev-1 = Fehler
diag-sev-2 = Warnung
diag-sev-3 = Hinweis
diag-sev-4 = Tipp

# Kontext: Meldungen der Sprachdienste im Editor
lsp-keine-dienste = Für diesen Reiter gibt es keine Sprachdienste.
lsp-keine-korrektur = Für diese Zeile gibt es keine Korrektur.
lsp-keine-definition = Keine Definition gefunden.
basicfix-klein = In Kleinbuchstaben umwandeln
basicfix-klein-alle = Alle Zeichenketten der Datei umwandeln ({ $n })
system-leiste = Systembibliothek { $name }: schreibgeschützt. Du kannst lesen, suchen und kopieren.
system-reiter = { $name } – Systembibliothek, schreibgeschützt
system-nur-lesen = schreibgeschützt
system-schreibgeschuetzt = Diese Datei gehört zur Systembibliothek und ist schreibgeschützt.
system-haltepunkt = In Dateien der Systembibliothek lassen sich keine Haltepunkte setzen.
erzeugt-leiste = Erzeugte Datei { $name }: schreibgeschützt. Der nächste Build überschreibt sie.
erzeugt-reiter = { $name } – vom Build erzeugt, schreibgeschützt
erzeugt-schreibgeschuetzt = Diese Datei erzeugt der Build; sie ist schreibgeschützt.
erzeugt-haltepunkt = In erzeugten Dateien lassen sich keine Haltepunkte setzen.
hilfe-cursor-keine = Zum Wort am Cursor gibt es keine Hilfe.

# Kontext: Liste Probleme unter dem Editor und Zähler in der Statuszeile
problems-none = Keine Probleme.
problems-line = Zeile { $line }
status-problems = { $e ->
    [0] { $w ->
        [0] Keine Probleme
        [one] 1 Warnung
       *[other] { $w } Warnungen
    }
    [one] { $w ->
        [0] 1 Fehler
        [one] 1 Fehler, 1 Warnung
       *[other] 1 Fehler, { $w } Warnungen
    }
   *[other] { $w ->
        [0] { $e } Fehler
        [one] { $e } Fehler, 1 Warnung
       *[other] { $e } Fehler, { $w } Warnungen
    }
}

# Kontext: Meldungen nach dem Formatieren (Prettyprint) im Code-Editor
format-fertig = Formatiert.
format-nichts = Schon formatiert, nichts zu ändern.
format-sortieren-auswahl = Zum Sortieren mehrere Zeilen markieren.
format-nicht-moeglich = Diesen Reiter kann man nicht formatieren (nur Assembler und BASIC).

# Kontext: Ablage unter dem Editor (Reiter Probleme, Suche, Gliederung)
dock-label = Ablage unter dem Editor
dock-problems = Probleme
dock-search = Suche
dock-outline = Gliederung
dock-close = Ablage schließen
dock-open = Ablage öffnen
dock-strip-name = Ablage
dock-strip-probleme = { $n ->
    [one] 1 Problem
   *[other] { $n } Probleme
}

# Kontext: Suche im Projekt (Ablage unter dem Editor)
search-label = Suche im Projekt
search-placeholder = In allen Dateien suchen …
search-abbrechen = Abbrechen
search-laeuft = { $n ->
    [one] Suche läuft … 1 Treffer
   *[other] Suche läuft … { $n } Treffer
 }
search-abgebrochen = { $n ->
    [one] Abgebrochen nach 1 Treffer
   *[other] Abgebrochen nach { $n } Treffern
 }
search-gekuerzt = Mehr als { $n } Treffer, die Anzeige ist gekürzt
search-nichts = Keine Treffer
search-fertig = { $n ->
    [one] 1 Treffer
   *[other] { $n } Treffer
} in { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
}

# Kontext: Gliederung der Datei (Ablage unter dem Editor)
outline-leer = Keine Labels, Konstanten oder Makros in dieser Datei.
outline-label = Label
outline-const = Konstante
outline-macro = Makro
# Kontext: Hinweis beim Umbenennen im Projektbaum
tree-umbenennen-erst-speichern = Umbenennen: erst alle geänderten Dateien speichern.
# Kontext: Meldung nach dem Umbenennen, wenn Include-Pfade in Quelltexten angepasst wurden
tree-includes-angepasst = { $n ->
    [one] 1 Include-Pfad in Quelltexten angepasst.
   *[other] { $n } Include-Pfade in Quelltexten angepasst.
 }

# Kontext: Beschriftung des Kontextmenüs im Code-Editor
editor-kontextmenu = Editor-Menü

# Kontext: Art-Auswahl im Dialog „Neue Datei“ und „Speichern unter“: keine Endung anhängen
tree-art-keine = Ohne Endung

# Kontext: Statuszeile: Zähler der Hinweise (Schweregrad 3) der Sprachdienste
status-hinweise = { $h ->
    [one] 1 Hinweis
   *[other] { $h } Hinweise
}

# Kontext: Statuszeile: weitere Meldungen (Fehler, Warnungen, Hinweise) in anderen Dateien des Projekts als die im Reiter
status-andere-dateien = { $n ->
    [one] 1 Meldung in anderen Dateien
   *[other] { $n } Meldungen in anderen Dateien
}

# Kontext: Probleme-Liste: Kurzzeile für das ganze Projekt
problems-projekt = Projekt: { $n } Meldungen in { $m ->
    [one] 1 Datei
   *[other] { $m } Dateien
}, davon { $e } Fehler in { $f ->
    [one] 1 Datei
   *[other] { $f } Dateien
}

# Kontext: Build und Starten (Kopfzeile, Ausgabe, Meldungen)
bau-erst-speichern = Build: erst alle geänderten Dateien speichern.
bau-medien-titel = Ungespeicherte Änderungen in Medien-Editoren
bau-medien-text = { $n ->
    [one] Diese Datei hat ungespeicherte Änderungen. Gebaut wird aus dem gespeicherten Stand, sie fehlen sonst im Programm:
   *[other] Diese { $n } Dateien haben ungespeicherte Änderungen. Gebaut wird aus dem gespeicherten Stand, sie fehlen sonst im Programm:
 }
bau-medien-speichern = Speichern und bauen
bau-medien-ohne = Ohne Speichern bauen
bau-log-bauen = Build: { $rel } …
bau-log-spruenge = { $n } zu weite Sprünge automatisch verlängert (`.branchlong auto`).
bau-log-fehler = Fehler: { $e }
bau-log-disk = Diskette { $file } ({ $size } Bytes): { $programs }
bau-log-disk-fehler = Diskette: { $e }
bau-log-fertig = Fertig: { $size } Bytes in { $artifact }
bau-fehlgeschlagen = { $n ->
    [one] Build fehlgeschlagen (1 Fehler). Siehe Probleme.
   *[other] Build fehlgeschlagen ({ $n } Fehler). Siehe Probleme.
 }
run-log-gestartet = Gestartet: { $line }
run-log-fehler = Start fehlgeschlagen: { $e }
run-log-beendet = Programm beendet.
run-fehlgeschlagen = Starten fehlgeschlagen: { $e }
run-ersetzen-log = Auf der SD-Karte liegt „{ $name }“ mit anderem Inhalt. Es wurde nichts geschrieben.
run-ersetzen-titel = Diskette auf der SD-Karte ersetzen?
run-ersetzen-text = Auf der SD-Karte des MEGA65 liegt „{ $name }“ mit anderem Inhalt. Beim Ersetzen geht verloren, was auf dem MEGA65 in diesem Abbild gespeichert wurde (zum Beispiel Spielstände oder Programme).
run-ersetzen-ok = Ersetzen
run-ersetzen-abgebrochen = „{ $name }“ nicht ersetzt. Der MEGA65 wartet noch auf Daten: Reset-Knopf drücken.
run-beendet = Emulator beendet.
run-nichts-laeuft = Es läuft nichts.
err-bau-laeuft = Es läuft schon ein Build.
err-nichts-zu-starten = Nichts zu starten: erst den Build starten.
err-keine-quelle = Keine Quelldatei für den Build: im Projekt gibt es keine .asm- oder BASIC-Datei (oder die aktive Datei ist keine).
err-daten-fehlen = Der Datenordner mit den Zieltabellen wurde nicht gefunden.
bar-bauen = Build
bar-starten = Starten
bar-stopp = Beenden
bar-baut = Build läuft …
bar-kopiert = Diskette wird auf die SD-Karte kopiert: { $p } %
bar-gebaut = Build fertig: { $size } Bytes
bar-fehler = { $n ->
    [one] Build: 1 Fehler
   *[other] Build: { $n } Fehler
 }
bar-laeuft = läuft
bar-ziel = Startziel
bar-debuggen = Debuggen
bar-baut-kurz = Baut …
bar-lauf-label = Lauf
bar-lauf-menue = Weitere Lauf-Befehle
bar-grund-laeuft = Das Programm läuft. Beende es zuerst.
bar-grund-sitzung = Eine Debug-Sitzung läuft. Beende sie zuerst.
bar-grund-startet = Es startet gerade etwas. Warte einen Moment.
bar-ziel-ohne-debug = kein Debuggen
dock-output = Ausgabe
output-leer = Noch keine Ausgabe. Build mit F7.
output-kopieren = Kopieren
output-leeren = Leeren
output-kopiert = Ausgabe kopiert.
problems-bau = Build-Ergebnis

# Kontext: Statuszeile: Speicherstreifen des Programms aus dem Build
bar-speicher = Belegter Speicher: { $segs }

# Kontext: Probleme: Meldungen nach dem Kopieren und Beschriftung des Kontextmenüs
problems-kopiert = In die Zwischenablage kopiert.
problems-keine-wahl = Kein Problem gewählt.
problems-title-menu = Problem

# Kontext: Maschine-Panel (rechts): Zustand und Build-Ergebnis
machine-title = Maschine
machine-system = System
machine-ziel = Startziel
machine-zustand = Zustand
machine-laeuft = läuft
machine-bereit = bereit
machine-bau = Letzter Build
machine-quelle = Quelle
machine-datei = Programm
machine-groesse = Größe
machine-bytes = { $n } Bytes
machine-start = Start (SYS)
machine-segment = Nr
machine-von = von
machine-bis = bis
machine-laenge = Länge
machine-kein-bau = Noch kein Build. Starte ihn mit F7.
machine-spaeter = Während einer Debug-Sitzung zeigt dieses Panel Register, Flags und das Bild der Maschine.

# Kontext: Tests (Ablage unter dem Editor)
dock-tests = Tests
tests-alle = Alle ausführen
tests-fehlgeschlagene = Fehlgeschlagene
tests-abbrechen = Abbrechen
tests-ziel = Ziel
tests-nur-statisch = Nur statische Prüfungen
tests-filter = Tests filtern …
tests-nur-fehler = nur Fehler
tests-laeuft = Läuft …
tests-stand = { $p } von { $n } bestanden
tests-keine = Noch kein Lauf oder keine Tests (`*.vctest`) im Projekt.
tests-state-passed = bestanden
tests-state-failed = fehlgeschlagen
tests-state-timeout = Zeit überschritten
tests-state-skipped = übersprungen
tests-hinweis = Hinweis
tests-gemessen = Gemessen
tests-quelle = Zur Quelle
tests-testdatei = Testdatei öffnen
tests-waehlen = Einen Test wählen, um Erwartung und Register zu sehen.

# Kontext: Probleme: zusammengefasste Warnungen zu weiter Sprünge (W203)
problems-spruenge = { $n } zu weite Sprünge automatisch verlängert (`.branchlong auto`)
problems-aufklappen = einzeln anzeigen

# Kontext: Ende des Emulators (vom Nutzer beendet oder abgestürzt)
run-log-ende = Emulator beendet.
run-log-ende-code = Emulator beendet (Rückgabewert { $code }).
run-ende-code = Der Emulator hat sich mit Rückgabewert { $code } beendet. Siehe Ausgabe.

# Kontext: Beenden mit Liste und Wiederherstellen unbenannter Reiter (E1.4)
leave-frage = { $n ->
    [one] 1 Reiter mit ungespeicherten Änderungen. Vor dem Fortfahren speichern?
   *[other] { $n } Reiter mit ungespeicherten Änderungen. Vor dem Fortfahren speichern?
 }
leave-unbenannt = (unbenannt, geht ohne Speichern verloren)
scratch-title = Unbenannte Reiter wiederherstellen
scratch-frage = Beim letzten Mal wurde das Programm nicht sauber beendet. { $n } unbenannte(r) Reiter mit Inhalt wurde(n) gesichert. Wiederherstellen?
scratch-zeichen = { $n } Zeichen
scratch-hinweis = Die Zwischenkopie liegt unverschlüsselt nur auf diesem Rechner und verfällt nach 14 Tagen.
scratch-wiederherstellen = Wiederherstellen

# Kontext: Layout der Arbeitsfläche (E1.4)
splitter-hilfe = Mit den Pfeiltasten verstellen, Umschalt für große Schritte, Pos1 und Ende für kleinste und größte Größe, Doppelklick stellt die Vorgabe her.
splitter-dock = Höhe der Ablage
splitter-panel = Breite des Maschine-Panels
splitter-seite = Breite der Seitenleiste
bereich-maximieren = Bereich maximieren
bereich-wiederherstellen = Bereich wiederherstellen
layout-zurueck = Layout zurückgesetzt.

# Kontext: Geteilte Ansicht (E1.4)
split-zu-wenig = Zum Teilen braucht es mindestens zwei Reiter.
split-hierher = Hier ablegen
split-rechts = Rechts ablegen (teilt)

# Kontext: Neues Projekt (E1.4)
err-neuprojekt-fehler = Das Projekt konnte nicht angelegt werden: { $detail }
np-zielsystem = Zielsystem
np-vorlage = Vorlage
np-sprache = Sprache
neuprojekt-angelegt = Projekt angelegt: { $dir }
err-kopieren-fehler = Das Projekt konnte nicht kopiert werden: { $detail }

# Kontext: Startseite (E1.4)
start-projektdatei = Projektdatei (.vcprj) wählen …
start-anheften = Projekt anheften
start-loesen = Anheften lösen
start-entfernen = Aus der Liste entfernen

# Kontext: Bereichsnamen für Bildschirmleser (E1.4)
split-gruppe-links = Dokumentenfeld links
split-gruppe-rechts = Dokumentenfeld rechts
split-gruppe-dokument = Dokumentenfeld

# Kontext: Zuletzt geöffnete Projekte in der Befehlspalette (E1.4)
palette-projekte = Projekte
palette-projekt = Projekt öffnen: { $name } ({ $path })
# Kontext: Startseite, Beispielprojekte (E1.4 Rest)
start-beispiele-alle = Alle Beispiele …
start-beispiele-suche = Beispiele suchen
start-beispiele-keine = Keine Beispiele gefunden.
# veraltet seit E-Start: Empfehlung wird nicht mehr als Beschriftung gezeigt
start-beispiele-empfohlen = Empfohlen
# Kontext: Startseite, Zuletzt-Liste (E1.4 Rest 2)
start-angeheftet-kopf = Angeheftet
start-zuletzt-kopf = Zuletzt geöffnet
start-weitere = Weitere … ({ $n })
start-weniger = Weniger anzeigen
start-aktionen = Weitere Aktionen zu { $name }
# Kontext: Disk-Editor (E2)
disk-oeffnen = Diskette öffnen …
disk-abbilder = Diskettenabbilder
disk-leer-titel = Keine Diskette geöffnet
disk-leer-text = Öffne ein Diskettenabbild (D64, D71, D81 oder ATR) oder doppelklicke eine solche Datei im Projektbaum.
disk-leer-projekt = Disketten dieses Projekts
disk-leer-nicht-gebaut = noch kein Build (F7)
err-disk-unlesbar = Das Diskettenabbild lässt sich nicht lesen: { $detail }
disk-karte-diskette = Diskette
disk-belegung = Belegung
disk-belegt-frei = { $used } Blöcke belegt · { $free } frei
disk-schliessen = Diskette schließen
disk-verzeichnis = Verzeichnis
disk-n-dateien = { $n ->
    [one] 1 Datei
   *[other] { $n } Dateien
 }
disk-spalte-name = Name
disk-spalte-typ = Typ
disk-spalte-bloecke = Blöcke
disk-spalte-groesse = Größe
disk-spalte-start = Start
disk-autostart = Autostart
disk-geschuetzt = Datei geschützt
disk-belegungskarte = Belegungskarte
disk-legende-datei = Gewählte Datei
disk-legende-belegt = Belegt
disk-legende-verz = Verzeichnis
disk-legende-kopf = Kopf/BAM
disk-kette-zeigen = Kette zeigen
disk-karte-label = Belegungskarte, Pfeiltasten wählen den Sektor
disk-karte-ansage = Spur { $t }, Sektor { $s }: { $was }
disk-folgen-zu = Folgen ▶ { $a }
disk-kettenende = Kettenende
disk-zurueck = Zurück
disk-datei-block = { $name } · Block { $n } von { $m }
disk-naechster-sektor = Nächster Sektor
disk-bytes-im-sektor = Bytes in diesem Sektor
disk-vormerken = Vormerken
disk-vormerken-datei = Vormerken: { $name }
disk-vm-alle = Alle
disk-vm-keine = Keine
disk-vm-prg = Programme
disk-vm-basic = BASIC
disk-ablegen = Dateien ablegen …
disk-pruefen = Prüfen
disk-uebernehmen = Ins Projekt übernehmen
disk-speichern-unter = Speichern unter …
disk-neu = Neue Diskette …
disk-ungespeichert = Image ungespeichert
disk-bericht = Prüfbericht
disk-bericht-ok = Keine Probleme gefunden.
disk-uebernahme = Übernahme
disk-ziel = Zielordner im Projekt
disk-opt-basic = BASIC als Quelltext
disk-opt-raw = Originaldatei behalten
disk-opt-asm = Auch als Assembler
disk-ziel-ungueltig = Der Zielordner muss im Projekt liegen.
disk-projekt-noetig = Zum Übernehmen muss ein Projekt geöffnet sein.
disk-ohne-dateisystem = Diese Diskette hat kein Dateisystem.
disk-neu-titel = Neue Diskette
disk-neu-format = Format
disk-neu-name = Name der Diskette
disk-neu-id = Kennung (2 Zeichen)
disk-neu-dos = DOS
disk-neu-dos25 = DOS 2.5 (erweiterte Dichte)
disk-neu-sektoren = Sektoren (720 bis 65535)
disk-neu-anlegen = Anlegen
disk-frage-titel = Ungespeicherte Diskette
disk-frage-text = Die Diskette „{ $name }“ hat ungespeicherte Änderungen.
err-disk-ohne-pfad = Die Diskette hat noch keinen Speicherort.
err-disk-zielordner = Der Zielordner muss innerhalb des Projekts liegen.
err-disk-nichts-vorgemerkt = Es ist keine Datei vorgemerkt.
err-disk-verschieben = { $detail }
err-disk-loeschen = { $detail }
disk-datei-hoch = Nach oben
disk-datei-loeschen = Datei löschen
disk-datei-runter = Nach unten
disk-ordnen-hinweis = Reihenfolge im Verzeichnis: Zeile ziehen oder Alt+Pfeil hoch/runter
disk-ordnen-zeile = Eintrag { $name } verschieben
err-disk-neu = Die Diskette lässt sich nicht anlegen: { $detail }
disk-einlegen = Im Emulator einlegen
disk-einlegen-erst = Erst speichern, dann einlegen
disk-eingelegt = Eingelegt: { $c }
err-disk-erst-speichern = Erst speichern, dann einlegen.

sprite-leer-titel = Kein Sprite geöffnet
sprite-leer-text = Wähle eine Sprite-Datei aus dem Projekt oder öffne eine andere.
sprite-leer-kein-projekt = Zum Bearbeiten von Sprites muss ein Projekt geöffnet sein.
sprite-keine-dateien = Dieses Projekt enthält noch keine Sprite-Dateien.
sprite-oeffnen = Sprite-Datei öffnen …
zeichensatz-leer-oeffnen = Zeichensatz öffnen …
kacheln-leer-oeffnen = Tileset öffnen …
palette-leer-oeffnen = Palette öffnen …
tracker-leer-oeffnen = Song öffnen …
sprite-dateien = Sprite-Dateien
sprite-werkzeuge = Werkzeuge
sprite-flaeche-label = Zeichenfläche
sprite-flaeche-hilfe = Pfeiltasten bewegen die Zellmarke, Eingabetaste oder Leertaste setzt einen Punkt, Entfernen löscht ihn. Ziffern wählen den Farbwert, D wählt den Stift, E den Radierer, I die Pipette. Plus und Minus zoomen, G schaltet das Raster.
sprite-zelle = x { $x } y { $y }
sprite-zelle-ansage = Zelle { $x }, { $y }: { $wert }
sprite-wert = Wert { $n }
sprite-wert-gewaehlt = Farbwert { $n }: { $name }
sprite-farbe-fuer = Farbe für „{ $name }“
sprite-durchsichtig = Dieser Wert ist durchsichtig und hat keine Farbe.
sprite-palette = Palette: { $name }
sprite-ansicht = Palettenansicht
sprite-ansicht-projekt = Projekt
sprite-raster = Raster
sprite-zoom-plus = Vergrößern
sprite-zoom-minus = Verkleinern
sprite-zoom-einpassen = Einpassen
sprite-zoom-text = { $z } %
sprite-kurz-wert = Farbwert
sprite-kurz-zoom = Zoom
sprite-frage-titel = Ungespeicherte Sprite-Datei
sprite-frage-text = Die Datei „{ $name }“ hat ungespeicherte Änderungen.
sprite-ungespeichert = ungespeichert
err-pixel-unlesbar = Die Datei „{ $rel }“ lässt sich nicht öffnen: { $detail }
err-pixel-speichern = Die Datei lässt sich nicht speichern: { $detail }

sprite-kopiert = Kopiert: { $w } × { $h } Punkte
sprite-ausgeschnitten = Ausgeschnitten: { $w } × { $h } Punkte
err-pixel-keine-auswahl = Es ist nichts ausgewählt.
err-pixel-zwischenablage-leer = Die Zwischenablage des Sprite-Editors ist leer.

sprite-spiegeln-h = Waagerecht spiegeln
sprite-spiegeln-v = Senkrecht spiegeln
sprite-links = Nach links
sprite-rechts = Nach rechts
sprite-oben = Nach oben
sprite-unten = Nach unten
sprite-leeren = Bild leeren
sprite-auswahl-menue = Auswahl
sprite-auswahl-loeschen = Auswahl löschen
sprite-auswahl-aufheben = Auswahl aufheben
sprite-auswahl-ansage = Auswahl { $w } × { $h }
sprite-anfang-gesetzt = Anfang bei { $x }, { $y } gesetzt. Zellmarke bewegen, Eingabetaste setzt das Ende, Escape bricht ab.
sprite-abgebrochen = Abgebrochen

sprite-bilder = Bilder
sprite-bilder-n = { $n ->
    [one] 1 Bild
   *[other] { $n } Bilder
 }
sprite-bild-neu = Neues Bild
sprite-bild-dupl = Bild duplizieren
sprite-bild-loeschen = Bild löschen
sprite-bild-ansage = Bild { $i } von { $n }
sprite-onion = Onion Skin
sprite-karte-sprite = Sprite
sprite-multicolor = Mehrfarbig
sprite-doppelt-breit = Doppelt breit
sprite-doppelt-hoch = Doppelt hoch
sprite-hinter-hintergrund = Hinter dem Hintergrund
sprite-im-spiel = { $n ->
    [one] Im Spiel auf 1 Punkt
   *[other] Im Spiel auf { $n } Punkte
 }

export-format-unbekannt = Unbekanntes Exportformat.
export-routine-braucht-adresse = Für die Einleseroutine wird eine gültige Adresse gebraucht, z. B. $2000.
err-export-fehler = Der Export schlägt fehl: { $detail }
err-export-abgelehnt = Das Einbinden ist hier nicht möglich: { $detail }
err-export-adresse = Für dieses Format wird eine gültige Adresse gebraucht.
err-export-routine-braucht-adresse = Für die Einleseroutine wird eine gültige Adresse gebraucht, z. B. $2000.

export-titel = Exportieren
export-format = Format
export-format-asm = Assembler
export-format-inc = Konstanten
export-format-bin = Binär
export-format-prg = PRG
export-format-data = BASIC DATA
export-format-play = BASIC-Programm (PLAY)
export-name = Name
export-adresse = Adresse
export-ladeadresse = Ladeadresse
export-routine = Einleseroutine mitliefern
export-routine-hinweis = Die Routine liest alle DATA-Zeilen mit POKE ab der Adresse in den Speicher, bei einem Bildschirm die Farben ins Farb-RAM. Aufruf mit GOSUB.
export-vorschau = Vorschau
export-tab-text = Text
export-tab-hex = Hex
export-keine-binaer = Keine Binärdaten.
export-bereit = { $n ->
    [one] Bereit: 1 Datei, { $bytes } Byte
   *[other] Bereit: { $n } Dateien, { $bytes } Byte
 }
export-ziel = Ziel im Quelltext
export-kein-ziel = Kein passender Quelltext ist geöffnet. Öffne zuerst die Datei, in die eingefügt werden soll.
export-testen = Im Emulator testen
export-speichern = In Projekt speichern
export-include = Als Include einfügen
export-kopieren = In Quelltext kopieren
export-aktionen = Export-Aktionen
export-gespeichert = Gespeichert im Projekt: { $files }
export-eingefuegt = In { $doc } eingefügt: { $line }
export-kopiert = In { $doc } kopiert
export-loader = Loader mitliefern
export-loader-aktivieren = Gleich aktivieren
export-loader-platz = Speicherplatz
export-loader-platz-auto = Automatisch
export-loader-platz-eigen = Eigene Adresse
export-loader-belegung = Belegung
export-loader-ziel = Ziel
export-loader-schutz = Schutz
export-loader-ohne-schutz = nicht nötig
export-loader-zeichen = Zeichen
export-loader-zeichen-gekuerzt = nur die ersten { $n }
export-loader-frei = Danach frei
export-loader-zuwachs = Programm
export-loader-ladezeit = Ladezeit
export-loader-aufruf = Aufruf
export-loader-byte = { $n } Byte
export-loader-sekunden = { $n ->
    [0] unter 1 s
   *[other] etwa { $n } s
}
export-loader-geschaetzt = Geschätzt, ohne dein Programm gerechnet.
export-loader-warnung = Warnung
# Hinweis „experimentell“ beim Anlegen eines Loaders; mit dem Etikett je Stufe entfernen (Schlüssel und Verwendung in ExportDialog.svelte)
export-loader-experimentell = Der DATA-Loader ist experimentell: Prüfe das Ergebnis im Emulator, bevor du dich darauf verlässt.
export-loader-kein-medium = Den Loader gibt es für Sprites, Player/Missile, Zeichensätze, Bildschirme und Paletten. Wähle eine solche Datei im Projektbaum.
export-eingefuegt-aufruf = In { $doc } eingefügt: { $line } – Aufruf: { $call }
export-angehaengt = Loader ans Ende von { $doc } angehängt – Aufruf: { $call }
export-nichts = Zum Exportieren muss ein Editor mit einer Mediendatei offen sein.

err-pixel-anim = Die Animation lässt sich nicht ändern: { $detail }
err-pixel-png = Das Bild lässt sich nicht laden: { $detail }
sprite-png-laden = PNG-Bild laden

sprite-zeitleiste = Zeitleiste
sprite-keine-animation = Keine Animation. Lege unter „Animationen“ eine an.
sprite-abspielen = Abspielen
sprite-stopp = Anhalten
sprite-ablauf = Ablauf umschalten
sprite-ablauf-loop = Schleife
sprite-ablauf-pingpong = Hin und zurück
sprite-ablauf-once = Einmal
sprite-anim-dauer = { $ticks } Bilder · { $s } s
sprite-anim-schritte = Schritte der Animation
sprite-schritt-titel = Schritt { $i }: Bild { $f }, { $d } Bilder lang
sprite-reiter-anim = Animationen
sprite-anim-neu = Neue Animation
sprite-anim-loeschen = Animation löschen
sprite-anim-name = Name der Animation
sprite-anim-keine = Noch keine Animation. „Neue Animation“ legt eine mit dem gewählten Bild an.
sprite-anim-anhaengen = Gewähltes Bild anhängen
sprite-anim-hoch = Schritt nach oben
sprite-anim-runter = Schritt nach unten
sprite-anim-entfernen = Schritt entfernen
sprite-anim-dauer-label = Dauer in Bildern (1/50 s)
sprite-anim-fehler = Die Animationen sind fehlerhaft: { $e }
sprite-png = PNG laden …
sprite-png-tipp = Lädt ein PNG-Bild in das gewählte Bild; die Datei wird dabei gespeichert
sprite-png-nichts = Zum Laden eines PNG-Bildes muss der Sprite-Editor mit einer Datei offen sein.

err-media-fehler = Die Datei lässt sich nicht anlegen: { $detail }
sprite-neu = Neue Sprite-Datei …
sprite-neu-titel = Neue Sprite-Datei
sprite-neu-profil = Art und System
sprite-neu-name = Name (Buchstaben, Ziffern, _ und -)
sprite-neu-ordner = Ordner im Projekt
sprite-neu-anlegen = Anlegen
sprite-neu-name-ungueltig = Der Name darf nur Buchstaben, Ziffern, _ und - enthalten.
system-name-vic20 = VC-20

sprite-karte-pmg = Player/Missile
sprite-pmg-breite = Breite Spieler { $n }
sprite-pmg-breite-0 = Normal
sprite-pmg-breite-1 = Doppelt
sprite-pmg-breite-3 = Vierfach
sprite-pmg-prior = Priorität
sprite-pmg-prior-0 = Nicht gesetzt
sprite-pmg-prior-1 = Spieler vor Spielfeld
sprite-pmg-prior-2 = P0/P1, Spielfeld, P2/P3
sprite-pmg-prior-4 = PF0/PF1, Spieler, PF2/PF3
sprite-pmg-prior-8 = Spielfeld vor Spielern

# Kontext: Sprite-Editor, Karte Player/Missile: Hinweis zur sichtbaren Fläche
sprite-pmg-sichtbar = Ein Player zeigt Zeile für Zeile den Speicher von oben nach unten. Die ersten etwa 32 Zeilen liegen über dem sichtbaren Bild: Zeichne das Motiv weiter unten, oder erhöhe die Höhe des Bildes. Nicht gesetzte Priorität wird mit 1 (Spieler vor Spielfeld) exportiert.

# Kontext: Sprite-Editor, Bilderliste: mehrere Bilder markieren und daraus eine Animation erzeugen
sprite-bilder-markiert = { $n ->
    [one] 1 Bild markiert
   *[other] { $n } Bilder markiert
}
sprite-anim-aus-auswahl = Animation aus Auswahl
sprite-anim-aus-auswahl-punkte = Animation aus Auswahl …
sprite-alle-markieren = Alle Bilder markieren
sprite-markierung-aufheben = Auswahl aufheben
sprite-markier-hinweis = Mit Umschalt- oder Strg-Klick mehrere Bilder markieren und daraus eine Animation machen.
sprite-anim-aus-titel = { $n ->
    [one] Animation aus 1 Bild
   *[other] Animation aus { $n } Bildern
 }
sprite-anim-aus-ablauf = Ablauf
sprite-anim-aus-tempo = Tempo (Bilder pro Sekunde)
sprite-anim-aus-ticks = entspricht { $t } Ticks (1/50 s) je Bild
sprite-anim-aus-hinweis = Die Bilder laufen in der Reihenfolge der Bilderliste.
sprite-anim-aus-erzeugen = Animation erzeugen
sprite-anim-aus-vergeben = Dieser Name ist schon vergeben.
sprite-anim-aus-ungueltig = Der Name darf nur Buchstaben, Ziffern und _ enthalten und nicht mit einer Ziffer beginnen.

sprite-anim-schritte-liste = Schritte der Animation
sprite-anim-ziehen-hinweis = Schritte lassen sich ziehen oder mit den Pfeilen verschieben; Klick auf ein Bild wählt es zum Bearbeiten.
sprite-anim-tempo-gemischt = unterschiedliche Dauer je Bild

# Kontext: Release-Auswahl und Erweiterungen
ext-werkzeuge-folgen = Befehle aus Erweiterungen laufen mit den Werkzeugen, die in einer späteren Version folgen.
release-ohne-editor = „{ $name }“ öffnet als Text: Der { $editor } ist in diesem Release nicht enthalten.
release-editor-sprite = Sprite-Editor
release-editor-disk = Disk-Editor
palette-herkunft = Befehl aus der Erweiterung { $paket }
beispiele-herkunft = Beispiel aus der Erweiterung { $paket }

# Kontext: Dateien aus dem Dateimanager in das Fenster ziehen
ablegen-hier = Dateien hier ablegen, um sie zu öffnen
ablegen-kopieren-titel = Ins Projekt kopieren und öffnen?
ablegen-kopieren-text = { $n ->
    [one] Diese Datei liegt außerhalb des Projekts. Sie wird ins Projekt kopiert (nichts wird überschrieben) und dort geöffnet:
   *[other] Diese { $n } Dateien liegen außerhalb des Projekts. Sie werden ins Projekt kopiert (nichts wird überschrieben) und dort geöffnet:
}
ablegen-kopieren-ja = Kopieren und öffnen
ablegen-kopiert = { $n ->
    [one] 1 Datei ins Projekt kopiert.
   *[other] { $n } Dateien ins Projekt kopiert.
}
ablegen-kein-projekt = „{ $name }“ lässt sich nur mit geöffnetem Projekt ablegen. Öffne zuerst ein Projekt.
ablegen-ordner = „{ $name }“ ist ein Ordner ohne Projektdatei und wird nicht geöffnet.
ablegen-fehlt = „{ $name }“ gibt es nicht mehr.
ablegen-typ = „{ $name }“ hat einen Dateityp, den VintageCoder nicht öffnet.
err-ablegen-keine-datei = „{ $name }“ ist keine Datei.
err-ablegen-zu-gross = „{ $name }“ ist zu groß zum Kopieren (über 32 MB).

# Kontext: Sprite-Editor, große Vorschau der Animation
sprite-vorschau-gross = Vorschau vergrößern
sprite-vorschau-gross-titel = Animation „{ $name }“
sprite-zoom-label = Zoom
sprite-vorschau-schritt = Schritt { $i } von { $n }
dialog-schliessen = Schließen
release-editor-char = Zeichensatz-Editor

# Kontext: Zeichensatz-Editor (E4)
zeichensatz-leer-titel = Kein Zeichensatz geöffnet
zeichensatz-leer-text = Wähle eine Zeichensatz-Datei (.vcchar) aus dem Projekt oder öffne eine andere.
zeichensatz-leer-kein-projekt = Zum Bearbeiten von Zeichensätzen muss ein Projekt geöffnet sein.
zeichensatz-keine-dateien = Das Projekt enthält noch keine Zeichensatz-Datei.
zeichensatz-dateien = Zeichensatz-Dateien
zeichensatz-uebersicht-titel = Zeichenübersicht
zeichensatz-anzahl = { $n } Zeichen
zeichensatz-ansage = Zeichen { $n }, { $hex }
zeichensatz-flaeche-label = Zeichen bearbeiten
zeichensatz-umgebung = Umgebung
zeichensatz-chip = Zeichen { $n } · { $hex }
zeichensatz-vorschau-label = Vorschau eines Textes in diesem Zeichensatz
zeichensatz-text-label = Text für die Vorschau
zeichensatz-nummer = Nummer
zeichensatz-nummer-hinweis = Bildschirmcode
zeichensatz-position = Position im Satz
zeichensatz-position-hinweis = Byte-Abstand zum Anfang ({ $n } Byte je Satz)
zeichensatz-zeichen-leeren = Zeichen leeren
zeichensatz-vorschau-text = HUGO UND GUMBO\nPUNKTE 00420
zeichensatz-bereiche = Bereiche
zeichensatz-bereich-alle = Alle
zeichensatz-bereich-buchstaben = Buchstaben
zeichensatz-bereich-ziffern = Ziffern
zeichensatz-bereich-zeichen = Satzzeichen
zeichensatz-bereich-frei = Frei
zeichensatz-bereich-von = von
zeichensatz-bereich-bis = bis
zeichensatz-bereich-ansage = Bereich { $name }: Zeichen { $von } bis { $bis }
zeichensatz-vorlage-titel = Vorlage
zeichensatz-vorlage-label = Vorlage zum Laden
zeichensatz-vorlage-keine = Selbst gestaltet, keine Vorlage geladen
zeichensatz-vorlage-laden = Vorlage laden
zeichensatz-vorlage-hinweis = Ersetzt alle Zeichen; mit Rückgängig kommst du zurück. Sätze aus einem ROM stehen nur als Verweis in der Datei.
zeichensatz-vorlage-fehlt = ROM nicht gefunden
zeichensatz-herkunft = Herkunft
zeichensatz-wie-vorlage = Wie die Vorlage
zeichensatz-geaendert = Gegenüber der Vorlage geändert
zeichensatz-original-zurueck = Zeichen auf Vorlage zurücksetzen
zeichensatz-aenderungen = { $n ->
    [one] 1 Zeichen weicht von der Vorlage ab
   *[other] { $n } Zeichen weichen von der Vorlage ab
 }
zeichensatz-neu = Neuer Zeichensatz …
zeichensatz-neu-titel = Neuer Zeichensatz
zeichensatz-neu-name = zeichensatz
zeichensatz-marke = Zeichensatz
zeichensatz-kasten-vorschau = Vorschau und Belegung
err-pixel-vorlage = Die Vorlage lässt sich nicht laden: { $detail }
zeichensatz-uebersicht-kurz = Zeichen
nav-main-projekt = Projekt
nav-projekt-uebersicht = Übersicht
view-title-projekt-uebersicht = Projekt: Übersicht
projekt-ohne-projekt = Öffne zuerst ein Projekt (über „Startseite“ ganz links oben oder den Befehl „Projekt öffnen …“), dann siehst du hier seine Übersicht und Einstellungen.
projekt-name-fehlt = Projektname fehlt
projekt-kein-programm = kein Programm
projekt-kein-ziel = Kein Zielsystem eingetragen
projekt-name = Name
projekt-beschreibung = Beschreibung
projekt-startdatei = Start-Programm
projekt-startdatei-auto = Automatisch: erstes Programm ({ $f })
projekt-gespeichert = Gespeichert.
projekt-variante-von = Videonorm von { $s }
projekt-keine-variante = keine
projekt-emulator-dieses-ziels = Emulator nur für dieses Ziel: { $e }
projekt-datei-oeffnen = Datei im Code-Editor öffnen
projekt-fehlt = fehlt
projekt-als-start = Als Start
projekt-nach-oben = { $f } nach oben
projekt-nach-unten = { $f } nach unten
projekt-letzter-bau = Letzter Build
projekt-noch-nicht-gebaut = Noch kein Build.
projekt-kopieren-titel = Projekt kopieren
projekt-kopieren-text = Eine Kopie des Projektordners anlegen.
projekt-kopieren-knopf = Projekt kopieren …
projekt-export-text = Der Export von Grafik, Zeichensätzen und Musik steht in den jeweiligen Editoren.
err-palette-unlesbar = Die Palette „{ $rel }“ lässt sich nicht öffnen: { $detail }
err-palette-hex = „{ $hex }“ ist kein Farbwert; erlaubt ist #rrggbb.
palette-rot = Rot
palette-gruen = Grün
palette-blau = Blau
palette-art-sprite = Sprite
palette-art-pmg = Player/Missile
palette-art-zeichensatz = Zeichensatz
palette-art-kacheln = Tiles
palette-art-bildschirm = Bildschirm
palette-leer-titel = Keine Palette geöffnet
palette-leer-kein-projekt = Zum Bearbeiten von Paletten muss ein Projekt geöffnet sein.
palette-leer-text = Wähle eine Palettendatei (.vcpal) aus dem Projekt oder öffne eine andere.
palette-pal-dateien = Palettendateien
palette-keine-dateien = Das Projekt enthält noch keine Palettendatei.
palette-raster-titel = Farbraster
palette-werkzeuge = Werkzeuge der Palette
palette-anzahl = { $n ->
    [one] 1 Farbe
   *[other] { $n } Farben
 }
palette-standard = Standardpalette
palette-raster-label = { $n ->
    [one] Farbraster mit 1 Farbe; Pfeiltasten wählen eine Farbe
   *[other] Farbraster mit { $n } Farben; Pfeiltasten wählen eine Farbe
 }
palette-farbe-ansage = Farbe { $n }, { $hex }, { $farbe }
palette-farbe-titel = Farbe { $n }
palette-art-marke = Palette
palette-kasten-mischer = Mischer
palette-kasten-name = Name
palette-kasten-farben = Farben
palette-kasten-werte = Werte
palette-farbfeld = Gewählte Farbe { $hex }
palette-regler = Farbkanäle
palette-hexwert = Hexwert
palette-hex-ungueltig = Das ist kein Farbwert; erlaubt ist #rrggbb.
palette-im-einsatz = Im Einsatz
palette-nicht-im-einsatz = Diese Farbe wird in keiner Mediendatei des Projekts verwendet.
palette-ausgabe = Ausgabe
palette-ausgabe-text = Als Assembler-Daten, { $n } Byte
palette-fuss = { $name } · Farbe { $n } ({ $hex }) von { $count }
kacheln-leer-titel = Kein Tileset geöffnet
kacheln-leer-kein-projekt = Zum Bearbeiten von Tiles muss ein Projekt geöffnet sein.
kacheln-leer-text = Wähle ein Tileset (.vctiles) aus dem Projekt oder öffne einen anderen.
kacheln-dateien = Tilesets
kacheln-keine-dateien = Das Projekt enthält noch kein Tileset.
kacheln-neu = Neues Tile
kacheln-liste-label = { $n ->
    [one] Tileset mit 1 Tile; Pfeiltasten wählen ein Tile
   *[other] Tileset mit { $n } Tiles; Pfeiltasten wählen ein Tile
 }
kacheln-ansage = Tile { $n }, { $name }, { $uses } mal verwendet
kacheln-doppelt = Gleich wie Tile { $j }
kacheln-flaeche-label = Tile bearbeiten
kacheln-drehen = Tile drehen
kacheln-rollen-links = Zellen nach links rollen
kacheln-rollen-rechts = Zellen nach rechts rollen
kacheln-rollen-oben = Zellen nach oben rollen
kacheln-rollen-unten = Zellen nach unten rollen
kacheln-leeren = Leeren
kacheln-pinsel-label = Ein Klick setzt
kacheln-pinsel-beides = Zeichen und Farbe
kacheln-pinsel-zeichen = Nur Zeichen
kacheln-pinsel-farbe = Nur Farbe
kacheln-chip = { $w }×{ $h } Zellen · Zeichensatz { $cs }
kacheln-marke = Tileset
kacheln-liste-titel = Tiles
kacheln-drehen-grund = nur bei quadratischen Tiles
kacheln-kasten-zeichen = Zeichen und Farbe
kacheln-kasten-speicher = Speicher
kacheln-zeichensaetze-kurz = Zeichensätze
kacheln-fuss-zelle = Zelle { $x }, { $y }
kacheln-zellen-label = Zellen des Tiles ({ $w } × { $h }); Pfeiltasten bewegen, Enter setzt das Zeichen, I nimmt es auf
kacheln-zelle-ansage = Zelle { $x }, { $y }: Zeichen { $code }, { $hex }
kacheln-zeichensaetze = Zeichensätze des Tilesets
kacheln-tafel-label = Zeichentafel mit { $n } Zeichen; Pfeiltasten wählen ein Zeichen
kacheln-tafel-hinweis = Ein Klick setzt das Zeichen in die markierte Zelle.
kacheln-bit7 = Zeichenbit 7 setzen (Farbwahl des Zeichens)
kacheln-fuss = Tile Nr. { $n } · { $count } Tiles
kacheln-name = Name des Tiles
kacheln-farbmodus = Farbe gilt
kacheln-farbe-je-kachel = Je Tile
kacheln-farbe-je-zelle = Je Zelle
kacheln-farbe-ohne = Ohne
kacheln-kachelfarbe = Farbe des Tiles
kacheln-pinselfarbe = Pinselfarbe
kacheln-hintergrund = Hintergrundfarbe
kacheln-eigenschaften = Eigenschaften
kacheln-keine-eigenschaften = Der Satz hat noch keine Eigenschaften.
kacheln-eigenschaft-neu = Neue Eigenschaft
kacheln-hinzufuegen = Hinzufügen
kacheln-groesse = Größe der Tiles
kacheln-breite = Breite
kacheln-hoehe = Höhe
kacheln-uebernehmen = Übernehmen
kacheln-zielzeichensatz = Zielzeichensatz
kacheln-fuellstand-label = Belegte Zeichen des Zielzeichensatzes
kacheln-fuellstand = von { $max } Zeichen belegt · { $frei } frei
kacheln-fuellstand-hinweis = Doppelte Zeichen werden beim Export zusammengeführt. Angepinnte Zeichen behalten ihre Nummer.
kacheln-zeichensatz-hinzu = Zeichensatz zum Tileset hinzufügen
kacheln-zeichensatz-benutzt = Wird von Zellen verwendet
kacheln-entfernen = { $name } entfernen
kacheln-banken = { $n ->
    [one] Der Satz wird in 1 Bildschirmbank verwendet.
   *[other] Der Satz wird in { $n } Bildschirmbanken verwendet.
 }
kacheln-satz-aktionen = Tile
kacheln-duplizieren = Duplizieren
kacheln-zusammenfuehren = Zusammenführen
kacheln-loeschen = Löschen
kacheln-loeschen-titel = Tile löschen?
kacheln-loeschen-text = Tile { $i } wird { $uses } mal in Bildschirmbanken verwendet. Beim Löschen zeigen diese Stellen danach auf Tile 0, höhere Tiles rücken nach, der Satz wird gespeichert.
kacheln-groesse-titel = Größe ändern?
kacheln-groesse-text = Bei { $w } × { $h } Zellen gehen belegte Zellen verloren. Rückgängig holt sie zurück.
err-kacheln-unlesbar = Das Tileset „{ $rel }“ lässt sich nicht öffnen: { $detail }
err-kacheln-zwischenablage = Es gibt nichts einzufügen: erst ein Tile kopieren (gleiche Größe).
err-kacheln-eigenschaft = Die Eigenschaft „{ $name }“ lässt sich nicht anlegen: Name leer oder schon vorhanden, oder alle acht Plätze sind belegt.
palette-frage-titel = Ungespeicherte Palette
kacheln-frage-titel = Ungespeichertes Tileset
zeichensatz-frage-titel = Ungespeicherter Zeichensatz
bildschirm-werkzeug-zeichen = Zeichen setzen
bildschirm-werkzeug-rahmen = Rahmen
bildschirm-werkzeug-fuellen = Füllen
bildschirm-werkzeug-text = Text tippen
bildschirm-werkzeug-pipette = Pipette
bildschirm-werkzeug-loeschen = Löschen
bildschirm-leer-titel = Kein Bildschirm geöffnet
bildschirm-leer-kein-projekt = Zum Bearbeiten von Bildschirmen muss ein Projekt geöffnet sein.
bildschirm-leer-text = Wähle eine Bildschirm-Datei (.vcscreen) aus dem Projekt oder öffne eine andere.
bildschirm-dateien = Bildschirm-Dateien
bildschirm-keine-dateien = Das Projekt enthält noch keine Bildschirm-Datei.
bildschirm-zeichen-titel = Zeichen
bildschirm-ohne-zeichensatz = Ohne Zeichensatz
bildschirm-tafel-label = Zeichentafel mit { $n } Zeichen; Pfeiltasten wählen ein Zeichen
bildschirm-farbe-titel = Zeichenfarbe
bildschirm-zeichenfarbe = Farbe der neuen Zeichen
bildschirm-flaeche-label = Bildschirm bearbeiten
bildschirm-werkzeuge = Werkzeuge des Bildschirms
bildschirm-zerlegen = In Tiles zerlegen …
bildschirm-text-hinweis = Text tippen: Zelle anklicken, dann schreiben; Pfeiltasten bewegen den Cursor, Esc beendet.
bildschirm-rahmen-hinweis = Rahmen: mit Enter die zweite Ecke setzen, Esc bricht ab.
bildschirm-zeichen-hinweis = Klick setzt das gewählte Zeichen, die rechte Maustaste löscht; mit Enter setzt du es an der Cursorzelle.
bildschirm-zellen-label = Zellen des Bildschirms ({ $w } × { $h }); Pfeiltasten bewegen den Cursor, Enter wendet das Werkzeug an
bildschirm-zelle-ansage = Spalte { $x }, Zeile { $y }: Zeichen { $code }, { $hex }
bildschirm-zelle-info = Spalte { $x } Zeile { $y } · Zeichen { $code } ({ $hex })
bildschirm-karte-titel = Bildschirm
bildschirm-groesse = Größe
bildschirm-groesse-farbram = Textbildschirm mit Farbe je Zelle
bildschirm-groesse-einfarbig = Textbildschirm, eine Zeichenfarbe
bildschirm-farben-system = Farben des Systems
bildschirm-rahmen = Rahmen
bildschirm-hintergrund = Hintergrund
bildschirm-zeichen-rolle = Zeichen
bildschirm-zeichensatz = Zeichensatz
bildschirm-ausgabe = Ausgabe
bildschirm-ausgabe-text = Als Assembler-Daten, { $n } Zeichen
bildschirm-zerlegen-titel = In Tiles zerlegen
bildschirm-zerlegen-text = Gleiche Blöcke werden Tiles. Tileset und Bildschirmbank entstehen neben dem Bildschirm, der Bildschirm bleibt unverändert.
bildschirm-kachelgroesse = Tile-Größe
bildschirm-zerlegen-los = Zerlegen
bildschirm-frage-titel = Ungespeicherter Bildschirm
err-bildschirm-unlesbar = Der Bildschirm „{ $rel }“ lässt sich nicht öffnen: { $detail }
err-karten-zu-gross = So groß kann eine Map nicht werden (höchstens 4096 Zellen je Richtung und 1048576 zusammen).
err-bildschirm-zerlegen = Das Zerlegen in Tiles ist nicht möglich: { $detail }
tracker-leer-titel = Kein Song geöffnet
tracker-leer-kein-projekt = Zum Bearbeiten von Songs muss ein Projekt geöffnet sein.
tracker-leer-text = Wähle einen Song (.vcsong oder .vcplay) aus dem Projekt oder öffne einen anderen.
tracker-dateien = Songs
tracker-keine-dateien = Das Projekt enthält noch keinen Song.
tracker-liste-titel = Reihenfolge, Muster und Instrumente
tracker-muster-neu = Neues Muster
tracker-muster-nr = Muster { $n }
tracker-reihenfolge = Reihenfolge
tracker-reihenfolge-label = { $n ->
    [one] Reihenfolge der Muster mit 1 Eintrag; Pfeiltasten wählen einen Eintrag
   *[other] Reihenfolge der Muster mit { $n } Einträgen; Pfeiltasten wählen einen Eintrag
 }
tracker-eintrag-ansage = Eintrag { $i }: Muster { $p }
tracker-schleife = Hier beginnt die Wiederholung
tracker-schleife-ab = Wiederholung ab Eintrag
tracker-anhaengen = Anhängen
tracker-setzen = Setzen
tracker-entfernen = Entfernen
tracker-nach-oben = Eintrag nach oben
tracker-nach-unten = Eintrag nach unten
tracker-muster-dup = Duplizieren
tracker-muster-loeschen = Löschen
tracker-play-hinweis = PLAY-Dateien haben ein Muster und keine Reihenfolge.
tracker-instrumente = Instrumente
tracker-instrumente-label = { $n ->
    [one] Instrumente mit 1 Eintrag; Pfeiltasten wählen ein Instrument
   *[other] Instrumente mit { $n } Einträgen; Pfeiltasten wählen ein Instrument
 }
tracker-instrument-ansage = Instrument { $i }: { $name }
tracker-instrument-neu = Neues Instrument
tracker-instrument-loeschen-hinweis = Nur das letzte, unbenutzte Instrument lässt sich löschen
tracker-raster-label = Muster bearbeiten
tracker-tempo = Tempo
tracker-zeilen = Zeilen
tracker-oktave = Oktave
tracker-schritt = Schritt
tracker-halbton-hoch = Halbton ↑
tracker-halbton-runter = Halbton ↓
tracker-instrument-anwenden = Instrument anwenden
tracker-muster-wahl = Muster wählen
tracker-stimme = Stimme { $n }
tracker-raster-liste = Raster des Musters ({ $r } Zeilen, { $c } Stimmen); Pfeiltasten bewegen, Klaviertasten tragen Noten ein
tracker-zelle-ansage = Reihe { $r }, Stimme { $c }: { $note }, Instrument { $ins }
tracker-reihe = Reihe { $r }
tracker-kanal = Stimme { $c }
tracker-tasten-hinweis = Z–M, Q–I: Noten · 1: Notenende · Entf: löschen · , .: Oktave · [ ]: Instrument
tracker-instrument-titel-n = Instrument { $n } · { $name }
tracker-instrument-name = Name des Instruments
tracker-klangform = Klangform
tracker-welle-dreieck = Dreieck
tracker-welle-saege = Säge
tracker-welle-rechteck = Rechteck
tracker-welle-rauschen = Rauschen
tracker-anschlag = Anschlag
tracker-abfall = Abfall
tracker-halten = Halten
tracker-ausklang = Ausklang
tracker-pulsbreite = Pulsbreite
tracker-verzerrung = Verzerrung
tracker-dist-rein = Reiner Ton
tracker-dist-bass = Bass
tracker-dist-buzz = Buzz
tracker-dist-gritty = Gritty
tracker-huellkurve = Hüllkurve je Bild
tracker-huellkurve-label = Lautstärke der 16 Bilder der Hüllkurve
tracker-env-bild = Bild { $k }: Lautstärke { $w }
tracker-env-schleife = Hüllkurve wiederholt ab Bild
tracker-lautstaerke = Lautstärke
tracker-frage-titel = Ungespeicherter Song
err-song-unlesbar = Der Song „{ $rel }“ lässt sich nicht öffnen: { $detail }
err-song-zwischenablage = Es gibt nichts einzufügen: erst Zellen kopieren.
err-song-instrument-loeschen = Gelöscht werden kann nur das letzte Instrument, wenn kein Muster es benutzt.
err-audio-fehler = Wiedergabe nicht möglich: { $detail }
tracker-abspielen-song = Song abspielen (Leertaste)
tracker-abspielen-muster = Muster abspielen (Umschalt+Leertaste)
tracker-muster-kurz = Muster ▶
tracker-stopp = Wiedergabe stoppen
tracker-mitscrollen = Mitscrollen
tracker-stumm = Stimme { $n } stumm
tracker-solo = Stimme { $n } solo
tracker-spielt = Wiedergabe: Eintrag { $i }, Zeile { $r }
err-song-import-fehler = { $detail }
tracker-quelle-filter = Songs (SID, GoatTracker, VintageCoder)
tracker-konvertieren = Übernehmen
tracker-konvertieren-titel = Song aus anderem System übernehmen
tracker-rmt-import = RMT-Modul importieren
tracker-import-name = Name der neuen Datei
tracker-import-ziel = Zielsystem
tracker-import-subtune = Subtune (1 bis { $n })
tracker-import-sekunden = Aufnahme in Sekunden
tracker-import-laeuft = Läuft …
tracker-stimmen = Stimmen
tracker-stimmen-sichtbar = Sichtbare Stimmen
tracker-alle-einblenden = Alle einblenden
tracker-klaviatur = Klaviatur
tracker-klaviatur-label = Klaviatur ab Oktave { $o }
tracker-taste-ansage = Taste { $note }
tracker-klaviatur-hinweis = Klick spielt die Note mit dem gewählten Instrument vor, trägt aber nichts ein. Beschriftet ist die Computertaste.
err-debug-kein-bau = Zum Debuggen muss erst ein Build vorliegen.
err-debug-fehler = Debuggen nicht möglich: { $detail }
err-debug-testlauf = Im Testlauf wird keine Debug-Sitzung gestartet.
err-debug-nur-usb = { $name }: Debuggen geht nur über USB, nicht über Ethernet.
err-debug-ziel-ohne-debug = { $grund }
err-debug-keine-sitzung = Es läuft keine Debug-Sitzung.
err-debug-keine-erkennung = Erst den Snapshot erkennen.
err-basicdbg-punkt = { $detail }
err-debug-zeile-ohne-code = Die Zeile { $zeile } hat keinen Code: dorthin lässt sich nicht laufen.
dbgui-adresse = Adresse ($D020 oder Symbol)
dbgui-art = Art des Punkts
dbgui-art-access = Zugriff
dbgui-art-exec = Ausführen
dbgui-art-read = Lesen
dbgui-art-write = Schreiben
dbgui-bau-fehlt = Der letzte Build ist fehlgeschlagen. Erst die Fehler beheben.
dbgui-bedingung = Bedingung (z. B. a == 5)
dbgui-beendet = Debug-Sitzung beendet.
dbgui-beob-eingabe = Ausdruck, Adresse oder Symbol
dbgui-beob-weg = Beobachtung entfernen
dbgui-beobachten = Beobachten
dbgui-bild-aktualisieren = Bild aktualisieren
dbgui-bild-alt = Bild des Emulators
dbgui-bild-auto = Bei jedem Halt aktualisieren
dbgui-bild-leer = Noch kein Bild. „Bild aktualisieren“ holt eines.
dbgui-bild-live = Live (Zeitlupe)
dbgui-bild-quelle = Bildquelle
dbgui-bildschirm = Bildschirm
dbgui-bildschirm-bei = Bildschirm bei
dbgui-disasm = Disassembler
dbgui-editor = Editor
dbgui-ende = Ende (bei Bereich)
dbgui-erkennen = Erkennen, was im Speicher liegt
dbgui-flags = Flags
dbgui-haltepunkt-bei = Haltepunkt bei ${ $a }
dbgui-haltepunkte = Haltepunkte
dbgui-hierher-hinweis = Cursor in eine Quelldatei setzen, dann „Bis hierher ausführen“.
dbgui-hinzufuegen = Hinzufügen
dbgui-ignorieren = Ignorieren
dbgui-treffer = Treffer { $n }
dbgui-keine-beobachtungen = Nichts beobachtet. Ein Ausdruck zeigt hier seinen Wert, wenn das Programm angehalten ist.
dbgui-keine-punkte = Keine Haltepunkte. Ein Klick links neben eine Zeile setzt einen.
dbgui-laeuft-hinweis = Das Programm läuft. Anhalten zeigt Register, Disassembler und Speicher.
dbgui-leer-hinweis = Haltepunkte setzt du im Editor am linken Rand (oder F9) und im Disassembler.
dbgui-leer-text = Führt den Build aus und startet das Programm im Startziel mit einer Debug-Sitzung: Haltepunkte, Einzelschritt, Register, Speicher.
dbgui-leer-titel = Keine Debug-Sitzung
dbgui-links = Haltepunkte und Beobachten
dbgui-mehrfarbig = mehrfarbig
dbgui-mem-eingabe = Adresse oder Symbol
dbgui-mem-los = Anzeigen
dbgui-mitte = Quelltext und Speicher
dbgui-moment = Snapshot
dbgui-moment-halt = Der Snapshot geht nur, wenn das Programm angehalten ist.
dbgui-moment-kacheln = Tiles aus dem Bildschirm bilden
dbgui-moment-name = Name des Snapshots
dbgui-moment-rom = Zeichensatz aus dem ROM holen
dbgui-moment-sichern = Als Dateien sichern
dbgui-moment-sprites = Sprites übernehmen
dbgui-punkt-adresse = Das ist keine Adresse. Beispiele: $D020, 0x0400 oder ein Symbol wie start.
dbgui-punkt-loeschen = Punkt löschen
dbgui-rechts = Bildschirm, CPU und Chips
dbgui-register = Register
dbgui-speicher = Speicher ab
dbgui-sprites-n = { $n ->
    [one] 1 Sprite
   *[other] { $n } Sprites
 }
dbgui-stapel = Stack
dbgui-stapel-leer = Stack leer
dbgui-start = Debuggen starten
dbgui-startet = Debug-Sitzung startet …
dbgui-build-zeit = Der Build ist nach fünf Minuten noch nicht fertig. Die Debug-Sitzung wurde nicht gestartet.
dbgui-ziel-ohne-debug = Mit dem Startziel „{ $ziel }“ kannst du nicht debuggen. Wähle in der Kopfzeile ein anderes Startziel.
dbgui-status-halt = Angehalten bei ${ $pc } { $ort }
dbgui-status-laeuft = Läuft
dbgui-status-startet = Startet …
dbgui-status-wartet = Wartet auf den Emulator
dbgui-text-eingabe = Text an den Emulator senden
dbgui-text-senden = Senden
dbgui-zeichensatz-bei = Zeichensatz bei ${ $a }
dbgui-zeichensatz-rom = Zeichensatz im ROM
dbgui-zeichensatz-unbekannt = Zeichensatz unbekannt
hexui-16 = 16 Byte
hexui-4kb = 4 KB je Seite
hexui-8 = 8 Byte
hexui-adr = ADR
hexui-anfang = Zum Anfang
hexui-ansicht = Hex-Ansicht
hexui-auswahl = Auswahl
hexui-bereich = Bereich
hexui-breite = Bytes je Zeile
hexui-byte = Byte
hexui-byte-ansage = Adresse { $off }, Wert { $v }
hexui-bytes = Byte
hexui-bytes-ab = { $n } Byte ab ${ $off }
hexui-datei = Datei
hexui-dateien = Binärdateien
hexui-ende = Zum Ende
hexui-extern = Im Standardprogramm öffnen
hexui-ganze-datei = Die ganze Datei ist geladen.
hexui-gedeutet = Gedeutet als
hexui-gefunden = Gefunden bei { $off }
hexui-kein-projekt = Kein Projekt geöffnet.
hexui-keine-dateien = Keine Binärdateien im Projekt.
hexui-ladeadresse = Ladeadresse ${ $a }
hexui-leer-text = Links eine Datei wählen. Die Hex-Ansicht zeigt Dateien nur an und verändert sie nie.
hexui-leer-titel = Keine Datei gewählt
hexui-liste = Hex-Ansicht, { $n } Byte
hexui-naechste = Nächste Seite
hexui-nichts-gefunden = Nichts gefunden.
hexui-nichts-gewaehlt = Ein Byte anklicken oder mit den Pfeiltasten wählen.
hexui-nur-erste = Gezeigt werden die ersten { $mib } MiB von { $n } Byte.
hexui-nur-lesen = Nur lesen
hexui-seite-label = Seitenwahl
hexui-speicheradresse = Speicheradresse ${ $a }
hexui-suche = Suchen: Bytes ($A9 00) oder Text
hexui-text = TEXT
hexui-text-deutung = Text
hexui-vorige = Vorige Seite
hexui-weiter-suchen = Suchen
hexui-wort = Wort (klein vorn)
spk-adresse = Adresse
spk-alle = Alle
spk-art = Art
spk-belegt = Vom Programm belegt
spk-bereiche = Bereiche
spk-byte = Byte
spk-ea = E/A
spk-filter = Filter
spk-frei = Freies RAM
spk-hinweis = Pfeiltasten wählen eine Seite. Der Balken im Kästchen zeigt, wie viel das Programm dort belegt.
spk-kaestchen = Jedes Kästchen = 256 Byte
spk-karte = Speicherkarte
spk-karte-label = Speicherkarte, 256 Seiten
spk-leer-text = Die Karte entsteht aus dem letzten Build. Starte erst den Build ({ $taste }).
spk-leer-titel = Noch kein Build
spk-programm = Programm
spk-programm-belegt = Vom Programm belegt
spk-programm-titel = Programm
spk-pruefungen = Prüfungen
spk-seite = Seite ${ $p }
spk-seite-ansage = Seite { $p }, { $kat }, { $used } Byte belegt
spk-seite-titel = Gewählte Seite
spk-umschaltung = Bankumschaltung
err-einst-ungueltig = Die Einstellungen sind ungültig: { $detail }
err-einst-schreiben = Die Einstellungen ließen sich nicht speichern: { $detail }
err-einst-import = Die Einstellungsdatei ließ sich nicht lesen: { $detail }
einst-assembler = Assembler
einst-assembler-eingebaut = Eingebaut (vc-asm). Kein weiteres Programm nötig.
einst-basic-dialekt = BASIC-Dialekt je Zielsystem
einst-basic-hinweis = Das BASIC eines Projekts folgt dem Zielsystem. Zeilennummern sind optional (Projekt ▸ Quellen).
einst-befehlshilfe = Befehlshilfe
einst-befehlshilfe-alt = Mit { $taste }
einst-befehlshilfe-aus = Aus
einst-befehlshilfe-hinweis = Wann die Karte mit Beschreibung, Opcode und Zyklen erscheint, wenn du mit der Maus über einem Befehl, Register oder einer Zahl ruhst. Fehler und Warnungen an Wellenlinien zeigen ihre Karte immer. Mit { $kuerzel } öffnest du die Hilfe zum Wort am Cursor, auch bei „Aus“.
einst-befehlshilfe-sofort = Sofort
einst-befehlshilfe-verzoegert = Verzögert
einst-bilder-fragen = Fragen
einst-bilder-immer = Immer laden
einst-bilder-nie = Nie laden
einst-darstellung-zurueck = Darstellung zurückgesetzt.
einst-darstellung-zuruecksetzen = Darstellung zurücksetzen (Farbschema, Zoom, Editor; ohne Syntaxfarben)
einst-datei = Einstellungsdatei
einst-datei-zeigen = Im Ordner zeigen
einst-debuglog = Debug-Protokoll in eine Datei schreiben
einst-debuglog-hinweis = Hilft bei der Fehlersuche. Die Datei bleibt auf diesem Rechner und wird nie gesendet.
einst-fehlersuche = Fehlersuche
einst-hilfe = Hilfe
einst-hilfe-bilder = Fehlende Handbuchbilder online laden
einst-hilfe-eigenes-fenster = Hilfe immer im eigenen Fenster öffnen
einst-hilfe-eigenes-fenster-hinweis = Aus: die Hilfe erscheint in der Arbeitsfläche, solange du sie nicht herauslöst. An: jeder Weg zur Hilfe öffnet das Hilfe-Fenster.
einst-hilfe-url = Anderer Ort der Handbuchbilder
einst-hilfe-url-leer = leer = mitgelieferte Bilder
einst-include-suche = Include-Suche: 1. Ordner des Projekts, 2. zusätzliche Ordner (-I), 3. Systemdateien von VintageCoder.
einst-kuerzel = Tastenkürzel
einst-kuerzel-fest = Die Kürzel sind fest. Diese Liste hilft beim Finden.
einst-kuerzel-keine = Nichts gefunden.
einst-kuerzel-suche = Befehl oder Kürzel suchen
einst-laedt = Lädt …
einst-menueleiste = Menüleiste im Fenster
einst-menueleiste-mac = Unter macOS steht die Menüleiste des Systems zur Verfügung.
einst-menueleiste-win = Die Menüleiste im Fenster ist eingeschaltet.
einst-pretty = Zeile beim Verlassen formatieren
einst-pretty-hinweis = Assembler und BASIC: die bearbeitete Zeile wird ausgerichtet, sobald du sie verlässt.
einst-projektordner = Projektordner
einst-projektordner-hinweis = Hier legt „Neues Projekt“ neue Projekte vorgeschlagen ab. Leer = Voreinstellung.
einst-schema = Farbschema
einst-schema-dunkel = Dunkel
einst-schema-hell = Hell
einst-schema-kontrast = Hoher Kontrast
einst-schema-system = System
einst-schrift = Editor-Schrift
einst-schrift-groesser = Schrift größer
einst-schrift-kleiner = Schrift kleiner
einst-seite-allgemein = Allgemein
einst-seite-aussehen = Aussehen
einst-seite-editor = Editor
einst-seite-kuerzel = Tastenkürzel
einst-seite-sicherung = Sicherung
einst-seite-toolchain = Toolchain
einst-seiten = Einstellungsseiten
einst-speichern = Speichern
einst-sprache = Sprache
einst-sprache-auto = Automatisch
einst-titel = Einstellungen
einst-umbruch = Zeilenumbruch
einst-ungespeichert = Ungespeicherte Änderungen
einst-upd-fragen = Noch nicht gefragt
einst-upd-hinweis = Es wird nichts ohne deine Zustimmung gesendet. „Nur auf Wunsch“ prüft erst, wenn du es auslöst.
einst-upd-nie = Nur auf Wunsch
einst-upd-taeglich = Täglich
einst-upd-url = Adresse der Versionsliste
einst-upd-url-leer = leer = Standard
einst-upd-woechentlich = Wöchentlich
einst-updates = Updates
einst-verwerfen = Verwerfen
einst-waehlen = Wählen …
einst-zeilenabstand = Zeilenabstand im Editor
einst-zeilenabstand-hinweis = Wie viel Platz eine Zeile im Quelltext bekommt. Kompakt zeigt die meisten Zeilen.
einst-zeilenabstand-kompakt = Kompakt
einst-zeilenabstand-locker = Locker
einst-zeilenabstand-standard = Standard
einst-zoom = Zoom
einst-zoom-groesser = Größer
einst-zoom-hinweis = Cmd/Strg + Plus, Minus und 0 stellen den Zoom ein.
einst-zoom-kleiner = Kleiner
einst-zyklen = Zyklen anzeigen
einst-zyklen-hinweis = Nach einem Build steht die Zyklenzahl jeder Zeile ganz links im Rand, vor der Zeilennummer.
konfig-exportieren = Konfiguration exportieren …
konfig-exportiert = Exportiert nach { $path } (ohne Passwörter).
konfig-hinweis = Zielsysteme, Emulatoren, Maschinen, Hilfe und Update-Wahl lassen sich sichern und auf einem anderen Rechner übernehmen. Passwörter der Maschinen sind nie dabei.
konfig-import-frage = Die Datei enthält { $z } Zielsysteme und { $m } Maschinen. Die aktuellen Einstellungen werden ersetzt.
konfig-importieren = Konfiguration importieren …
konfig-passwoerter-bleiben = Passwörter bereits bekannter Maschinen bleiben erhalten.
konfig-reset-frage = Alle Einstellungen gehen auf die Vorgabe zurück, auch Zielsysteme, Emulatoren, Maschinen und ihre Passwörter. Das lässt sich nicht rückgängig machen.
konfig-titel = Sicherung
konfig-uebernehmen = Übernehmen
konfig-uebernommen = Übernommen aus { $path }.
konfig-zurueckgesetzt = Einstellungen auf die Vorgabe zurückgesetzt.
konfig-zuruecksetzen = Auf Vorgabe zurücksetzen …
einst-seite-ziele = Ziele und Hardware
einst-seite-roms = ROMs
roms-byte = Byte
roms-dateien = { $n ->
    [one] 1 Datei
   *[other] { $n } Dateien
 }
roms-erwartet = Erwartete Größe in Byte: { $n }
roms-fehlt-optional = Fehlt (optional)
roms-fehlt-ort = nicht vorhanden
roms-fremde = ROMs anderer Programme mitbenutzen (VICE, Xemu, atari800)
roms-fremde-hinweis = Nur lesend; es wird nichts kopiert oder verändert. Standard: aus.
roms-neu-pruefen = Neu prüfen
roms-ordner-oeffnen = ROM-Ordner öffnen
roms-orte = Durchsuchte Orte
roms-systeme = Systeme
roms-woher = VintageCoder liefert keine ROMs mit. Lege deine ROM-Dateien in den ROM-Ordner; sie werden über Prüfsummen erkannt.
ziele-art = Art des Emulators
ziele-baud = Baudrate (leer = 2000000)
ziele-emu-hinzu = Emulator hinzufügen …
ziele-emulatoren = Emulatoren
ziele-entfernen = Entfernen
ziele-eth-ungeprueft = Starten über Ethernet und die eigene Übertragung von D81-Disketten auf die SD-Karte sind an einem MEGA65 geprüft (nur mit einer Zweitkarte). Vor dem ersten Kopieren die Karte sichern.
ziele-eth-debug-usb = Starten und Disketten laufen über Ethernet. Debuggen (F6) geht nur über USB: Ist oben eine serielle Schnittstelle eingetragen, nimmt F6 von selbst diese.
ziele-usb-kann = Über USB: Programme starten (F5) und debuggen (F6). Disketten gehen nicht mit, dafür braucht es Ethernet.
ziele-link-eigen = Für diese Maschine sind aus einer früheren Einstellung abweichende Verbindungen je Aktion gespeichert. Sie gehen der Auswahl oben vor.
ziele-link-eigen-weg = Abweichungen entfernen
ziele-experimentell = experimentell
ziele-experimentell-hinweis = Die Anbindung eines echten MEGA65 ist experimentell: Nicht alle Wege sind am Gerät geprüft, und ein ROM- oder Core-Update kann sie stören.
ziele-ethernet = Ethernet
ziele-auto = Automatisch (empfohlen)
ziele-auto-info = Die IDE wählt je Aktion den besten Weg: Starten und Disketten über Ethernet (wenn unten eingeschaltet), Debuggen über USB (wenn eine serielle Schnittstelle eingetragen ist).
ziele-eth-nutzen = Ethernet nutzen (Starten und Disketten)
ziele-gefunden-auto = Gefunden: { $p }
ziele-geraet = Serielle Schnittstelle
ziele-hardware = Echte Hardware
ziele-hinzu = Hinzufügen
ziele-host = Adresse (192.168.1.50 oder host:port)
ziele-hw-hinzu = { $name } anbinden
ziele-kein-system = Kein Zielsystem gewählt.
ziele-keine-emulatoren = Noch kein Emulator eingetragen.
ziele-name = Name
ziele-nicht-gefunden = Nicht gefunden. Pfad von Hand eintragen.
ziele-passwort = Netzwerkpasswort (leer = keines)
ziele-pfad = Programm (leer = automatisch suchen)
ziele-pfad-auto = automatisch
ziele-pw-verbergen = Verbergen
ziele-pw-zeigen = Zeigen
ziele-reset-vor = Maschine vor der Übertragung zurücksetzen
ziele-rom = ROM (atari800: Betriebssystem, Xemu: Ordner mit MEGA65.ROM)
ziele-run-nach = Nach der Übertragung RUN ausführen
ziele-sd-ordner = Ordner auf der SD-Karte
ziele-sd-ordner-hinweis = Leer: oberste Ebene. Sonst ein vorhandener Ordner, Namen nach 8.3, Ebenen mit / getrennt, zum Beispiel SPIELE/VC.
ziele-sd-ohne-frage = Diskette auf der SD-Karte ohne Rückfrage ersetzen
ziele-sd-ohne-frage-hinweis = Gespeichertes im Abbild auf dem MEGA65 (Spielstände, Programme) geht beim Ersetzen verloren. Aus: VintageCoder fragt vorher.
ziele-schnittstelle = Netzwerkschnittstelle des Rechners
ziele-standard = Standard
ziele-start-emulator = Emulator (Standard des Systems)
ziele-start-hinweis = Das Startziel gilt für F5 und den Start-Knopf dieses Systems.
ziele-startziel = Startziel
ziele-suchen = Suchen
ziele-system-hinzu = System hinzufügen …
ziele-system-weg = System entfernen
ziele-systeme = Zielsysteme
ziele-testen = Testen
ziele-testet = Testet …
ziele-zf-abweichend = { $feld }: Die Einträge unterscheiden sich
ziele-zf-angebot = Du hast getrennte MEGA65-Einträge für USB und Ethernet. Gehören zwei davon zum selben Gerät, kannst du sie zu einem Eintrag mit der Verbindung „Automatisch“ zusammenführen.
ziele-zf-baud = Baudrate
ziele-zf-eintrag-eth = Eintrag mit Ethernet
ziele-zf-eintrag-usb = Eintrag mit USB
ziele-zf-entfaellt = Das entfällt
ziele-zf-ergebnis = Der gemeinsame Eintrag
ziele-zf-gleich = VintageCoder kann nicht erkennen, ob beide Einträge derselbe MEGA65 sind. Führe sie nur dann zusammen.
ziele-zf-iface-auto = Netzwerkschnittstelle automatisch
ziele-zf-ja = ja
ziele-zf-ja-knopf = Zusammenführen
ziele-zf-knopf = Zu einem Eintrag zusammenführen …
ziele-zf-leer = nicht eingetragen
ziele-zf-nein = nein
ziele-zf-oberste = oberste Ebene
ziele-zf-offen = Wähle beide Einträge und bei jedem abweichenden Wert, welcher gelten soll.
ziele-zf-ohne-schnittstelle = keine serielle Schnittstelle
ziele-zf-ohne-usb = Keiner der beiden Einträge hat eine serielle Schnittstelle: Zum Debuggen (F6) trägst du sie danach noch ein.
ziele-zf-speichern = Gespeichert wird erst mit „Speichern“; bis dahin stellt „Verwerfen“ den gespeicherten Stand wieder her.
ziele-zf-startziel = Startziele, die einen der beiden Einträge nennen, auch die in Projekten, gelten für den gemeinsamen Eintrag. Wo bisher über USB gestartet wurde, startet es danach über Ethernet.
ziele-zf-titel = MEGA65-Einträge zusammenführen
ziele-zf-vom-eth = { $wert } (vom Ethernet-Eintrag)
ziele-zf-vom-usb = { $wert } (vom USB-Eintrag)
ziele-zf-was = Aus zwei Einträgen wird einer mit der Verbindung „Automatisch“ und eingeschaltetem Ethernet: Starten und Disketten laufen über Ethernet, Debuggen über USB.
ziele-zf-weg-eintrag = Der zweite Eintrag.
ziele-zf-weg-je-aktion = Die eigenen Verbindungen je Aktion (Starten, Kopieren, Debuggen) aus einer früheren Einstellung.
ziele-zf-weg-passwort = Eines der beiden abweichenden Netzwerkpasswörter (das vom USB-Eintrag bleibt).
ziele-zf-weg-werte = Bei abweichenden Werten der nicht gewählte.
ziele-usb = USB
# Kontext: Hinweis bei der USB-Verbindung eines MEGA65 (Hardwarevoraussetzung)
ziele-usb-jtag = Für USB muss im MEGA65 ein JTAG-Adapter verbaut sein (z. B. Trenz TE0790-03). Es gelten die gleichen Voraussetzungen wie bei den offiziellen mega65-tools.
ziele-verbindung = Verbindung
ziele-verbindung-testen = Verbindung testen
einst-seite-info = Info und Update
info-aenderungen = Änderungen ansehen
info-aktuell = Du hast die neueste Version.
info-betreff = Betreff
info-drittanbieter = Drittanbieter
info-feedback = Feedback
info-feedback-hinweis = Das Feedback wird als Mail vorbereitet. Gesendet wird erst in deinem Mailprogramm; der Text enthält nur technische Angaben, keine Dateien und keine Namen.
info-feedback-titel = Feedback senden
info-format-warnung = Achtung: Die neue Version schreibt ein höheres Projektformat. Ältere Versionen können die Projekte danach nicht mehr lesen.
info-gekuerzt = Der Text wurde für den Mail-Link gekürzt; „Kopieren“ übernimmt den vollständigen Text.
info-hinweise-auf = Hinweise anzeigen
info-hinweise-zu = Hinweise ausblenden
info-jetzt-pruefen = Jetzt nach Updates suchen
info-kein-netz = Diese Seite ruft von selbst nichts aus dem Netz ab.
info-kopieren = In die Zwischenablage
info-kopieren-fehlt = Die Zwischenablage ist hier nicht erreichbar. Den Text markieren und von Hand kopieren.
info-kopiert = In die Zwischenablage kopiert.
info-letzte-pruefung = Letzte Prüfung { $t }: { $r }
info-mail-geoeffnet = Mailprogramm geöffnet. Gesendet wird erst dort.
info-mail-oeffnen = Mail vorbereiten
info-vcasm = Assemblersprache: VCASM { $v }
info-neue-version = Neue Version { $v } verfügbar
info-nie-geprueft = Noch nie nach Updates gesucht.
info-prueft = Prüft …
info-quelltext = Quelltext
info-spaeter = Später erinnern
info-text = Text
info-ueber = Über VintageCoder
info-ueberspringen = Diese Version überspringen
info-update-hinweis = Update { $v } verfügbar
info-update-hinweis-text = Es wird nur die Versionsliste abgefragt; nichts wird geladen oder installiert. Die Häufigkeit stellst du unter Allgemein ein.
info-webseite = Webseite
info-zurueckgezogen = Die installierte Version wurde zurückgezogen. Bitte aktualisieren.
err-wiz-fehler = Der Assistent meldet: { $detail }
err-wiz-kein-ordner = Es gibt keinen Ordner für die Einstellungen.
err-wiz-keine-sitzung = Der Assistent ist nicht geöffnet.
wiz-abbrechen = Abbrechen
wiz-aenderungen-text = Das wird geändert. Haken weg = nicht übernehmen. Vor dem Schreiben wird eine Sicherung der Einstellungen angelegt.
wiz-beispiele = Beispiele
wiz-beispiele-fehlen = In dieser Installation liegen keine Beispiele.
wiz-beispiele-kopieren = Beispielprojekte der gewählten Systeme kopieren
wiz-beispiele-kopiert = { $n ->
    [one] 1 Beispiel kopiert.
   *[other] { $n } Beispiele kopiert.
 }
wiz-beispiele-ziel = Ziel: { $p }
wiz-einrichtung = Einrichtung
wiz-einrichtung-text = Der Assistent richtet Zielsysteme, Emulatoren, ROMs und Hardware ein. Er installiert nichts und lädt nichts herunter.
wiz-emulatoren-text = Emulatoren werden gesucht; trag den Pfad von Hand ein, wenn einer fehlt.
wiz-fertig-spaeter = Alles lässt sich jederzeit unter Einstellungen oder über Hilfe ▸ Assistent ändern.
wiz-fertig-text = Die Einrichtung ist fertig.
wiz-hardware-text = Echte Maschinen (Ultimate, MEGA65) sind freiwillig. Verbindungen lassen sich hier testen.
wiz-hinweise = Hinweise
wiz-keine-installation = Der Assistent installiert nichts und lädt nichts herunter. Du kannst jederzeit abbrechen; geschrieben wird erst am Ende.
wiz-nichts-zu-aendern = Es gibt nichts zu ändern. Alles steht schon so.
wiz-rueckgaengig = Rückgängig
wiz-schliessen = Schließen
wiz-schnell = Schnelleinrichtung (7 Schritte)
wiz-schritte = Schritte des Assistenten
wiz-sicherung = Sicherung der alten Einstellungen: { $p }
wiz-spaeter = Später fortsetzen
wiz-systeme-text = Für welche Systeme willst du programmieren? Abgewählte Systeme verschwinden aus der Oberfläche, ihre Einträge bleiben erhalten.
wiz-teil-design = Darstellung und Editor …
wiz-teil-emulatoren = Emulatoren …
wiz-teil-hardware = Hardware …
wiz-teil-roms = ROMs …
wiz-titel = Einrichtung
wiz-uebernehmen = Übernehmen
wiz-uebernommen = Übernommen.
wiz-unvollstaendig = Die Einrichtung ist noch nicht abgeschlossen.
wiz-voll = Alles selbst einstellen (12 Schritte)
wiz-weiter = Weiter
wiz-willkommen-text = Willkommen bei VintageCoder. Die Schnelleinrichtung fragt nur das Nötigste; wer alles selbst einstellen will, nimmt den langen Weg.
wiz-zurueck = Zurück
view-title-hilfe = Hilfe
hilfe-bilder-einmal = Nur dieses Mal
hilfe-bilder-frage = Handbuchbilder laden
hilfe-bilder-immer = Immer laden
hilfe-bilder-nie = Nie laden
hilfe-bilder-text = Dieses Bild des Handbuchs liegt nicht im Paket. Soll es aus dem Netz geladen werden? Dabei wird nur das Bild angefragt, nichts von dir gesendet.
hilfe-kein-eintrag = Zu „{ $w }“ gibt es keinen Hilfeeintrag.
hilfe-nichts-gefunden = Nichts gefunden.
hilfe-suche = Hilfe durchsuchen: Themen, Befehle, Direktiven, Register …
hilfe-themen = Hilfethemen
hilfe-willkommen = Hilfe und Handbuch
hilfe-willkommen-text = Links ein Thema wählen oder suchen. F1 im Editor schlägt das Wort unter dem Cursor nach.
hilfe-zurueck = Zurück
startui-alle = Alle
startui-beispiel-sub = Lauffähige Spiele und Demos
startui-beispiele-sub = lauffähig auf echter Hardware und im Emulator
startui-frei-verwendbar = Mit VintageCoder erzeugte Dateien und die Syntax von VCASM dürfen frei verwendet werden.
startui-n-projekte = { $n ->
    [one] 1 Projekt
   *[other] { $n } Projekte
 }
startui-neues-sub = Aus Vorlage für ein Zielsystem
startui-oeffnen-sub = Ordner oder Projektdatei wählen
startui-system-filter = Beispiele nach System filtern
einst-assembler-optionen = Assembler-Optionen beim Build
ziele-args-titel = Startparameter
args-an = an
args-aus = aus
args-auf-standard = Auf Standard zurücksetzen
args-beispiel = Beispiel: { $x }
args-bereich = Bereich: { $a } bis { $b }
args-braucht = Braucht: { $x }
args-katalog = Katalog: { $l }. Nicht gesetzte Parameter bleiben beim Programm auf ihrem Standard.
args-kein-katalog = Für diese Sorte gibt es keinen Parameterkatalog; das freie Feld genügt.
args-migrierbar = { $n } Parameter im freien Feld kennt der Katalog.
args-n-gesetzt = { $n } gesetzt
args-nicht-geprueft = Achtung: dieser Katalog ist nicht gegen das Programm geprüft.
args-nicht-zusammen = Nicht zusammen mit: { $x }
args-standard = Standard
args-standard-des-programms = Standard des Programms: { $d }
args-uebernehmen = In die Auswahl übernehmen
args-variable-einfuegen = Variable einfügen:
args-vorschau = Vorschau (Beispielprojekt „demo“):
args-weitere = Weitere Parameter
args-zuruecksetzen-eins = Zurücksetzen
einst-startbild = Startbild
einst-startbild-an = Startbild beim Programmstart zeigen
einst-tasten = Tasten
einst-einzeltasten = Einzeltasten der Editoren
einst-einzeltasten-hinweis = Buchstaben und Ziffern wählen Werkzeuge und tragen Noten ein. Aus: nur Kürzel mit Cmd/Strg oder Alt wirken.
einst-tasten-klaviatur = Computertasten auf der Klaviatur anzeigen
einst-tastenlayout-hinweis = Die Tasten gelten nach ihrer Lage auf der Tastatur, daher ist keine Wahl des Tastaturlayouts nötig.
splash-text = Assembler-Entwicklung für 8-Bit-Computer
startui-willkommen = Willkommen bei VintageCoder
startui-willkommen-text = Die Einrichtung sucht Emulatoren, wählt deine Zielsysteme und legt Beispiele an (der Assembler ist schon dabei). Sie dauert wenige Minuten und lässt sich jederzeit wiederholen.
startui-willkommen-einrichten = Einrichtung starten
startui-willkommen-spaeter = Später
startui-willkommen-nie = Nicht mehr fragen
startui-willkommen-nie-hinweis = „Später“ (oder Esc) schließt das Fenster nur bis zum nächsten Start. Es erscheint nicht mehr, sobald die Einrichtung einmal bis zur Übernahme durchgelaufen ist, oder mit „Nicht mehr fragen“; wieder einschalten unter Einstellungen ▸ Allgemein.
wiz-beim-start-fragen = Beim Start nach der Einrichtung fragen
wiz-beim-start-fragen-hinweis = Solange die Einrichtung nicht bis zur Übernahme durchgelaufen ist, erscheint bei jedem Start das Willkommensfenster. Ausschalten gilt dauerhaft (auch unter Einstellungen ▸ Allgemein).
einst-einrichtung-fragen-an = Beim Start nach der Einrichtung fragen
einst-einrichtung-fragen-hinweis = Das Willkommensfenster erscheint bei jedem Start, bis die Einrichtung einmal bis zur Übernahme durchgelaufen ist. Ausgeschaltet bleibt es weg; Einschalten fragt wieder bei jedem Start, bis die Einrichtung durchgelaufen ist.
kopierdlg-system = Zielsystem der Kopie
kopierdlg-system-wie-original = Wie das Original
kopierdlg-system-hinweis = Kopie für ein anderes System angelegt. Der Code wurde nicht umgesetzt: bitte Quellen selbst anpassen.
kopierdlg-system-hinweis-lang = Das gewählte System wird Normalziel der Kopie. Der Code wird nicht umgesetzt; die Quellen bleiben unverändert. Zielsystemabhängig sind zum Beispiel Zeropage- und Speicheradressen, Sprite- und Zeichensatzformate und die Palette.
include-oeffnen = Eingebundene Datei öffnen
include-im-baum-zeigen = Im Projektbaum zeigen
include-nicht-gefunden = Datei nicht gefunden: {$path}
include-altpfad = Der Altpfad {$path} (build/export) existiert nicht mehr: bitte die Mediendatei selbst einbinden (W214).
roms-import = ROMs übernehmen
roms-datei-waehlen = ROM-Datei oder Zip wählen …
roms-fremde-suchen = ROMs anderer Programme suchen
roms-liste-kopieren = Fundliste kopieren
roms-import-hinweis = Es wird nichts ohne Bestätigung kopiert. Dateien lassen sich auch auf das Fenster ziehen. ROMs werden nie mitgeliefert und nie heruntergeladen.
roms-import-nichts = In der Auswahl wurde nichts Erkennbares gefunden.
roms-import-nichts-fremd = In den bekannten Orten anderer Programme wurden keine erkannten ROMs gefunden.
roms-import-haken = {$name} übernehmen
roms-import-kopieren = wird kopiert
roms-import-da = schon vorhanden
roms-import-ausfuehren = {$n} übernehmen
roms-import-fertig = {$n} ROM(s) in den ROM-Ordner kopiert.
roms-fest-gespeichert = Auswahl in roms.json gespeichert.
roms-liste-kopiert = Fundliste in die Zwischenablage kopiert.
roms-fest-label = Festgelegte Datei für {$rolle}
roms-fest-auto = Automatisch
ziele-installiert = Installiert: {$pfad}
ziele-laedt-und-installiert = Lädt und installiert …
ziele-laedt-frage = {$name} {$version} ({$mb} MB) wird von {$host} geladen, geprüft und nach {$nach} entpackt. Es wird erst nach „Jetzt laden“ etwas geladen.
ziele-jetzt-laden = Jetzt laden
ziele-portabel-installieren = Portabel installieren ({$version}) …
err-emu-install-fehler = Die Installation ist fehlgeschlagen: {$detail}
err-roms-fehler = Die ROM-Auswahl konnte nicht gespeichert werden: {$detail}
wiz-erstes-text = Ein Projekt ist der schnellste Weg, VintageCoder auszuprobieren.
wiz-erstes-neu = Neues Projekt anlegen …
wiz-erstes-beispiel = Beispiel öffnen: {$name}
startui-neues-erkannt = Neues erkannt
startui-neues-text = Seit der letzten Einrichtung wurde gefunden: {$liste}.
startui-neues-einrichten = Emulatoren einrichten
startui-neues-merken = Als bekannt merken
startui-neues-aus = Nicht mehr zeigen
projekt-art-asm = Assembler
projekt-art-basic = BASIC
projekt-gruppe-dialekt = Dialekt
projekt-quelle-entfernen = {$f} aus den Quellen entfernen
projekt-hinzufuegen = Hinzufügen
projekt-illegale = Illegale Opcodes
projekt-illegale-auto = wie vorgegeben
projekt-illegale-deny = Fehler
projekt-illegale-warn = Warnung
projekt-illegale-allow = Erlaubt
projekt-startziel-emulator = Emulator
projekt-abbild-format = Format
projekt-abbild-name = Diskettenname
projekt-abbild-weg = Diskette entfernen
projekt-abbild-aus = Es wird kein Diskettenabbild erzeugt.
projekt-abbild-neu = {$f}-Abbild erzeugen
dbgui-chips = Chips
dbgui-chips-keine = Für dieses Zielsystem gibt es keine Chipbeschreibung.
dbgui-test-startet = Test „{$name}“ wird im Debugger vorbereitet.
tests-debuggen = Diesen Test debuggen
dbgui-test-sitzung = Test-Sitzung
status-debug-pc = Debug: angehalten bei ${$pc}
machine-debug = Debug-Sitzung
machine-flags = Flags
md-keine-markdown-datei = Das ist keine Markdown-Datei.
md-hier-nichts = Hier gibt es dafür nichts zu tun.
md-link-geoeffnet = Adresse im Browser geöffnet: {$url}
md-bild-fehlt = Bild nicht gefunden oder zu groß
md-bild = Bild
md-aufgabe = Aufgabe abhaken
md-vorschau-label = Markdown-Vorschau
md-leer = Die Datei ist leer.
md-mehr = {$n} weitere Blöcke anzeigen
md-vorschau = Vorschau
md-quelltext = Quelltext
md-leiste = Markdown
md-ansicht = Ansicht
bau-abgestuerzt = Der Build ist intern abgestürzt ({ $was }). Das Programm läuft weiter; bitte den Build noch einmal starten.
# Kontext: Fehlercode extern-ausfuehrbar (Datei würde beim Öffnen ein Programm ausführen; die Oberfläche fragt nach)
err-extern-ausfuehrbar = { $rel } ist ein ausführbares Programm. Öffnen würde es starten.
rf-papierkorb-titel = Papierkorb nicht verfügbar
rf-papierkorb-text = „{$name}“ konnte nicht in den Papierkorb gelegt werden und wurde nicht gelöscht. Endgültig löschen? Das lässt sich nicht rückgängig machen.
rf-endgueltig-loeschen = Endgültig löschen
rf-programm-titel = Diese Datei ist ein Programm
rf-programm-text = „{$name}“ ist ein Programm. Trotzdem öffnen? Es würde gestartet.
rf-trotzdem-oeffnen = Trotzdem öffnen
err-fileops-papierkorb-fehlgeschlagen = „{$rel}“ konnte nicht in den Papierkorb gelegt werden. Die Datei wurde nicht gelöscht.
# Kontext: Fehlercode fileops-papierkorb-fehlgeschlagen (Datei bleibt; die Oberfläche fragt nach endgültigem Löschen)
np-sprache-vorlage = Sprache und Vorlage
neuprojekt-name = Name
neuprojekt-ort = Ort
neuprojekt-weitere-einstellungen = Weitere Einstellungen
neuprojekt-vorgaben = Vorgaben: { $v }
neuprojekt-vorgabe-emulator = Emulator aus den Einstellungen
neuprojekt-vorgabe-keine-diskette = keine Diskette
neuprojekt-vorgabe-ohne = ohne README und Git
neuprojekt-vorgabe-mit-readme-git = mit README und Git
neuprojekt-vorgabe-mit-readme = mit README, ohne Git
neuprojekt-vorgabe-mit-git = ohne README, mit Git
neuprojekt-emulator-feld = Emulator
neuprojekt-emulator-global = aus den Einstellungen ({ $e })
neuprojekt-dateien = Dateien
projekt-kein-programmtyp = { $f } ist kein Programm (erwartet: .asm, .s, .bas, .tur, .sbas, .lst)
nav-projekt-einstellungen = Einstellungen
nav-projekt-ausgabe = Ausgabe
nav-projekt-export = Export
view-title-projekt-einstellungen = Projekt: Einstellungen
view-title-projekt-ausgabe = Projekt: Ausgabe
view-title-projekt-export = Projekt: Export
projekt-karte-projekt = Projekt
projekt-karte-system = System und Start
projekt-zielsystem = Zielsystem
projekt-weitere-ziele = (und { $n } weitere, siehe „Erweitert“)
projekt-videonorm = Videonorm
projekt-speicher = Speicher
projekt-speicher-von = Speicher von { $s }
projekt-speicher-hinweis-16k = C16 und C116: kein Benutzerport
projekt-speicher-unbekannt = Unbekannte Speichergröße: { $v }
projekt-emulator = Emulator
projekt-aus-einstellungen = aus den Einstellungen
projekt-aus-einstellungen-klammer = aus den Einstellungen ({ $e })
projekt-aus-einstellungen-wert = { $e } (aus den Einstellungen)
projekt-emulator-aus-projekt = { $e } (für dieses Projekt)
projekt-startziel-f5 = Startziel (F5)
projekt-weitere-programme = Weitere Programme
projekt-weitere-programme-text = Der Build erzeugt sie mit, wenn das Projekt eine Diskette hat. Jede Datei ist ein eigenes Programm; Teile eines Programms bindest du mit #include ein.
projekt-keine-weiteren-programme = Keine. Der Build erzeugt nur das Start-Programm.
projekt-spalte-nr = Nr.
projekt-spalte-datei = Datei
projekt-spalte-art = Art
projekt-spalte-groesse = Größe
projekt-spalte-zeit = Zeit
projekt-programm-hinzu = + Programm hinzufügen …
projekt-programm-keine-datei = Wähle zuerst eine Datei im Projektbaum.
projekt-programm-ist-start = „{ $f }“ ist schon das Start-Programm.
projekt-programm-schon-da = „{ $f }“ ist schon ein Programm des Projekts.
projekt-programm-aufgenommen = „{ $f }“ ist jetzt ein Programm des Projekts.
projekt-programm-aufgenommen-start = „{ $f }“ ist jetzt ein Programm des Projekts und das Start-Programm.
projekt-start-gesetzt = „{ $f }“ ist jetzt das Start-Programm.
projekt-startdatei-fehlt-hinweis = Eine Datei fehlt hier? Nimm sie im Projektbaum per Rechtsklick ▸ „Als Programm aufnehmen“ auf.
projekt-datei-aus-projekt = Datei aus dem Projekt
projekt-abbrechen = Abbrechen
projekt-erweitert = Erweitert
projekt-erweitert-inhalt = illegale Opcodes · Sitzung wiederherstellen · Projektbild
projekt-ziele-dieses-projekts = Zielsysteme dieses Projekts
projekt-ziele-hinweis = Weitere Ziele lassen sich nicht hinzufügen. Das letzte Ziel bleibt.
projekt-sitzung-wiederherstellen = Sitzung wiederherstellen (offene Reiter)
projekt-projektbild = Projektbild beim Build erzeugen

# Kontext: Projekt ▸ Einstellungen ▸ Erweitert, Hinweis unter dem Schalter
projekt-projektbild-hinweis = Nach dem Build läuft das Programm kurz unsichtbar in VICE; sein Bild wird als projektbild.png gespeichert und auf der Startseite gezeigt. Eine eigene projektbild.png bleibt unberührt. Aus: Es wird keines erzeugt und keines angezeigt.

# Kontext: Projekt ▸ Einstellungen ▸ Erweitert, System ohne Bildschirmfoto
projekt-projektbild-nicht-moeglich = Für dieses Zielsystem entsteht kein Bild beim Build (nur C64, C128, C16, Plus/4 und VC-20 mit VICE). Eine eigene projektbild.png wird auf der Startseite gezeigt, solange der Schalter an ist.
projekt-ort = Ort
projekt-heute = heute, { $z }
zeit-uhr = { $z } Uhr
zeit-datum-uhr = { $d } { $z } Uhr
projekt-bau-erfolgreich = Letzter Build erfolgreich
projekt-bau-fehlgeschlagen = Letzter Build fehlgeschlagen (Fehler: { $n })
projekt-zuletzt-gebaut = Zeitpunkt
projekt-hinweise = Hinweise
projekt-hinweis-fehlt = Datei fehlt: { $f }
projekt-zur-ausgabe = Zur Ausgabe ›
projekt-zu-einstellungen = Zu den Einstellungen ›
projekt-erzeugte-dateien = Erzeugte Dateien
projekt-art-programm = Programm
projekt-art-listing = Listing
projekt-art-symbole = Symbole
projekt-art-labels = Labels
projekt-art-variablen = Variablen
projekt-art-belegung = Speicherbelegung
projekt-art-quelltext = Quelltext
projekt-oeffnen = Öffnen
projekt-ausgabe-oeffnen = { $datei } nur lesend öffnen
projekt-ausgabe-zeigen = { $datei } im Ordner zeigen
projekt-art-abbild = Diskettenabbild
projekt-im-ordner-zeigen = Im Ordner zeigen
projekt-diskette = Disketten
projekt-abbilddatei = Abbilddatei
projekt-diskette-start = Startdiskette
projekt-diskette-hinzu = + Diskette
projekt-als-startdiskette = Als Startdiskette
projekt-belegung = Belegung (letzter Build)
projekt-belegt-bloecke = { $n } von { $m } Blöcken
projekt-belegt-sektoren = { $n } von { $m } Sektoren
projekt-spalte-bloecke = Blöcke
projekt-spalte-sektoren = Sektoren
projekt-schon-auf = schon auf { $name }
projekt-disk-hat-problem = Diese Diskette hat ein Problem
projekt-disk-nicht-geschrieben = So wird beim Build kein Abbild geschrieben; die vorhandenen bleiben erhalten.
projekt-name-hinweis-ordner = Der Name ist auch der Name von Ordner und Projektdatei.
projekt-name-regel = Name: Buchstaben (auch ä, ö, ü, ß), Ziffern, „-“ und „_“, ohne Leerzeichen, höchstens 48 Zeichen.
projekt-ordner-nicht-umbenennbar = Dieser Projektordner lässt sich nicht umbenennen.
projekt-ordner-vorhanden = „{ $name }“ gibt es an diesem Ort schon. Ein vorhandener Ordner wird nie überschrieben.
projekt-datei-vorhanden = { $name } gibt es im Projekt schon und wird nicht überschrieben.
projekt-umbenennen-titel = Projekt in „{ $name }“ umbenennen?
projekt-umbenennen-text = Ordner und Projektdatei werden mit umbenannt.
projekt-umbenennen-ordner = Ordner
projekt-umbenennen-datei = Projektdatei
projekt-umbenennen-nie = Ein vorhandener Ordner wird nie überschrieben.
projekt-umbenennen-knopf = Umbenennen
projekt-umbenennen-beschaeftigt = Während eines Builds oder einer Debug-Sitzung lässt sich das Projekt nicht umbenennen.
projekt-umbenannt = Projekt in „{ $name }“ umbenannt.
toast-flaeche-nicht-hier = Diesen Befehl gibt es im Sprite-, Zeichensatz- und Map-Editor.
toast-onion-nicht-hier = Onion Skin gibt es im Sprite-Editor ab dem zweiten Bild.
projekt-diskliste-leer = Die Diskette braucht mindestens einen Eintrag. Ohne Diskette: „Diskette entfernen“.
projekt-spalte-eintrag = Eintrag
projekt-spalte-quelle = Quelle
projekt-spalte-diskname = Name auf der Diskette
projekt-spalte-typ = Typ
projekt-spalte-adresse = Ladeadresse
projekt-eintrag-daten = Editor-Daten
projekt-disk-adresse-von = Ladeadresse von { $f }
projekt-disk-unveraendert = unverändert
projekt-spalte-reihenfolge = Reihenfolge
projekt-eintrag-programm = Programm aus dem Build
projekt-eintrag-datei = Projektdatei
projekt-plus-programm = + Programm aus dem Build
projekt-plus-datei = + Projektdatei …
projekt-disk-ziehen = Ziehen, um die Reihenfolge zu ändern
projekt-disk-reihenfolge-hinweis = Wird beim Build in dieser Reihenfolge geschrieben.
projekt-disk-name-von = Name auf der Diskette für { $f }
projekt-disk-typ-von = Typ von { $f }
projekt-disk-eintrag-entfernen = { $f } von der Diskette nehmen
projekt-hinweis-fehlt-diskette = Datei fehlt: { $f } (Eintrag der Diskette)
projekt-disk-beim-start = Beim Start einlegen
projekt-disk-nicht-einlegen = nicht
projekt-disk-laufwerk = Laufwerk { $n }
projekt-disk-laufwerk-hinweis = Gilt für den Start in VICE (Startdiskette in Laufwerk 8). Xemu und ein echter MEGA65 (Ethernet) legen nur Laufwerk 9 ein, andere echte Geräte keine weiteren Disketten.
projekt-disk-laufwerk-hinweis-atari = Die Startdiskette liegt dann in D1:. Gilt für den Start in atari800 (Laufwerke ohne Lücke); Altirra und echte Geräte legen weitere Disketten nicht ein.
dbgui-status-angehalten = Angehalten
dbgui-nicht-verfuegbar = Nicht verfügbar: Dieses Gerät liefert das nicht.
dbgui-nur-speicher = Dieses Gerät kann Speicher lesen, anhalten und fortsetzen. Register, Einzelschritt und Haltepunkte bietet seine Schnittstelle nicht.
dbgui-mem-neu = Aktualisieren
dbgui-mem-live = Gelesen wird auch bei laufendem Programm, aber nur auf „Aktualisieren“ und nach Eingaben. Das Lesen von $D01E, $D01F, $DC0D und $DD0D löscht dort anstehende Meldungen; die Chip-Fenster lassen diese Register aus.
ziele-fujisan-zweck = Nur Debugger (.xex-Programme); startet keine Programme über F5.
ziele-fujisan-debugger = Debugger für Atari
ziele-fujisan-auto = Automatisch (Fujisan, wenn gefunden)

# Kontext: Projekt ▸ Einstellungen ▸ Karte „Editoren“ (je Projekt abschaltbar), Namen auch in Meldungen
release-editor-tiles = Tile- und Map-Editor
release-editor-screen = Bildschirm-Editor
release-editor-palette = Palette-Editor
release-editor-tracker = Tracker
release-editor-hex = Hex-Editor
release-editor-memmap = Speicher
projekt-karte-editoren = Editoren
projekt-editoren-hinweis = Abgewählte Editoren sind in diesem Projekt ausgeblendet: in der Navigation, in der Befehlspalette, bei den Tastenkürzeln und in der Hilfe. Die Wahl steht in der Projektdatei; die Dateien selbst bleiben unverändert.
projekt-editoren-immer = Code, Projekt, Debug, Einstellungen und Hilfe bleiben immer sichtbar.
# Kontext: Meldung beim Öffnen einer Datei, deren Editor das Projekt abgeschaltet hat
projekt-ohne-editor = „{ $name }“ öffnet als Text: Der { $editor } ist in diesem Projekt abgeschaltet (Projekt ▸ Einstellungen ▸ Editoren).
# Kontext: Meldung, wenn ein Befehl eines abgeschalteten Editors aufgerufen wird
projekt-editor-aus-befehl = Der { $editor } ist in diesem Projekt abgeschaltet (Projekt ▸ Einstellungen ▸ Editoren).
projekt-editor-ungespeichert = Im { $editor } sind noch Änderungen ungespeichert. Speichere zuerst, dann lässt er sich abschalten.

# Speichern über eine außerhalb geänderte Datei (Rückfrage)
extern-titel = Datei wurde außerhalb geändert
extern-text = „{ $name }“ wurde seit dem letzten Laden oder Speichern an anderer Stelle geändert. „Meine Fassung speichern“ überschreibt diese Änderungen, „Fremde Fassung laden“ verwirft deine. Beides lässt sich nicht zurückholen.
extern-meine = Meine Fassung speichern
extern-fremde = Fremde Fassung laden
paketui-erst-speichern = Paket: erst alle geänderten Dateien speichern.
err-datei-extern-geaendert = „{ $name }“ wurde außerhalb geändert. Speichere zuerst im Editor; dort wählst du, welche Fassung gilt.

# Gemeinsamer Rahmen der Arbeitsansichten und Bausteine (DESIGN.md §4, §11)
rahmen-neu = Neu …
rahmen-oeffnen = Öffnen …
rahmen-mehr = Weitere Aktionen
rahmen-dateiaktionen = Datei
rahmen-werkzeuge = Werkzeugleiste
rahmen-seitenspalte = Seitenspalte
rahmen-ungespeichert = ungespeichert
rahmen-art-werkzeug = Werkzeug
rahmen-art-dokument = Dokument
rahmen-art-info = Info
zahlenfeld-mehr = Erhöhen
zahlenfeld-weniger = Verringern
zahlenfeld-erwartet = Gib eine Zahl von { $min } bis { $max } ein.
sprite-liste-titel = Bilder und Animationen
sprite-bild-aktionen = Bild bearbeiten
sprite-gruppe-umformen = Umformen
sprite-gruppe-ansicht = Ansicht
sprite-onion-grund = erst ab dem zweiten Bild
sprite-kasten-zeichenfarbe = Zeichenfarbe
sprite-kasten-vorschau = Vorschau und Speicher
sprite-info-je-bild = je Bild
sprite-info-gesamt = gesamt ({ $n ->
    [one] { $n } Bild
   *[other] { $n } Bilder
})
sprite-info-byte = { $n } Byte
gallery-bausteine-label = Bausteine des Rahmens
gallery-ankreuz-a = Mehrfachauswahl A
gallery-ankreuz-b = Mehrfachauswahl B
gallery-ankreuz-hinweis = Wirkt erst bei der Übernahme.
gallery-liste-label = Mehrzeilenliste
gallery-liste-lang = Ein sehr langer Eintrag, der in einer schmalen Spalte umbricht und nie abgeschnitten wird
gallery-button-danger = Löschen
tracker-marke = Song
tracker-marke-play = PLAY
tracker-muster = Muster
tracker-gruppe-wiedergabe = Wiedergabe
tracker-gruppe-umformen = Umformen
tracker-kasten-eingabe = Eingabe
tracker-kasten-info = Überblick
disk-marke = Diskette
disk-liste-titel = Disketten des Projekts
disk-liste-keine = Das Projekt enthält noch keine Diskette.
disk-flaeche-label = Verzeichnis und Belegungskarte
disk-format = Format
disk-groesse = Größe
hexui-marke = Hex
hexui-suche-titel = Suche
hexui-name = Name
hexui-groesse = Größe
spk-marke = Speicher
spk-bedienung = Bedienung

# Debugger im Rahmen (0.5.0, Etappe 2)
dbgui-marke = Debug
dbgui-keine-sitzung = Keine Debug-Sitzung
dbgui-grund-ohne-register = Dieses Gerät liefert keine CPU-Register.
dbgui-zeile = Zeile
dbgui-lauf = Lauf
dbgui-schritte = Schritte
dbgui-ansicht = Ansicht
dbgui-ansicht-code = Code
dbgui-ansicht-codedis = Code + Disassembly
dbgui-ziel = Ziel
dbgui-ende-knopf = Debuggen beenden
dbgui-kurz-weiter = Weiter
dbgui-kurz-pause = Anhalten
dbgui-kurz-ende = Beenden
dbgui-kurz-ueber = Über
dbgui-kurz-hinein = Hinein
dbgui-kurz-raus = Hinaus
dbgui-kurz-rueck = Rückblick
dbgui-punkt-neu = Haltepunkt anlegen
dbgui-beob-neu = Beobachtung anlegen
dbgui-zum-quelltext = Zum Quelltext
dbgui-speicher-titel = Speicher
dbgui-cpu = CPU
dbgui-ohne-quelle = Für diese Stelle gibt es keinen Quelltext (zum Beispiel im ROM). Die Disassembly zeigt sie.
dbgui-im-editor = Im Editor öffnen
dbgui-quelle = Quelltext { $datei }
dbgui-quelle-fehlt = Die Datei { $datei } lässt sich nicht lesen.
dbgui-haltepunkt-zeile = Haltepunkt in Zeile { $n }
dbgui-zeile-waehlen = Quelltextzeile { $n } wählen

# Debugger: Aufrufkette, Namen, Werte (Etappe 2, M2)
dbgui-kette = Aufrufkette
dbgui-kette-hinweis = Klick auf eine Ebene zeigt dort den Quelltext.
dbgui-ebene-von = Ebene { $n } von { $m }
dbgui-zurueck-pc = Zurück zum PC
dbgui-ret-hier = kommt hierher zurück
dbgui-namen = Namen
dbgui-namen-label = Namen statt Zahlen
dbgui-stack-tab = Stack
dbgui-stack-bytes = Bytes
dbgui-stack-bedeutung = Bedeutung
dbgui-stack-jsr = JSR geprüft
dbgui-stack-system = Systemstart
dbgui-stack-unklar = unklar
dbgui-stack-hinweis = Die Kette wird aus den Rücksprungadressen erraten: vor dem Ziel muss ein JSR stehen. Selbst abgelegte Werte (PHA) und Sprungtabellen mit RTS erscheinen als „unklar“ und nicht als Aufruf.
dbgui-springt = springt
dbgui-springt-nicht = springt nicht
dbgui-bild-mehr = Mehr
dbgui-unten-zu = Ablage zuklappen
dbgui-unten-auf = Ablage aufklappen

# Debugger: Speicher folgt, Sperren (Etappe 2, M3)
dbgui-folgen = Folgen
dbgui-folgen-liest = nächster Zugriff: liest ${ $a } { $name }
dbgui-folgen-schreibt = nächster Zugriff: schreibt ${ $a } { $name }
dbgui-folgen-gesperrt = „Folgen“ ist gesperrt: Zugriffe lassen sich nur aus den Registern berechnen.
dbgui-kette-nicht-titel = Aufrufkette – nicht verfügbar
dbgui-kette-nicht = Dieses Gerät liefert keinen Stackpointer.
dbgui-punkte-nicht-titel = Haltepunkte – nicht verfügbar
dbgui-punkte-nicht = Dieses Gerät kennt keine Haltepunkte. Starte dafür mit VICE.
dbgui-ohne-register-titel = Keine laufende Zeile, keine Werte
dbgui-ohne-register = Der Quelltext bleibt zum Nachschlagen. Ohne CPU-Register weiß VintageCoder nicht, wo das Programm steht.
dbgui-status-live = läuft · Speicher wird auf Knopfdruck gelesen

# Debugger: VICE vor 3.10, Zugriffe (Etappe 2, M4)
dbgui-vice-einrichten = Emulatoren einrichten
dbgui-zugriffe = Zugriffe
# Kontext: Fehlercode projekt-schreibgeschuetzt (#59)
err-projekt-schreibgeschuetzt = Dieses Projekt liegt in einem schreibgeschützten Ordner ({ $path }). Build und Speichern sind dort nicht möglich. Lege eine Kopie an und arbeite in der Kopie.

# Kontext: Hinweis beim ersten Build oder Ändern in einem schreibgeschützten Projekt (#59)
schreibschutz-titel = Schreibgeschütztes Projekt
schreibschutz-text = Dieses Projekt liegt in einem schreibgeschützten Bereich ({ $path }). Änderungen und Build sind dort nicht möglich. Lege eine Kopie an und arbeite in der Kopie.
schreibschutz-kopie = Kopie anlegen …
schreibschutz-ansehen = Nur ansehen

# Debugger E2 „Bild“: Ansicht, Strahl, „Was liegt dort?“ (Konzept-Debugger-Aufwertung, Ideen 5 und 6)
dbgui-ansicht-bild = Bild
dbgui-bild-kein-geraet = Kein Bild von diesem Gerät
dbgui-bild-kein-geraet-text = Dieses Gerät liefert kein Bild. Der Quelltext bleibt deine Hauptansicht; Register, Speicher und Haltepunkte gehen wie gewohnt.
dbgui-bild-vom-halt = Das Programm läuft: Das Bild ist das vom letzten Halt.
dbgui-bild-vergroessern = Vergrößern
dbgui-bild-verkleinern = Verkleinern
dbgui-bild-gross-label = Bild des Emulators. Pfeiltasten wählen einen Bildpunkt, Eingabe hält ihn fest, Esc geht zurück.
dbgui-strahl-anzeigen = Strahl anzeigen
dbgui-strahl-zeile = Strahl: Zeile { $zeile } · Zyklus { $zyklus }
dbgui-strahl-laeuft = Der Strahl wird beim Halt gelesen.
dbgui-strahl-nicht = Der Strahl wird nur für VICE 3.10 mit PAL eingezeichnet.
dbgui-strahl-keiner = Beim letzten Halt wurde kein Strahl gelesen.
dbgui-strahl-titel = Strahl
dbgui-strahl-zeile-lbl = Zeile
dbgui-strahl-zyklus-lbl = Zyklus
dbgui-von = von
dbgui-strahl-seit = seit Bildanfang
dbgui-takte = Takte
dbgui-strahl-bereich = Bereich
dbgui-bereich-oben = Oberer Rand
dbgui-bereich-unten = Unterer Rand
dbgui-bereich-text = Textzeile { $z }
dbgui-strahl-alt = Unter der Linie steht noch das vorige Bild (abgedunkelt). Die Zeile des Strahls selbst ist noch nicht gezeichnet.
dbgui-unter-zeiger = Unter dem Zeiger
dbgui-gewaehlt = Gewählter Punkt
dbgui-was-nicht = „Was liegt dort?“ gibt es nur für den C64 mit VICE 3.10 (PAL) und nur, wenn das Programm angehalten ist.
dbgui-was-hinweis = Zeige oder klicke auf einen Punkt im Bild, oder wähle ihn mit den Pfeiltasten.
dbgui-pixel = Bildpunkt
dbgui-zelle = Zelle
dbgui-zelle-wert = Spalte { $spalte }, Zeile { $zeile }
dbgui-zeichen = Zeichencode
dbgui-farbbyte = Farbbyte
dbgui-farb-ram = Farb-RAM
dbgui-bitmap-bei = Bitmap bei
dbgui-zeichenform = Zeichenform bei
dbgui-zeichen-rom = Zeichen-ROM
dbgui-bereich = Bereich
dbgui-rand = Rahmen
dbgui-modus = Betriebsart
dbgui-modus-text = Text
dbgui-modus-mehrfarbtext = Mehrfarbtext
dbgui-modus-ecm = Text mit erweitertem Hintergrund (ECM)
dbgui-modus-bitmap = Bitmap
dbgui-modus-mehrfarbbitmap = Mehrfarben-Bitmap
dbgui-modus-ungueltig = ungültige Kombination (schwarz)
dbgui-sprites-hier = Sprites hier
dbgui-zeiger = Zeiger
dbgui-keine = keine
dbgui-und = und
dbgui-bild-halte-aenderung = Halte an, wenn das jemand ändert
dbgui-bild-im-speicher = Im Speicher zeigen
dbgui-bild-beobachtet = Beobachtet Schreibzugriffe auf { $a }.
dbgui-bild-beobachten-fehlt = Die Beobachtung ließ sich nicht setzen. Prüfe die Liste der Haltepunkte.
dbgui-was-grenze = Gedeutet wird der Zustand von jetzt (VIC-Bank, $D011, $D016, $D018, Sprite-Register). Wechselt dein Programm das mitten im Bild (Raster-Splits, Sprite-Multiplexer), kann die Zuordnung abweichen.
dbgui-fuss-bild = Zeiger: Zeile { $zeile } · Zyklus { $zyklus }
dbgui-c64-farben = Schwarz|Weiß|Rot|Cyan|Violett|Grün|Blau|Gelb|Orange|Braun|Hellrot|Dunkelgrau|Mittelgrau|Hellgrün|Hellblau|Hellgrau

# Kontext: Projekt ▸ Projektstruktur (dev#79): wer bindet wen ein
nav-projekt-struktur = Projektstruktur
view-title-projekt-struktur = Projekt: Projektstruktur
tree-in-struktur-zeigen = In Projektstruktur zeigen
struktur-laedt = Die Projektstruktur wird gelesen …
struktur-leer-titel = Noch keine Programme im Projekt
struktur-leer-text = Nimm im Projektbaum per Rechtsklick eine Quelldatei als Programm auf („Als Programm aufnehmen“). Dann siehst du hier, welche Dateien sie einbindet.
struktur-leer-knopf = Projekt-Einstellungen …
struktur-leiste = Projektstruktur
struktur-ansicht = Ansicht
struktur-ansicht-liste = Liste
struktur-ansicht-graph = Graph
struktur-nicht-aktive = Nicht aktive zeigen
struktur-alles-auf = Alles aufklappen
struktur-alles-zu = Alles zuklappen
struktur-gross = Vergrößern
struktur-klein = Verkleinern
struktur-zahlen = { $p ->
    [one] 1 Programm
   *[other] { $p } Programme
 } · { $e } eingebunden · { $n } nicht aktiv
struktur-zahl-fehlend = { $n ->
    [one] 1 Datei fehlt
   *[other] { $n } Dateien fehlen
 }
struktur-zahl-zyklen = { $n ->
    [one] 1 Zyklus
   *[other] { $n } Zyklen
 }
struktur-label = Projektstruktur nach Einbindung
struktur-graph-label = Graph der Include-Beziehungen
struktur-graph-tasten = Pfeiltasten verschieben den Graphen, Plus und Minus zoomen, 0 passt ein. Tab springt zu den Dateien: dort wechseln die Pfeiltasten zwischen verbundenen Dateien, Eingabe öffnet die Datei, Esc geht zurück zum Graphen.
struktur-zoom = Zoom
struktur-zoom-plus = Hineinzoomen
struktur-zoom-minus = Herauszoomen
struktur-einpassen = Einpassen
struktur-marke-medium = MED
struktur-marke-missing = FEHLT
struktur-marke-zyklus = ZYKLUS
struktur-tip-medium = Medium (Sprite, Zeichensatz, Musik …): wird beim Einbinden in Quelltext umgewandelt, hat selbst keine Includes.
struktur-tip-missing = Datei nicht gefunden: Der Pfad im Quelltext führt ins Leere. Der Build meldet das als Fehler.
struktur-tip-zyklus = Zyklus: Die Datei bindet sich selbst oder eine Datei ein, die sie wieder einbindet. Weiter aufklappen geht nicht.
struktur-zustand-start = Start-Programm
struktur-zustand-prg = Programm
struktur-zustand-inc = Eingebunden
struktur-zustand-off = Nicht aktiv
struktur-zustand-medium = Medium
struktur-zustand-missing = Datei nicht gefunden
struktur-zeile = Zeile { $n }
struktur-keine-includes = In den Programmen steht keine Include-Anweisung.
struktur-detail-titel = Einzelheiten
struktur-detail-leer = Wähle eine Datei, dann siehst du, was sie einbindet und wer sie einbindet.
struktur-bindet-ein = Bindet ein
struktur-eingebunden-von = Eingebunden von
struktur-nichts = nichts
struktur-fehlt-meldung = Datei nicht gefunden: { $f }
struktur-fehlt-pruefen = Warum fehlt die Datei?
struktur-leg-pfeil = bindet ein
struktur-leg-zyklus = Zyklus
struktur-leg-fehlt = Datei fehlt
struktur-grenzen = Nur Include-Anweisungen im Quelltext mit Pfad in Anführungszeichen; nicht erfasst: .incbin, Systembibliotheken in spitzen Klammern, Pfade aus Makros und Bedingungen.
struktur-grenzen-knopf = Grenzen dieser Ansicht
# Debugger E3 „Zeit“: Rückblick und Takte (Konzept-Debugger-Aufwertung, Ideen 7 und 9; Versionssperre dev#83)
dbgui-rb-kopf = { $n ->
    [0] Rückblick: am Halt
    [one] Rückblick: 1 Befehl vor dem Halt
   *[other] Rückblick: { $n } Befehle vor dem Halt
 }
dbgui-rb-nur-lesen = Nur lesen: Register und Befehle von damals, Speicher und Bild von jetzt. Nichts wird zurückgespult.
dbgui-rb-zurueck = Zurück zum Jetzt
dbgui-rb-regler = Rückblick: Befehle vor dem Halt
dbgui-rb-jetzt = jetzt
dbgui-rb-liste = Verlauf
dbgui-rb-puffer = Geladen: { $n } Befehle. VICE merkt sich höchstens { $puffer }; ältere Befehle gibt es nicht.
dbgui-rb-puffer-vorgabe = Geladen: { $n } Befehle. Die Puffergröße von VICE ließ sich nicht lesen; angenommen sind { $puffer }.
dbgui-rb-nur-zeilen = Angezeigt werden die letzten { $max } Befehle, der Regler reicht weiter zurück.
dbgui-rb-spalte-schritt = Schritt
dbgui-rb-spalte-adresse = Adresse
dbgui-rb-spalte-befehl = Befehl
dbgui-rb-spalte-takt = Takt
dbgui-rb-leer = Der Verlauf ist noch leer. Er füllt sich, sobald das Programm Befehle ausgeführt hat.
dbgui-rb-laeuft = Das Programm läuft. Der Verlauf wird beim nächsten Halt gelesen.
dbgui-rb-laedt = Der Verlauf wird gelesen …
dbgui-rb-fehler = Der Verlauf ließ sich nicht lesen: { $text }
dbgui-rb-tabelle = Letzte Befehle, neueste oben. Pfeil hoch und runter wählen, Pos1 geht zum Halt, Esc zurück zum Jetzt.
dbgui-rb-cpu-damals = CPU damals
dbgui-rb-vor-befehl = vor dem Befehl { $befehl }
dbgui-rb-danach = Danach
dbgui-rb-danach-nichts = Der Befehl hat kein Register und kein Flag geändert.
dbgui-rb-bildschirm-jetzt = Bildschirm (jetzt)
dbgui-rb-fuss = Rückblick { $k } von { $n } · Pfeiltasten: ein Befehl · Esc: zurück zum Jetzt
dbgui-rb-quelle = Zeile des Befehls aus dem Rückblick
dbgui-rb-ohne-zeile = Dieser Befehl liegt außerhalb deines Programms (ROM, KERNAL oder Daten): keine Quellzeile.
dbgui-ansicht-takte = Takte
dbgui-tk-titel = Takte im Verlauf
dbgui-tk-statistik = { $n } Befehle · { $takte } Takte
dbgui-tk-zeilen-nur = ≈ { $zeilen } Rasterzeilen
dbgui-tk-an-der-zeile = Takte an der Zeile
dbgui-tk-leiste = Verteilung der Takte auf die Routinen
dbgui-tk-leiste-rest = alles übrige
dbgui-tk-routinen = Routinen
dbgui-tk-spalte-nr = Nr.
dbgui-tk-spalte-routine = Routine
dbgui-tk-spalte-aufrufe = Aufrufe
dbgui-tk-spalte-takte = Takte
dbgui-tk-spalte-zeilen = Zeilen
dbgui-tk-spalte-anteil = Anteil
dbgui-tk-system = System (außerhalb deines Programms)
dbgui-tk-hinweis = Die Takte eines Befehls zählen zu der Routine, in der er steht. Ein Interrupt erscheint deshalb als eigene Zeile. „Zeilen“ sind Rasterzeilen (PAL: 63 Takte). Gemessen wird am Taktzähler von VICE, gestohlene Takte der Grafik sind mit drin.
dbgui-tk-puffer = VICE merkt sich höchstens { $puffer } Befehle; geladen sind { $n }. Das reicht für ungefähr { $anteil } % eines PAL-Bildes.
dbgui-tk-luecken = { $n } Sprünge des Taktzählers wurden nicht mitgerechnet (zum Beispiel nach einem Reset).
dbgui-tk-leer = Noch keine Befehle im Verlauf. Lass das Programm laufen und halte es an.
dbgui-tk-laeuft = Das Programm läuft. Die Takte werden beim nächsten Halt gelesen.
dbgui-tk-laedt = Der Verlauf wird gelesen …
dbgui-tk-gesperrt-titel = Takte gehen mit dieser Version nicht
dbgui-tk-gesperrt-geraet-titel = Takte gehen mit diesem Gerät nicht
dbgui-tk-gesperrt-text = Die Takte und der Rückblick lesen den CPU-Verlauf von VICE. Alles andere im Debugger funktioniert wie gewohnt. Du kannst eine neuere Version einrichten oder die Laufzeit einzelner Routinen wie bisher in den Tests messen.
dbgui-tk-gesperrt-geraet-text = Die Takte und der Rückblick lesen den CPU-Verlauf von VICE. Dieses Gerät hat keinen. Alles andere im Debugger funktioniert, soweit das Gerät es kann.
dbgui-tk-kasten-titel = Takte
dbgui-tk-kasten-gesperrt = Takte – nicht verfügbar
dbgui-tk-seit-halt = Seit dem vorigen Halt
dbgui-tk-seit-halt-wert = { $takte } Takte
dbgui-tk-seit-halt-nochnicht = Erst nach dem zweiten Halt.
dbgui-tk-zaehler = Taktzähler
dbgui-tk-genau = Der letzte Befehl zählt mit seinen Tabellentakten; Sprünge und Seitenwechsel können 1 bis 2 Takte mehr brauchen.
dbgui-tk-kasten-laeuft = Die Takte werden beim Halt gelesen.
dbgui-tk-ansehen = Takte ansehen
dbgui-tk-einheit = Tk

# Debugger: Haltepunkt auf Rasterzeile (Versionssperre `rasterhalt`, VICE ab 3.10)
dbgui-art-raster = Rasterzeile
dbgui-raster-zeile = Rasterzeile (0–{ $max })
dbgui-raster-zyklus = Ab Zyklus (optional, 0–{ $max })
dbgui-raster-eintrag = Zeile { $n }
dbgui-raster-eintrag-zyklus = Zeile { $n } ab Zyklus { $c }
dbgui-raster-hinweis = Hält am Befehl, der in dieser Zeile läuft, nicht genau in der Zeile: je Bild einmal, am ersten Befehl der Zeile (mit Zyklus: am ersten Befehl ab diesem Zyklus).
dbgui-raster-zeile-bereich = Rasterzeile: eine ganze Zahl von 0 bis { $max }.
dbgui-raster-zyklus-bereich = Zyklus: eine ganze Zahl von 0 bis { $max }.
dbgui-raster-zeile-fehlt = Gib eine Rasterzeile an.
dbgui-raster-nicht-gemessen = Haltepunkte auf Rasterzeilen gibt es nur für den C64 mit VICE (x64sc); nur dort sind sie gemessen.
dbgui-raster-gesperrt-titel = Rasterzeile – nicht verfügbar

# BASIC-Debugger
dbgui-var-titel = Variablen
dbgui-var-name = Name
dbgui-var-typ = Typ
dbgui-var-wert = Wert
dbgui-var-typ-num = Zahl
dbgui-var-typ-int = Integer
dbgui-var-typ-str = String
dbgui-var-typ-fn = Funktion
dbgui-var-suchen = Variable suchen
dbgui-var-leer = Noch keine Variablen.
dbgui-var-nichts = Keine Variable passt.
dbgui-var-geaendert = seit dem vorigen Halt geändert
dbgui-var-elemente = { $n } Elemente
dbgui-var-string = Länge { $n } · { $a }
dbgui-var-gekuerzt = Gezeigt: { $n } von { $m } Elementen.
dbgui-basic-zeile = Zeile { $n }
dbgui-basic-anweisung = Anweisung { $n }
dbgui-basic-halt = BASIC angehalten · { $ort }
dbgui-basic-mitten = BASIC angehalten mitten in der Anweisung · { $ort }
dbgui-basic-maschine = Maschinencode aus Zeile { $n } · PC ${ $pc }
dbgui-basic-direkt = BASIC: kein Programm läuft
dbgui-basic-beendet = BASIC-Programm beendet
dbgui-basic-hier = Hier
dbgui-basic-for = bis { $bis } Schritt { $schritt }
dbgui-basic-gesperrt-titel = BASIC-Ansicht – nicht verfügbar
dbgui-basic-rom-unbekannt = Unbekannte BASIC-Version: nur Maschinenebene.
dbgui-basic-rom-unbestaetigt = BASIC-Version unbestätigt: Variablen und Aufrufkette sind eine Deutung.
dbgui-basic-experimentell = BASIC-Debugger – experimentell: Nur für den C64, BASIC V2 und VICE 3.10 unter macOS gebaut; die Bedienung ist noch nicht von Hand geprüft.
dbgui-basic-version = Mit VICE { $v } ist die BASIC-Ansicht nicht gemessen (nur VICE 3.10 unter macOS).
dbgui-basic-abweichung = Das Programm im Emulator weicht vom Build ab: keine Quellzeilen.
dbgui-basic-kein-unterprogramm = Du bist in keinem Unterprogramm.
dbgui-basic-nur-maschine = Nur im Maschinencode (SYS, #asm).
dbgui-basic-verlauf-leer = Noch keine Halte.
dbgui-basic-verlauf-hinweis = Die Anweisungen der bisherigen Halte, neueste oben. Nur lesen.
dbgui-basic-maschine-an = CPU und Chips zeigen
dbgui-basic-maschine-aus = CPU und Chips verbergen
dbgui-art-zeile = BASIC
# Kontext: Haltepunktliste, BASIC
dbgui-art-basic-zeile = BASIC-Zeile
dbgui-punkt-bearbeiten = Bedingung und Ignorieren ändern
dbgui-punkt-uebernehmen = Übernehmen
dbgui-basic-feld-zeile = Zeilennummer
dbgui-basic-feld-bedingung = Bedingung (leer: immer)
dbgui-basic-bedingung-beispiel = z. B. a>5 and n$="x"
dbgui-basic-bedingung-hinweis = Schreib sie wie nach IF. Mit Bedingung oder Ignorieren hält der Emulator bei jedem Durchlauf der Zeile kurz an: Das Programm läuft dann langsamer.
dbgui-schritt-anweisung = Anweisung
dbgui-schritt-anweisung-lang = Schritt: Anweisung
dbgui-schritt-zeile = Zeile
dbgui-schritt-zeile-lang = Schritt: Zeile
status-debug-basic = Debug: angehalten in Zeile { $n }

# Zusatzfenster (dev#116): herausgelöste Ansichten
fenster-titel-hilfe = Hilfe
fenster-ins-haupt = Ins Hauptfenster
fenster-themen = Themen
fenster-titel-sprites = Sprite-Editor
fenster-titel-zeichensatz = Zeichensatz-Editor
fenster-titel-kacheln = Tile-Editor
fenster-titel-karten = Map-Editor
fenster-titel-bildschirm = Bildschirm-Editor
fenster-titel-palette = Palette-Editor
fenster-titel-tracker = Tracker
fenster-titel-disk = Disk-Editor
fenster-titel-debugger = Debugger
fenster-titel-hex = Hex-Ansicht
fenster-titel-speicher = Speicherkarte
fenster-titel-register = Register-Designer
fenster-geloest-titel = { $name } ist in einem eigenen Fenster
fenster-geloest-text = Die Datei wird dort bearbeitet und gespeichert. Ein Klick im Projektbaum öffnet Dateien dieser Art dort.
fenster-geloest-zeigen = Fenster zeigen
fenster-geloest-text-debug = Die Debug-Sitzung läuft dort weiter. Schritte, Haltepunkte und die Ausführungszeile im Code gelten weiter wie bisher.
fenster-geloest-debug-keine = Keine Debug-Sitzung aktiv
fenster-geloest-text-hex = Die Datei liest du dort; verändert wird sie nie. Ein Klick auf eine Binärdatei im Projektbaum öffnet sie dort.
fenster-geloest-text-speicher = Die Karte zeigt dort den Stand des letzten Builds und folgt jedem neuen Build.
fenster-geloest-text-register = Auswahl und die bestimmten Bits bleiben dort erhalten. Lesen aus dem Quelltext und Einfügen in den Editor wirken weiter auf deine Quelltext-Reiter.
fenster-geloest-disk = Ziehe eine Datei aus dem Projektbaum hierher, um sie auf die dort offene Diskette zu legen.
fenster-disk-abgelegt = { $name }: { $text } (noch nicht gespeichert)
fenster-disk-nicht = { $name }: { $text }
fenster-disk-oeffnet = { $name } wird im Disk-Fenster geöffnet
fenster-nichts-hier = Wähle im Menü der Statuszeile, welches Fenster zurückkommen soll
fenster-bleibt-offen = { $name } bleibt offen: dort sind Änderungen noch nicht gespeichert
fenster-belegt = { $name } bleibt im eigenen Fenster: speichere zuerst die Datei, die hier im selben Editor offen ist
err-fenster-nicht-gespeichert = Die Datei konnte von hier nicht gespeichert werden. Speichere sie in ihrem Fenster
fenster-nichts-loesbar = Diese Ansicht lässt sich nicht in einem eigenen Fenster öffnen. Das geht mit der Hilfe (F1) und mit Ansichten, die dafür einen Knopf in der Kopfzeile haben.
fenster-nichts-offen = Es ist kein Zusatzfenster offen.
fenster-status = { $n ->
    [one] 1 Fenster
   *[other] { $n } Fenster
}
fenster-liste = Zusatzfenster
fenster-zeigen = { $name } zeigen
fenster-holen = { $name } ins Hauptfenster holen
fenster-ziehen-tip = Aus dem Fenster ziehen öffnet die Ansicht in einem eigenen Fenster.
fenster-ziehen-los = Loslassen: eigenes Fenster
fenster-tour = Geführte Tour im Hauptfenster starten
# Kontext: Fehlercode fenster-fehler
err-fenster-fehler = Das Fenster ließ sich nicht öffnen: { $detail }

# Systembibliothek: eigene Kopie im Projekt und Absprung (Wunsch 2026-12-15)
include-system-kopieren = Systembibliothek ins Projekt kopieren
include-system-oeffnen = Systembibliothek öffnen (schreibgeschützt)
system-kopiert = { $path } ist jetzt eine Datei im Projekt; die Include-Zeile zeigt darauf.
system-kopie-schon-da = { $path } gab es schon (gleicher Inhalt); die Include-Zeile zeigt darauf.
system-kopie-nur-kopiert = Kopie liegt als { $path } im Projekt.
system-kopieren-knopf = Ins Projekt kopieren
# Kontext: Fehlercode system-kopie-existiert
err-system-kopie-existiert = { $rel } gibt es schon und ist anders als die Systembibliothek. Sie wird nicht überschrieben; benenne die Datei um oder lösche sie.

# Code-Fenster (dev#116, E3a): Text-Reiter in einem eigenen Fenster
fenster-titel-code = Code
code-fenster-leer-titel = { $n ->
    [one] 1 Datei ist im Code-Fenster
   *[other] { $n } Dateien sind im Code-Fenster
}
code-fenster-leer-text = Öffne hier eine Datei oder hole die Reiter zurück. Eine Datei, die im Code-Fenster offen ist, öffnet sich dort.
code-fenster-alle-holen = Alle Reiter ins Hauptfenster
code-fenster-leer = Keine Datei offen. Öffne eine Datei im Hauptfenster oder ziehe einen Reiter hierher.
tab-eigenes-fenster = In eigenem Fenster öffnen
tab-ins-hauptfenster = Ins Hauptfenster
code-fenster-ins-haupt = Aktiven Reiter ins Hauptfenster
code-fenster-eigenes = Aktiven Reiter in eigenem Fenster öffnen
code-fenster-geoeffnet = { $name } im Code-Fenster geöffnet
code-haupt-geoeffnet = { $name } im Hauptfenster geöffnet
code-umzug-nicht = { $name } ließ sich nicht in das andere Fenster übergeben und bleibt hier
code-umzug-system = Dieser Reiter ist schreibgeschützt und bleibt, wo er ist
tab-ziehen-tip = Aus dem Fenster ziehen öffnet die Datei in einem eigenen Fenster.
tab-ziehen-tip-code = Aus dem Fenster ziehen öffnet die Datei im Code-Fenster.
tab-ziehen-tip-haupt = Aus dem Fenster ziehen schickt die Datei ins Hauptfenster.
tab-zug-eigenes = Loslassen: eigenes Fenster · Esc bricht ab
tab-zug-code = Loslassen: ins Code-Fenster · Esc bricht ab
tab-zug-haupt = Loslassen: ins Hauptfenster · Esc bricht ab
tab-zug-letzter = Loslassen: ins Hauptfenster · das Code-Fenster schließt sich · Esc bricht ab
tab-zug-ansage = { $name } wird gezogen.
tab-jetzt-code = { $name } ist jetzt im Code-Fenster
tab-jetzt-haupt = { $name } ist jetzt im Hauptfenster
tab-jetzt-haupt-mehrere = { $n } Reiter sind jetzt im Hauptfenster
tab-unterwegs = Der Reiter ist unterwegs
code-fuss-kurz = { $line }:{ $col }
code-fuss-probleme = { $n ->
    [0] Keine Probleme
    [one] 1 Problem
   *[other] { $n } Probleme
}
code-notfall = Das Code-Fenster hat nicht geantwortet. { $namen } kam aus der Zwischenkopie ins Hauptfenster zurück.
sicherung-titel = Ungespeicherte Änderungen wiederherstellen?
sicherung-text = Beim letzten Mal wurde VintageCoder beendet, ohne dass alles gespeichert war: { $namen }. Die Änderungen liegen als Zwischenkopie vor.
sicherung-wiederherstellen = Wiederherstellen
sicherung-verwerfen = Verwerfen
sicherung-fertig = { $n ->
    [one] 1 Datei aus der Zwischenkopie wiederhergestellt (noch nicht gespeichert)
   *[other] { $n } Dateien aus der Zwischenkopie wiederhergestellt (noch nicht gespeichert)
}
err-fenster-reiter-unterwegs = Der Reiter wechselt gerade das Fenster. Versuche es gleich noch einmal.
err-fenster-reiter-fremd = Die Datei gehört dem anderen Fenster.
err-fenster-antwortet-nicht = Das Fenster { $fenster } hat nicht geantwortet.
code-fuss-label = Fußzeile des Code-Fensters
# E3-Nachbesserung: Maschine-Panel bei offenem Debugger-Fenster, Punkte nur für die Sitzung
machine-fern-halt = Angehalten bei ${ $pc }
machine-fern-basic = Angehalten in Zeile { $n }
machine-fern-beendet = Beendet
machine-fern-keine = Keine Sitzung
machine-fern-hinweis = Das volle Panel mit Registern, Flags und Bild steht im Debugger-Fenster.
dbgui-nur-sitzung = Nur in dieser Sitzung
dbgui-nur-sitzung-text = Nur in dieser Sitzung: Die Datei gehört nicht zum Projekt. Der Haltepunkt wird nicht gemerkt und ist mit der Sitzung weg.
# Zeitlupe: aktuelle Zeile mitlaufen lassen (dev#158)
dbgui-zeit-pc = Aktuelle Zeile mitlaufen lassen
dbgui-zeit-pc-grund-aus = Gilt nur mit „Live (Zeitlupe)“.
dbgui-zeit-pc-grund-geraet = Dieses Gerät liefert den Program Counter nicht mit dem Bild.
dbgui-zeit-pc-grund-basic = Im BASIC-Debugger gibt es diese Zeile nicht: Dort zählt die BASIC-Zeile beim Halt.
dbgui-zeit-marke = Zeitlupe: Stichprobe, kein Halt
dbgui-zeit-marke-datei = Zeitlupe: { $datei }, Zeile { $n } (Stichprobe, kein Halt)
dbgui-zeit-marke-ohne = Zeitlupe: ${ $pc } ohne Quelltextzeile (Stichprobe, kein Halt)
