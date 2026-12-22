# Handprüfung 0.5.0: Projekt öffnen zeigt eine Quelldatei

Stand 2026-12-21, geschrieben gegen `merge-050`. Wunsch des Inhabers: Beim Öffnen eines Projekts zeigt der Bereich **Code** eine Quelldatei, nämlich 1. das Start-Programm, sonst 2. die zuletzt im Projekt geöffnete Quelldatei, sonst 3. die erste Quelldatei des Projekts (erstes Programm, sonst erste Quelldatei im Projektbaum). Ein Projekt ohne Quelldatei bleibt leer.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`, vorher neu bauen (Stand muss diese Änderung enthalten).
- **Start:** Schritt 1 mit `./test.sh 7` (Projekt `jumprun`, C64, mit Startparameter `--open`); die Schritte 2 bis 5 starten die App **ohne** Argument (`./start.sh` bzw. App direkt), damit kein Startparameter mitspielt.
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**.
- Notiere dir den Start-Stern im Projektbaum von `jumprun` (`jumprun.asm`) und setze ihn am Ende zurück.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | `./test.sh 7` starten (Startparameter `--open` nennt eine Datei) | Das Projekt öffnet mit genau der Datei, die `test.sh` nennt (`jumprun.asm`); der Startparameter hat Vorrang, es öffnet keine zweite Datei | ok (Mac, 2026-12-21) |
| 2 | App ohne Argument starten, auf der Startseite **Beispiel öffnen** ▸ `jumprun` (Arbeitskopie) | Der Bereich Code zeigt gleich `jumprun.asm` (mit ★ START im Projektbaum), ohne dass du eine Datei anklickst | ok (Mac, 2026-12-21) |
| 3 | Im Projektbaum eine andere Datei per Rechtsklick **Als Start-Programm** setzen (zum Beispiel unter `lib/`, nach **Als Programm aufnehmen**), Projekt schließen und aus **Zuletzt geöffnet** wieder öffnen | Die neue Start-Datei ist offen und aktiv | ok (Mac, 2026-12-21) |
| 4 | Projekt anlegen oder öffnen, das noch keine Programme hat (nur Quelldateien `a.asm`, `b.asm`), in `b.asm` arbeiten, schließen, wieder öffnen | Es öffnet `b.asm`, die zuletzt geöffnete Datei | ok (Mac, 2026-12-21) |
| 5 | Dasselbe Projekt, `b.asm` vorher löschen, wieder öffnen | Es öffnet die erste Quelldatei im Projektbaum (`a.asm`); keine Fehlermeldung | ok (Mac, 2026-12-21) |
| 6 | In den Einstellungen des Projekts (Projekt ▸ Einstellungen ▸ Erweitert) **Sitzung wiederherstellen** einschalten, zwei Dateien öffnen, schließen, wieder öffnen | Beide Reiter sind wieder da und die zuletzt aktive Datei ist aktiv (die Wiederherstellung hat Vorrang vor der Startdatei) | ok (Mac, 2026-12-21) |

Nach dem Test: Start-Programm von `jumprun` wieder auf `jumprun.asm` setzen.
