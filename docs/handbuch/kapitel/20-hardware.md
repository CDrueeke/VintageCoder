---
id: hardware
titel: Echte Hardware
reihenfolge: 20
stufe: Fortgeschritten
zeit: 45 Minuten
siehe_auch: [bauen-starten, debugger, disketten, systeme, tests]
referenz: [mega65-hardware, mega65, settings, debugger, tests]
teil: Teil V: Disketten, Systeme, Hardware
---

# Echte Hardware

**Ziel:** Du startest deine Programme nicht nur im Emulator, sondern auf einem echten **MEGA65** oder auf einem **Ultimate 64 / Ultimate II+**, und du weißt, was über welche Verbindung geht.

Dieses Kapitel gehört zur Stufe „Fortgeschritten“: Du solltest den Build eines Programms starten und es im Emulator ausführen können (siehe [Build und Starten](kapitel:bauen-starten)).

## Das brauchst du

**Für den MEGA65 über Ethernet** (Starten und Disketten):

- Core 0.96 oder neuer,
- DIP-Schalter 2 auf ON,
- die Datei `ETHLOAD.M65` im Stammverzeichnis der SD-Karte,
- ein Netzwerkkabel; MEGA65 und Rechner im selben Netz,
- für Disketten zusätzlich eine **gesicherte** SD-Karte oder eine zweite Karte.

**Für den MEGA65 über USB** (Starten und Debuggen):

- einen **im MEGA65 verbauten JTAG-Adapter** (z. B. Trenz TE0790-03),
- ein USB-Kabel zum Rechner.

> **USB braucht einen JTAG-Adapter.** Für die Anbindung per USB muss im MEGA65 ein JTAG-Adapter verbaut sein (z. B. Trenz TE0790-03). Es gelten die gleichen Voraussetzungen wie bei den offiziellen mega65-tools. Ein MEGA65 hat ab Werk keinen solchen Anschluss: Der Adapter wird auf die Stiftleiste JB1 der Hauptplatine gesteckt, dafür muss das Gehäuse geöffnet werden. **Ethernet braucht den Adapter nicht.**

**Für den Ultimate 64 / Ultimate II+:**

- ein Gerät im selben Netz, dessen Firmware die REST-Schnittstelle bietet,
- seine Adresse und, falls eingestellt, das Netzwerkpasswort.

## Überblick

Das **Startziel** eines Systems bestimmt, wohin **F5** dein Programm schickt: in den Emulator oder auf eine eingerichtete Maschine. Der Build selbst ist in beiden Fällen derselbe. Entwickle deshalb zuerst im Emulator und wechsle für die Probe auf das Gerät nur das Startziel.

| Gerät | Zielsystem | Verbindung | Starten | Debuggen |
|---|---|---|---|---|
| MEGA65 | MEGA65 | Ethernet und/oder USB | ja | nur über USB, mit Haltepunkt und Einzelschritt |
| Ultimate 64 / II+ | C64 | Netzwerk | ja (`.prg`, `.crt`) | nur Speicher, Anhalten, Fortsetzen |

VintageCoder greift beim Start der Oberfläche nicht auf deine Geräte zu. Eine Verbindung wird erst aufgebaut, wenn du testest, startest oder debuggst.

> **Info:** Die Einstellungen liegen mit dem Netzwerkpasswort in der Datei `settings.json` deines Konfigurationsordners.

## Eine Maschine anlegen

1. Öffne die Einstellungen (**⚙** oder **Cmd/Strg+Komma**) und die Seite **Ziele und Hardware**.
2. Wähle links das System (MEGA65 oder C64).
3. Klicke unter **Echte Hardware** auf **… anbinden** („MEGA65 (USB oder Ethernet) anbinden“ oder „Ultimate 64 / II+ (Netzwerk) anbinden“). *Erwartet:* Eine neue Karte für die Maschine.
4. Fülle die Felder aus (siehe unten) und klicke unten auf **Speichern**. Solange du nicht speicherst, ist alles nur ein Entwurf; **Verwerfen** nimmt ihn zurück.
5. Wähle in der Karte **Startziel** die Maschine statt „Emulator (Standard des Systems)“ und speichere. Dasselbe geht schnell über das Feld **Startziel** in der Kopfzeile.

![Einstellungen, Seite „Ziele und Hardware“ mit gewähltem MEGA65: die Karte einer angebundenen Maschine mit dem Feld „Verbindung“ auf „Automatisch (empfohlen)“, dem Schalter „Ethernet nutzen“, der seriellen Schnittstelle und dem Knopf „Verbindung testen“.](bild:einstellungen-mega65-hardware "Die Maschinenkarte eines echten MEGA65.")

## Der MEGA65

> **Info:** Die Anbindung eines echten MEGA65 ist **experimentell**: Nicht alle Wege sind am Gerät geprüft, und ein ROM- oder Core-Update kann sie stören. Geprüft wurde an einem MEGA65 R6 mit Core 0.97 und ROM 920413: Starten über Ethernet, Starten und Debuggen über USB (jeweils von Windows und vom Mac), beide Wege zusammen (von Windows) und die Übertragung von Disketten mit einer **zweiten** SD-Karte (vom Mac). Von Linux aus ist am Gerät noch nichts bestätigt.

### Was geht über welche Verbindung?

| Aufgabe am echten MEGA65 | USB | Ethernet |
|---|---|---|
| Programm laden und starten (**F5**) | ja (große Programme dauern spürbar) | ja (Fernzugriff vorher mit Shift + £ einschalten) |
| Debuggen (**F6**): Haltepunkt, Register, Einzelschritt, Speicher | ja | nein |
| Schreib-Beobachtung (Haltepunkt der Art Schreiben) | ja (langsam, per Einzelschritt) | nein |
| Diskette auf die SD-Karte kopieren, einhängen, mit Startdiskette starten | nein (zurückgestellt) | ja (nur D81, Startdiskette) |
| Verbindung testen | ja (der Monitor antwortet) | ja (hört, ob sich der MEGA65 meldet) |
| Du brauchst | **JTAG-Adapter im MEGA65** (z. B. Trenz TE0790-03), USB-Kabel und eine eingetragene serielle Schnittstelle | Core 0.96 oder neuer, DIP-Schalter 2 an, `ETHLOAD.M65` auf der SD-Karte, MEGA65 und Rechner im selben Netz; **kein JTAG-Adapter** |

**Beides zusammen:** Jede Verbindung funktioniert allein. Hast du beide eingerichtet, laufen Starten und Disketten über Ethernet und das Debuggen von selbst über USB.

### Die Felder der Maschine

| Feld | Bedeutung |
|---|---|
| Name, **Entfernen** | so heißt die Maschine in der Zielauswahl, zum Beispiel „MEGA65 (USB + Ethernet)“ |
| **Verbindung** | **Automatisch (empfohlen)**, **USB** oder **Ethernet** |
| **Ethernet nutzen (Starten und Disketten)** | nur bei **Automatisch** |
| **Serielle Schnittstelle** | der USB-Anschluss; die Liste bietet gefundene Schnittstellen an (Beispiele: `COM3`, `/dev/ttyUSB0`, `/dev/cu.usbserial-…`) |
| **Baudrate (leer = 2000000)** | leer lassen |
| **Netzwerkschnittstelle des Rechners** | z. B. `en0` (macOS) oder `eth0` (Linux), unter Windows die Nummer der Schnittstelle; oft darf das Feld leer bleiben |
| **Nach der Übertragung RUN ausführen** | aus: das Programm wird nur geladen |

Bei **Automatisch** wählt die IDE je Aktion den Weg: Starten und Disketten über Ethernet, wenn es eingeschaltet ist, sonst über USB; Debuggen über USB, wenn eine serielle Schnittstelle eingetragen ist. Maschinen, die du früher angelegt hast, behalten ihre Einstellung, bis du sie änderst oder zusammenführst (nächster Absatz). Weist die Karte auf abweichende Verbindungen je Aktion aus einer früheren Einstellung hin, räumt **Abweichungen entfernen** sie weg.

**Alte getrennte Einträge zusammenführen:** Hast du für dein Gerät noch einen Eintrag fest auf **USB** und einen fest auf **Ethernet**, bietet die Seite **Ziele und Hardware** unter den Maschinen **Zu einem Eintrag zusammenführen …** an. VintageCoder kann nicht erkennen, ob beide derselbe MEGA65 sind; das entscheidest du. Bei mehreren Einträgen wählst du die beiden aus, bei abweichenden Werten (zum Beispiel Name oder SD-Ordner), welcher gilt. Die Rückfrage nennt auch, was entfällt. Startziele, die einen der alten Einträge nennen, auch in Projekten, gelten für den gemeinsamen Eintrag; wo bisher über USB gestartet wurde, startet es danach über Ethernet. Gespeichert wird erst mit **Speichern**.

### Ethernet am Gerät vorbereiten

1. Prüfe, dass der Core **0.96 oder neuer** ist.
2. Stelle **DIP-Schalter 2 auf ON**. Er sitzt im Gehäuse auf der Hauptplatine (Schalterblock S4) und ist bei vielen Geräten ab Werk aus. Schalte den MEGA65 aus, ziehe alle Kabel, löse die drei unteren Schrauben und schiebe Schalter 2 in Richtung der Aufschrift „ON“.
3. Lege `ETHLOAD.M65` in das Stammverzeichnis der SD-Karte, falls sie dort fehlt (die Datei gehört zum offiziellen SD-Karten-Abbild).
4. Verbinde MEGA65 und Rechner mit dem Netz. Ein direktes Kabel ist am sichersten; WLAN und Firmennetze blockieren die Übertragung (IPv6 Link-Local) oft.
5. Schalte den MEGA65 ein und drücke **Shift + £**. *Erwartet:* Die Betriebsleuchte blinkt grün/gelb. Der Fernzugriff gilt nur bis zum nächsten Reset oder Ausschalten.
6. Windows: Erlaube VintageCoder in der Firewall eingehendes UDP.

> **Achtung:** Der Fernzugriff steht jedem im selben Netz offen, einschließlich der SD-Karte. Schalte ihn nicht in fremden Netzen ein.

### USB vorbereiten

1. Der JTAG-Adapter ist im MEGA65 verbaut. Richte dich beim Einbau nach der Dokumentation zum MEGA65 und zu den mega65-tools.
2. Verbinde den Adapter mit dem Rechner und schalte den MEGA65 ein.
3. Wähle in der Karte der Maschine die **Serielle Schnittstelle** aus der Liste. Erscheint keine, fehlt meist das Kabel oder der Treiber.
4. Linux: Dein Benutzer muss die Schnittstelle öffnen dürfen (Gruppe `dialout` bzw. `uucp`).
5. Schließe Programme, die dieselbe Schnittstelle belegen, zum Beispiel M65Connect, `m65` oder ein Terminal.

### Verbindung testen

1. Für Ethernet: Drücke am MEGA65 **Shift + £**.
2. Klicke in der Karte der Maschine auf **Verbindung testen**. *Erwartet:* Bei **Automatisch** werden alle eingerichteten Wege geprüft und gemeinsam gemeldet, zum Beispiel „USB: Monitor antwortet · Ethernet: …: MEGA65 im Netz gefunden (…).“

Der Ethernet-Test hört bis zu fünf Sekunden, ob sich der MEGA65 meldet; er sendet nichts.

## Übung: Hallo auf dem MEGA65

Du brauchst die eingerichtete Maschine als **Startziel** des MEGA65.

### 1. Das Assemblerbeispiel starten

1. Öffne auf der Startseite das Beispiel `hello` für den MEGA65 (`examples/mega65/hello`).
2. Über Ethernet: Drücke am MEGA65 **Shift + £**. Über USB: Der MEGA65 steht bei `READY.`.
3. Drücke **F5**. *Erwartet:* Der MEGA65 zeigt „hallo mega65!“ und zwei weitere Zeilen, im Rahmen laufen die 256 Farben als Streifen. Das Programm läuft in einer Endlosschleife.
4. Drücke den **Reset-Knopf**, bevor du erneut startest. Über Ethernet drückst du danach wieder **Shift + £**.

![Foto eines MEGA65 mit Monitor: Auf dem Bildschirm läuft das Beispiel examples/mega65/hello mit drei Textzeilen ab „HALLO MEGA65!“ und Farbstreifen oben und unten im Rahmen, davor die Tastatur des Rechners.](bild:mega65-hello-geraet "Das Beispiel hello auf dem echten MEGA65.")

### 2. Das BASIC-Beispiel starten

1. Öffne das Beispiel `hello_basic` für den MEGA65.
2. Bereite die Verbindung vor wie oben und drücke **F5**. *Erwartet:* „hallo mega65!“, der Rahmen läuft durch die 16 Farben.
3. Drücke eine Taste. *Erwartet:* Rahmen und Hintergrund werden blau, es erscheint „tschuess!“.

### 3. Mit dem Debugger anhalten (nur USB)

Für diesen Teil brauchst du den JTAG-Adapter und eine eingetragene serielle Schnittstelle.

1. Öffne wieder das Beispiel `hello` und setze den MEGA65 bis `READY.` zurück.
2. Setze in `hello.asm` einen Haltepunkt auf die Zeile `lda #$00` direkt nach `mega65_enable_vic4` (Klick in den Rand oder **F9**).
3. Drücke **F6**. *Erwartet:* Der Bereich Debug nennt „MEGA65 (Hardware, USB)“, das Programm hält am Haltepunkt (an dieser oder der folgenden Zeile).
4. Gehe mit **F10** Befehl für Befehl weiter, bis `ldz #$00` erreicht ist. Sieh im Abschnitt **Speicher** ab Adresse `$0040` nach. *Erwartet:* `00 00 01 00`, der 32-Bit-Zeiger auf `$0001_0000` in der Zeropage.
5. Gehe weiter bis hinter `stq POINTER`. *Erwartet:* `01 00 01 00`, der Zeiger wurde um eins erhöht.
6. Drücke **Alt+F5** (Weiter). *Erwartet:* Die Farbstreifen laufen.
7. Beende die Sitzung mit **Umschalt+F5**. Der Haltepunkt wird entfernt, der MEGA65 läuft weiter.

Am echten Gerät ist **genau ein Haltepunkt** möglich. Die Hardware hält **vor** dem Befehl an.

## Disketten auf dem MEGA65 (nur Ethernet)

Hat dein Projekt eine Diskette und läuft der Start über Ethernet, geht bei **F5** die **Startdiskette** auf die SD-Karte, wird in Laufwerk 8 eingehängt, und danach wird das Programm übertragen und gestartet.

Hat eine weitere Diskette im Projekt **Beim Start einlegen: 9**, geht sie mit und wird in Laufwerk 9 eingehängt (am Gerät noch nicht geprüft). Scheitert etwas mit Laufwerk 9, wird das Programm nicht gestartet, und die Meldung sagt es.

> **Achtung:** Sichere die SD-Karte vor dem ersten Versuch, am besten als ganzes Abbild (zum Beispiel mit Win32 Disk Imager oder `dd`), oder verwende eine zweite Karte. Eine zweite Karte bereitest du mit dem Formatierer des MEGA65 und den offiziellen Dateien vor, einschließlich `ETHLOAD.M65`. Eine Karte im äußeren microSD-Schacht hat Vorrang vor der inneren. Die Übertragung ist bisher nur mit einer zweiten Karte geprüft, nie mit einer täglich benutzten.

### Übung: BASIC-Beispiel von der Diskette

1. Wähle auf der Startseite beim Beispiel `hello_basic` für den MEGA65 **Kopieren …**, nenne die Kopie `hallo65` und öffne sie.
2. Klicke im Hauptbereich **Projekt** auf der Seite **Ausgabe** in der Karte **Disketten** auf den Knopf zum Erzeugen eines D81-Abbilds.
3. Drücke **F7**. *Erwartet:* Im Reiter **Ausgabe** steht eine Zeile zur Diskette `build/hallo65.d81` mit `HELLO_BASIC`.
4. Setze den MEGA65 zurück, drücke **Shift + £** und dann **F5**. *Erwartet:* Die Statusleiste zeigt „Diskette wird auf die SD-Karte kopiert: … %“ (bei 1,6 MiB etwa 35 Sekunden). Danach meldet die IDE `HALLO65.D81` auf der Karte, eingehängt, Programm gestartet, und das Programm läuft.
5. Starte nach Reset und **Shift + £** noch einmal. *Erwartet:* „war schon gleich, nichts geschrieben“; das Abbild wird nur eingehängt.

### Regeln für die SD-Karte

| Thema | Verhalten |
|---|---|
| Welche Diskette | die **Startdiskette** und die Diskette für **Laufwerk 9**; D81 (D64 am Gerät nicht geprüft) |
| Ablageort | die oberste Ebene der Karte oder der **Ordner auf der SD-Karte** aus den Einstellungen |
| Name | auf der Karte im Format 8.3. Passt der Dateiname nicht, entsteht aus den ersten vier Zeichen und vier Hexziffern ein kurzer Name, bei jedem Lauf derselbe; die Meldung nennt ihn |
| gleiche Datei vorhanden | wird nur eingehängt |
| anderer Inhalt vorhanden | Rückfrage „Diskette auf der SD-Karte ersetzen?“; erst **Ersetzen** überschreibt. Was auf dem MEGA65 in das Abbild gespeichert wurde, geht dabei verloren |
| `MEGA65.D81` | wird nie ersetzt |
| Schutz | geschrieben wird nur in die FAT32-Partition; jeder Sektor wird zurückgelesen und verglichen |

Willst du die Rückfrage nicht, schalte in den Einstellungen unter **Ziele und Hardware** beim MEGA65 **Diskette auf der SD-Karte ohne Rückfrage ersetzen** ein. Dann ist alles, was auf dem MEGA65 in diesem Abbild gespeichert wurde, beim nächsten Kopieren ohne Vorwarnung weg.

**Ordner auf der SD-Karte:** In den Einstellungen unter **Ziele und Hardware** kannst du beim MEGA65 einen Ordner eintragen, zum Beispiel `SPIELE/VC`. Die Disketten werden dorthin kopiert und von dort eingehängt. Der Ordner muss vorhanden sein (lege ihn am PC oder im Dateimanager des MEGA65 an), jede Ebene braucht einen Namen im Format 8.3, höchstens sechs Ebenen; versteckte Ordner und Systemordner gehen nicht. Am Gerät ist der Ordner noch nicht geprüft. Nach dem Freezer kann eine Diskette aus einem Ordner aus dem Laufwerk verschwunden sein, weil der MEGA65 sie dann in der obersten Ebene sucht: Starte dann neu mit **F5**.

Brichst du die Rückfrage ab, wartet der MEGA65 noch auf Daten: Drücke den Reset-Knopf. Schalte den MEGA65 während der Übertragung nicht aus.

Kann die Diskette nicht mitgehen (falsches Format, falsche Länge des Abbilds, Start über USB), wird nur das Programm übertragen, und die IDE nennt den Grund. Im Disk-Editor gibt es noch keinen Knopf zum Kopieren auf den MEGA65.

## Was beim Starten passiert

| Fall | Ablauf |
|---|---|
| Ethernet, Programm ab `$2001` | Kaltstart, dann `RUN`. Dafür wird kurz die ROM-Kopie im Arbeitsspeicher geändert; geflasht wird nichts. Danach ist der Fernzugriff aus |
| Ethernet, andere Ladeadresse | Sprung zur Adresse der SYS-Zeile, ohne den Rechner neu zu initialisieren |
| USB, Programm ab `$2001` | `RUN` wird in den Tastaturpuffer geschrieben; der MEGA65 muss dafür bei `READY.` stehen |
| USB, großes Programm | die Übertragung läuft in kleinen Blöcken; ein Programm von rund 24 KiB braucht spürbar lange (geschätzt eine halbe Minute) |
| Debuggen (**F6**) | nur über USB, überträgt nur das Programm, nie die Diskette |

Ist der MEGA65 das Startziel und nur Ethernet eingerichtet, meldet **F6**, dass Debuggen nur über USB geht. VintageCoder startet dann nicht ersatzweise den Emulator.

## Ultimate 64 / Ultimate II+

> **Info:** Die Gerätetests dieser Anbindung liefen mit einer Ultimate 64 II und der Firmware 3.14d.

### Einrichten

1. Lege unter **Ziele und Hardware** beim System C64 die Maschine an (**Ultimate 64 / II+ (Netzwerk) anbinden**).
2. Trage die **Adresse (192.168.1.50 oder host:port)** deines Geräts ein und, falls am Gerät eingestellt, das **Netzwerkpasswort (leer = keines)**. **Zeigen** blendet es ein.
3. Entscheide über die Schalter **Maschine vor der Übertragung zurücksetzen** und **Nach der Übertragung RUN ausführen**.
4. Klicke auf **Verbindung testen**. *Erwartet:* „verbunden: …“ mit Produkt, Firmware und Rechnername.
5. Klicke auf **Speichern** und wähle die Maschine als **Startziel**.

![Die Maschinenkarte „Ultimate 64“ (Ultimate 64 / II+ (Netzwerk)) mit der Adresse 192.168.1.50 als Beispiel, verdecktem Netzwerkpasswort mit dem Knopf „Zeigen“, den beiden Schaltern und den Knöpfen „Verbindung testen“ und „Entfernen“.](bild:einstellungen-ultimate "Die Maschinenkarte einer Ultimate.")

### Übung: Hallo auf dem Ultimate

1. Öffne das Beispiel `hello` für den C64 (`examples/c64/hello`).
2. Drücke **F5**. *Erwartet:* Auf dem Gerät erscheinen die Begrüßung und die 16 Farben mit Namen; die IDE meldet „… Programm gestartet (… Bytes)“.
3. Drücke am Gerät die Leertaste. *Erwartet:* Das Programm kehrt zum BASIC zurück.

### Was geht

| Aufgabe | Verhalten |
|---|---|
| Starten (**F5**) | nur C64-Programme: `.prg` und Module `.crt`. Ein Modul setzt das Gerät immer zurück und startet |
| Disketten | werden nicht übertragen |
| Debuggen (**F6**) | Abschnitte **Speicher**, **Beobachten** (ohne Register) und **Chips**, dazu Anhalten, Fortsetzen und **Aktualisieren** |
| Register, Stack, Disassembler, Haltepunkte, Snapshot | „Nicht verfügbar“ |

Gelesen wird auch bei laufendem Programm, aber nicht fortlaufend: beim Start, nach Eingaben und mit **Aktualisieren**. Das Lesen von `$D01E`, `$D01F`, `$DC0D` und `$DD0D` löscht auf dem Gerät anstehende Meldungen; die Chip-Fenster lassen diese Register aus.

> **Info:** Die Debugger-Ansicht für die Ultimate ist am Gerät noch nicht geprüft.

### Tests auf dem Gerät

Mit der Kommandozeile laufen Postfach-Tests auch auf echter Hardware (siehe [Automatisch testen](kapitel:tests)). Das Beispiel `programmtest` bringt dafür eine Testdatei mit. Arbeite in einer Kopie des Beispiels, öffne ein Terminal in ihrem Ordner und gib ein (mit der Adresse deines Geräts):

```
vcc build
vcc test programmtest_postfach.vctest --backend u64:192.168.1.50
```

`vcc` fragt vor dem Lauf auf Hardware nach; `--yes` überspringt die Frage. Das Gerät wird zurückgesetzt, lädt das Programm und startet es.

Auf dem **Ultimate 64** (nicht auf dem Ultimate II+) kann `programmtest_zyklen.vctest` außerdem Zyklen messen. Dafür muss am Gerät unter *Data Streams ▸ Debug Stream Mode* „6510 Only“ stehen. Der zweite Test dieser Datei ist absichtlich zu knapp bemessen und meldet deshalb einen Hinweis.

## Fehlerfälle

### MEGA65 über Ethernet

| Meldung (Anfang) | Abhilfe |
|---|---|
| „Kein MEGA65 im Netz gefunden“ | **Shift + £** drücken (Leuchte blinkt?), DIP-Schalter 2 prüfen, Kabel und Netz prüfen, Firewall |
| „Der MEGA65 antwortet nicht (nach … Versuchen …)“ | Fernzugriff nach jedem Reset und Ausschalten neu einschalten, Kabel prüfen |
| „ETHLOAD.M65 auf dem MEGA65 meldet sich nicht“ | Datei im Stammverzeichnis der SD-Karte? **Shift + £** |
| „Netzwerkschnittstelle „…“ nicht gefunden“ | richtige Schnittstelle eintragen oder das Feld leeren |
| „UDP-Port … nicht verfügbar“ | ein anderes Programm sucht schon den MEGA65; beenden |
| „Senden an den MEGA65 fehlgeschlagen“ | Netzwerkverbindung des Rechners prüfen |
| „Die Bestätigung des MEGA65 stimmt nicht …“ | erneut versuchen; läuft auf dem Gerät ein anderes Programm, zurücksetzen |

### MEGA65 über USB

| Meldung (Anfang) | Abhilfe |
|---|---|
| „Serielle Schnittstelle fehlt“ | in der Karte der Maschine eintragen |
| „… Schnittstelle nicht gefunden.“ | MEGA65 ein? Kabel? Portname? JTAG-Adapter verbaut? |
| „… Schnittstelle ist belegt.“ | M65Connect, `m65` oder Terminal beenden |
| „… keine Berechtigung für die Schnittstelle“ | Linux: Gruppe `dialout` bzw. `uucp` |
| „… der MEGA65-Monitor antwortet nicht.“ | richtige Schnittstelle? MEGA65 aus- und wieder einschalten |
| „… unlesbare Antwort“ | Baudrate leer lassen (2000000) |
| „Programm geladen, aber nicht gestartet: Der MEGA65 hat RUN nicht gelesen.“ | bis `READY.` zurücksetzen und erneut starten |
| „Programm geladen, aber nicht gestartet: Bei $… liegt für die CPU gerade ROM.“ | Programm ab `$2001` mit BASIC-Starter im Build erzeugen oder auf dem MEGA65 selbst starten |
| „… Debuggen geht nur über USB, nicht über Ethernet.“ | serielle Schnittstelle eintragen (JTAG-Adapter nötig) |

Schlägt der Test über USB fehl, weist die IDE zusätzlich auf den JTAG-Adapter hin.

### SD-Karte und Disketten

| Meldung (Anfang) | Abhilfe |
|---|---|
| „… FAT 1 und FAT 2 sind verschieden“ | Karte am PC reparieren (Windows `chkdsk /f`, macOS Festplattendienstprogramm „Erste Hilfe“, Linux `fsck.vfat`). Es wurde nichts geschrieben |
| „„…“ liegt schon auf der SD-Karte und hat einen anderen Inhalt“ | mit **Ersetzen** bestätigen oder die Diskette anders nennen |
| „… ist aber anders groß oder nicht zusammenhängend“ | die Datei am PC löschen oder umbenennen |
| „… gehört zum System des MEGA65“ | der Diskette einen anderen Namen geben |
| „Den Ordner „…“ gibt es nicht auf der SD-Karte“ | den Ordner anlegen oder die Angabe **Ordner auf der SD-Karte** berichtigen (leer = oberste Ebene) |
| „Auf den MEGA65 lassen sich nur D81-Abbilder legen.“ | Format der Startdiskette auf D81 stellen |
| „… kein zusammenhängender freier Platz“ oder „… kein Eintrag mehr frei“ | am PC Platz schaffen |
| „Die Diskette … geht NICHT mit“ | Verbindung auf Ethernet stellen oder den genannten Grund beheben |
| „… liest sich anders als geschrieben“ oder „SD-Karte des MEGA65: …“ | Reset-Knopf drücken, Karte am PC prüfen |

### Ultimate

| Meldung | Abhilfe |
|---|---|
| „Adresse fehlt“ | Adresse in der Karte eintragen |
| „Ultimate 64 unter …: …“ oder „keine Verbindung: …“ | Gerät eingeschaltet? Im selben Netz? Adresse richtig? |
| „Netzwerkpasswort der Ultimate fehlt oder ist falsch (403)“ | Passwort wie am Gerät eintragen |
| „Die Ultimate-Hardware spielt nur C64-Programme“ | Startziel eines anderen Systems verwenden |
| „Auf der Ultimate lassen sich nur .prg-Programme und .crt-Module starten (keine Diskette)“ | ein Programm oder Modul als Start-Programm wählen |

## Wie geht es weiter?

- Disketten einrichten: [Disketten](kapitel:disketten)
- Debugger im Einzelnen: [Der Debugger](kapitel:debugger)
- Nachschlagen: [MEGA65 am Gerät](hilfe:mega65-hardware), [MEGA65](hilfe:mega65), [Einstellungen](hilfe:settings), [Tests mit vcc test](hilfe:tests)
