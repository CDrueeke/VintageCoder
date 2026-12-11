# MEGA65 am Gerät (USB und Ethernet)

> **Experimentell.** Starten über Ethernet ist an einem MEGA65 R6 (Core 0.97, ROM 920413) geprüft, von Windows und von einem Mac aus. Die Übertragung von Disketten auf die SD-Karte über Ethernet ist an einer **Zweitkarte** geprüft (kopieren, vergleichen, einhängen, ersetzen, F5 mit Startdiskette, vom Mac aus); mit der Karte, die du täglich benutzt, hat das noch niemand versucht. Über USB sind Laden, Starten und Debuggen aus der IDE am Gerät geprüft, von Windows und von einem Mac. Beide Wege zusammen sind von Windows aus geprüft.

## Zwei Verbindungen
Eine Maschine vom Typ MEGA65 trägst du unter Einstellungen ▸ **Ziele und Hardware** ▸ MEGA65 ▸ **Echte Hardware** mit dem Knopf **… anbinden** ein. Es gibt **einen Eintrag je MEGA65**, in der Zielauswahl steht er mit den eingerichteten Wegen, zum Beispiel „MEGA65 (USB + Ethernet)“. Das Feld **Verbindung** steht auf **Automatisch (empfohlen)**: Du trägst die **serielle Schnittstelle** (USB) ein und/oder schaltest **Ethernet nutzen** ein, und die IDE wählt je Aktion den besten Weg: Starten und Disketten über Ethernet (wenn eingeschaltet), Debuggen über USB (wenn eingetragen). Die Tabelle zeigt, was jeder Weg kann. Wer es festlegen will, wählt **USB** oder **Ethernet**.

![Einstellungen, Seite „Ziele und Hardware“ mit gewähltem MEGA65: die Karte einer angebundenen Maschine mit dem Feld „Verbindung“ auf „Automatisch (empfohlen)“, dem Schalter „Ethernet nutzen“, der seriellen Schnittstelle und dem Knopf „Verbindung testen“.](bild:einstellungen-mega65-hardware "Die Maschinenkarte eines echten MEGA65.")

> **USB braucht einen JTAG-Adapter.** Für die Anbindung per USB muss im MEGA65 ein JTAG-Adapter verbaut sein (z. B. Trenz TE0790-03). Es gelten die gleichen Voraussetzungen wie bei den offiziellen mega65-tools.

| Aufgabe am echten MEGA65 | USB | Ethernet |
|---|---|---|
| Programm laden und starten (F5) | ja (eigener Monitor; große Programme dauern spürbar) | ja (ohne die 16-Byte-Blöcke des USB-Monitors; Fernzugriff vorher mit Shift + £ einschalten) |
| Debuggen (F6): Haltepunkt, Register, Einzelschritt, Speicher | ja | nein |
| Schreib-Beobachtung (Haltepunkt der Art Schreiben) | ja (langsam, per Einzelschritt) | nein |
| Diskette auf die SD-Karte kopieren, einhängen, mit Startdiskette starten | nein (zurückgestellt) | ja (nur D81, Startdiskette) |
| Verbindung testen | ja (der Monitor antwortet) | ja (hört, ob sich der MEGA65 meldet) |
| Du brauchst | JTAG-Adapter im MEGA65 (z. B. Trenz TE0790-03), USB-Kabel und eine eingetragene serielle Schnittstelle | Core 0.96 oder neuer, DIP-Schalter 2 an, `ETHLOAD.M65` auf der SD-Karte, MEGA65 und Rechner im selben Netz |

**Beides zusammen:** Bei **Automatisch** (oder mit **Ethernet** und eingetragener serieller Schnittstelle) laufen Starten und Disketten über Ethernet und Debuggen von selbst über USB. Jede Verbindung funktioniert auch allein; ohne USB meldet F6, dass Debuggen nur über USB geht.

**Programm läuft noch (USB):** Ein Programm ab `$2001` startet das BASIC mit `RUN`. Läuft auf dem MEGA65 noch ein Programm, liest niemand den Befehl: F5 und F6 melden dann „Programm geladen, aber nicht gestartet“. Den MEGA65 bis `READY.` zurücksetzen und erneut starten.

**Große Programme (USB):** Der Monitor nimmt nur kurze Eingabezeilen an, die IDE schreibt das Programm deshalb in Blöcken zu 16 Bytes und wartet je Block auf die Antwort. Ein Programm von rund 24 KiB braucht über USB spürbar lange (nach Schätzung eine halbe Minute). Über Ethernet gibt es diese 16-Byte-Blöcke nicht; eine Zeitmessung dafür gibt es noch nicht.

Die IDE braucht dafür kein Fremdwerkzeug: Lass die Felder `etherload` und `mega65_ftp` bei der Maschine **leer**. Wer stattdessen die Werkzeuge aus dem Paket `mega65-tools` (github.com/MEGA65/mega65-tools, nicht mitgeliefert) verwenden will, trägt ihre Pfade ein: Mit `etherload` startet die IDE Programme und bindet Abbilder ein, mit `mega65_ftp` kopiert sie Disketten.

## Ethernet einrichten (am Gerät)
1. Core **0.96 oder neuer**.
2. **DIP-Schalter 2 auf ON.** Er sitzt im Gehäuse auf der Hauptplatine (Schalterblock S4); bei vielen Geräten ist er ab Werk aus. Dazu ausschalten, alle Kabel ziehen, die drei unteren Schrauben lösen und Schalter 2 in Richtung der Aufschrift „ON“ schieben.
3. Die Datei `ETHLOAD.M65` liegt im Stammverzeichnis der SD-Karte (gehört zum offiziellen SD-Karten-Abbild).
4. **Fernzugriff einschalten mit Shift + £** (die Betriebsleuchte blinkt grün/gelb). Das gilt nur bis zum nächsten Reset oder Ausschalten.
5. PC und MEGA65 im selben Netz (IPv6 Link-Local). WLAN und Firmennetze blockieren das oft.
6. Im Feld **Netzwerkschnittstelle des Rechners** die Schnittstelle des PCs eintragen (macOS z. B. `en0`, Linux `eth0`, Windows der Index) oder das Feld leer lassen.
7. Windows: Die Firewall muss eingehendes UDP für VintageCoder erlauben.

**Sicherheit:** Der Fernzugriff steht jedem im selben Netz offen (Steuerung und SD-Karte). Nicht in fremden Netzen einschalten.

## Programm starten
F5 mit der Maschine als Startziel. Die IDE sucht den MEGA65, überträgt das Programm in den Arbeitsspeicher und startet es:
- **Programme ab `$2001`** (BASIC und Maschinenprogramme mit SYS-Zeile): Der MEGA65 macht einen Kaltstart und führt `RUN` aus. Ohne den Schalter **Nach der Übertragung RUN ausführen** wird nur geladen. Dafür ändert die Übertragung kurz die ROM-Kopie im Arbeitsspeicher; geflasht wird nichts.
- **Andere Ladeadressen:** Die IDE springt zur Adresse der SYS-Zeile, ohne den Rechner neu zu initialisieren.

Nach einem Start ist der Fernzugriff aus; vor dem nächsten F5 erneut Shift + £ drücken. Antwortet das Gerät nicht, nennt die Meldung die möglichen Ursachen.

## Diskette auf die SD-Karte, einbinden, starten
**Am Gerät mit einer Zweitkarte geprüft. Vor dem ersten Versuch die SD-Karte sichern** (am besten als ganzes Abbild), oder eine zweite Karte verwenden. Das Kopieren einer Diskette (1,6 MiB) dauert etwa 35 Sekunden; die Statusleiste zeigt den Fortschritt.

- **F5** bei einem Projekt mit Diskette: Die **Startdiskette** (erste Diskette, nur **D81**) geht auf die Karte, wird eingehängt, dann wird das gebaute Programm übertragen und gestartet. Das gilt nur, wenn Ethernet benutzt wird (**Automatisch** mit eingeschaltetem Ethernet oder Verbindung **Ethernet**); über **USB** wird nur das Programm übertragen, mit Hinweis. Passt etwas nicht (anderes Format, Ordner auf der SD-Karte eingetragen, Werkzeug fehlt), wird ebenfalls nur das Programm übertragen und der Grund genannt. Weitere Disketten gehen nicht mit. Im Disk-Editor gibt es noch keinen Knopf zum Kopieren.
- **Ablage:** immer in der **obersten Ebene** der Karte (das Feld **Ordner auf der SD-Karte** muss leer sein). Der Name muss auf der Karte das Format 8.3 haben: Passt der Dateiname nicht (länger als acht Zeichen, Leerzeichen, Umlaute), entsteht aus den ersten vier Zeichen und vier Hexziffern ein kurzer Name, bei jedem Lauf derselbe. Die Meldung nennt ihn.
- **Ersetzen:** Liegt eine Datei gleichen Namens mit demselben Inhalt schon da, wird nichts geschrieben, nur eingehängt. Hat sie einen anderen Inhalt, wird **nie ohne Bestätigung** ersetzt: Beim Ersetzen geht verloren, was auf dem MEGA65 in das Abbild gespeichert wurde. Ist die Datei anders groß oder nicht zusammenhängend, wird abgebrochen. `MEGA65.D81` wird nie ersetzt.
- Mit eingetragenen Fremdwerkzeugen lässt sich der Inhalt nicht vergleichen: `mega65_ftp` überschreibt eine gleichnamige Datei, deshalb fragt die IDE **vor jedem** Kopieren.
- **Absicherung:** Geschrieben wird nur in die FAT32-Partition (Dateizuordnung, Verzeichnis, freier Platz), nie in die Partitionstabelle oder die Systempartition. Jeder Sektor wird zurückgelesen und verglichen; bei jeder Abweichung wird abgebrochen.
- Während der Übertragung den MEGA65 nicht ausschalten. Nach einem Abbruch den Reset-Knopf drücken.
- **Nach einem Abbruch** kann die Dateizuordnung der Karte uneinheitlich sein. Meldet die IDE, dass FAT 1 und FAT 2 verschieden sind, schreibt sie nichts mehr: Karte in den PC stecken und reparieren lassen (Windows `chkdsk /f`, macOS Festplattendienstprogramm „Erste Hilfe“, Linux `fsck.vfat`).
- Mit eingetragenen Fremdwerkzeugen (`mega65_ftp`, `etherload`) gelten deren Regeln: Dateinamen ohne Leerzeichen, auch ein Ordner auf der SD-Karte.

## Verbindung testen
Der Knopf **Verbindung testen** der Maschine prüft die gewählte Verbindung. USB prüft, ob der Monitor antwortet. Ethernet hört, ob sich der MEGA65 im Netz meldet (sendet nichts); ist `etherload` eingetragen, prüft er stattdessen die Fremdwerkzeuge.

## Aufrufzeilen anpassen
Die Optionen der Werkzeuge stehen in einer Datendatei (`data/mega65/tools.json`, eingebaut). Eine Datei `mega65-tools.json` im Konfigurationsordner (`~/.config/vintagecoder`, Windows `%APPDATA%\vintagecoder`) ersetzt sie, falls sich Optionen der Werkzeuge ändern oder am Gerät anders herausstellen. Platzhalter: `{iface}`, `{file}`, `{image}`, `{dir}`, `{localdir}`, `{name}`; `{iface_args}` entfällt, wenn keine Schnittstelle eingetragen ist.

## Noch offen
Die Übertragung von Disketten mit den Fremdwerkzeugen (`mega65_ftp`, `etherload`) ist am Gerät nicht geprüft. Die eigene Übertragung ist mit einer Zweitkarte geprüft, nicht mit einer täglich benutzten Karte. Starten über Ethernet von Linux aus ist noch nicht bestätigt.
