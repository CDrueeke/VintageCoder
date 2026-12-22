# Handprüfung 0.5.0: Denise als C64-Startziel (dev#118)

Stand 2026-12-19, geschrieben gegen `claude/0.5.0` (Kopf `2f88493f`). Quellen: Hilfe „Emulatoren“ (Abschnitt „Denise (C64, nur Starten)“), „Build und Starten“, „Debugger“, Handbuch Kapitel 00, 08, 09 und 19, `data/emulators/catalog.json`, `data/args/denise.json`, `crates/vc-i18n/catalog/de/launch.ftl`, Ablauftest `ui/tools/e2e-denise.mjs`, Commits `ca093a69` (Denise als Startziel, dev#118), `0a78f3b9` (Startdiskette immer mit `-attach8`, PRG und `-autostart-prg`, dev#147), `16761076` (Debuggen nur mit einem Startziel, das es kann), `9af0e956` (Videonorm in den Projekteinstellungen). `FEATURES.md` führt Denise als `EMU-DENISE`, Stufe Beta. Noch nichts davon ist von Hand geprüft.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 7` (Prüfpunkt 7: Projekt `projekte/jumprun`, C64, öffnet `jumprun.asm`; die selbstlaufende Demo „Hugo & Gumbo“). Für Teil D (Diskette) zusätzlich `./test.sh 3` (Projekt `prallball`, Ansicht Disk; `prallball.vcprj` hat einen Abschnitt `disk`). Für Teil E (Eingabe) `./test.sh 6` (Projekt `muenzpfad`; Joystick in Port 2, Tasten Z, X, Leertaste, Q, A laut `README.md` des Projekts).
- **Was `<n>` bedeutet:** `test.sh` kennt 1 bis 9; jede Zahl ist ein Projekt mit einer beim Start geöffneten Datei oder Ansicht: 1 `randtest` (`graphics/level.vcscreen`), 2 `hello-m65` (`hello.asm`), 3 `prallball` (Ansicht Disk), 4 `muenzpfad` (`graphics/hg.vctiles`), 5 `muenzpfad` (`graphics/hero_base.vcsprite`), 6 `muenzpfad` (`muenzpfad.asm`), 7 `jumprun` (`jumprun.asm`), 8 `hello-c128` (`hello.asm`), 9 `hello-pet` (`hello.asm`).
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**; `test.sh` bricht sonst ab.
- **Stand der Handtest-App:** `start.sh` nennt „Stand 027ff236“, also 104 Commits vor `2f88493f`. **Denise** (`ca093a69`, `0a78f3b9`, `16761076`) ist darin **nicht enthalten**. Baue die Handtest-App vor dieser Liste neu.
- **Denise selbst:** Version 3.0 (nur diese ist gemessen; es gibt keine Versionssperre). Auf dem Mac sucht VintageCoder unter `/Applications/denise.app`; sonst trägst du den Pfad ein oder lässt suchen. Das Flatpak (Linux) findet VintageCoder nicht von selbst: Startskript mit `flatpak run` eintragen. Unter Windows lädt VintageCoder Denise **auf Klick** portabel (Knopf **Portabel installieren**); das ist ein Download, den nur du auslöst.
- **VICE** (`x64sc`) muss ebenfalls da sein; für Teil C braucht F6 ein anderes Startziel.
- Denise legt seine eigenen Einstellungen selbst ab; VintageCoder ändert sie nicht.

## Teil A: Auswahl

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | `./test.sh 7`. In der Kopfzeile das Feld **Startziel** (mit „C64 · VICE x64sc“) anklicken | Menü der Startziele. Es nennt den Emulator (VICE) und zusätzlich **Denise**; das Häkchen steht am aktuellen Ziel (VICE). Denise trägt die zweite Zeile „kein Debuggen“ | ok (Mac, 2026-12-21) |
| 2 | Denise wählen | Häkchen wechselt zu Denise; das Menü liegt ganz im Fenster, auch bei 900 × 600 | ok (Mac, 2026-12-21) |
| 3 | Menü bei Fenster 900 × 600 und Zoom 1,5 | Nichts abgeschnitten, nichts ragt über den Fensterrand | ok (Mac, 2026-12-21) |
| 4 | Ein anderes Projekt mit anderem System als C64 (z. B. `./test.sh 8`, C128) | Das Startziel-Menü bietet **kein** Denise an (Denise gilt nur für C64) | ok (Mac, 2026-12-21) |
| 5 | Einstellungen (Zahnrad oder **Cmd/Strg+Komma**) ▸ **Ziele und Hardware** ▸ System C64 ▸ Karte **Emulatoren** ▸ **Emulator hinzufügen …** | Die Auswahl der Art nennt **Denise**; nach dem Hinzufügen gibt es eine Karte mit der Art „Denise“ | ok (Mac, 2026-12-21) |
| 6 | Karte ansehen | Sie meldet, ob Denise gefunden wurde. Fehlt Denise, nennt sie die Schritte; unter Windows steht der Knopf **Portabel installieren (3.0 …)** | ok (Mac, 2026-12-21) |
| 7 | Denise als **Standard-Emulator** setzen | Möglich; VICE bleibt trotzdem der Standard **neuer** Projekte | ok (Mac, 2026-12-21) |
| 8 | Startziel eines Projekts wieder auf VICE stellen | Häkchen am Emulator VICE | ok (Mac, 2026-12-21) |

## Teil B: Start

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 9 | Startziel Denise, `jumprun`: **F5** | Build, dann öffnet sich das Denise-Fenster. Die Ausgabe nennt: „Denise braucht, bis das Programm läuft, einige Sekunden bis rund eine halbe Minute, von einer Diskette länger (gemessen mit Denise 3.0); bis dahin zeigt das Fenster nur den BASIC-Anfangsbildschirm.“ | ok (Mac, 2026-12-21) |
| 10 | Warten | Bis das Programm läuft, zeigt das Fenster den BASIC-Anfangsbildschirm; dann beginnt die Demo (Titelbild, vier Bilder, Finale, wieder von vorn; Musik) | ok (Mac, 2026-12-21) |
| 11 | In der Kopfzeile ansehen | **Starten** ist zu **Beenden** geworden (Quadrat, rot, `⇧F5`); **Debuggen** ist gesperrt | ok (Mac, 2026-12-21) |
| 12 | **Umschalt+F5** | Denise geht zu; Kopfzeile wie vor dem Start | ok (Mac, 2026-12-21) |
| 13 | **F5** nochmals, Denise-Fenster stehen lassen, **F5** noch einmal | **Starten** ist gesperrt, solange das Programm läuft (Grund im Tooltip); es gibt keine zwei Denise-Fenster | ok (Mac, 2026-12-21) |
| 14 | Menü **Projekt** ▸ „Aktive Datei starten“ (**Alt+Umschalt+F5**) | Startet die aktive Datei in Denise | ok (Mac, 2026-12-21) |
| 15 | Denise nicht installiert (Pfad leer oder falsch, nur wenn herstellbar) | Meldung „Denise wurde nicht gefunden. Installiere es oder trage den Pfad des Programms unter Einstellungen ▸ Ziele ein.“ mit Hinweis; es startet **nie still** ein anderer Emulator. Unter Windows zusätzlich „… kannst du Denise auf Klick portabel installieren.“ | ok (Mac, 2026-12-21) |

## Teil C: Videonorm und Debuggen

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 16 | Projekteinstellungen (Bereich **Projekt** ▸ Einstellungen): Videonorm PAL oder NTSC wählen, **F5** | Denise bekommt die Videonorm aus dem Projekt (nicht aus den Startparametern) | ok (Mac, 2026-12-21) |
| 17 | In der Karte **Denise** unter **Startparameter** Gruppe **Bild**: ein VIC-II-Modell wählen, das nicht zur Videonorm des Projekts passt (z. B. `VIC-II 6567R8 (NTSC)` bei PAL), **F5** | Das Modell wird **nicht** gesetzt; die Ausgabe sagt: „Das VIC-II-Modell … passt nicht zur Videonorm … des Projekts und wird nicht gesetzt: die Videonorm des Projekts gilt.“ | ok (Mac, 2026-12-21) |
| 18 | Zwei VIC-II-Modelle zugleich einschalten | Sie schließen sich aus (Konflikt laut `data/args/denise.json`); wie die Oberfläche das zeigt, ist nicht beschrieben, Beobachtung notieren | ok (Mac, 2026-12-21) |
| 19 | **F6** mit Denise als Startziel | Startet nichts, meldet den Grund; der Knopf **Debuggen** ist gesperrt, Tooltip nennt den Grund | ok (Mac, 2026-12-21) |
| 20 | Bereich **Debug** ohne Sitzung | **Debuggen starten** ist aus; darunter steht „Mit dem Startziel „Denise“ kannst du nicht debuggen. Wähle in der Kopfzeile ein anderes Startziel.“ | ok (Mac, 2026-12-21) |
| 21 | Startziel auf VICE stellen, **F6** | Debuggen geht wieder (VICE) | ok (Mac, 2026-12-21) |
| 22 | **Einlegen** im Disk-Editor, Projektbild und Tests mit Startziel Denise | Sie nehmen **VICE**, nicht Denise | ok (Mac, 2026-12-21) |

## Teil D: Diskette

`./test.sh 3` (`prallball`, hat eine Diskette). Startziel Denise.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 23 | **F5** | Die Startdiskette liegt in **Laufwerk 8**, das Programm (PRG) startet von dort (immer mit `-attach8`, PRG und `-autostart-prg`). Es dauert **länger** als ohne Diskette | ok (Mac, 2026-12-21) |
| 24 | Zwei oder mehr Disketten im Projekt | Weitere Disketten kommen in die Laufwerke 9 bis 11. Es läuft immer **ein** Programm je Start | ok (Mac, 2026-12-21) |
| 25 | Start-Programm ist kein PRG (nur wenn herstellbar) | Meldung „Denise startet von der Diskette nur ein PRG: „…“ ist keins. Starte ein PRG oder nimm die Diskette aus den Projekteinstellungen.“ Es startet nichts anderes | ok (Mac, 2026-12-21) |

## Teil E: Tastatur und Joystick (nur Beobachtung)

Für Tastatur und Joystick in Denise gibt es in Handbuch, Hilfe und Katalog **keine** Aussage. Die Schritte halten nur fest, was du siehst; sie haben kein Soll.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 26 | `./test.sh 6` (`muenzpfad`), Startziel Denise, **F5**. Im Denise-Fenster die Tasten **Z**, **X** (laufen), **Leertaste** (springen), **Q**, **A** (Leiter) drücken | Beobachten: Reagiert das Spiel? | ok (Mac, 2026-12-21; Beobachtung: Spiel reagiert wie erwartet) |
| 27 | Joystick in Port 2 (am Rechner angeschlossen oder in Denise zugewiesen) | Beobachten: Reagiert das Spiel? Welche Belegung braucht Denise? | ok (Mac, 2026-12-21; Beobachtung: Spiel reagiert wie erwartet) |
| 28 | Eingabe bei Tastatur QWERTZ (deutsch) | Beobachten: Stimmt die Belegung der Buchstaben? | ok (Mac, 2026-12-21; Beobachtung: Spiel reagiert wie erwartet) |

## Was ausdrücklich nicht dazugehört

- **Kein Debuggen mit Denise.** Der Denise-Debugger ist nach Auftrag Sache von 0.6.0. Das Repository sagt dazu nur: Denise kann nur starten; Debuggen geht mit VICE (Hilfe „Emulatoren“, Änderungsliste). Prüfe hier **nicht**, ob Haltepunkte, Register, Speicher oder Bild des Emulators mit Denise gehen.
- **Kein Test über Denise** (Testläufe mit Denise sind im Katalog ausgeschlossen: `"test": false`).
- **Keine Bilder des Emulators** im Bereich Debug (`image_on_halt`, `live_image` sind `false`).
- **Keine Versionssperre.** Es gibt keine Mindestversion; gemessen ist nur Denise 3.0.
- **Nur C64.** Kein C128, Plus/4, VC-20, PET, MEGA65 oder Atari.
- **`<Abbild>:position` als Startweg** gibt es nicht mehr (`0a78f3b9`: blieb unter Windows bei größeren Programmen bei „LOADING“ stehen).

## Nicht belegt, bitte klären

- **Tastatur und Joystick in Denise** (Teil E): Ob und wie sie gehen, ist in den Unterlagen nicht beschrieben; Schritte 26 bis 28 sind Beobachtungen.
- **Der Denise-Debugger in 0.6.0:** Die Zuordnung stammt aus dem Auftrag; im Repository steht sie nicht (nur „Denise kann nur starten“).
- **„Einlegen“ im Disk-Editor** (Schritt 22): Die Hilfe sagt nur, dass VICE genommen wird; wie sich das in der Oberfläche zeigt (Meldung oder nicht), ist nicht beschrieben.
- **Windows und Linux:** Ablauf und Pfade nur laut Hilfe („Portabel installieren“, Flatpak); wie das Handtest-Paket dort gestartet wird und was `<n>` dort bedeutet, ist nicht beschrieben (`test.sh` ist ein Mac-Skript).
- **Schritt 13:** Dass **Starten** bei laufendem Programm gesperrt ist, folgt aus der Lauf-Gruppe (DESIGN 11.28: bei laufendem Programm wird **Starten** zu **Beenden**), nicht aus einer Denise-eigenen Aussage. Ein zweites Denise-Fenster wäre ein Fehler.
- **Schritt 14, 15:** Gelten aus der allgemeinen Lauf-Gruppe und aus `launch.ftl`; an Denise nicht eigens beschrieben.
- **Reservierte Startparameter:** `data/args/denise.json` führt unter `reserved` Optionen wie `-attach8` und `-autostart-prg`, die VintageCoder selbst setzt; wie die Oberfläche einen Versuch zeigt, sie zusätzlich einzutragen, ist nicht beschrieben.
