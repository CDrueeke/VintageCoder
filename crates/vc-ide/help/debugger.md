# Debugger

**F6** (oder der Knopf **Debuggen** in der Lauf-Gruppe der Kopfzeile) startet den Build und dann das Startprogramm im Emulator und öffnet die Debug-Sitzung im Hauptbereich **Debug**; das Programm läuft sofort los und hält erst an einem Haltepunkt oder mit **Anhalten** (**Alt+Umschalt+F6** debuggt die aktive Datei). Ohne Sitzung zeigt der Bereich die Karte „Keine Debug-Sitzung“ mit dem Knopf **Debuggen starten**. Welcher Emulator oder welche Maschine startet, bestimmt das Startziel aus den [Einstellungen](help:settings). Alle Debug-Befehle stehen im Menü **Projekt ▸ Debuggen** und in der Befehlspalette (**Cmd/Strg+K**). In der Statusleiste steht während einer Sitzung „Debug: angehalten bei $PC“; ein Klick bringt dich in den Bereich Debug zurück. Kann das gewählte Startziel nicht debuggen (zum Beispiel Denise, Altirra, MEGA65 nur über Ethernet), sind **F6** und **Debuggen starten** aus und nennen den Grund; es startet nie still ein anderes Ziel.

## Was der Adapter kann
Nicht jeder Adapter liefert alles. Die Debug-Zeile zeigt den Zustand („läuft“, „Angehalten bei $0810 · datei:zeile“); kann ein Adapter einen Schritt gerade nicht, steht der Grund daneben.

| Adapter | Register | Schritt | Haltepunkte | Datenhaltepunkte |
|---|---|---|---|---|
| VICE (C64, C128, Plus/4, VC-20) | ja | ja | mehrere | ja (Hardware-Checkpoints) |
| Fujisan (Atari 8 Bit, TCP) | ja (auch setzen, per Vorspann) | ja (auch „Über“) | mehrere | nein |
| atari800 (Textmonitor) | ja | ja | nur einer zugleich | nein |
| MEGA65 (UART-Monitor, Xemu oder Hardware über USB, nicht über Ethernet) | ja | ja | einer | als Schreib-Beobachtung per Einzelschritt (langsam) |
| Ultimate 64 / II+ (REST) | nein | nein | nein | nein |

**Atari:** Für `.xex`-Programme nimmt der Debugger **Fujisan**, wenn es gefunden wird (Einstellung `emulators.fujisan.path`, sonst automatische Suche, auch die mit `vcc emulator install fujisan` geladene Version), sonst atari800. Programm und Wahl stellst du unter Einstellungen ▸ **Ziele und Hardware** ▸ Atari auf der Karte **Fujisan** ein (**Suchen**, **Testen**, **Portabel installieren**, wo es ein Paket gibt; **Debugger für Atari**: automatisch, Fujisan oder atari800; in der Einstellungsdatei `emulators.fujisan.path` und `debug_for_atari`). Fujisan läuft als eigenes Programm, wird über seinen TCP-Server (Port 6502) gesteuert und lässt sich per Knopf anhalten; Register setzt der Adapter selbst (Vorspann im RAM), Datenhaltepunkte und Zyklenzählung gibt es nicht, Speicher schreibt Fujisan Byte für Byte (langsam, etwa 50 Byte je Sekunde). Diskettenabbilder und Module debuggt weiter atari800 (**F8** im Emulatorfenster zum Anhalten). Mehr: [Kommandozeile](help:cli) (`vcc emulator`).

atari800 lässt sich nicht per Knopf anhalten (**F8** im Emulatorfenster). **Ultimate 64 / II+:** Die Netzwerkschnittstelle liefert nur Speicher, Anhalten und Fortsetzen. Der Bereich Debug zeigt deshalb **Speicher**, **Beobachten** (Adressen, Symbole, `[adresse]`; keine Register) und **Chips**; Register, Stack, Disassembler, Haltepunkte und Snapshot stehen als „Nicht verfügbar“ da. Gelesen wird auch bei laufendem Programm, aber nicht laufend: beim Start, nach Eingaben und mit **Aktualisieren**. Das Lesen von `$D01E`, `$D01F`, `$DC0D` und `$DD0D` löscht dort anstehende Meldungen; die Chip-Fenster lassen diese Register aus, im Speicherfeld werden sie gelesen. Speicher ändern lässt sich in der Oberfläche nicht.

## Was wo geht
Welche Funktion welcher Emulator und welches Gerät bietet (Stand 0.5.0). „–“ heißt: gibt es dort nicht.

| Emulator / Gerät | Starten (F5) | Weitere Disketten | Debuggen (F6) | Register, Schritt | Haltepunkte | Datenhaltepunkte | Bild im Bereich Debug |
|---|---|---|---|---|---|---|---|
| VICE (C64, C128, Plus/4, C16, VC-20) | ja | ja | ja | ja | mehrere | ja | ja |
| atari800 | ja | ja | ja | ja | einer | – | – |
| Denise (C64, nur Starten; F6 nimmt VICE) | ja | ja | – | – | – | – | – |
| Fujisan (Debugger für `.xex`) | – | – | ja | ja | mehrere | – | ja |
| Altirra (nur Windows) | ja, nur das Programm | – | – | – | – | – | – |
| Xemu (MEGA65) | ja, nur das Programm | – | ja (nicht unter macOS) | ja | einer | Schreib-Beobachtung, langsam | – |
| MEGA65 am Gerät über USB | ja, nur das Programm | – | ja | ja | einer | Schreib-Beobachtung, langsam | – |
| MEGA65 am Gerät über Ethernet | ja | ja (Startdiskette D81, auf die SD-Karte) | – (nimmt USB, wenn eingetragen) | – | – | – | – |
| Ultimate 64 / II+ (Netzwerk) | ja (`.prg`) | – | nur Speicher, Anhalten, Fortsetzen | – | – | – | – |

Die Zeilen stützen sich auf [Build und Starten](help:build), [Disketten](help:disks), [Debugger](help:debugger) und [MEGA65 am Gerät](help:mega65-hardware). Altirra, Xemu und die Ultimate sind nicht in jeder Kombination am Gerät geprüft; maßgeblich ist, was die Meldung beim Start sagt.

## Bedienung
In der Werkzeugleiste des Bereichs Debug stehen die Knöpfe in den Gruppen **Lauf**, **Schritte** und **Ansicht**. Die wichtigen tragen Symbol und Name (**Weiter**, **Anhalten**, **Beenden**, **Über**, **Hinein**, **Hinaus**, **Rückblick**), bei viel Platz auch ihr Kürzel. Wird es eng, verschwinden zuerst die Kürzel, dann die Namen, am längsten bleibt **Weiter**; in schmalen Fenstern (zum Beispiel im eigenen Debugger-Fenster) stehen nur Symbole. Gefüllt ist höchstens ein Knopf: **Weiter**, solange das Programm angehalten ist, **Anhalten**, solange es läuft. Die Maus darüber zeigt Name und Taste, bei einem grauen Knopf auch den Grund.

| Name (Knopf, Menü Projekt ▸ Debuggen) | Taste | Wirkung |
|---|---|---|
| Debuggen: Weiter | Alt+F5 | läuft bis zum nächsten Haltepunkt (ohne Sitzung startet es eine) |
| Debuggen: Anhalten | Alt+F6 | hält an (VICE, Ultimate; atari800: **F8** im Emulatorfenster) |
| Debuggen: Schritt über | F10 (Mac: ⌘⌥O) | ein Befehl, `JSR` wird übersprungen |
| Debuggen: Schritt hinein | F11 (Mac: ⌘⌥I) | ein Befehl, `JSR` springt hinein |
| Debuggen: Schritt hinaus | Umschalt+F11 (Mac: ⌘⌥U) | läuft bis zum Rücksprung (`RTS`/`RTI`) des aktuellen Unterprogramms; Aufrufe darin werden übersprungen, sonst Einzelschritte. Nach 10 s ohne Rücksprung bricht es mit Meldung ab (dann Haltepunkt am Rücksprung setzen). Am MEGA65 über USB läuft ein längeres Unterprogramm bis zur Rücksprungadresse aus dem Stack weiter; dann hält es erst hinter dem Befehl dort und prüft unterwegs keine anderen Haltepunkte |
| Debuggen beenden (Knopf **Beenden**) | Umschalt+F5 | beendet die Sitzung |
| Debuggen: Bis hierher ausführen | keine | läuft bis zur Zeile am Cursor im Editor (einmaliger Haltepunkt) |
| Debuggen: Rückblick auf die letzten Befehle | Cmd/Strg+Alt+R | zeigt die letzten Befehle vor dem Halt (siehe „Zeit“) |

Auf dem Mac sind F10, F11 und Umschalt+F11 Systemtasten; dort gelten die Kürzel mit Cmd+Alt, Menü und Befehlspalette zeigen sie an. Die Befehle wirken aus jedem Fenster.

Der Zustand („Startet …“, „Läuft“, „Angehalten bei $0810 datei:zeile“, „Wartet auf den Emulator“) steht in der Kopfzeile, rechts in der Werkzeugleiste der Name des Emulators. Kann ein Emulator einen Schritt gerade nicht, steht der Grund darunter. Eine Sitzung, die aus dem Panel Tests mit **Diesen Test debuggen** entstand, trägt die Marke „Test-Sitzung“.

## Die Debug-Fläche
Der Bereich Debug hat den gemeinsamen Rahmen der Oberfläche. In mittelbreiten Fenstern steht die linke Spalte hinter einem Knopf in der Kopfzeile, in schmalen auch die rechte.

- **Kopfzeile:** Zustand der Sitzung, rechts **Snapshot …**, **Debuggen beenden** und **In eigenem Fenster öffnen**.
- **Werkzeugleiste:** **Lauf** (Weiter, Anhalten, Beenden), **Schritte** (Über, Hinein, Hinaus, Rückblick) und **Ansicht** (**Code**, **Code + Disassembly**, **Bild**, **Takte**). Rechts der Schalter **Namen** („Namen statt Zahlen“: die Disassembly zeigt Namen deiner Labels und Konstanten statt Adressen) und der Name des Emulators.
- **Links:** **Aufrufkette**, **Haltepunkte** (siehe [Haltepunkte](help:breakpoints)) und **Beobachten**.
- **Mitte:** der **Quelltext** als Hauptansicht, auf Wunsch mit der **Disassembly** daneben; darunter die **Ablage** mit den Reitern **Speicher** und **Stack** (bei Rückblick auch **Verlauf**). Der Pfeil in ihrer Kopfzeile klappt sie auf und zu; unter 700 Pixeln Höhe ist sie zunächst zu.
- **Rechts:** die Kästen **Bildschirm**, **Takte**, **CPU** (Register, Flags, Stack) und **Chips**, bei Bedarf **Zugriffe** und **CPU damals**.

Einzelheiten:

- **Quelltext:** die Datei des Halts mit Zeilennummern; die Zeile des PC trägt einen Pfeil. Ein Klick auf die Zeilennummer setzt oder löscht einen Haltepunkt, **Im Editor öffnen** springt in den Editor. Hat eine Stelle keinen Quelltext (ROM), zeigt die Ansicht die Disassembly allein.
- **Werte an der Zeile:** Nach einem eigenen Schritt zeigt die Zeile, was der Befehl bewirkt hat (`A = $1B`, `Z = 1`, `springt`). An der PC-Zeile steht eine gestrichelte Vorschau: ob eine Verzweigung springt, bei `sta`, `stx`, `sty` der geschriebene Wert. Diese **Schrittwerte** (und die **Zugriffe** deiner Schritte) gehören zur Sitzung, nicht zu einem Fenster; ein Eingabefeld gibt es nicht.
- **Aufrufkette:** die Ebenen der Unterprogramme, geraten aus den Rücksprungadressen auf dem Stack (vor dem Ziel muss ein `JSR` stehen); ein Klick zeigt dort den Quelltext, **Zurück zum PC** kehrt um.
- **Register** (Kasten **CPU**): PC, A, X, Y, SP als Hexwerte (geänderte sind hervorgehoben) und die Flags N V B D I Z C als Kästchen (nur Anzeige). Darunter stehen weitere Werte des Emulators, bei VICE und atari800 etwa die Rasterposition, und der **Stack**.
- **Disassembly** ab dem PC mit Adresse, Bytes, Befehl und Zyklen. Der runde Knopf vor einer Zeile setzt oder löscht dort einen Haltepunkt; in der Zeile des PC führt der Link `datei:zeile` in den Quelltext.
- **Speicher** (16 Byte je Zeile, hex und als Zeichen, geänderte Bytes hervorgehoben): Adresse oder Symbol eingeben, Enter oder **Anzeigen**. Der Schalter **Folgen** springt zur Adresse, die der nächste Befehl liest oder schreibt; eine eigene Adresse schaltet ihn aus, bei Geräten ohne Register ist er gesperrt.
- **Stack** (Reiter): die Bytes auf dem Stack mit Adresse und Bedeutung; Rücksprungadressen sind „JSR geprüft“, „Systemstart“ oder „unklar“. Die Deutung ist geraten.
- **Beobachten:** Das Plus öffnet das Eingabefeld. Ausdrücke (Register, Symbole, `[adresse]`) werden bei jedem Halt neu ausgewertet und hexadezimal und dezimal gezeigt; ✕ entfernt einen. Ausdrücke sind auch vor dem Start der Sitzung möglich.
- **Chips:** Kontrollkästchen je Baustein des Zielsystems; ein angehakter Chip zeigt seine Register mit Adresse, Name und aktuellem Wert (Maus darüber: Beschreibung). Ohne Chipbeschreibung steht „Für dieses Zielsystem gibt es keine Chipbeschreibung.“

Läuft das Programm, steht in den Spalten „Das Programm läuft. Anhalten zeigt Register, Disassembler und Speicher.“ (bei der Ultimate bleibt der Speicher sichtbar) Rechtsklickmenüs und Blättern per Knopf im Speicher gibt es nicht. Das Panel **Maschine** zeigt in einer Sitzung zusätzlich Register, Flags und das Bild in klein.

**Nur in dieser Sitzung:** Ein Haltepunkt in einer Datei, die nicht zum Projekt gehört, trägt diesen Hinweis (in der Liste und als gestrichelte Unterstreichung an der Zeilennummer). Er wird nicht gemerkt und ist mit der Sitzung weg.

## Im eigenen Fenster
Die ganze Debug-Ansicht lässt sich in ein eigenes Fenster lösen (Knopf **In eigenem Fenster öffnen** in der Kopfzeile, **Cmd/Strg+Alt+A** oder den Titel aus dem Fenster ziehen); **Zurück ins Hauptfenster** holt sie zurück. Ebenso lassen sich Editor-Reiter in ein **Code-Fenster** neben den Debugger legen (**Cmd/Strg+Alt+A** auf dem aktiven Reiter).
- Die **Sitzung gehört VintageCoder, nicht dem Fenster:** Schließt du das Debugger-Fenster, läuft sie weiter, und die Ansicht kommt mit ihrem Zustand ins Hauptfenster zurück. Nach einem Neustart öffnet es sich nicht von selbst.
- **Haltepunkte und Schrittwerte** gehören der Sitzung und gelten in beiden Fenstern gleich; ein Schritt aus dem einen oder dem anderen Fenster verhält sich gleich.
- Schritte, **F6** und die anderen Debug-Tasten wirken aus jedem Fenster; dabei holt sich kein Fenster von selbst nach vorn. Build und Start laufen im Hauptfenster.
- Das Panel **Maschine** zeigt dann nur den Kurzzustand („Läuft“, „Angehalten bei $PC“) und **Debugger-Fenster zeigen**; Register, Flags und Bild stehen im Debugger-Fenster.
- **F1** öffnet die Hilfe im Hilfefenster, aus dem Code-Fenster mit dem Wort unter dem Cursor.

## Snapshot (Screen, Zeichensatz, Sprites)

Der Knopf **Snapshot …** in der Kopfzeile öffnet einen Dialog; die Funktion liest aus dem angehaltenen Rechner (C64, Atari 8-Bit) den aktuellen Bildschirm, den Zeichensatz und die aktiven Sprites und legt sie unter `graphics/snapshot/` an.

- **Erkennen, was im Speicher liegt** wertet die Hardware aus: C64 – VIC-Bank (`$DD00`), `$D018`, Farb-RAM, Sprite-Zeiger; Atari – Display-Liste (`$0230`), `CHBAS` (`$02F4`) und Farb-Schattenregister. Das Ergebnis steht darunter: Modus und Bildschirmadresse, Zeichensatz, Zahl der Sprites.
- Mit den Schaltern **Sprites übernehmen** und **Tiles aus dem Bildschirm bilden** wählst du, was zusätzlich entsteht. Liegt die Standardschrift im ROM, kommt **Zeichensatz aus dem ROM holen** dazu.
- Dann gibst du einen Namen ein und klickst **Als Dateien sichern**. Der Snapshot geht nur bei angehaltenem Programm. Es entstehen `<name>_screen.vcscreen`, `<name>_charset.vcchar`, `<name>_sprite0.vcsprite` … und `<name>_tiles.vctiles`.
- Der C64-Speicher wird als RAM gelesen, auch unter ROM und E/A (VICE). Hinweis: Die Standardschriften gehören den Herstellern – gespeicherte ROM-Zeichensätze nicht in öffentliche Repositories einchecken.
- Nicht unterstützt: Bitmap-Modi (kein Textbildschirm) und ANTIC-Modi außer 2.

Eine Vorschau und das Ändern der erkannten Adressen gibt es nicht.

## Emulator-Bild (VICE, Fujisan)
Der Kasten **Bildschirm** (rechte Seitenspalte) zeigt das Bild des VICE-Emulators in VintageCoder: C64, C128 (VIC-II und VDC), VC-20 und Plus/4. Beim Atari liefert Fujisan ein Bild, atari800 nicht; MEGA65 und Ultimate liefern keines („Dieser Emulator liefert kein Bild.“). Das Panel **Maschine** zeigt das Bild kleiner.
- **Bild aktualisieren** holt das Bild sofort über den Monitor des Emulators. **Vergrößern** (oder die Ansicht **Bild** in der Werkzeugleiste) zeigt es groß, **Esc** geht zurück. **Strahl anzeigen** zeichnet Zeile und Zyklus des Halts ein (nur C64 mit VICE 3.10, PAL).
- Unter **Mehr** steht der Schalter **Bei jedem Halt aktualisieren**: VintageCoder holt das Bild dann bei jedem Halt (Haltepunkt, Einzelschritt, Pause) selbst; es ist genau der Zustand, an dem die Maschine steht.
- **Live (Zeitlupe)** (ebenfalls unter **Mehr**): VintageCoder hält die Maschine alle paar Millisekunden an, holt das Bild und setzt sie fort. Die Maschine läuft dabei mit etwa 40 bis 80 Prozent ihres Tempos und ohne Ton; zum Spielen ist das nicht gedacht.
- **Aktuelle Zeile mitlaufen lassen** (neben „Live (Zeitlupe)“, vorgegeben an): Läuft die Maschine in der Zeitlupe, liest VintageCoder bei jedem Bild im selben kurzen Stillstand den Program Counter und markiert die Zeile in **Code** und **Code + Disassembly** mit einem **gestrichelten Rahmen**, ohne Balken und ohne Fläche. Das ist eine **Stichprobe, kein Halt**: Die Markierung springt von Bild zu Bild und zeigt nicht jeden Befehl; die Register bleiben leer. Liegt die Stelle in einer anderen Datei, wechselt die Quelle nicht, die Zeile darüber nennt sie; ohne Quelltextzeile (zum Beispiel im KERNAL) steht dort der Program Counter. Das Lesen verlängert den Stillstand nicht spürbar (rund 0,2 Millisekunden). Das geht mit VICE; Geräte, die den Program Counter nicht mitliefern, und der BASIC-Debugger sperren den Schalter und nennen den Grund.
- **Was liegt dort?** (große Ansicht, nur C64 mit VICE 3.10, PAL, bei angehaltenem Programm): Zeigen, Klicken oder die Pfeiltasten nennen Zelle, Zeichencode, Farbe, Adressen, Zeichenform, Betriebsart und Sprites an dem Bildpunkt; auf Wunsch setzt **Halte an, wenn das jemand ändert** eine Beobachtung auf Schreibzugriffe. Die Deutung gilt für den Zustand von jetzt; Raster-Splits und Sprite-Multiplexer können abweichen.
- **Bildquelle:** Beim C128 schaltet eine Auswahlliste zwischen VIC-II (40 Spalten) und VDC (80 Spalten) um.
- **Text an den Emulator senden:** Das Feld schreibt Text in den Tastaturpuffer des Emulators (Enter oder **Senden**), zum Beispiel `RUN`. Das ist nur Text: Tastatur und Joystick werden nicht an den Emulator weitergegeben.
- Das Bild hat die volle Größe des VICE-Bildpuffers (C64 504 × 312, C128 VIC-II 384 × 272, VDC 856 × 288, Plus/4 384 × 288, VC-20 568 × 284); nicht gezeichnete Ränder sind schwarz.

Bild als PNG speichern, in die Zwischenablage kopieren und als Projektbild setzen gibt es nicht.

## Zeit: Rückblick und Takte (VICE ab 3.10)
Beide lesen den **CPU-Verlauf** von VICE: die letzten Befehle mit Register, Taktzähler und Befehlsbytes. VICE merkt sich höchstens so viele Befehle, wie die Einstellung `MonitorChisLines` sagt (Vorgabe 8192); VintageCoder fragt nie mehr an und nennt die Größe in der Oberfläche. Der Verlauf wird nur beim Halt gelesen, nie bei laufendem Programm.
- **Rückblick** (Knopf in der Gruppe Schritte, `Cmd/Strg+Alt+R`): Unter dem Quelltext erscheint der Reiter **Verlauf** mit den letzten Befehlen, neueste oben. Ein Klick, die Pfeiltasten oder der Schieber wählen einen Befehl. **Das ist nur ein Blick zurück:** Register und Befehle sind die von damals, Speicher und Bild sind die von jetzt. Es wird nichts zurückgespult und nichts verändert. Der Quelltext markiert die Zeile des Befehls, der Kasten **CPU damals** zeigt die Register vor dem Befehl und was er geändert hat. **Esc** geht erst zurück zum Jetzt, dann schließt es den Rückblick; ein Schritt oder ein neuer Halt beginnt wieder beim Halt.
- **Takte** (Ansicht **Takte** in der Werkzeugleiste): Zeigt, wie viele Takte jede Routine im gelesenen Verlauf verbraucht hat (Aufrufe, Takte, Rasterzeilen zu 63 Takten, Anteil) und einen Balken mit den größten Routinen. Die Takte eines Befehls zählen zu der Routine, in der er steht. Mit **Takte an der Zeile** stehen die Takte auch im Quelltext. Der Kasten **Takte** rechts nennt die Takte seit dem vorigen Halt. Der letzte Befehl vor dem Halt zählt mit seinen Tabellentakten; Sprünge und Seitenwechsel können 1 bis 2 Takte mehr brauchen.
- **Gesperrt:** Mit VICE vor 3.10 und mit anderen Geräten (Fujisan, Xemu, MEGA65 über USB, Ultimate) sind Rückblick und Takte gesperrt und sagen, warum. Alles andere im Debugger geht wie gewohnt. Ist die Version von VICE nicht zu ermitteln, bleiben sie offen und weisen darauf hin.
- Das Zurückspulen des Programms gibt es nicht. Einen Haltepunkt auf eine Rasterzeile gibt es nur für den C64 mit VICE ab 3.10 (gemessen unter macOS; mit älterem VICE, anderen Rechnern und Geräten ist die Art gesperrt und nennt den Grund, siehe [Haltepunkte](help:breakpoints)); er hält je Bild einmal am Befehl, der in der Zeile läuft, nicht auf den Takt genau.

## Hex-Ansicht (Daten ▸ Hex)
Die Hex-Ansicht zeigt Binärdateien des Projekts nur zum Lesen. Links wählst du unter **Binärdateien** eine Datei (im Dateibaum geht auch **Als Hex ansehen (nur Lesen)**). In der Mitte stehen Adresse, Bytes und Text; die Auswahl geht mit Klick, Umschalt, Ziehen und den Pfeiltasten. Rechts zeigt **Gedeutet als** das Byte (dezimal, hex, binär), das Wort (kleines Byte vorn) und den Text, bei Programmdateien auch die Ladeadresse und die Speicheradresse der Auswahl. **Suchen** nimmt Bytes (`$A9 00`) oder Text. **16 Byte** und **8 Byte** stellen die Zeilenbreite ein. Gelesen werden höchstens die ersten 4 MiB, angezeigt 4 KB je Seite; die Knöpfe der Seitenwahl blättern. **Im Standardprogramm öffnen** übergibt die Datei an das Betriebssystem.
Die Hex-Ansicht lässt sich in ein eigenes Fenster lösen (Knopf **In eigenem Fenster öffnen** in der Kopfzeile oder Cmd/Strg+Alt+A); Datei, Seite, Auswahl und Suche ziehen mit, und ein Klick auf eine Binärdatei im Projektbaum öffnet sie dort.
