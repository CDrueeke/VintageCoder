# Handprüfung MEGA65: zweite Diskette in Laufwerk 9 (dev#108)

**Stand 2026-12-22: Schritte 1 und 2 am Gerät bestanden** (Mac, Ethernet, Testkarte, Stand 60529f49): beide D81 neu angelegt, zurückgelesen, in Laufwerk 8 und 9 eingehängt; `DIR` und `DIR U9` am Bildschirm vom Inhaber bestätigt. Die Meldung der App sagt noch „am Gerät ungeprüft“. Die übrigen Schritte sind nur gegen das nachgebildete Gerät geprüft (echte Ethlets und Hilfsprogramm, nachgebildeter Hypervisor). Jeder Schritt läuft **nur auf ausdrückliches Wort des Inhabers**, mit einer **Zweitkarte** (Sicherung wie in `handpruefung-mega65-sd.md`). Beim ersten Fehlschlag anhalten.

Vorbereitung: MEGA65-Projekt (BASIC 65) mit Startdiskette D81 und einer zweiten D81 mit „Beim Start einlegen: 9“, auf der eine eigene Datei liegt. Ethernet wie in `handpruefung-mega65-ethernet.md`.

| Nr | Aktion | Erwartung |
|---|---|---|
| 1 | Reset, Shift + £, F5 | Beide Abbilder auf der Karte, Programm läuft, Meldung nennt Laufwerk 9 |
| 2 | `DIR` und `DIR U9` | Inhalt der ersten bzw. der zweiten Diskette (bleibt das Einhängen in 9 über den Kaltstart erhalten?) |
| 3 | Programm liest von `U9` und schreibt dorthin | Lesen und Schreiben gehen |
| 4 | Reset, Shift + £, F5 ohne Änderung | Keine Rückfrage zu unveränderten Abbildern; nach Schritt 3 Rückfrage zur zweiten Diskette, „Ersetzen“ stellt sie wieder her |
| 5 | Beide Abbilder geändert, F5 | Zwei Rückfragen nacheinander; vor der zweiten Antwort ist nichts geschrieben |
| 6 | Die Disketten im Projekt tauschen, F5 | Entweder läuft es, oder die Meldung nennt „schon eingehängt“ und das Programm startet nicht; nach Reset-Knopf läuft es |
| 7 | Zweite Diskette als D64 (Karte mit 2 oder 4 KB je Cluster), F5 | `DIR U9` zeigt den Inhalt |
| 8 | Nur bei Abnahme des USB-Wegs (`VC_M65_USB_DISK=1`): 1, 2 und 4 über USB | wie oben |

Nach Schritt 1 und 5 die Karte am PC mit `chkdsk` bzw. `fsck_msdos -n` prüfen.

## Ordner auf der SD-Karte

**Stand: nichts davon ist am Gerät gelaufen.** Dieselben Regeln wie oben. Vorbereitung: auf der Zweitkarte den Ordner `SPIELE/VC` anlegen (am PC), in den Einstellungen beim MEGA65 **Ordner auf der SD-Karte** = `SPIELE/VC`; in der obersten Ebene liegt eine gleichnamige D81 mit anderem Inhalt. Grundlage ist der Hypervisor-Quelltext (mega65-core, `src/hyppo/dos.asm` und `freeze.asm`), neuer als der Core 0.97 am Gerät.

| Nr | Aktion | Erwartung |
|---|---|---|
| O1 | Reset, Shift + £, F5 | Abbild in `SPIELE/VC`, Programm läuft, `DIR` zeigt die Diskette aus dem Ordner, nicht die aus der obersten Ebene |
| O2 | Danach im BASIC `DIR` der Karte bzw. eine Datei aus der obersten Ebene mit `MOUNT` | Geht wie sonst: Das Verzeichnis steht wieder oben |
| O3 | Mit zweiter Diskette (9): F5 | `DIR U9` zeigt die zweite Diskette aus dem Ordner |
| O4 | Etwas auf die Diskette speichern, Reset, F5 | Rückfrage nennt `SPIELE/VC/…`; die Datei oben bleibt unverändert |
| O5 | Freezer öffnen und zurück, `DIR` | **Vermutet:** Die Diskette aus dem Ordner fehlt oder die gleichnamige aus der obersten Ebene liegt ein. Ergebnis festhalten |
| O6 | Ordnerangabe auf einen fehlenden Ordner ändern, F5 | Meldung nennt den Ordner, nichts wird geschrieben |
| O7 | Zwei Ebenen mit Endung im Namen (`A.DIR/B`), F5 | wie O1 |
| O8 | Nur bei Abnahme des USB-Wegs: O1, O3 und O6 über USB | wie oben |

Nach O1, O3 und O4 die Karte am PC mit `chkdsk` bzw. `fsck_msdos -n` prüfen.
