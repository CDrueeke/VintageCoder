# Rundgang 0.4.0

Etwa 2 bis 3 Stunden, in beliebiger Reihenfolge und auch in Etappen. Jede `.command`-Datei startet die App gleich an der richtigen Stelle. Vorher eine laufende VintageCoder-App beenden, sonst übernimmt sie den Start. Alles bleibt in `home/` in diesem Ordner, deine echten Einstellungen und Projekte bleiben unberührt (zum Zurücksetzen `home/` löschen).

Bei jedem Punkt reicht „ok“ oder ein Satz, was nicht stimmt. Gern mit der Nummer.

## A. Start und neues Projekt (`start-startseite.command`)

- [x] 1. Willkommensfenster: nennt nur Emulatoren, keinen Assembler.
- [x] 2. „Neues Projekt“: vier Angaben (Zielsystem, Sprache und Vorlage, Name, Ort), Rest unter „Weitere Einstellungen“. Anlegen: die Hauptdatei liegt direkt im Projektordner.
- [x] 3. Beispiele: „Hello“ (Assembler und BASIC) und „figur“ (der Roboter Bit, unter „Alle Beispiele …“ ▸ C64) öffnen, F5 startet.
- [x] 4. Helles Design: das Tastenkürzel auf der Karte „Neues Projekt“ ist lesbar.

## B. Bereich Projekt (`start-projekt.command`)

- [x] 5. Vier Seiten: Übersicht, Einstellungen, Ausgabe, Export. Verständlich ohne Erklärung?
- [x] 6. Klick auf `jumprun.vcprj` im Projektbaum öffnet die Projekteinstellungen, nicht den JSON-Text.
- [x] 7. Projekt umbenennen: Rückfrage, danach heißen Ordner und Projektdatei neu.
- [x] 8. Ausgabe: „+ Diskette“, eine zweite Diskette anlegen. Je Diskette ein Reiter mit Format, Name, Abbilddatei, Inhaltsliste.
- [x] 9. Einträge in der Liste umordnen (auch am Griff ziehen), Namen auf der Diskette und Typ ändern.
- [x] 10. Editor-Daten auf die Diskette: eine Datei aus `graphics/` hinzufügen, Spalte „Ladeadresse“ ansehen, bauen. Die Belegung nach dem Bau stimmt.
- [x] 11. F5: VICE lädt das Programm von der Diskette.
- [x] 12. Karte „ROMs im Projekt“: eine eigene ROM-Datei kopieren, Anzeige prüfen, wieder entfernen.

## C. Projektpaket (`start-projekt.command`)

- [x] 13. Datei ▸ „Als Paket sichern“: Prüfliste vor dem Speichern, Datei `.vcpack` entsteht.
- [x] 14. „Paket öffnen“ mit dieser Datei: Prüfung, neuer Ordner, nichts wird überschrieben.
- [x] 15. Das Paket auf das Fenster ziehen: derselbe Dialog. (Doppelklick im Finder geht erst mit installierter App.)

## D. Editor (`start-editor.command`)

- [x] 16. `windows1252.txt` öffnen: Umlaute stimmen, kurzer Hinweis zur erkannten Kodierung. Etwas ändern und speichern, danach erneut öffnen.
- [x] 17. `mit-bom.asm` öffnen: kein sichtbares Zeichen am Anfang.
- [x] 18. Datei ▸ „Standardzeichensatz hinzufügen“, „Zeichensatz aus ROM importieren“, „… aus PNG-Raster“: ein Dialog mit drei Reitern, jeder Weg ergibt einen Zeichensatz.

## E. BASIC (`start-basic.command`)

- [x] 19. Mit der Maus über `poke`, `for`, `print`: Hilfe mit Schreibweise, Erklärung und Beispiel. F1 auf einem Befehl.
- [x] 20. Bearbeiten ▸ Zahlen und BASIC ▸ „Hex-Vorschläge“ (oder Befehlspalette): Adressen wie 53280 werden als `$D020` angeboten, je Zeile wählbar.
- [x] 21. Lange Variablennamen funktionieren ohne `#longnames`; das Programm läuft mit F5.
- [x] 22. Inhalt von `gemischt.bas` in die Hauptdatei `hello_basic.bas` kopieren und bauen (F7): Warnung B160 (Zeilennummern und Labels gemischt).

## F. Hilfe und Befehlsreferenz (`start-hilfe.command`)

- [x] 23. Hilfe: Gruppe „Assembler-Referenz“ mit Grundlagen und vier Befehlsseiten. Tabellen lesbar, auch die Opcode-Matrix?
- [x] 24. Grundlagenseite überfliegen: stimmt der Ton für deine Nutzer?
- [x] 25. F1 auf einem Befehl im Quelltext (`lda`, `bne`): Tabelle der Formen.
- [x] 26. Beide Bücher im Ordner `buecher/` ansehen (Anwenderhandbuch, VCASM-Entwicklerhandbuch).

## G. Grafik und Disketten

- [x] 27. `start-sprites.command`: Reiter „Animation“, die Schrittliste ist voll breit. Ansicht ▸ Editor: Zoom, Raster, Onion Skin wirken.
- [x] 28. `start-disk.command`: „Neue Diskette …“ als ATR mit DOS 2.5 und mit MyDOS; Datei hineinlegen („Dateien ablegen …“) und löschen („Datei löschen“ oder Entf), Rückgängig holt sie zurück.
- [x] 32. Dateibaum in Grafik, Musik und Daten: steht links wie im Code, Cmd+B klappt ihn ein, ein Klick öffnet die Datei im passenden Editor.

## H. Spiele

- [x] 29. `start-hugo-atari.command` und `start-hugo-mega65.command`: Gumbo jagt Hugo, der Hopser klappt meistens.
- [x] 30. `start-hugo-atari.command`: Einstellungen ▸ Ziele und Hardware ▸ Atari, Karte „Fujisan“ ist da.

## I. Englisch (`start-englisch.command`)

- [x] 31. Stichprobe: Projektbereich, Paketdialog, BASIC-Hilfe, Assembler-Referenz.

## J. MEGA65 mit Xemu starten (Mac und Windows)

- [x] 33. Mac, `start-hugo-mega65.command`: F5 startet das Spiel in Xemu, ohne Fehlermeldung und ohne Absturz.
- [ ] 34. Windows: dasselbe Projekt öffnen, F5 startet das Spiel in Xemu.
- [ ] 35. Windows: F6 (Debugger) mit Haltepunkt, dann Weiter; Xemu bleibt offen (unter macOS stürzt es hier ab).
- [ ] 36. Windows mit den Open-ROMs: F5 mit einem Assembler-Programm mit `SYS`-Zeile (auf dem Mac startet Xemus `-prg` damit nichts, unter Windows ungeprüft).

## Nicht in diesem Rundgang

Geräte (MEGA65 SD über Netz, Schreib-Beobachtung, Ultimate) prüfen wir einzeln und nur auf dein Wort. Den übrigen Windows- und den Linux-Test prüfe ich gesondert. Die Bilder im Handbuch sind noch nicht neu aufgenommen. Die Versionsnummer in der App ist noch die alte.
