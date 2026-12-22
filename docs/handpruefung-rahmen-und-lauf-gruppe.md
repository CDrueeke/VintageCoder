# Handprüfung 0.5.0: Rahmen der Oberfläche und Lauf-Gruppe

Stand 2026-12-19, geschrieben gegen `claude/0.5.0` (Kopf `2f88493f`). Quellen: `DESIGN.md` (Abschnitte 0, 1, 2, 4, 11.28, 14), Handbuch Kapitel 03 und 08, Hilfe „Build und Starten“. Noch nichts davon ist von Hand geprüft.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 7` (Prüfpunkt 7: Projekt `projekte/jumprun`, C64, öffnet `jumprun.asm`). Alles Weitere in dieser Liste erreichst du über Navigation und Menü.
- **Was `<n>` bedeutet:** `test.sh` kennt die Zahlen 1 bis 9. Jede Zahl ist ein Prüfpunkt, das heißt ein Projekt mit einer Datei oder Ansicht, die beim Start geöffnet wird:

| n | Projekt | öffnet |
|---|---|---|
| 1 | `randtest` | `graphics/level.vcscreen` |
| 2 | `hello-m65` | `hello.asm` |
| 3 | `prallball` | Ansicht Disk |
| 4 | `muenzpfad` | `graphics/hg.vctiles` |
| 5 | `muenzpfad` | `graphics/hero_base.vcsprite` |
| 6 | `muenzpfad` | `muenzpfad.asm` |
| 7 | `jumprun` | `jumprun.asm` |
| 8 | `hello-c128` | `hello.asm` |
| 9 | `hello-pet` | `hello.asm` |

- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**. `test.sh` bricht sonst mit „VintageCoder läuft noch: bitte zuerst mit Cmd+Q beenden.“ ab.
- `test.sh` setzt `VC_NO_WIZARD=1` und `VC_CONFIG_DIR=./einstellungen`: deine echten Einstellungen bleiben unberührt.
- **Stand der Handtest-App:** `start.sh` nennt „Stand 027ff236“. Das ist **104 Commits vor** `2f88493f`. Die Lauf-Gruppe (`c15939da`) ist darin **nicht** enthalten. Vor dieser Liste muss die Handtest-App auf `2f88493f` oder neuer gebaut sein; sonst fehlen die Knöpfe, die hier geprüft werden. Außerdem zeigt `VC_DATA` in `test.sh` auf den Ordner `data` eines anderen Worktrees (`.../worktrees/rahmen/data`): auch dort muss der Stand stimmen.
- Emulator: VICE (`x64sc`) muss gefunden sein (Startseite, Kasten **Toolchain und Hardware**: „bereit“).
- Erwartete Zahlen für Kopfzeilenstufen (Teil C) sind am Mac im Dunkel gemessen. Weicht ein anderes System ab, notiere den Wert im Feld „Ist“; das ist zunächst eine Beobachtung, kein Fehler.

## Teil A: Aufbau des Fensters (DESIGN 2)

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | `./test.sh 7`. Fenstergröße ansehen | Startgröße 1440 × 900; das Fenster lässt sich nicht kleiner als 900 × 600 ziehen | ok (Mac, 2026-12-21) |
| 2 | Kopfzeile ansehen (Bereich **Code**) | Links Seitenleistenknopf und nur der Projektname; Mitte die Hauptnavigation; rechts die **Lauf-Gruppe** (Build, Starten, Debuggen), ein Trennstrich, Ziel, dann Einstellungen. Es gibt keine zweite Reihe unter der Kopfzeile | ok (Mac, 2026-12-21) |
| 3 | Statuszeile ansehen | Links der volle Projektpfad (unter dem Home-Ordner als `~/…`), danach Datei und Hinweise. Pfad mit der Maus berühren: voller Pfad im Tooltip | ok (Mac, 2026-12-21) |
| 4 | Fenster schmaler ziehen | Der Pfad wird **in der Mitte** mit „…“ gekürzt, Anfang und Ende bleiben lesbar | ok (Mac, 2026-12-21) |
| 5 | Ablage unter dem Editor ansehen | Beim ersten Start zugeklappt: ein Streifen „Ablage“ mit der letzten Meldung. Klick auf den Streifen öffnet sie am Reiter **Ausgabe** | ok (Mac, 2026-12-21) |
| 6 | **Cmd/Strg+J** zweimal | Ablage klappt auf und zu; der Editor behält Cursor und Scrollposition | ok (Mac, 2026-12-21) |
| 7 | Ablage zuklappen, dann **F7** (Build) | Die Ablage klappt von selbst auf, Reiter **Ausgabe**; Statuszeile „Build fertig: N Bytes“ | ok (Mac, 2026-12-21) |
| 8 | Hauptbereich **Grafik** wählen | Knopf „Grafik · Sprites ▾“ (Unterseite in gedämpfter Schrift mit Punkt davor); Klick auf den aktiven Knopf öffnet ein Menü mit den Unterseiten Sprites, Zeichensatz, Tiles, Bildschirm, Maps, Palette; ✓ an der aktuellen | ok (Mac, 2026-12-21) |
| 9 | Menü mit Pfeiltasten bedienen, Eingabe, dann Esc | Pfeile bewegen, Eingabe wählt, Esc schließt und gibt den Fokus an den Knopf zurück | ok (Mac, 2026-12-21) |
| 10 | Klick auf einen anderen Hauptpunkt (z. B. **Daten**) | Wechselt zur zuletzt benutzten Unterseite von Daten, ohne Menü | ok (Mac, 2026-12-21) |

## Teil B: Rahmen der Arbeitsansichten (DESIGN 4)

Jede dieser Ansichten hat denselben Rahmen: links der Projektbaum, oben die Kopfzeile des Dokuments ②, darunter genau eine Werkzeugleiste ③, in der Mitte die Arbeitsfläche, unten die Fußzeile ⑦. Rechts liegt eine Seitenspalte. Zeichensatz, Tiles und Palette haben keine eigene Dateiliste (der Projektbaum wählt).

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 11 | Reihum öffnen: Grafik ▸ Sprites, Zeichensatz, Tiles, Bildschirm, Maps, Palette; Musik (Tracker); Daten ▸ Disk, Hex, Speicher, Register. (`jumprun` hat Dateien für Sprites, Zeichensatz, Tiles, Bildschirm und Tracker; für Maps, Palette und Disk gibt es dort keine Datei: den Rahmen prüfst du dann so weit, wie die Ansicht ihn ohne Datei zeigt) | Überall derselbe Rahmen, gleiche Höhen (Kopfzeile ② 40 px, Werkzeugleiste ③ 40 px, Fußzeile ⑦ 26 px), nichts springt beim Wechsel | ok (Mac, 2026-12-21) |
| 12 | In einer Ansicht mit Datei (z. B. Sprites, Datei `hero_base.vcsprite`) die Kopfzeile ② ansehen | Von links: Art-Marke („Sprite“), Name, Punkt für ungespeichert, Maße gedämpft. Rechts in dieser Reihenfolge: Neu, Öffnen, Importieren, Exportieren, **Speichern** (Hauptknopf, zuletzt), danach „⋯“. Ganz rechts der Knopf „In eigenem Fenster öffnen“ hinter einem Trennstrich | ok (Mac, 2026-12-21) |
| 13 | Dieselbe Kopfzeile bei kleinem Fenster (900 × 600) | Zuerst schrumpft der Statustext (Maße mit „…“), dann weichen Aktionen nach Rang ins Menü „⋯“; Aktionen ohne Rang weichen nie | ok (Mac, 2026-12-21) |
| 14 | Projektbaum mit dem Knopf links in der Kopfzeile ein- und ausklappen | Er hat in jeder Ansicht dieselbe Breite wie im Bereich Code; zugeklappt bleibt ein Streifen | ok (Mac, 2026-12-21) |
| 15 | Hex-Ansicht (Daten ▸ Hex) bei Fenster 900 × 600 | Schaltet von selbst auf 8 Bytes je Zeile, die Textspalte wird nicht abgeschnitten | ok (Mac, 2026-12-21) |
| 16 | In einer Ansicht eine Änderung machen (z. B. ein Sprite-Punkt) | Punkt „ungespeichert“ in der Kopfzeile ② und im Reiter bzw. in der Dateiliste | ok (Mac, 2026-12-21) |

## Teil C: Kopfzeile nach Breite und Zoom (DESIGN 14, 11.28)

Zoom einstellen mit **Cmd/Strg+Plus** (je Druck 0,1), **Cmd/Strg+Minus** und **Cmd/Strg+0** (Originalgröße 1,0). Fenstergröße 900 × 600 stellst du ein, indem du das Fenster auf die kleinste Größe ziehst. Der Wert „Stufe/L“ steht als `data-stufe` und `data-lauf` am Kopf (nur in der Webansicht sichtbar); von Hand prüfst du, **was** zu sehen ist.

| Nr | Fenster und Zoom | Erwartet (gemessen am Mac, Dunkel; Stufe / Lauf-Gruppe) | Ist |
|---|---|---|---|
| 17 | 1440 × 900, Zoom 1,0 | Stufe 2 / L1: Lauf-Knöpfe mit Symbol und Name, ohne Kürzel (das Kürzel steht im Tooltip). Sprache, Farbschema und Suche stehen im Menü **Weitere Funktionen** (⋯) | ok (Mac, 2026-12-21) |
| 18 | 1280 × 800, Zoom 1,0 | Stufe 2 / L3: drei Symbolknöpfe, **Starten** gefüllt | ok (Mac, 2026-12-21) |
| 19 | 1100 × 700 und 1000 × 700, Zoom 1,0 | Stufe 2 / L2: Text nur an **Starten**; **Build** und **Debuggen** nur Symbol | ok (Mac, 2026-12-21) |
| 20 | 900 × 600, Zoom 1,0 | Stufe 2 / L3 | ok (Mac, 2026-12-21) |
| 21 | 900 × 600, Zoom 1,2 und 1,3 (1,25 ist mit den Tasten nicht genau einstellbar, siehe unten) | bei 1,25 gemessen: Stufe 5 / L3 (Hauptpunkte nur Symbole, der Projektname darf ganz weichen); bei 1,2 und 1,3 nicht gemessen, Ist notieren | ok (Mac, 2026-12-21) |
| 22 | 900 × 600, Zoom 1,5 (fünf Druck auf Plus) | Stufe 6 / L3: die Hauptnavigation ist **ein Menüknopf** (Symbol und Name des Bereichs); sein Menü hat die Gruppe „Hauptbereiche“ und darunter die Unterseiten des aktuellen Bereichs, ✓ am aktuellen | ok (Mac, 2026-12-21) |
| 23 | 900 × 600, Zoom 2,0 (zehn Druck auf Plus) | Stufe 7 / L3: der Menüknopf zeigt nur sein Symbol | ok (Mac, 2026-12-21) |
| 24 | Bei 22 und 23: **Starten**, Ziel und Einstellungen suchen | Sie sind auf **jeder** Stufe sichtbar und erreichbar; nichts ragt aus dem Fenster, nichts liegt unter der Statuszeile | ok (Mac, 2026-12-21) |
| 25 | Projektname bei engem Platz | Steht ganz da, oder mit „…“ (voller Name im Tooltip), oder ist ganz ausgeblendet; nie ein abgeschnittenes „Üb…“ | ok (Mac, 2026-12-21) |
| 26 | Bei 900 × 600 und Zoom 1,0 bis 2,0 jede Ansicht aus Schritt 11 öffnen | Nichts abgeschnitten, kein Knopf unerreichbar, nichts rutscht unter die Statuszeile; Leertexte rollen, statt überzustehen | ok (Mac, 2026-12-21) |
| 27 | **Cmd/Strg+0** | Zoom 1,0, Kopfzeile wie Schritt 17 bis 20 | ok (Mac, 2026-12-21) |

## Teil D: Hell, Dunkel, hoher Kontrast

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 28 | Farbschema im Kopf (oder im Menü ⋯) auf **Dunkel**, dann **Hell**; alternativ Menü **Ansicht** ▸ „Hell/Dunkel umschalten“ | Wechsel sofort; Kopfzeile, Lauf-Gruppe, Navigation, Statuszeile und Rahmen der Ansichten (Schritt 11) lesbar | ok (Mac, 2026-12-21) |
| 29 | Hell: **Starten** ansehen | Der einzige gefüllte Knopf der Kopfzeile (Akzentfläche); Schrift darauf lesbar | ok (Mac, 2026-12-21) |
| 30 | Menü **Ansicht** ▸ **Hoher Kontrast** | Alle Zustände erkennbar; Zustände tragen Text oder Zeichen, nicht nur Farbe (Schritt 31 bis 36) | ok (Mac, 2026-12-21) |

## Teil E: Lauf-Gruppe mit F5, F6, F7 und Umschalt+F5 (DESIGN 11.28)

Zoom 1,0, Fenster groß. Die Gruppe steht nur mit offenem Projekt. Ein gesperrter Knopf ist grau (45 %), bleibt aber fokussierbar; sein Tooltip nennt den Grund, und ein Klick oder die Taste zeigt den Grund zusätzlich als Meldung.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 31 | Ausgangszustand | **Build** `F7`, **Starten** `F5` (gefüllt), **Debuggen** `F6`; Kasten mit ruhigem Rahmen | ok (Mac, 2026-12-21) |
| 32 | Mit der Maus über jeden Knopf | Tooltip mit Name und Taste | ok (Mac, 2026-12-21) |
| 33 | **F7** (oder Knopf **Build**) | Während des Builds heißt der Knopf „Baut …“ und dreht ein Symbol; **Starten** und **Debuggen** sind gesperrt. Danach Statuszeile „Build fertig: N Bytes“. Ein Build lässt sich nicht abbrechen (jumprun baut sehr schnell: der Zustand ist kaum zu sehen) | ok (Mac, 2026-12-21) |
| 34 | Menü **Projekt**: Eintrag „Build starten“ | Wirkt wie F7 | ok (Mac, 2026-12-21) |
| 35 | **F5** | Build, dann öffnet sich der Emulator (VICE) mit dem Programm. In der Kopfzeile wird **Starten** zu **Beenden** (Quadrat statt Dreieck, Rahmen und Symbol rot, Kürzel `⇧F5`) | ok (Mac, 2026-12-21) |
| 36 | Während das Programm läuft: **Debuggen** ansehen und anklicken, dann **F6** | Gesperrt, Grund im Tooltip („Das Programm läuft …“) und als Meldung; es startet nichts. **Build** bleibt benutzbar | ok (Mac, 2026-12-21) |
| 37 | **Umschalt+F5** (oder Knopf **Beenden**) | Emulator geht zu; **Starten** ist wieder der Knopf mit Dreieck | ok (Mac, 2026-12-21) |
| 38 | **F6** | Build, Emulator startet, die Oberfläche wechselt in den Bereich **Debug**. In der Kopfzeile wird **Debuggen** zu **Beenden** (`⇧F5`); der Kasten bekommt einen Akzentrahmen mit Ring. **Build** und **Starten** sind gesperrt, der Grund nennt die Debug-Sitzung („Eine Debug-Sitzung läuft …“) | ok (Mac, 2026-12-21) |
| 39 | Bei laufender Sitzung **F5** und **F7** drücken | Beide melden den Grund und tun nichts | ok (Mac, 2026-12-21) |
| 40 | **Umschalt+F5** | Sitzung endet, Emulator geht zu, Kopfzeile wie Schritt 31 | ok (Mac, 2026-12-21) |
| 41 | Menü **Projekt** ▸ Untermenü **Aktive Datei** („Build der aktiven Datei“, „Aktive Datei starten“, „Aktive Datei debuggen“) und die Tasten **Alt+Umschalt+F7**, **F5**, **F6** (Mac: Wahltaste) | Dieselben Abläufe für die Datei im Editor statt des Start-Programms | ok (Mac, 2026-12-21) |
| 42 | Menü **Projekt** ▸ **Debuggen**: „Debuggen beenden“ | Beendet je nach Zustand das Programm oder die Sitzung (derselbe Befehl wie Umschalt+F5) | ok (Mac, 2026-12-21) |
| 43 | Startziel-Menü im Kopf öffnen (Feld mit „C64 · VICE x64sc“) | Ziele ohne Debugger tragen die zweite Zeile „kein Debuggen“. Siehe auch `docs/handpruefung-denise.md` | ok (Mac, 2026-12-21) |

## Nicht belegt, bitte klären

- **Zoom 1,25 genau:** Die Tasten ändern den Zoom in Schritten von 0,1 (`ui/src/lib/commands.ts`, `zoom_plus`). Ein Weg zu genau 1,25 (Auftrag: „Zoom 1/1,25/1,5/2“) ist in Handbuch, Hilfe und Katalog nicht beschrieben; die Einstellungen kennen nur „Größer“ und „Kleiner“. DESIGN nennt 1,25 als Messwert. Schritt 21 nimmt daher 1,2 und 1,3.
- **Sichtbarkeit von `data-stufe` und `data-lauf`:** Die Stufen stehen nur im DOM (Ablauftest `ui/tools/e2e-kopf.mjs`). Am echten Fenster prüfst du nur das Aussehen; eine Anzeige der Stufe gibt es nicht.
- **Stufe L4** (nur Starten mit ▾-Menü) tritt erst unter etwa 450 CSS-Pixeln Breite auf und ist mit dem kleinsten Fenster nicht erreichbar (DESIGN 11.28).
- **Erwartete Stufen auf Windows und Linux:** Die Zahlen oben sind nur am Mac gemessen.
- **Hoher Kontrast:** Es gibt keine Soll-Werte (Kontrastverhältnisse), nur die Vorgabe „Prüfen: Dunkel, Hell, Hoher Kontrast“ (DESIGN 11.28).
- **F5 in Xemu am Mac (hello-m65, `./test.sh 2`):** Ob die Lauf-Gruppe für das Startziel Xemu **Debuggen** sperrt (laut Handbuch ist Debuggen mit Xemu nicht unter macOS möglich), ist nicht ausdrücklich beschrieben.
- **Rahmen ohne Liste:** Dass Zeichensatz, Tiles und Palette keine eigene Dateiliste haben, steht in DESIGN 4; ob die Spalte ④ dort ganz fehlt oder leer bleibt, ist nicht beschrieben.
