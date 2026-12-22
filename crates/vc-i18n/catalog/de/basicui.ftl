# SPDX-License-Identifier: GPL-3.0-or-later
# Texte der Oberfläche zu BASIC (Karte „BASIC“ in den Projekt-Einstellungen: Nummerierung, Build-Option „kompakt“, Syntaxprüfung).
# Kontext: Fehlercode projekt-fehler kommt fertig aus dem Kern.

basicui-karte-titel = BASIC
basicui-nummerierung-titel = Zeilennummern
basicui-nummerierung-hinweis = Zeilen ohne eigene Nummer bekommen beim Build fortlaufende Nummern. Eine Zeile „#numbering start=… step=…“ in der Datei geht diesen Werten vor.
basicui-feld-start = Start
basicui-feld-schritt = Schrittweite
basicui-fehler-bereich = Start darf höchstens { $max } sein, die Schrittweite mindestens 1.
basicui-kompakt = Kompakt-Build
basicui-kompakt-hinweis = Entfernt beim Build Leerzeichen innerhalb der Anweisungen, wo das nichts ändert (nur Commodore). Der Quelltext bleibt unverändert.
basicui-rem = REM beim Build weglassen
basicui-rem-hinweis = Übernimmt REM-Kommentare nicht in das Programm, das der Build erzeugt. Zeilen nur mit REM entfallen; ist eine davon Sprungziel, bleibt sie als leeres REM. Nicht geeignet, wenn dein Programm REM-Text liest (z. B. Maschinencode in REM-Zeilen). Der Quelltext bleibt unverändert.
basicui-pruefung = Syntaxprüfung beim Build
basicui-pruefung-hinweis = Meldet verdächtige Stellen (Warnungen B150 bis B167) in der Problemliste.
basicui-abgeschaltet = Abgeschaltete Meldungen
basicui-abgeschaltet-hinweis = Kennungen mit Komma getrennt, zum Beispiel B152, B154.
basicui-speichern = Speichern
basicui-gespeichert = BASIC-Einstellungen gespeichert.
