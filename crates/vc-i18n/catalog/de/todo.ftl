# SPDX-License-Identifier: GPL-3.0-or-later
# ToDo-Anmerkungen (dev#112): Reiter „ToDo“ in der Ablage, Statuszeile, Einstellungen. Fachbegriffe (ToDo, TODO, FIXME, HACK, Marke) bleiben stehen.

dock-todo = ToDo
dock-strip-todo = ToDo { $n }
status-todo = ToDo { $n }
todo-filter = Marke wählen
todo-alle = Alle
todo-nur-datei = Nur diese Datei
todo-menue = ToDo
todo-kopiert = In die Zwischenablage kopiert.
todo-keine-wahl = Wähle erst ein ToDo in der Liste.
todo-zeile = { $marke }: { $text } ({ $rel }, Zeile { $line })
todo-summe = { $n ->
    [one] 1 ToDo
   *[other] { $n } ToDo
} in { $m ->
    [one] 1 Datei
   *[other] { $m } Dateien
}
todo-summe-keine = Keine ToDo gefunden.
todo-unvollstaendig = Liste unvollständig (zu viele Einträge oder Dateien über 2 MB)
todo-zuletzt = zuletzt erzeugt: { $dateien }
todo-leer-titel = Keine ToDo
todo-leer-text = Ein Kommentar ist ein ToDo, wenn eine Marke ({ $marken }) großgeschrieben am Anfang steht, zum Beispiel „; TODO: Sprite fertig“ oder „REM FIXME Zeile prüfen“.
todo-aus = ToDo-Anmerkungen sind ausgeschaltet.
todo-aus-titel = ToDo-Anmerkungen sind aus
todo-aus-text = Sie werden weder hervorgehoben noch aufgelistet.
todo-einstellungen = Einstellungen öffnen
todo-erzeugt = { $n ->
    [one] ToDo-Datei erzeugt: { $dateien }
   *[other] { $n } ToDo-Dateien erzeugt: { $dateien }
}
todo-unveraendert = Die ToDo-Datei ist schon auf dem neuesten Stand.
err-todo-datei-name = „{ $name }“ ist kein Name für die ToDo-Datei. Er muss auf .md, .markdown oder .txt enden und im Projekt liegen.
err-todo-marker-defekt = In „{ $rel }“ fehlt eine der beiden Markierungszeilen von VintageCoder (oder sie stehen vertauscht). Nichts wurde geschrieben. Stelle die Zeilen wieder her oder lösche beide.

todo-set-titel = ToDo-Anmerkungen
todo-set-an = Hervorheben und auflisten
todo-set-an-hinweis = Kommentare mit einer Marke am Anfang werden im Editor eingefärbt und stehen in der Ablage unter „ToDo“.
todo-set-marken = Marken
todo-set-marken-hinweis = Durch Leerzeichen getrennt, großgeschrieben. Standard: TODO FIXME HACK XXX NOTE.
todo-set-marken-zurueck = Marken zurücksetzen
todo-set-datei-titel = ToDo-Datei
todo-set-datei-hinweis = „ToDo-Datei erzeugen“ schreibt die Liste als Markdown ins Projekt. Ersetzt wird nur der Bereich zwischen den beiden Markierungszeilen von VintageCoder; dein Text darum bleibt.
todo-set-dateiname = Dateiname
todo-set-dateiname-hinweis = Im Projekt, zum Beispiel TODO.md. Endung .md, .markdown oder .txt.
todo-set-je-marke = Je Marke eine Datei
todo-set-je-marke-hinweis = TODO.md, FIXME.md und so weiter, im Ordner des Dateinamens.
todo-set-speichern = Beim Speichern automatisch erzeugen
todo-set-bauen = Beim Build automatisch erzeugen
todo-datei-titel = ToDo
todo-datei-hinweis = Von VintageCoder aus den Kommentaren deines Projekts erzeugt. Beim nächsten Erzeugen wird nur der Teil zwischen den beiden Markierungszeilen ersetzt; Abhaken wird dabei überschrieben. Dein eigener Text außerhalb der Markierungen bleibt.
