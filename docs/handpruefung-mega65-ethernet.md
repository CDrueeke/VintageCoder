# Handprüfung MEGA65 über Ethernet (eigene Umsetzung)

Jeder Schritt sendet etwas an das Gerät und läuft **nur auf ausdrückliches Wort des Inhabers**, vorher mit Angabe, was gesendet wird. Beim ersten Fehlschlag anhalten.
Ausgeschlossen bleibt: Flashen, Core-/ROM-Wechsel, Core-Plätze, `$D6CF`, der Befehl „!“, SD-Zugriffe durch uns, `mega65_ftp`, `etherload`.

Voraussetzungen am Gerät: DIP-Schalter 2 an, `ETHLOAD.M65` im Stammverzeichnis der SD-Karte (kommt mit dem offiziellen SD-Karten-Abbild), Netzwerkkabel zum selben Netz wie der Rechner, Fernsteuerung mit **Shift + £** eingeschaltet (Betriebsleuchte blinkt grün/gelb; nach jedem Aus- und Einschalten und Reset neu).

| Schritt | Befehl | Was geschieht | Erwartung |
|---|---|---|---|
| 1 Lauschen | `cargo run -p vc-emu --example m65suchen -- 15 [Schnittstelle]` | nur Empfang auf UDP 4510, sendet nichts | `GEFUNDEN fe80::…` (Beacon `mega65` etwa einmal je Sekunde) |
| 2 Wecken und Ping | `… --example m65laden -- ping [Schnittstelle]` | ein Weckpaket (128 Byte, Magic `eGSKEYCODE`, Code `$8000`) an `ff02::1`; das Gerät lädt dann `ETHLOAD.M65` von **seiner eigenen** SD-Karte (nicht von uns); danach der Echo-Ethlet (1280 Byte) | „Echo-Ethlet beantwortet“; Rahmen kurz rot |
| 3 Laden | `… -- laden build/x.prg` | Programm per Speicher-schreiben-Ethlet (DMA) an die Ladeadresse, nicht gestartet | „Programm geschrieben“; mit Gerätemonitor (USB) gegenlesen |
| 4 Starten | `… -- starten build/x.prg` | wie 3, dann Sprung-Ethlet zur SYS-Adresse (ohne KERNAL-Kaltstart) | Programm läuft; Programme mit KERNAL-Aufrufen können sich abweichend verhalten |
| 5 Start wie RUN | `… -- run build/x.prg` | wie 3 (Programm ab `$2001`), dann der BASIC-Start-Ethlet: ändert kurzzeitig den BASIC-Einsprung im ROM-Abbild im Arbeitsspeicher, Kaltstart, RUN | Startbildschirm, dann läuft das Programm |

Wiederholen ohne neues Wecken: `ping-ohne-wecken` (ETHLOAD läuft schon, bis zum Reset oder Aus). Nach einem Sprung läuft ETHLOAD nicht mehr; vor dem nächsten Versuch Shift + £ neu und `ping` mit Wecken.
Gegenlesen des Speichers über Ethernet gibt es in dieser Umsetzung nicht (nur schreiben); Prüfen am Bildschirm oder über USB.

Start „wie nach RUN“ (Schritt 5, Entscheidung Inhaber 2026-12-07) schreibt in das ROM-Abbild im Arbeitsspeicher, nie in den Flash.

## Ergebnis 2026-12-07 (MEGA65 R6, Core 0.97, ROM 920413, von Windows aus, Stand aef160da)

- Schritte 1 bis 4 bestanden: Beacon empfangen, Echo beantwortet, Programm geschrieben, Sprung bestätigt; ein Testprogramm (`sei`, Schleife `inc $d020`) lief, der Rahmen flimmerte.
- DIP-Schalter 2 (Block S4, Richtung „ON“) war ab Werk **aus**; ohne ihn sendet das Gerät keinen Beacon und die Betriebsleuchte blinkt nach Shift + £ nicht.
- Windows: eingehendes UDP muss für das Programm in der Firewall erlaubt sein.
- Der Bildschirm zeigt nach dem Sprung wirre Zeichen: Ohne Kaltstart bleibt die Bildumgebung so, wie ETHLOAD sie hinterlässt. Programme, die den Bildschirm nicht selbst einrichten, brauchen den Start „wie nach RUN“ (offen).
- BASIC-Programme (ohne SYS-Zeile) werden geschrieben, aber nicht gestartet.
- Vom Mac aus noch nicht bestätigt (dort kam vor dem Einschalten des DIP-Schalters nichts an). Überholt: Am 2026-12-09 vom Mac aus bestätigt (Gerät gefunden, F5 startet), siehe handpruefung-mega65-hauptfeature.md.
- Nachtrag, Stand 40e09b9c: Schritt 5 (Start wie nach RUN) bestanden. `hello_basic` lief nach dem Kaltstart mit sauberem Bild, Text und laufenden Rahmenfarben (so gewollt).
