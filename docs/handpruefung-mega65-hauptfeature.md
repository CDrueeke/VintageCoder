# Gerätetests vor 0.4.0: echter MEGA65 (Hauptfeature)

Inhaber 2026-12-08: alle fünf offenen Punkte vor dem Release prüfen, die SD-Karte vorher sichern. **Das ist die Planung, keine Freigabe zum Senden.** Jeder Schritt läuft nur auf ausdrückliches Wort, vorher mit Angabe, was gesendet und geschrieben wird. Beim ersten Fehlschlag anhalten, nicht wiederholen, berichten.

Ausgeschlossen bleibt: Flashen, Core- oder ROM-Wechsel, Core-Plätze, `$D6CF`, der Befehl `!`, `mega65_ftp`, `etherload`. SD-Zugriffe nur in Block E und nur nach der Sicherung.

## Vorbereitung (einmal)

- Stand: Testpaket aus dem Commit mit den USB-/Netz-Korrekturen vom 2026-12-08 oder neuer.
- MEGA65: DIP-Schalter 2 an, `ETHLOAD.M65` auf der SD-Karte, Netzwerkkabel; für Ethernet **Shift + £** nach jedem Reset.
- USB-Kabel zum Monitor; M65Connect, `m65` und andere Terminals zu.
- In der IDE eine Maschine MEGA65 unter Einstellungen ▸ Ziele und Hardware, als Startziel gewählt. Die Zielauswahl muss den Weg nennen („(USB)“ bzw. „(Ethernet)“).
- Prüfprojekt: MEGA65, BASIC, eine Zeile `10 GOTO 10`, ohne Diskette.

## A. USB: Meldung, wenn `RUN` nicht gelesen wird (Windows)

| Nr | Tun | Gesendet | Erwartung |
|---|---|---|---|
| A1 | Gerät an `READY.`, F5 | Register lesen, anhalten, Programm und BASIC-Ende schreiben, `RUN:` in den Tastaturpuffer, weiter, Anzahl der Zeichen lesen (`$D0`) | Programm läuft, **keine** Meldung |
| A2 | ohne Reset noch einmal F5 | wie A1 (schreibt dasselbe Programm in den laufenden Rechner) | nach etwa 2 s „Programm geladen, aber nicht gestartet … `RUN` nicht gelesen“ |
| A3 | Gerät zurücksetzen, F5 | wie A1 | läuft wieder, keine Meldung |
| A4 | Zurücksetzen, F6; dann Debuggen beenden und ohne Reset erneut F6 | wie A1, dazu Haltepunkt | beim zweiten Mal dieselbe Meldung im Debugger |

## B. Ethernet: F5 aus der Oberfläche (Windows)

Maschine auf **Ethernet**, serielle Schnittstelle leer.

| Nr | Tun | Gesendet | Erwartung |
|---|---|---|---|
| B1 | „Verbindung testen“ | nichts (nur lauschen) | Gerät gefunden |
| B2 | Shift + £, F5 | Weckpaket, Echo, Programm in den Speicher, Start wie RUN (ändert kurz die ROM-Kopie im Arbeitsspeicher) | Kaltstart, Programm läuft |
| B3 | F6 | **nichts** | Meldung „Debuggen geht nur über USB“, Xemu startet nicht |

## C. Beide Wege zusammen (Windows)

Maschine auf **Ethernet**, serielle Schnittstelle zusätzlich eingetragen.

| Nr | Tun | Erwartung |
|---|---|---|
| C1 | Gerät zurücksetzen, Shift + £, F5 | Start über Ethernet wie B2 |
| C2 | Gerät zurücksetzen, F6 | Debuggen läuft von selbst über USB, Haltepunkt hält |
| C3 | Debuggen beenden, zurücksetzen, Shift + £, F5 | Ethernet geht danach noch |

## D. Vom Mac aus

| Nr | Tun | Erwartung |
|---|---|---|
| D1 | USB: Verbindung testen, F5, F6 mit Haltepunkt | wie unter Windows |
| D2, D3 | 2026-12-09 | 89d53f52 | bestanden (Inhaber, Mac, Ethernet: Gerät gefunden, F5 startet) |
| E (Hilfsprogramm `m65sd`, Schritte 1 bis 11) | 2026-12-09 | 89d53f52 | bestanden (Inhaber, Mac, Zweitkarte, Ethernet; `en0` musste angegeben werden). Schreiben und Zurücklesen in Ordnung; `kopieren` 1608 Sektoren in 35 s, `vergleichen` 0 Abweichungen (9,3 s), `einhaengen` und `DIR` zeigen die Diskette, `ersetzen` schrieb genau 1 geänderten Sektor, zweites `kopieren` 0 Sektoren. Karte unter Windows: SHA256 von `TEST.D81` gleich, übrige Dateien unverändert, `chkdsk` ohne Fehler an unseren Strukturen (Befunde nur bei den Systemdateien: Zeitstempel, und `M65OOM`: `..`-Eintrag; beides schon vorher da) |
| E (IDE) | 2026-12-09 | 89d53f52 | bestanden (Inhaber, Mac, Ethernet, Projekt mit D81-Startdiskette, F5): kopiert, hängt ein, startet. Befund: Kopieren dauert etwa 35 s ohne Fortschrittsanzeige in der IDE (Wunsch Inhaber) |
| D2 | Ethernet: „Verbindung testen“ (sendet nichts) | Gerät gefunden; sonst anhalten und Netzwerkschnittstelle klären |
| D3 | Shift + £, F5 | Programm läuft |

Linux wird nicht am Gerät geprüft; für 0.4.0 nichts darüber behaupten.

## E. Disketten über Ethernet auf die SD-Karte (zuletzt)

Ein Fehler beim Schreiben kann die Karte unbrauchbar machen. Ablauf und Schritte: [handpruefung-mega65-sd.md](handpruefung-mega65-sd.md), Schritte 1 bis 11 in dieser Reihenfolge.

1. **Sichern** (Inhaber, bei ausgeschaltetem MEGA65): ganze Karte als Abbild lesen, unter Windows z. B. mit Win32 Disk Imager („Read“). Das Abbild aufheben, bis alle Schritte bestanden sind.
2. Besser zusätzlich mit einer **Zweitkarte** prüfen, dann bleibt die benutzte Karte außen vor.
3. Schritte 1 bis 3 schreiben nichts, Schritt 4 schreibt einen freien Sektor mit seinem eigenen Inhalt, ab Schritt 5 entsteht `TEST.D81`.
4. Danach aus der IDE: Projekt mit D81-Diskette, Maschine auf Ethernet, F5 kopiert, hängt ein und startet.

## Ergebnis

| Block | Datum | Stand (Commit) | Ergebnis |
|---|---|---|---|
| A | 2026-12-08 | 58e0edd8 | A1 bis A4 bestanden (Inhaber, Windows, USB) |
| B | 2026-12-08 | 58e0edd8 | B1 bis B3 bestanden (Inhaber, Windows, Ethernet; F5 aus der Oberfläche) |
| C | 2026-12-09 | 58e0edd8 | C1 bis C3 bestanden (Inhaber, Windows, `start-mega65-hello.cmd`; Ethernet mit eingetragenem COM-Anschluss, F6 von selbst über USB, danach F5 wieder über Ethernet) |
| D1 | 2026-12-09 | 89d53f52 | bestanden (Inhaber, Mac, `start-hugo-mega65.command`, nur USB). Befund: Mac stellte 2000000 Baud nicht ein (behoben, IOSSIOSPEED); F6 bis zum Haltepunkt bei 24 KiB sehr langsam (16-Byte-Blöcke), als Einschränkung dokumentiert |
| C | | | |
| D | | | |
| E | | | |
