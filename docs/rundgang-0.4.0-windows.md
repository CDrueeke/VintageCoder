# Rundgang 0.4.0 unter Windows

Der Mac-Rundgang (`rundgang-0.4.0.md`) ist abgeschlossen. Hier steht nur, was unter Windows anders sein kann oder seit dem Mac-Rundgang geändert wurde. Eigene Einstellungen und Projekte bleiben unberührt (umgelenkter Benutzerordner, Wegwerfkopien).

Bei jedem Punkt reicht „ok“ oder ein Satz, was nicht stimmt, gern mit der Nummer.

## A. Start und Projekt

- [x] W1. „Neues Projekt“ anlegen, Ordner mit Umlaut im Namen; F5 startet im Emulator.
- [x] W2. Projekt umbenennen (mit Umlaut): Ordner und Projektdatei heißen neu.
- [x] W3. Projektpaket sichern, öffnen und auf das Fenster ziehen.
- [x] W4. `windows1252.txt` und `mit-bom.asm` öffnen: Umlaute stimmen, kein sichtbares Zeichen am Anfang.

## B. Seit dem Mac-Rundgang geändert

- [x] W5. Projekt ▸ Einstellungen ▸ Erweitert: kein Abschnitt „Quellgruppen“ mehr; „Weitere Programme“ nennt `#include`.
- [x] W6. BASIC-Projekt, zweite `.bas`-Datei offen: F5 und F7 nehmen das Start-Programm; Alt+Umschalt+F7 baut die offene Datei.
- [x] W7. Projekt mit Diskette und einem weiteren Programm, das nicht darauf steht: Alt+Umschalt+F7 auf diesem Programm schreibt keine Diskette.
- [x] W8. BASIC-Projekt für den MEGA65 ohne Diskette: Ladeadresse `$2001`, Start in Xemu (Issue 24).

## C. Oberfläche

- [x] W9. Datei aus dem Projektbaum in den Editor, auf eine Diskette und in einen Grafik-Editor ziehen.
- [x] W10. Disk-Editor: Datei hineinlegen und mit Entf löschen, Rückgängig holt sie zurück.
- [x] W11. F5 mit Diskette: VICE lädt das Programm von der Diskette; Atari mit Altirra startet.

## D. MEGA65 mit Xemu (Punkte 34 bis 36 des Rundgangs)

- [x] 34. Hugo & Gumbo für den MEGA65: F5 startet das Spiel in Xemu.
- [x] 35. F6 (Debugger) mit Haltepunkt, dann Weiter: Xemu bleibt offen.
- [x] 36. Mit den Open-ROMs: F5 mit einem Assembler-Programm mit `SYS`-Zeile startet es.

## Nicht in diesem Rundgang

Echte Geräte nur einzeln und nur auf Wort. Die Versionsnummer in der App ist noch die alte.

## Tastenkürzel (2026-12-08, Stand 58e0edd8, echte Tastatur)

- [x] F7, F5, F6, F10 (ein Schritt je Druck), Umschalt+F5
- [x] Fokus außerhalb des Editors: F7, Strg+Alt+0, Alt+F8
- [x] Alt+Umschalt+F7, Strg+S
- [x] AltGr-Zeichen; Strg+C, V, Z je einmal
- [x] Strg+Umschalt+W; ohne Projekt F5 und Strg+R ohne Wirkung

Belege: W1 bis W11 und 35 laut Windows-Sitzung auf 769c66b7 (Kürzel danach mit 58e0edd8 bestätigt), 34 und 36 auf 58e0edd8, W3 vom Inhaber.
