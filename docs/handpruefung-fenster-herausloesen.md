# Handprüfung 0.5.0: Fenster herauslösen (dev#116)

Stand 2026-12-19, geschrieben gegen `claude/0.5.0` (Kopf `2f88493f`). Quellen: `DESIGN.md` (Abschnitt „Zusatzfenster“, „Code-Fenster“, „Debugger-Fenster“, 13, 14, 17), Hilfe „Editor“, „Sprite-Editor“, „Debugger“, Handbuch Kapitel 09 und 13, Texte in `crates/vc-i18n/catalog/de/ui.ftl` (Abschnitte „Zusatzfenster“ und „Code-Fenster“). Noch nichts davon ist von Hand geprüft.

Gemeint sind: das **Hilfefenster**, die **acht Editorfenster** (Sprite-Editor, Zeichensatz-Editor, Tile-Editor, Map-Editor, Bildschirm-Editor, Palette-Editor, Tracker, Disk-Editor), das **Code-Fenster** und das **Debugger-Fenster**. Projekt, Hex, Speicher und Register lassen sich nicht lösen (kein Knopf, kein Griff).

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 7` (Prüfpunkt 7: Projekt `projekte/jumprun`, C64, öffnet `jumprun.asm`). `jumprun` hat Dateien für Sprite-Editor, Zeichensatz-Editor, Tile-Editor, Bildschirm-Editor und Tracker. Für den Disk-Editor zusätzlich `./test.sh 3` (Projekt `prallball`, Ansicht Disk). Für Palette-Editor und Map-Editor siehe „Nicht belegt“.
- **Was `<n>` bedeutet:** `test.sh` kennt 1 bis 9; jede Zahl ist ein Projekt mit einer beim Start geöffneten Datei oder Ansicht: 1 `randtest` (`graphics/level.vcscreen`), 2 `hello-m65` (`hello.asm`), 3 `prallball` (Ansicht Disk), 4 `muenzpfad` (`graphics/hg.vctiles`), 5 `muenzpfad` (`graphics/hero_base.vcsprite`), 6 `muenzpfad` (`muenzpfad.asm`), 7 `jumprun` (`jumprun.asm`), 8 `hello-c128` (`hello.asm`), 9 `hello-pet` (`hello.asm`).
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q** (unter Windows und Linux mit dem Beenden-Befehl der Oberfläche); `test.sh` ist ein zsh-Skript für den Mac. Auf Windows und Linux startest du die dortigen Handtest-Pakete von Hand; der Aufruf ist in diesen Unterlagen nicht beschrieben.
- **Stand der Handtest-App:** `start.sh` nennt „Stand 027ff236“, also 104 Commits vor `2f88493f`. Das Code-Fenster (E3a), das Ziehen von Reitern (E3b) und das Debugger-Fenster (E3c) sind darin **nicht** enthalten. Die Hilfe im Fenster (E1) und die Medien-Editoren in eigenen Fenstern (E2) sind enthalten. Baue die Handtest-App vor Teil D bis F neu.
- Prüfe nur an **Kopien**: Du speicherst Dateien in den Editorfenstern. `projekte/` der Handtest-App ist schon eine Kopie.
- Jede Plattform braucht einen eigenen Durchgang (Teil G). Auf dem Mac reicht für Teil A bis F **ein** Durchgang; Windows und Mint wiederholst du mit den Schritten, die in Teil G stehen.

## Teil A: Hilfefenster

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | **F1** (oder Menü **Hilfe**) | Die Hilfe öffnet im Hauptfenster | ok (Mac, 2026-12-21) |
| 2 | **Cmd/Strg+Alt+A** (oder Knopf „In eigenem Fenster öffnen“, oder die Überschrift **Hilfe** mit der Maus aus dem Fenster ziehen) | Beim Ziehen zeigt der Kopf „Loslassen: eigenes Fenster“; **Esc** bricht ab, ohne etwas zu ändern. Loslassen öffnet ein eigenes Fenster unter dem Zeiger | ok (Mac, 2026-12-21) |
| 3 | Hauptfenster danach ansehen | Statuszeile rechts „1 Fenster“ mit Menü (Fenster zeigen, ins Hauptfenster holen) | ok (Mac, 2026-12-21) |
| 4 | Hilfefenster ansehen | Keine Hauptnavigation, kein Projektbaum, keine Statuszeile. Kleinste Größe 420 × 360. Am Mac ist die obere Leiste die Titelleiste (ziehbar, links Platz für die Fensterknöpfe); unter Windows und Linux die Titelleiste des Systems ohne Menüleiste | ok (Mac, 2026-12-21) |
| 5 | Ein Thema lesen, **F1** im Hauptfenster ohne Wort unter dem Cursor (dev#156: **F1 auf einem Wort** lässt den Fokus im Editor, das Fenster bleibt, wo es ist) | Das Hilfefenster kommt nach vorn; es öffnet keine zweite Hilfe | ok (Mac, 2026-12-21) |
| 6 | **Esc** im Hilfefenster | Schließt das Fenster **nie** (schließt nur ein Menü oder Ähnliches) | ok (Mac, 2026-12-21) |
| 7 | Sprache und Farbschema im Hauptfenster umschalten; Zoom (**Cmd/Strg+Plus**) | Gilt auch im Hilfefenster | ok (Mac, 2026-12-21) |
| 8 | Knopf **Ins Hauptfenster** (unter 480 px Breite nur das Symbol) oder **Cmd/Strg+Alt+A** im Fenster | Die Hilfe ist wieder im Hauptfenster; das Zusatzfenster ist weg | ok (Mac, 2026-12-21) |
| 9 | Hilfe wieder lösen, dann den **Schließen**-Knopf des Fensters | Das Fenster schließt; die Hilfe erscheint **nicht** von selbst im Hauptfenster. Statuszeile ohne „n Fenster“ | ok (Mac, 2026-12-21) |
| 10 | Hilfe wieder öffnen | Thema, Zurück-Weg, Suche und Rollstand sind noch da | ok (Mac, 2026-12-21) |

## Teil B: Die acht Editoren

Je Editor dieselben Schritte. Ansicht öffnen (Grafik ▸ …, Musik, Daten ▸ Disk) und eine Datei laden:

| Editor | Datei in `jumprun` | Fenstertitel (Katalog) |
|---|---|---|
| Sprite-Editor | `graphics/hero_base.vcsprite` | `VintageCoder · Sprite-Editor · hero_base` |
| Zeichensatz-Editor | `graphics/chars.vcchar` | `… Zeichensatz-Editor …` |
| Tile-Editor | `graphics/hg.vctiles` | `… Tile-Editor …` |
| Bildschirm-Editor | `graphics/title.vcscreen` | `… Bildschirm-Editor …` |
| Tracker | `music/tune.vcsong` | `… Tracker …` |
| Disk-Editor | (`./test.sh 3`, `prallball`) | `… Disk-Editor …` |
| Map-Editor, Palette-Editor | keine Datei in den Handtest-Projekten | `… Map-Editor …`, `… Palette-Editor …` |

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 11 | In der Kopfzeile ② des Editors: ganz rechts hinter dem Trennstrich der Knopf „In eigenem Fenster öffnen“ | Er steht dort bei **jedem** der acht Editoren; er wandert nie ins Menü „⋯“ | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 12 | Knopf drücken | Neues Fenster mit der Datei; Rückgängig-Verlauf und ungespeichert-Punkt bleiben. Titel `VintageCoder · <Editor> · <Name>`. Kleinste Größe 640 × 480; am Mac ist die obere Zeile die Titelleiste | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 13 | Hauptfenster ansehen | An der Stelle des Editors steht der Kasten „<Name> ist in einem eigenen Fenster“ mit dem Text zur Bearbeitung dort und dem Knopf **Fenster zeigen** | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 14 | **Fenster zeigen** | Holt das Zusatzfenster nach vorn | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 15 | Im Projektbaum eine Datei **derselben Art** anklicken | Sie öffnet im Zusatzfenster, das nach vorn kommt | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 16 | Im Zusatzfenster eine Änderung machen, **Cmd/Strg+S** | Datei gespeichert (Punkt weg). Kürzel für die Datei (Speichern, Rückgängig, Zwischenablage, Exportieren, Ansicht) wirken im Fenster | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 17 | **Exportieren …** im Zusatzfenster | Der Dialog erscheint **in diesem Fenster** | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 18 | Alternative Wege zum Lösen: **Cmd/Strg+Alt+A**; Überschrift (Art-Marke und Name) mit der Maus ab etwa 8 px aus dem Fenster ziehen | Beim Ziehen „Loslassen: eigenes Fenster“, **Esc** bricht ab | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 19 | Änderung machen, ohne zu speichern; im Hauptfenster **F5** | Speichert aus dem Editorfenster zuerst nur dessen Datei (und wie immer die Quelltexte); Build und Start laufen im Hauptfenster | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 20 | Änderung machen; **Cmd/Strg+Alt+S** (Alle speichern) im Hauptfenster | Speichert alles: Code-Reiter, Editoren im Hauptfenster und alle Editorfenster | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 21 | Änderung machen, ungespeichert lassen; im Hauptfenster **Cmd+Q** (oder Projekt wechseln) | Die Rückfrage nennt die ungespeicherte Datei mit dem Namen ihres Fensters | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 22 | Dieselbe ungespeicherte Datei im Projektbaum umbenennen, verschieben oder löschen | Gesperrt, solange die Datei in einem Zusatzfenster ungespeichert ist | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 23 | **Ins Hauptfenster** (oder **Cmd/Strg+Alt+A** im Fenster) | Der Editor ist wieder im Hauptfenster, ungespeicherter Inhalt bleibt erhalten, das Zusatzfenster weg | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 24 | Erneut lösen, dann den **Schließen**-Knopf des Zusatzfensters | Inhalt geht ans Hauptfenster zurück (nichts geht verloren); das Hauptfenster zeigt ihn **nicht** von selbst | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 25 | Zwei Editoren zugleich lösen (z. B. Sprite-Editor und Tracker) | Je Art genau ein Fenster; Statuszeile „2 Fenster“ | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 26 | Im Disk-Editor-Fenster (`./test.sh 3`): Datei aus dem **Projektbaum des Hauptfensters** auf den Hinweis „Disk-Editor ist in einem eigenen Fenster“ ziehen | Datei kommt auf die dort offene Diskette (laut Meldung „… (noch nicht gespeichert)“) | Wunsch statt Fehler: direkt ins Disk-Fenster ziehen geht nicht, nur auf den Hinweis im Hauptfenster (dev#157) |
| 27 | Datei aus Finder oder Explorer auf das Disk-Fenster ziehen | Wird auf die Diskette gelegt | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |
| 28 | Cmd/Strg+Alt+A in **Projekt**, **Hex**, **Speicher**, **Register** | Meldung „Diese Ansicht lässt sich nicht in einem eigenen Fenster öffnen …“; kein Knopf, kein Griff | übersprungen (überholt durch E4); Projekt nicht lösbar: ok |
| 29 | Geführte Tour starten (Menü **Hilfe**) | Die Tour holt die Editoren ins Hauptfenster zurück | ok (Mac, 2026-12-21; 11–25 am Sprite-Editor) |

## Teil C: Code-Fenster (E3a und E3b)

`./test.sh 7`, Bereich **Code**. Öffne zwei Quelltexte (z. B. `jumprun.asm` und `hal_c64.asm`) in Reitern.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 30 | **Cmd/Strg+Alt+A** auf dem aktiven Reiter (oder Knopf „In eigenem Fenster öffnen“ rechts in der Reiterleiste, oder Eintrag im Kontextmenü des Reiters) | Das Code-Fenster öffnet mit dem Reiter; Meldung „… im Code-Fenster geöffnet“. Der Reiter ist im Hauptfenster weg | ok (Mac, 2026-12-21) |
| 31 | Code-Fenster ansehen | Oben Reiterleiste (am Mac Titelleiste, links Platz für Fensterknöpfe), darunter ein oder zwei Editorhälften, unten eine **Fußzeile** (26 px): `Zeile 40, Spalte 9`, Sprache und Dialekt, Zeilenende, Kodierung (`UTF-8`); rechts die Zahl der **Probleme** und der Stand des Builds. Kein Projektbaum, keine Ablage, kein Panel. Vorgabe 900 × 700, kleinste Größe 480 × 360. Titel „VintageCoder · Code“ | ok (Mac, 2026-12-21) |
| 32 | Fenster auf 480 × 360 und auf unter 600 px Breite ziehen | Fußzeile in kurzer Fassung: nur `40:9`, Sprache und Probleme; nichts abgeschnitten (auch mit Zoom 1,5) | ok (Mac, 2026-12-21) |
| 33 | Text im Code-Fenster ändern (ungespeichert), Cursor setzen, Haltepunkt setzen | Alles gilt wie im Hauptfenster; Text, Auswahl, Rückgängig-Verlauf, ungespeichert-Punkt, Haltepunkte und Lesezeichen kamen beim Umzug mit | ok (Mac, 2026-12-21) |
| 34 | Im Projektbaum die Datei anklicken, die im Code-Fenster liegt | Sie öffnet **dort**, das Code-Fenster kommt nach vorn („Öffnen folgt dem Besitzer“) | ok (Mac, 2026-12-21) |
| 35 | Im Projektbaum eine Datei ohne Besitzer öffnen | Sie öffnet in dem Fenster, das zuletzt den Fokus hatte; Hinweis „<Name> im Code-Fenster geöffnet“ bzw. „… im Hauptfenster geöffnet“. Mediendateien öffnet immer das Hauptfenster | ok (Mac, 2026-12-21) |
| 36 | Reiter mit der Maus **ziehen**: über die Leiste hinaus nach außerhalb des Fensters, dann loslassen | Ab 6 px Weg wird gezogen; innerhalb der Leiste ordnet er um. Außerhalb zeigt der Reiter einen gestrichelten Rahmen, daneben „Loslassen: eigenes Fenster“ (Hauptfenster) bzw. „Loslassen: ins Hauptfenster“ (aus dem Code-Fenster); beim letzten Reiter „… das Code-Fenster schließt sich“. **Esc** bricht ab ohne Meldung | ok (Mac, 2026-12-21) |
| 37 | Zweiten Reiter ebenfalls ins Code-Fenster; dann **Cmd/Strg+Alt+A** dort | Der aktive Reiter wandert zurück ins Hauptfenster („… ist jetzt im Hauptfenster“) | ok (Mac, 2026-12-21) |
| 38 | Schreibgeschützten Reiter versuchen zu lösen (Systembibliothek, erzeugte Datei) | Meldung „Dieser Reiter ist schreibgeschützt und bleibt, wo er ist“ | ok (Mac, 2026-12-21) |
| 39 | Letzten Reiter im Code-Fenster wegholen | Das Code-Fenster schließt sich selbst | ok (Mac, 2026-12-21) |
| 40 | Code-Fenster mit Reitern, **Schließen**-Knopf des Fensters | Alle Reiter gehen ins Hauptfenster, ungespeichert bleibt ungespeichert | ok (Mac, 2026-12-21) |
| 41 | Alle Text-Reiter im Code-Fenster, Hauptfenster ansehen | Das Dokumentenfeld zeigt „n Dateien sind im Code-Fenster“ mit **Fenster zeigen** und **Alle Reiter ins Hauptfenster** | ok (Mac, 2026-12-21) |
| 42 | **F5**, **F6**, **F7** im Code-Fenster | Speichert zuerst die Reiter des Code-Fensters; Build und Start laufen im Hauptfenster, das nicht von selbst nach vorn kommt (Debuggen holt es nach vorn, außer das Debugger-Fenster ist offen) | ok (Mac, 2026-12-21) |
| 43 | **F1** im Code-Fenster mit dem Cursor auf einem Wort | Öffnet das Hilfefenster mit dem Wort unter dem Cursor, nicht die Hilfe im Hauptfenster | ok (Mac, 2026-12-21) |
| 44 | Projekt wechseln mit ungespeicherten Änderungen im Code-Fenster | Die Rückfrage nennt die Datei mit „(Code)“; das Code-Fenster schließt sich beim Wechsel | ok (Mac, 2026-12-21) |
| 45 | Hauptfenster beenden, Neustart (`./test.sh 7`) mit **Wiederherstellen** oder **Verwerfen** | Gab es ungespeicherten Text, bietet das Hauptfenster **Wiederherstellen** oder **Verwerfen** an (Zwischenkopie alle 1,5 s); „Abbrechen“ lässt die Sicherung stehen | ok (Mac, 2026-12-21) |

## Teil D: Debugger-Fenster (E3c)

Voraussetzung: VICE 3.10 oder neuer (siehe `docs/handpruefung-debugger-umbau.md`). `./test.sh 7`, Haltepunkt in `jumprun.asm` Zeile 69, **F6**, angehalten.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 46 | Bereich **Debug**: Knopf „In eigenem Fenster öffnen“ ganz rechts in ② (oder **Cmd/Strg+Alt+A** in der Debug-Ansicht, oder den Titel aus dem Fenster ziehen) | Das Debugger-Fenster öffnet, Mindestgröße 900 × 600 | ok (Mac, 2026-12-21) |
| 47 | Hauptfenster ansehen | Hinweis „Debugger ist in einem eigenen Fenster“ mit dem Stand der Sitzung und den Knöpfen **Fenster zeigen** und **Zurück ins Hauptfenster** | ok (Mac, 2026-12-21) |
| 48 | Debugger-Fenster ansehen | Dieselbe Ansicht mit Rahmen, ohne Projektbaum, ohne Kopfzeile `.tb` der Lauf-Gruppe; Kopfzeile ② mit Status und **Debuggen beenden** | ok (Mac, 2026-12-21) |
| 49 | Schritte (F10, F11, Alt+F5, Umschalt+F11) mit dem Fokus im Hauptfenster oder Code-Fenster | Wirken auf die Sitzung; dabei kommt kein Fenster von selbst nach vorn | ok (Mac, 2026-12-21) |
| 50 | Haltepunkt im Debugger-Fenster setzen; im Code-Fenster oder Editor nachsehen | Der Haltepunkt erscheint dort (und umgekehrt); die Ausführungszeile geht an beide Editorfenster | ok (Mac, 2026-12-21) |
| 51 | Panel **Maschine** (**Cmd/Strg+Alt+B**) im Hauptfenster, Bereich **Code** | Abschnitt „Debug-Sitzung“ zeigt nur den Kurzzustand: „Angehalten bei $…“ (bei BASIC „Angehalten in Zeile …“), „Läuft“, „Beendet“ oder „Keine Sitzung“, dazu der Hinweis und **Debugger-Fenster zeigen**. Register, Flags und Bild nur im Fenster | ok (Mac, 2026-12-21) |
| 52 | Schritte gehen, Werte an den Quellzeilen ansehen; Fenster schließen und wieder lösen | Die Schrittwerte bleiben stehen (sie gehören zur Sitzung) | ok (Mac, 2026-12-21) |
| 53 | In einer Datei **außerhalb** des Projekts einen Haltepunkt setzen | In der Punktliste „Nur in dieser Sitzung“, an der Zeilennummer gestrichelte Unterstreichung | ok (Mac, 2026-12-21) |
| 54 | **Schließen**-Knopf des Debugger-Fensters | Sitzung läuft weiter und fragt nichts; die Ansicht kehrt mit Ansicht, Beobachtungen und Rückblick ins Hauptfenster zurück | ok (Mac, 2026-12-21) |
| 55 | Debuggen beenden (Umschalt+F5); Fenster danach | Debugger-Fenster zeigt „Keine Debug-Sitzung aktiv“ bzw. wird zurückgeholt | ok (Mac, 2026-12-21) |
| 56 | Debugger-Fenster offen, im Hauptfenster **F6** | Build und Start laufen im Hauptfenster, das hinten bleibt; die Sitzung zeigt sich im Debugger-Fenster | ok (Mac, 2026-12-21) |
| 57 | Fenstergröße 900 × 600, Zoom 1,0 und 1,5 | Alle Regeln der Debug-Ansicht gelten unverändert (nichts abgeschnitten, Ablage zugeklappt bei geringer Höhe) | ok (Mac, 2026-12-21) |

## Teil E: Mehrere Fenster zusammen

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 58 | Hilfe, Sprite-Editor und Code-Fenster zugleich lösen | Statuszeile „3 Fenster“; Menü zeigt jedes zum Zeigen oder Zurückholen | ok (Mac, 2026-12-21) |
| 59 | Befehl **Alle Fenster zurückholen** (Befehlspalette **Cmd/Strg+K** oder Menü **Ansicht**) | Alle Zusatzfenster kehren ins Hauptfenster zurück | ok (Mac, 2026-12-21) |
| 60 | Ohne Zusatzfenster den Befehl „Zurück ins Hauptfenster“ ausführen | Meldung „Es ist kein Zusatzfenster offen.“ | ok (Mac, 2026-12-21) |
| 61 | Zusatzfenster zeigen, Hauptfenster in den Vordergrund holen | Beim Halt einer Debug-Sitzung holt sich kein Fenster von selbst nach vorn (DESIGN, Abschnitt Debugger-Fenster) | ok (Mac, 2026-12-21) |

## Teil F: Neustart-Verhalten und Merken

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 62 | Hilfe, Sprite-Editor (mit Datei) und Code-Fenster in bestimmte Größe und Lage bringen; VintageCoder beenden (Cmd+Q), neu starten | Lage und Größe je Fensterart sind gemerkt; die Fenster erscheinen wieder (Hilfe mit dem zuletzt gelesenen Thema; gibt es das Thema nicht mehr, ohne Meldung die Themenliste) | ok (Mac, 2026-12-21) |
| 63 | Editorfenster (Sprite-Editor mit Datei): Projekt neu öffnen | Jedes Projekt merkt sich, welche Editorfenster mit welcher Datei offen waren; sie gehen bei der Rückkehr ins Projekt wieder auf | ok (Mac, 2026-12-21) |
| 64 | Ein Editorfenster selbst schließen oder zurückholen, Projekt neu öffnen | Es ist für dieses Projekt vergessen und geht nicht wieder auf | ok (Mac, 2026-12-21) |
| 65 | Code-Fenster: Neustart | Es öffnet **nicht** von selbst; das Projekt öffnet die gemerkten Dateien bei der Rückkehr dort wieder (Reihenfolge der beiden Aussagen in DESIGN: siehe „Nicht belegt“) | ok (Mac, 2026-12-21) |
| 66 | Debugger-Fenster: Neustart | Öffnet **nicht** von selbst wieder (es gibt dann keine Sitzung) | ok (Mac, 2026-12-21) |
| 67 | Projektwechsel | Editorfenster mit unveränderter Datei schließen sich; eines mit ungespeicherten Änderungen bleibt offen | ok (Mac, 2026-12-21) |

## Teil G: Plattformen, zweiter Monitor, Wayland

Jeder Schritt gilt für die Plattform, auf der du gerade testest. Notiere Plattform und Sitzung (Mac; Windows 11; Linux Mint Cinnamon X11; Linux Mint Cinnamon Wayland) im Feld „Ist“.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 68 | **Mac:** Zusatzfenster ansehen | Obere Leiste ist die Titelleiste (54 px, links Platz für Fensterknöpfe, ziehbar) | ok (Mac, 2026-12-21; 78 nur Mac) |
| 69 | **Windows und Linux:** Zusatzfenster ansehen | Titelleiste des Systems **ohne Menüleiste**; Kürzel (**Strg+S**, **Strg+Alt+A**, **Strg+Alt+S**, **F1**) führt die Oberfläche selbst aus | ok (Windows; Mint X11 und Wayland: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22; F1 öffnet die Hilfe im Hauptfenster) |
| 70 | **Windows:** Kürzel im Zusatzfenster, solange die Oberfläche den Fokus hat | Funktionieren (die Oberfläche führt die Befehle selbst aus) | ok (Windows, 2026-12-22) |
| 71 | Auf einem **zweiten Monitor**: ein Zusatzfenster hinüberziehen, Größe ändern, beenden, neu starten | Das Fenster erscheint wieder auf dem zweiten Monitor, Größe und Lage gemerkt | offen: zweiter Monitor nötig |
| 72 | Zweiten Monitor abziehen, neu starten | Das Fenster erscheint mittig auf dem Hauptbildschirm; die alte Lage bleibt gemerkt, solange du es nicht verschiebst | offen: zweiter Monitor nötig |
| 73 | Kleinen Bildschirm (z. B. 720 Punkte hoch) oder viel Systemleiste: Fenster mit großer gemerkter Größe öffnen | Größe und Lage werden auf den nutzbaren Bereich begrenzt (ohne Systemleiste, Dock, Menüleiste), die Höhe zusätzlich um 40 Punkte für die Titelleiste; die kleinste Größe der Fensterart hat Vorrang (dev#145) | ok (Mac, Auflösung verkleinert, 2026-12-22) |
| 74 | **Mint Wayland:** Zusatzfenster öffnen | Position legt das System fest. Verlässlich gemerkt wird nur die **Größe** | Abweichung (Mint Wayland: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22): Größe 901 × 732 gemerkt, die Höhe ragt aber unter die Systemleiste (dev#165) |
| 75 | **Mint Wayland:** Reiter und Editor-Titel mit der Maus herausziehen | Von Hand zu prüfen (DESIGN nennt nur „Soll (Vorschlag)“): notiere, wo das Fenster erscheint und ob Loslassen es öffnet | beobachtet (Mint Wayland: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22): Loslassen außerhalb öffnet das Fenster oben links, nicht unter dem Zeiger; Ziehen innerhalb des Hauptfensters bewirkt nichts |
| 76 | **Mint X11:** Reiter mit der Maus herausziehen | Das Fenster entsteht unter dem Zeiger | Abweichung (Mint X11: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22): Fenster öffnet, aber an fester Stelle oben links statt unter dem Zeiger (dev#166) |
| 77 | Mint (X11 und Wayland): Dialoghöhen in Zusatzfenstern messen (Exportieren …, Rückfrage beim Beenden) | Dialoge nicht abgeschnitten, nichts unter der Fenstergrenze | ok (Mint X11 und Wayland: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22); die Rückfrage beim Beenden erscheint im Hauptfenster |
| 78 | Alle Plattformen: Fenstergröße 900 × 600 (Debugger), 640 × 480 (Editoren und Daten-Ansichten), 480 × 360 (Code), 420 × 360 (Hilfe), je mit Zoom 1,0 und 1,5 | Nichts abgeschnitten, kein Knopf unerreichbar | ok (Mac, 2026-12-21; 78 nur Mac) |

## Teil H: Daten-Ansichten Hex, Speicherkarte, Register-Designer (E4)

Voraussetzung: Projekt `jumprun`, einmal gebaut (F7). Bereich **Daten**. Gemeint ist der **Register-Designer**, nicht die Registeranzeige des Debuggers. Der Ablauftest `e2e-datenfenster` deckt Schritt 79 bis 90 am Kern ab; von Hand zu prüfen bleiben Fensterlage, Ziehen mit der Maus und die Plattformen.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 79 | **Hex:** eine Binärdatei öffnen, eine Seite weiter, ein Byte wählen; Knopf „In eigenem Fenster öffnen“ in der Kopfzeile | Neues Fenster mit derselben Datei, Seite und Auswahl; im Hauptfenster der Hinweis „Hex ist in einem eigenen Fenster“ | ok (Mac, 2026-12-21) |
| 80 | Im Hex-Fenster suchen; im Hauptfenster eine andere Binärdatei im Projektbaum anklicken | Das Fenster zeigt die neue Datei, das Hauptfenster bleibt beim Hinweis | ok (Mac, 2026-12-21) |
| 81 | **Ins Hauptfenster** im Hex-Fenster | Die Ansicht ist zurück mit Datei, Suche und Auswahl des Fensters | ok (Mac, 2026-12-21) |
| 82 | **Speicherkarte:** Filter „RAM“ und eine Seite wählen, lösen | Fenster mit demselben Filter und derselben Seite; 256 Kästchen sichtbar | ok (Mac, 2026-12-21) |
| 83 | Im Hauptfenster **F7** (Bauen), Speicherkarte im Fenster ansehen | Das Fenster folgt dem neuen Build und behält die gewählte Seite | ok (Mac, 2026-12-21) |
| 84 | **Register-Designer:** ein Register wählen, ein Bit setzen, lösen; im Hauptfenster die Datei `.asm` öffnen und die Schreibmarke setzen | Fenster zeigt dasselbe Register und Bit; Ziel nennt die aktive Quelldatei des Hauptfensters | ok (Mac, 2026-12-21) |
| 85 | Im Register-Fenster **Einfügen**, dann im Hauptfenster die Datei ansehen | Der Code steht ungespeichert an der Schreibmarke; das Fenster meldet Datei und Zeile | ok (Mac, 2026-12-21) |
| 86 | Schreibmarke im Hauptfenster auf eine Zeile mit `sta $d020` setzen, im Fenster **Aus Quelltext lesen** (Befehl „Register: Aus Quelltext lesen“) | Das Register $D020 wird gewählt | ok (Mac, 2026-12-21) |
| 87 | **Cmd/Strg+Alt+A** in jeder der drei Ansichten | Löst die Ansicht; derselbe Befehl im Fenster holt sie zurück; je Art höchstens ein Fenster | ok (Mac, 2026-12-21) |
| 88 | Hex-Fenster mit Datei offen lassen, Projekt wechseln, zurückwechseln | Beim Wechsel schließt es; beim Zurückkommen öffnet es wieder mit derselben Datei (Speicherkarte und Register ohne Datei ebenso) | ok (Mac, 2026-12-21) |
| 89 | Schließen-Knopf eines Daten-Fensters | Keine Rückfrage; die Ansicht kehrt mit ihrem Stand ins Hauptfenster zurück | ok (Mac, 2026-12-21) |
| 90 | Fenstergröße 640 × 480 bei Zoom 1,0 und 1,5, je Ansicht | Nichts abgeschnitten, Knöpfe der Kopfzeile erreichbar (bei wenig Platz im Menü „⋯“) | ok (Mac, 2026-12-21) |
| 91 | Titel des Fensters aus dem Fenster ziehen und loslassen (je Ansicht) | Fenster entsteht an der Stelle (Mac, Windows, Mint X11); Mint Wayland: Lage legt das System fest, notiere wo | ok (Mac, 2026-12-21) |
| 92 | Zweiter Monitor: Daten-Fenster hinüberziehen, beenden, neu starten, Projekt öffnen | Es erscheint wieder dort, Größe und Lage gemerkt | offen: zweiter Monitor nötig |
| 93 | **Windows, Mint X11, Mint Wayland:** Schritte 79, 82, 84, 87 | Wie auf dem Mac; Kürzel funktionieren im Fenster, obwohl das System keine Menüleiste dort hat | ok (Windows; Mint X11 und Wayland: Mint 22.3 VM, automatisiert von der Windows-Session, Stand 60529f49, 2026-12-22; frisches Hex-Fenster unter Wayland erst nach etwa 3 s gefüllt) |

## Teil I: Einstellung „Hilfe immer im eigenen Fenster öffnen“

Voraussetzung: Projekt `jumprun`, Hilfe-Fenster zu. Instanz: Handtest-App `<Ablage>/VintageCoder-handtest-050`, Start mit `./test.sh 7`. Der Ablauftest `e2e-fenster` (Abschnitt 11b) deckt Schalter, Speichern und Öffnen am Kern ab; von Hand zu prüfen bleiben das echte Fenster, der Fokus bei F1 und das Merken nach dem Neustart.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 94 | **Einstellungen ▸ Allgemein**, Karte **Hilfe** ansehen | Schalter **Hilfe immer im eigenen Fenster öffnen** mit Hinweis darunter, vorgegeben aus; nichts abgeschnitten (auch bei Zoom 1,5) | ok (Mac, 2026-12-21) |
| 95 | Schalter **aus**: F1 auf einem Befehl im Editor, dann Menü **Hilfe** | Die Hilfe öffnet in der Arbeitsfläche, es entsteht kein Fenster | ok (Mac, 2026-12-21) |
| 96 | Schalter **an**, Hilfe-Fenster ist zu: Menü **Hilfe**, danach F1 mit dem Cursor auf `lda` | Es entsteht ein Hilfe-Fenster; die Arbeitsfläche zeigt die Hilfe nicht. Bei F1 auf dem Wort zeigt das Fenster das Thema, und du tippst im Editor weiter (ohne dass das Fenster den Fokus hält, soweit es neu entstand: bitte notieren) | ok (Mac, 2026-12-21) |
| 97 | Schalter **an**: Hilfe-Fenster schließen, dann Schalter **aus** | Beim nächsten Öffnen steht die Hilfe wieder in der Arbeitsfläche; ein selbst herausgelöstes Fenster wird auch bei **aus** weiter benutzt | ok (Mac, 2026-12-21) |
| 98 | Schalter **an** lassen, VintageCoder beenden und neu starten, F1 | Der Schalter steht noch auf **an**, F1 öffnet das Hilfe-Fenster. Danach **Einstellungen ▸ Sicherung ▸ Exportieren**: die Datei enthält `always_window` unter `help` | ok (Mac, 2026-12-21) |

## Nicht belegt, bitte klären

- **Start auf Windows und Linux:** `test.sh` ist ein zsh-Skript für den Mac; wie die Handtest-Pakete dort gestartet werden und was `<n>` dort bedeutet, ist in diesen Unterlagen nicht beschrieben.
- **Palette-Editor und Map-Editor:** In den Handtest-Projekten liegt keine Palette- oder Map-Datei. Das Handbuch nennt für die Palette ein MEGA65-Projekt mit `graphics/pal.vcpal` (Kapitel 15), das in den Beispielen und der Handtest-App fehlt; für den Map-Editor fehlt ein Beispiel ganz. Entweder eine Datei in einer Projektkopie anlegen oder die Handtest-Projekte ergänzen.
- **Menü zum Zurückholen:** DESIGN spricht von „Menü *Fenster-Befehle*“ und von einem Menü „Fenster“; der Katalog kennt die Befehle „In eigenem Fenster öffnen“, „Zurück ins Hauptfenster“ und „Alle Fenster zurückholen“ (`cmd.ftl`). Unter welchem Menü der Menüleiste sie stehen, ist nicht belegt; Befehlspalette und Statuszeile sind belegt.
- **Code-Fenster nach Neustart (Schritt 65):** DESIGN sagt „wird beim Start nicht von selbst geöffnet“ und zugleich „ein Projekt merkt sich … und öffnet sie bei der Rückkehr dort wieder“. Ob das Fenster dafür von selbst erscheint, ist nicht eindeutig.
- **Hilfe nach Neustart (Schritt 62):** DESIGN sagt: Lage und Größe werden gemerkt und das Fenster beim nächsten Start „wieder geöffnet“; ob das auch gilt, wenn das Hilfefenster vorher geschlossen wurde, ist nicht beschrieben (angenommen: nur wenn es offen war).
- **Wayland, Verhalten im Einzelnen:** DESIGN nennt „Soll (Vorschlag)“: Das Herausziehen und „unter dem Zeiger“ sind von Hand zu prüfen. Ein bestätigtes Soll für Wayland gibt es nicht.
- **Windows/Linux, Fensterverhalten bei Mehrbildschirm:** Außer dev#145 (nutzbarer Bereich) ist nichts beschrieben.
- **Zoom in Zusatzfenstern:** „Sprache, Farbschema und Zoom gelten für alle Fenster“ (DESIGN); die Tastenkürzel dafür sind im Hauptfenster belegt, im Zusatzfenster nur durch den Quelltext (`ui/src/*Fenster.svelte`).
