# DESIGN – Gestaltung der VintageCoder-Oberfläche

Verbindliches Nachschlagewerk für alles, was man in VintageCoder sieht und bedient (`ui/`, Svelte in einer Tauri-Hülle). Wer eine Ansicht, einen Dialog oder
einen Baustein ändert, liest zuerst die betroffenen Abschnitte und hält die [Checkliste](#19-checkliste-für-neue-ansichten) ein.

Stand: 2026-12-20, nach Version 0.4.0 (Etappe E: `gap` und `padding` in `app.css`, den Bausteinen und den Ansichten auf die Abstandsskala, [8.1](#81-abstände); Etappe H: Debugger auf Linie, [11.29](#1129-codeflächen-des-debuggers); Etappe G: eine Tabellenform `.tbl`, Zeile 28, [11.7](#117-tabellen); Etappe F: Kastenformen, `.pjc` zum Baustein Kasten, Codeflächen des Debuggers und benannte Kastenformen, [11.6](#116-kasten-card), [11.29](#1129-codeflächen-des-debuggers), [11.30](#1130-benannte-kastenformen); Etappe B: eine Eingabeform `.inp`, [11.4](#114-eingaben); Etappe C: keine Systemfelder für Auswahl und Zahlen mehr, [11.4](#114-eingaben); Etappe D: keine Systemfelder für Ankreuzen, Wahl und Regler mehr, [11.2](#112-auswahlgruppe-segmentsvelte-seg), [11.3](#113-einaus-switchsvelte-sw-und-ankreuzfeld-ankreuzfeldsvelte), [11.5](#115-schieber-und-farbwahl); Bausteine Ankreuzfeld und Mehrzeilenliste, [11.3](#113-einaus-switchsvelte-sw-und-ankreuzfeld-ankreuzfeldsvelte) und [11.4](#114-eingaben); Lauf-Gruppe in der Kopfzeile und beschriftete Debug-Leiste, [11.28](#1128-lauf-gruppe-laufgruppesvelte); ToDo-Reiter und Syntaxfarben mit Farbwahl, dev#112 und dev#115; Projektstruktur, [11.22](#1122-projektstruktur-viewsprojektstruktursvelte-dev79); Kopfzeile Variante A gebaut, dev#76; Kopfzeile nach gemessener Breite, [14](#14-fensterbreiten-und-anpassung); Probleme: Kopieren, dev#74; Projektname im Kopf und Pfad in der Statuszeile, dev#72; Projektbaum: Programme und Aktivzustand der Quelldateien, [11.8](#118-baum)). Die frühere Oberfläche beschreibt [docs/design-alte-oberflaeche.md](docs/design-alte-oberflaeche.md).

## 0. So ist dieses Dokument zu lesen

Jede Regel trägt einen Stand. Ohne Kennzeichen beschreibt sie den heutigen Code.

| Kennzeichen | Bedeutung |
|---|---|
| **Ist** | so steht es heute im Code |
| **Soll (bestätigt)** | vom Inhaber entschieden, noch nicht oder nur teilweise gebaut |
| **Soll (Vorschlag)** | vorgeschlagen, noch nicht entschieden |
| **Offen** | noch nicht entworfen |

Für **neuen** Code gilt das Soll, wo es eines gibt. Bestehender Code wird in eigenen Arbeitsschritten umgestellt, nicht nebenbei.
Weicht der Code von einer **Ist**-Angabe ab, gilt der Code, und dieses Dokument wird im selben Änderungsschritt berichtigt.

## Inhalt

1. [Grundsätze](#1-grundsätze) · 2. [Fenster](#2-fenster-und-grundgerüst) · 3. [Navigation](#3-navigation) · 4. [Rahmen der Arbeitsansichten](#4-rahmen-der-arbeitsansichten) ·
5. [Seiten](#5-seiten) · 6. [Farben](#6-farben) · 7. [Schrift](#7-schrift) · 8. [Maße](#8-maße-abstände-ecken-ebenen) · 9. [Bewegung](#9-bewegung) ·
10. [Symbole](#10-symbole) · 11. [Bausteine](#11-bausteine) · 12. [Zustände](#12-zustände-und-rückmeldung) · 13. [Tastatur und Maus](#13-tastatur-und-maus) ·
14. [Fensterbreiten](#14-fensterbreiten-und-anpassung) · 15. [Barrierefreiheit](#15-barrierefreiheit) · 16. [Texte](#16-sprache-und-texte) · 17. [Plattformen](#17-plattformen) ·
18. [Prüfen](#18-prüfen) · 19. [Checkliste](#19-checkliste-für-neue-ansichten) · 20. [Abweichungen](#20-bekannte-abweichungen-und-umstellung) · 21. [Wo steht was](#21-wo-steht-was)

## 1. Grundsätze

1. **Ein Muster für alles.** Gleiche Dinge sehen gleich aus, heißen gleich und liegen am selben Platz.
2. **Die Fläche gehört der Arbeit.** Rahmen, Leisten und Hinweise bleiben schmal; die Arbeitsfläche passt sich ein.
3. **Werkzeug, Dokument, Info trennen.** Was nur beim Arbeiten gilt, wird nicht gespeichert. Was in die Datei geht, gehört zum Dokument und kennt Rückgängig.
4. **Nichts geschieht still.** Jeder Befehl wirkt oder sagt, warum nicht. Zerstörendes fragt nach.
5. **Alles ohne Maus erreichbar.** Jede Aktion steht in der Befehlstabelle oder ist per Tastatur bedienbar.
6. **Farbe ist nie der einzige Unterschied.** Zustände tragen zusätzlich Form, Zeichen oder Text.
7. **Nur Rollenfarben und Variablen.** Keine festen Farbwerte in Ansichten; Ausnahmen sind Daten (Palettenfarben des Zielsystems) und die [feste Zeichenfläche](#64-feste-dunkle-zeichenflächen).
8. **Der Kern ist die Quelle der Wahrheit.** Die Oberfläche hält Anzeigezustand; Fehler kommen als `{code, args}` und werden mit dem Katalog formatiert.
9. **Nur zeigen, was geht.** Was das Release oder das Projekt abgeschaltet hat, erscheint nicht; was das Zielsystem nicht kann, wird gesperrt und begründet.

## 2. Fenster und Grundgerüst

**Ist.** Startgröße 1440 × 900, kleinste Größe 900 × 600 (`crates/vc-shell/tauri.conf.json`).

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ Kopf 54 px: Name │ Hauptnavigation (mittig) │ Build Starten Debuggen Ziel ⚙  │
├──────────────────────────────────────────────────────────────────────────────┤
│ Körper (.body): Flächen als schwebende Karten, Abstand 10 px, Rand 10 px     │
├──────────────────────────────────────────────────────────────────────────────┤
│ Statuszeile (.status) 34 px: links Projektpfad, dann Datei, rechts Hinweise  │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Ist (2026-12-12):** Es gibt **keine zweite Reihe** (früher `.subbar`, 36 px). Der Körper beginnt in **allen** Ansichten direkt unter dem Kopf (54 px); beim Wechsel zwischen den Bereichen springt nichts. Die Unterseiten stehen im aktiven Hauptpunkt ([3](#3-navigation)).
- Auf dem Mac hat der Kopf links 84 px Rand für die Fensterknöpfe (`:root[data-platform="mac"]`).
- **Kopf in drei Teilen (Ist, 2026-12-12, dev#72):** Der Kopf ist ein Raster `1fr auto 1fr`. Links (`.tb-links`): Seitenleistenknopf und **nur der Projektname** (`.pname`, einzeilig, schrumpft zuerst; Regel in [14](#14-fensterbreiten-und-anpassung)). Mitte: die Hauptnavigation (`nav`), schrumpft nie. Rechts (`.tb-rechts`, rechtsbündig): **Lauf-Gruppe** (Build, Starten bzw. Beenden, Debuggen; [11.28](#1128-lauf-gruppe-laufgruppesvelte)), Trenner, Ziel, Sprache, Farbschema, Einstellungen, Suche. Links und rechts sind gleich breit, solange die rechte Gruppe in ihre Hälfte passt; braucht sie mehr, wächst nur ihre Spalte und die Navigation rückt etwas nach links, **nichts überdeckt die Navigation**. Die drei Teile tragen `data-tauri-drag-region`, der Name ist für Zeigerereignisse durchlässig (Fenster ziehen), außer er ist gekürzt und hat einen Tooltip (er trägt dann selbst `data-tauri-drag-region`).
- **Projektpfad in der Statuszeile (Ist, 2026-12-12, dev#72):** Mit offenem Projekt steht links in der Statuszeile der **volle Projektpfad** (`ui.project.pretty`, Mono 11 px, `--dim`; unter dem Home-Ordner als `~/…`). Er nimmt den freien Platz zwischen Anfang der Zeile und den Statustexten (Datei, Probleme, Cursor, Build) und wird **nach der tatsächlich verfügbaren Breite in der Mitte gekürzt** (`pfadPassend`, `ui/src/lib/pfadkurz.ts`: ResizeObserver, Messung im echten Layout; Anfang und Ende bleiben lesbar, „…“ dazwischen). Der volle Pfad steht im Tooltip ([11.11](#1111-tooltip)) und als `aria-label` („Projektpfad: …“). Er ist nicht klickbar. Ohne Projekt steht dort „Kein Projekt geöffnet.“.
- Die Seite selbst scrollt nie (`body { overflow: hidden }`); Scrollbereiche liegen innerhalb der Karten.
- Text der Oberfläche ist nicht markierbar; Eingabefelder und bearbeitbare Inhalte sind es.
- Die Menüleiste ist die des Systems; sie, die Befehlspalette und die Kürzel liefern dieselben Befehlskennungen (`crates/vc-commands`).

### Zusatzfenster (dev#116, Etappe 1: Hilfe, Etappe 2: Medien-Editoren)

**Soll (Vorschlag)**, soweit nicht anders gekennzeichnet. So gebaut; Entscheidungen des Inhabers vom 2026-12-13 gehen vor.

- **Eine Ansicht gehört genau einem Fenster.** Herauslösen ist Verschieben, keine Kopie. Das Hauptfenster gibt die Ansicht erst ab, wenn das neue Fenster bereit ist.
- Herauslösen: Befehl **In eigenem Fenster öffnen** (`Cmd/Strg+Alt+A`, Menü Ansicht und Palette), Symbolknopf `popout` im Kopf der Ansicht, oder den Kopf mit der Maus **aus dem Fenster ziehen** (`herausziehbar`, ab 8 px außerhalb; der Kopf zeigt dann „Loslassen: eigenes Fenster“, Esc bricht ab). Das Fenster entsteht unter dem Zeiger. **Soll (bestätigt, 2026-12-14):** `Cmd/Strg+Alt+A` wirkt in beide Richtungen (herauslösen und zurückholen), und in der Hilfe ist die Überschrift „Hilfe“ der Griff zum Herausziehen.
- Zurück: **Ins Hauptfenster** (Knopf mit `popin`; unter 480 px nur das Symbol), derselbe Befehl, Menü *Fenster-Befehle* oder die Statuszeile. Der Fensterknopf „Schließen“ schließt die Hilfe; Thema, Zurück-Weg, Suche und Rollstand bleiben für das nächste Öffnen. **Soll (bestätigt, 2026-12-14):** Schließen schließt nur; die Hilfe erscheint nicht von selbst im Hauptfenster.
- **Zuletzt gelesenes Thema (Ist, 2026-12-14, Entscheidung des Inhabers):** Es wird dauerhaft gemerkt (Webview-Speicher); das nach einem Neustart wieder geöffnete Hilfefenster zeigt es. Gibt es das Thema nicht mehr, steht ohne Meldung die Themenliste da.
- **Statuszeile:** Gibt es Zusatzfenster, steht rechts „n Fenster“ (Menü: zeigen, ins Hauptfenster holen). Ohne Zusatzfenster steht dort nichts.
- **Zusatzfenster:** keine Hauptnavigation, kein Projektbaum, keine Statuszeile (**Ausnahme: das Code-Fenster, siehe unten, hat eine schmale Fußzeile**). Kleinste Größe 420 × 360 (Code-Fenster 480 × 360, Medien-Editoren und Daten-Ansichten 640 × 480, Debugger-Fenster 900 × 600). Am Mac ist die obere Leiste die Titelleiste (54 px, links 70 px für die Fensterknöpfe, ziehbar); unter Windows und Linux Titelleiste des Systems **ohne Menüleiste**, die Kürzel führt die Oberfläche aus.
- Lage und Größe werden je Fensterart gemerkt (`fenster.json`) und beim nächsten Start wieder geöffnet. Fehlt der Bildschirm, erscheint das Fenster mittig auf dem Hauptbildschirm; die alte Lage bleibt gemerkt, solange es nicht verschoben wird.
- Sprache, Farbschema und Zoom gelten für alle Fenster.
- **F1** und *Hilfe* wirken im Hilfefenster, wenn es offen ist, und holen es nach vorn. **Ausnahme (Soll (bestätigt, 2026-12-21, dev#156); gebaut):** **F1 auf einem Wort im Editor** (Hauptfenster oder Code-Fenster) zeigt das Thema im offenen Hilfefenster, **ohne den Fokus zu nehmen**: Der Fokus bleibt im Editor, das Fenster wird nicht nach vorn geholt. Ohne Wort unter dem Cursor und bei *Hilfe* im Menü bleibt es beim Nach-vorn-Holen. **Esc schließt nie ein Fenster.**

**Medien-Editoren (Etappe 2, Soll (Vorschlag)).** Lösbar sind Sprite-, Zeichensatz-, Tile-, Map-, Bildschirm- und Palette-Editor, der Tracker und der Disk-Editor, je Art ein Fenster. **Daten-Ansichten (E4, Soll (Vorschlag)):** Hex, Speicherkarte und Register-Designer (nicht die Registeranzeige des Debuggers) lösen sich ebenso (Knopf, Griff, Cmd/Strg+Alt+A, je Art ein Fenster, 640 × 480). Ansichten, die sich noch nicht lösen lassen (Projekt), haben weder Knopf noch Griff. Der Debugger löst sich als Ganzes ins [Debugger-Fenster](#debugger-fenster-dev116-etappe-e3c). Der Code löst sich nicht als Ansicht, sondern Reiter für Reiter ins [Code-Fenster](#code-fenster-dev116-etappe-e3a).

- **Kopfzeile ②** (Platz des Knopfs **Soll (bestätigt, 2026-12-14)**): ganz rechts, hinter einem Trennstrich, der Symbolknopf `popout` („In eigenem Fenster öffnen“), im Zusatzfenster `popin` („Ins Hauptfenster“). Er gehört nicht zu den Datei-Aktionen, hat keinen Rang und wandert nie ins Menü „⋯“. **Art-Marke und Name** sind der Griff zum Herausziehen.
- **Zusatzfenster eines Editors:** dieselbe Ansicht mit dem Rahmen aus [4](#4-rahmen-der-arbeitsansichten), ohne Projektbaum, ① entfällt. Kleinste Größe 640 × 480 (**Soll (bestätigt, 2026-12-14)**). Ohne offene Datei steht oben eine Zeile mit dem Namen des Editors und „Ins Hauptfenster“. Am Mac ist ② bzw. diese Zeile die Titelleiste. Fenstertitel „VintageCoder · Sprite-Editor · hero“.
- **Hauptfenster:** An der Stelle des Editors steht der [Gelöst-Kasten](#1125-gelöst-kasten-gelöstsvelte). Ein Klick im Projektbaum öffnet die Datei im Zusatzfenster und holt es nach vorn.
- **Nichts geht verloren.** Das Dokument bleibt im Kern und wechselt nur den Besitzer. Schließen des Fensters gibt den Inhalt ans Hauptfenster zurück (es zeigt ihn nicht von selbst). Die Rückfrage beim Beenden, Projektwechsel und Schließen des Hauptfensters nennt jede ungespeicherte Datei mit dem Namen ihres Fensters; Umbenennen, Verschieben und Rückgängig im Baum sind auch bei ungespeicherten Dateien in Zusatzfenstern gesperrt. Beim Projektwechsel schließen sich Editorfenster mit unveränderter Datei; eines mit ungespeicherten Änderungen bleibt offen. **Soll (bestätigt, 2026-12-14):** Jedes Projekt merkt sich, welche Editorfenster mit welcher Datei offen waren; sie gehen bei der Rückkehr ins Projekt und beim nächsten Start wieder auf. Ein Fenster, das du selbst schließt oder zurückholst, ist für dieses Projekt vergessen.
- Kürzel für die Datei (Speichern, Rückgängig, Zwischenablage, Exportieren, Ansicht) wirken im Fenster. **Soll (bestätigt, 2026-12-14):** Der Export-Dialog erscheint in dem Fenster, aus dem exportiert wird (Ziele sind die Quelltext-Reiter des Hauptfensters). **Soll (bestätigt, 2026-12-14):** Bauen und Starten speichern aus einem Editorfenster zuerst nur dessen Datei und laufen im Hauptfenster (das wie immer die Code-Reiter speichert); **Alle speichern** (`Cmd/Strg+Alt+S`) speichert aus jedem Fenster alles: Code-Reiter, Editoren im Hauptfenster und alle Editorfenster. **Soll (bestätigt, 2026-12-14):** Muss dabei etwas gefragt werden (Name, außerhalb geändert), kommt das Hauptfenster nach vorn. Dateien aus dem Dateimanager lassen sich auf das Disk-Fenster ziehen. Die geführte Tour holt die Editoren zurück.

### Code-Fenster (dev#116, Etappe E3a)

**Soll (bestätigt, 2026-12-16)**, Entscheidungen N1 bis N12 des Inhabers; gebaut in E3a, soweit nicht anders gekennzeichnet.

- **Zwei Gefäße für Text:** das Dokumentenfeld des Hauptfensters und das **Code-Fenster** (Kennung `fenster-code`, höchstens eines). **Jede Textdatei gehört genau einem Gefäß**; der Kern führt die Tabelle „Datei → Gefäß“. Unbenannte Reiter (Notizen) und Systemreiter stehen nicht darin und ziehen nach Regeln unten um oder bleiben.
- **Umzug eines Reiters ist Verschieben, keine Kopie:** Knopf `popout` rechts in der Reiterleiste („In eigenem Fenster öffnen“, im Code-Fenster `popin`: „Ins Hauptfenster“), Eintrag im Kontextmenü des Reiters und **Cmd/Strg+Alt+A** bewegen den **aktiven Reiter** in das jeweils andere Gefäß (N2). Text, Auswahl, Rückgängig-Verlauf, ungespeichert-Punkt, Haltepunkte und Lesezeichen kommen mit; das Ziel meldet „übernommen“, erst dann gibt die Quelle den Reiter ab (nach 6 s ohne Antwort bleibt er, wo er war, mit Meldung). Schreibgeschützte Reiter (Systembibliothek, erzeugte Dateien) bleiben.
- **Öffnen folgt dem Besitzer:** eine Datei, die im anderen Gefäß offen ist, öffnet sich dort (und holt dessen Fenster nach vorn). Eine Datei ohne Besitzer öffnet in dem Gefäß (Hauptfenster oder Code-Fenster), das zuletzt den Fokus hatte (Entscheidung des Inhabers 2026-12-18: wer im Hauptfenster klickt, bekommt die Datei dort), mit dem Hinweis „main.asm im Code-Fenster geöffnet“ (N1). Mediendateien öffnet immer das Hauptfenster.
- **Das Code-Fenster schließt sich selbst, wenn sein letzter Reiter geht** (N3). Mit dem Schließknopf des Fensters oder „Alle zurückholen“ gehen **alle Reiter ins Hauptfenster** (ungespeichert bleibt ungespeichert), nichts geht verloren. Beim Projektwechsel schließt es sich (die Rückfrage vorher nennt jede ungespeicherte Datei mit „(Code)“). Es wird beim Start nicht von selbst geöffnet; ein Projekt merkt sich aber, welche Dateien in ihm lagen, und öffnet sie bei der Rückkehr dort wieder. N7: nichts kommt von selbst nach vorn.
- **Aufbau:** oben die Reiterleiste (Titelleiste am Mac, links Platz für die Fensterknöpfe, ziehbar), darunter ein oder zwei Editorhälften (geteilte Ansicht wie im Hauptfenster, N5), unten die **Fußzeile**. Kein Projektbaum, keine Ablage, kein Panel. Kleinste Größe **480 × 360**, Vorgabe 900 × 700. Fenstertitel „VintageCoder · Code“.
- **Fußzeile des Code-Fensters (Soll (bestätigt, 2026-12-16), N9):** **26 px** hoch (`--h-fuss`, fest: `height`, `min-height`, `max-height`, `box-sizing: border-box`, kein Schrumpfen; sie darf nie aus der Schrift folgen, in WebView2 maß sie sonst 18,5 px), `data-rahmen="fuss"`, Text `--fs-1` in `--dim`, oben eine Trennlinie. Von links: Zeile und Spalte (`Zeile 40, Spalte 9`), Sprache und Dialekt, Zeilenende, Kodierung (`UTF-8`); rechtsbündig die Zahl der **Probleme** (einziger Knopf, öffnet im Hauptfenster die Ablage „Probleme“) und der Stand des Builds. Unter **600 px** Fensterbreite steht nur `40:9`, die Sprache und die Probleme. Sie ersetzt die Statuszeile (34 px) des Hauptfensters nicht, sie ist die einzige Ausnahme von „Zusatzfenster haben keine Statuszeile“.
- **F1 und „Hilfe“ im Code-Fenster (Soll (bestätigt, 2026-12-18); gebaut)** öffnen das abdockbare Hilfefenster mit dem Wort unter dem Cursor und der Sprache des Reiters dort, nicht die Hilfe im Hauptfenster. Das Hauptfenster legt das Fenster bei Bedarf an und bleibt, wo es ist.
- **Bauen, Starten, Debuggen** (F5, F6, F7 und Menü) speichern zuerst die Reiter des Code-Fensters und laufen im Hauptfenster; **Alle speichern** und Bauen im Hauptfenster speichern auch die Reiter des Code-Fensters. Debuggen holt das Hauptfenster nach vorn, **außer** das Debugger-Fenster ist offen: dann zeigt sich die Sitzung dort und das Hauptfenster bleibt, wo es ist.
- **Export-Dialog und Register-Designer** (Ziel „In Quelltext kopieren“, „Einfügen“) sehen auch die Dateien im Code-Fenster, lesen sie über das andere Fenster und schreiben dorthin; das Fenster der Datei kommt dabei nach vorn. **Soll (bestätigt, 2026-12-18; gebaut):** Auch „Aus Quelltext lesen“, „Ersetzen“ und die Zeilennummern bei BASIC-Zielen wirken auf Dateien im Code-Fenster, mit deren ungespeichertem Text. „Aus Quelltext lesen“ nimmt im Hauptfenster dessen aktiven Quelltext-Reiter, hat es keinen, den aktiven des Code-Fensters; aus dem Code-Fenster selbst (Befehl, Kontextmenü) geht die Auswahl an das Hauptfenster, wo der Designer steht.
- **Haltepunkte, Lesezeichen und die Ausführungszeile** gelten für beide Gefäße; der Debugger sieht die Marken beider. Die Zwischenkopie (N8): beide Fenster sichern ungespeicherten Text alle 1,5 s im Kern, der ihn je Projekt in einer Datei im Konfigurationsordner hält; beim nächsten Start bietet das Hauptfenster **Wiederherstellen** oder **Verwerfen** an (Rückfrage nach 11.13, „Abbrechen“ lässt die Sicherung stehen). Antwortet das Code-Fenster beim Schließen nicht, kommt sein letzter Stand aus der Zwischenkopie ins Hauptfenster.
- **Gelöst-Kasten für Code (11.25):** stehen alle Text-Reiter im Code-Fenster, zeigt das Dokumentenfeld statt des Leertexts „n Dateien sind im Code-Fenster“ mit **Fenster zeigen** und **Alle Reiter ins Hauptfenster**.

### Bereiche der Arbeitsfläche

Vier Bereiche: **Seitenleiste** (Projektbaum), **Dokumentenfeld**, **Ablage** (unter dem Editor) und **Panel** (Maschine). Jeder außer dem Dokumentenfeld
lässt sich zu einem Streifen einklappen; einer kann die Fläche füllen (Maximieren per Kopfknopf, Doppelklick auf den Kopf oder Befehl).
Zen und „maximiert“ werden nie gemerkt, Größen und Sichtbarkeit schon.

**Soll (bestätigt, 2026-12-12; gebaut):** Die **Ablage ist standardmäßig eingeklappt** und zeigt dann einen Streifen (`.dockstrip`, 28 px, volle Breite): Pfeil, „Ablage“ oder die Zahl der Probleme, dahinter die letzte Meldung des Protokolls (abgeschnitten). Klick, Enter und Leertaste öffnen sie am passenden Reiter (Probleme, sonst Ausgabe).
Ein Ereignis klappt sie von selbst auf (`dockAuto` in `layout.svelte.ts`): Build gestartet (Ausgabe, nur wenn sie zu ist), Build mit Fehlern (Probleme), Programmstart und -ende mit Fehlercode (Ausgabe, nur wenn zu), Fehler beim Start (Ausgabe), Testlauf (Tests). Das Selbstaufklappen verschiebt den Quelltext nicht (der Editor behält Cursor und Scrollposition, er wird nur niedriger),
wird **nicht gemerkt** und lässt Zen sowie einen maximierten Bereich in Ruhe. Was der Inhaber selbst tut (Reiter, Streifen, Schließen, Befehl ⌘J, Statuszeile), wird gemerkt (`dockSetzen`, `lay.dockWahl`); ohne gemerkte Wahl bleibt sie zu. Schließt der Inhaber sie, bleibt sie bis zum nächsten Ereignis zu.
Die Vorgabehöhe der aufgeklappten Ablage bleibt 210 px (Tabelle unten unverändert).

| Größe | kleinste | Vorgabe | größte |
|---|---|---|---|
| Seitenleiste (Breite) | 180 | 252 | 520 |
| Panel (Breite) | 220 | 300 | 700 |
| Ablage (Höhe) | 90 | 210 | 700 |

Trennlinien (`Splitter`): ziehen, Pfeiltasten (mit Umschalt 50 statt 10 px), Pos1/Ende, Doppelklick stellt die Vorgabe her.

## 3. Navigation

**Ist** (`ui/src/lib/nav.ts`, Kopfzeile Variante A). Hauptbereiche in der Kopfzeile, links davor die Startseite. Hat der **aktive** Hauptbereich Unterseiten, zeigt sein Knopf die aktuelle Unterseite und ein Dreieck; ein Klick darauf öffnet ein Menü mit den Unterseiten.

| Hauptbereich | Unterseiten |
|---|---|
| Startseite | – |
| Projekt | Übersicht, Einstellungen, Ausgabe, Export |
| Code | – |
| Grafik | Sprites, Zeichensatz, Tiles, Bildschirm, Maps, Palette |
| Musik | – (Tracker) |
| Daten | Disk, Hex, Speicher, Register |
| Debug | – (Quelltext, Disassembly, Speicher) |

- Der aktive Bereich ist in der Hauptnavigation markiert (`aria-current="page"`). **Ist:** Auf den Einstellungen der App ist kein Hauptbereich markiert und kein Menü offen (bei Galerie, Hilfe, Einrichtung und Messung bleibt der Bereich markiert, aber ohne Unterseite und ohne Menü).
- **Unterseite im Knopf (Ist):** nur bei Projekt, Grafik und Daten und nur beim **aktiven** Hauptpunkt: „Grafik · Sprites ▾“ ein Knopf (`Segment.svelte` mit `Menu.svelte`, `plain`). Die Unterseite steht in der Nebenfarbe `--dim` mit einem Punkt davor (`--faint`), das Dreieck ist `--dim` und bei Zeiger oder offenem Menü `--accent2`. Der Hover-Hinweis ist „Unterbereiche“ (`nav-sub-label`).
- **Menü (Ist):** Klick auf den aktiven Knopf öffnet es unter dem Knopf ([11.10](#1110-menüs)): `menuitemradio`, ✓ an der aktuellen Seite, Pfeil auf/ab, Eingabe wählt, Esc schließt und gibt den Fokus an den Knopf zurück, Klick daneben schließt, am Fensterrand klappt es um. Ein Klick auf einen **anderen** Hauptpunkt wechselt wie bisher zu dessen zuletzt benutzter Unterseite (kein Menü). Code, Musik, Debug und Startseite haben kein Menü.
- **Namen (Ist):** Der Knopf trägt `aria-haspopup="menu"`, `aria-expanded` und `aria-current="page"`; sein Name für Hilfstechnik ist „Hauptbereich, Unterseite“ (zum Beispiel „Grafik, Sprites“). Kürzel und Befehle der Unterseiten (`nav:<bereich>:<seite>`, Cmd/Strg+Alt+…, Befehlspalette) bleiben unverändert.
- Bei sehr hohem Zoom wird die ganze Hauptnavigation zu einem Menüknopf ([14](#14-fensterbreiten-und-anpassung), Stufen 6 und 7).
- Frühere Seitennamen bleiben über `SUB_ALIAS` gültig. Eine umbenannte Seite bekommt dort einen Eintrag.
- Ein Editor, den das Release nicht enthält oder das Projekt abgeschaltet hat, fehlt in der Navigation; sein Befehl meldet den Grund.

## 4. Rahmen der Arbeitsansichten

**Soll (bestätigt, 2026-12-11).** Gilt für jede Ansicht, in der man an einem Dokument arbeitet oder ein Programm untersucht.

```
┌───────────┬──────────────────────────────────────────────────────────────────┐
│           │ ② Kopfzeile: [Art] Name ●  Maße          … Aktionen   Speichern  │ 40
│           ├──────────────────────────────────────────────────────────────────┤
│ ① Projekt-│ ③ Werkzeugleiste (genau eine)                        Ansicht     │ 40
│   baum    ├──────────────┬─────────────────────────────┬─────────────────────┤
│           │ ④ Liste      │ ⑤ Arbeitsfläche             │ ⑥ Seitenspalte      │
│           │    230       │    füllt den Rest           │    300              │
│           │              │                             │  Werkzeug           │
│           │              │                             │  Dokument           │
│           │              │                             │  Info               │
│           ├──────────────┴─────────────────────────────┴─────────────────────┤
│           │ ⑦ Fußzeile: Position · Auswahl · Meldung zur Ansicht             │ 26
└───────────┴──────────────────────────────────────────────────────────────────┘
```

Bilder: `assets/docs/mockups/layout-0.5.0/` (liegt nur lokal).

**Ist:** Baustein `Rahmen.svelte` (②–⑦), Leisten aus Daten (`leiste.ts`, `Leiste.svelte`); ① steht in `App.svelte`. Umgestellt (Etappe 1, abgeschlossen): **Sprites, Zeichensatz, Tiles, Bildschirm, Maps, Palette, Tracker, Disk, Hex, Speicher**; mit Etappe 2 auch der **Debugger** (`DebugView.svelte`, ohne Ausnahme in `tools/check_design.py`). Der Debugger hat keine Datei-Aktionen im Sinn von ②: die Kopfzeile trägt Status, „Snapshot …“ und „Debuggen beenden“.
**Bestätigte Ausnahme (Entscheidung des Inhabers, 2026-12-19): der Projektbaum im Debugger.** Im Debug-Bereich ist ① nicht der volle Baum, sondern ein schmaler Streifen: standardmäßig zu, per Streifenknopf aufklappbar (dann derselbe Baum wie sonst); der Zustand `ui.debugBaum` ist ein eigener (Vorgabe `false`, wird nicht gemerkt; `state.svelte.ts`, `App.svelte`, Befehl „Seitenleiste“ in `commands.ts`). Grund: Der Debugger braucht die Breite für Quelle, Register, Speicher und Variablen (900 × 600). Er ist die einzige Arbeitsansicht mit dieser Abweichung; sie bleibt, bis der Inhaber etwas anderes entscheidet. Zeichensatz, Kacheln und Palette haben keine eigene Dateiliste (der Projektbaum wählt); Bildschirm und Maps zeigen die Dateien derselben Art unter der Zeichen- bzw. Kachelauswahl; die Palette hat keine Liste, die Farben sind die Arbeitsfläche. Die Hex-Ansicht schaltet bei schmaler Fläche (900 × 600) von selbst auf 8 Bytes je Zeile, damit die Textspalte nicht abgeschnitten wird; wer 16 ausdrücklich wählt, scrollt. Die Ansicht „Tiles/Zellen“ der Maps steht als Umschalter in der Werkzeugleiste, die Auswahl-Aktionen im Kasten Werkzeug.

### ① Projektbaum
In jeder Arbeitsansicht derselbe, mit derselben Breite wie im Code-Bereich. Die gewählte Datei ist die geöffnete. Einklappbar zum Streifen. **Ist (#65):** Die Projektdatei (`name.vcprj` im Projektordner) steht nicht im Baum; die Projekt-Einstellungen erreicht man über den Bereich Projekt (Cmd/Strg+Alt+0) und den Befehl „Projekt-Einstellungen …“. Dateien in Unterordnern und alle übrigen Dateien erscheinen unverändert.

### ② Kopfzeile des Dokuments
- Von links: Art-Marke („Sprite“, „Diskette“), Name, Punkt für ungespeichert, Maße oder Format in gedämpfter Schrift.
- Rechts **alle** Datei-Aktionen, in dieser Reihenfolge: Neu, Öffnen, Importieren (z. B. „PNG laden …“), Exportieren, **Speichern** (Hauptknopf, zuletzt), danach „⋯“.
- Datei-Aktionen stehen nirgends sonst: nicht in der Werkzeugleiste, nicht als Knopfspalte, nicht zusätzlich in der Seitenspalte.

### ③ Werkzeugleiste
- Genau eine Zeile: links Werkzeuge und Operationen in Gruppen (Trennstrich zwischen Gruppen), rechts Ansichtsoptionen (Raster, Zoom, Vorschau).
- Passt nicht alles, wandert der Rest in ein „⋯“-Menü. Es gibt keine zweite Zeile.
- Reihenfolge der Gruppen: Zeichnen/Setzen · Umformen · Rückgängig/Wiederholen · Prüfen.
- **Debug-Leiste (Soll (bestätigt, 2026-12-16); gebaut):** Die Aktionen Weiter, Anhalten, Beenden, Über, Hinein, Hinaus und Rückblick tragen **Symbol und Text**, solange der Platz reicht; im Knopf steht zusätzlich das **Kürzel** (`Kbd`), solange noch mehr Platz ist. Es weicht in dieser Reihenfolge: zuerst das Kürzel, dann der Text (Beenden, Hinaus, Rückblick; dann Anhalten; dann Über und Hinein; zuletzt Weiter, Feld `textRang`), dann gehen Aktionen nach `rang` in das Menü „⋯“ ([11.20](#1120-rahmen-und-leisten-rahmensvelte-leistesvelte)); der Tooltip nennt Name, Kürzel und bei Sperre den Grund. Es ist **höchstens ein Knopf gefüllt** (`.btn.pri`): Weiter, solange das Programm angehalten ist, Anhalten, solange es läuft; ohne Sitzung ist keiner gefüllt. Es gibt kein „Neu starten“. Im Debugger-Fenster (420 × 360 und kleiner) bleiben dadurch nur die Symbole, Weiter gefüllt; eine Lauf-Gruppe gibt es dort nicht (F5/F6/F7 gehen an das Hauptfenster).

### ④ Liste
Die Teile des Dokuments oder die Dateien derselben Art (Bilder, Zeichen, Muster, Register, Disketten, Haltepunkte). 230 px, eigene Überschrift, Anlegen/Kopieren/Löschen direkt darunter.
Hat eine Ansicht keine Liste, entfällt die Spalte, die Reihenfolge der übrigen bleibt.

### ⑤ Arbeitsfläche
Eingepasst, Vergrößerung in ganzen Stufen, höchstens **ein** Scrollbereich. Hintergrund `--canvas`.

### ⑥ Seitenspalte
300 px, Kästen in fester Reihenfolge:

| Kasten | Inhalt | gespeichert | Rückgängig |
|---|---|---|---|
| Werkzeug | Farbe, Pinsel, Oktave, Ausgabeart | nein | nein |
| Dokument | Eigenschaften der Datei | ja | ja |
| Info | nur Anzeige: Speicherbedarf, Belegung, CPU | – | – |

Die Seitenspalte darf scrollen.

**Soll (bestätigt, 2026-12-15): Jeder Kasten der Seitenspalte lässt sich einzeln zuklappen**, in allen Editoren, weil die Kästen viel Platz brauchen. Der Kopf des Kastens ist der Knopf (`Kasten.svelte`, Pfeil `chevd` vor der Überschrift, zugeklappt nach rechts gedreht; `aria-expanded`; Klick, Enter und Leertaste); zugeklappt bleibt nur die Kopfzeile. Der Zustand gilt je Art und Überschrift des Kastens und wird gemerkt (`localStorage`, `kasten:<art>:<Überschrift>`); offen ist die Vorgabe. Der Inhalt bleibt im Dokument (verborgen, nicht entfernt), damit Zustände und Eingaben erhalten bleiben. Neue Kästen in der Seitenspalte nutzen `Kasten.svelte` mit `art` und bekommen das damit.

### ⑦ Fußzeile der Ansicht
Zeigerposition, Auswahl, Größe der Auswahl, Meldungen zur Ansicht. Keine Knöpfe.

### Zuordnung je Ansicht

**Soll (Vorschlag).** Gezeichnet sind Sprites, Disk, Debug und Register; die übrigen Zeilen sind aus dem Rahmen abgeleitet. **Soll (bestätigt, 2026-12-15):** die Zeile *Maps* samt Aufbau nach [11.26](#1126-große-und-scrollende-maps-kartenviewsveltekartenuebersichtsveltekartenanbauensveltekartenscrollsvelte).

| Ansicht | Liste | Arbeitsfläche | Seitenspalte (Werkzeug / Dokument / Info) |
|---|---|---|---|
| Sprites | Bilder, Animationen | Pixelraster | Zeichenfarbe / Sprite / Speicher |
| Zeichensatz | Zeichen | Zeichenraster | Farbe / Zeichensatz / Belegung |
| Tiles | Tiles | Tile-Raster | Zeichen, Farbe / Tileset / Speicher |
| Bildschirm | Dateien, Zeichenauswahl | Bildschirm | Farbe / Bildschirm / Ausgabe |
| Maps | Dateien, Tiles | Übersicht (nur große Maps), Map, darunter die Screens | Auswahl / Map, Scrollen / Speicher und Prüfung |
| Palette | Farben | Palette und Vorschau | Mischer / Palette / Werte |
| Tracker | Positionen, Muster, Instrumente | Mustereditor | Oktave, Instrument / Song / Kanäle |
| Disk | Disketten | Verzeichnis, Belegungskarte | – / Datei / Sektor, Belegung |
| Hex | Dateien | Hexfeld | Suche / – / Wert unter dem Cursor |
| Speicher | Abschnitte | Speicherplan | Filter / – / Details |
| Debug | Aufrufkette, Haltepunkte, Beobachten (ohne Register: Hinweiskästen statt Listen) | Quelltext (Hauptansicht), Disassembly daneben oder allein, Speicher darunter (Reiter Speicher/Stack, im Rückblick auch Verlauf; „Folgen“ springt zum nächsten Zugriff des Befehls an der PC-Zeile, eine eigene Adresse schaltet es aus); Ansicht „Takte“ ersetzt die Quelle durch Balken und Routinentabelle ([11.22](#1122-rückblick-und-takte-debugger-e3-soll-vorschlag-und-versionssperre)) | – / – / Bildschirm, Takte, CPU (und „CPU damals“), Chips |
| Register (Stufe 3, Ist) | Register des Chips, nach Gruppen, mit Suche | Bits und Felder (Hex/Dez/Bin, acht Bitkästchen, Farbtafel bei Farbton+Helligkeit, Gesamtwert bei Werten über mehrere Register, Felder) | Ausgabe / Ziel / Vergleich (mit Wert aus dem Quelltext) |

**Soll (bestätigt, 2026-12-11): Der Code-Bereich behält seinen Aufbau** (Projektbaum, Reiter mit Editor, Ablage, Panel „Maschine“) und bekommt weder Dokument-Kopfzeile noch Werkzeugleiste.
Er folgt aber den Werten für Schrift, Ecken, Abstände und Höhen und den [Bausteinen](#11-bausteine); das Panel „Maschine“ sieht aus wie die Seitenspalte (⑥) der anderen Ansichten.

## 5. Seiten

Startseite, Projekt (vier Unterseiten), Einstellungen der App und Hilfe sind **Seiten**, keine Arbeitsansichten.

**Ist:** Karten ohne Projektbaum; Projekt und Einstellungen schmal und linksbündig, rechts viel leere Fläche.

**Soll (bestätigt, 2026-12-11).** Bilder `assets/docs/mockups/layout-0.5.0/07` bis `10` (nur lokal).

- Inhalt **mittig**, auf allen Seiten gleich breit: **1180 px** (schmaler, wenn das Fenster kleiner ist).
- Seitenüberschrift 18 px; darunter Kästen nach [11.6](#116-kasten-card), ein oder zwei Spalten mit 12 px Abstand.
- Keine Kopfzeile mit Datei-Aktionen, keine Werkzeugleiste, kein Projektbaum.
- **Projekt:** Übersicht einspaltig über die volle Breite, Einstellungen zweispaltig; Ein/Aus als Schalter.
- **Einstellungen der App:** links die Seitenliste (220 px), rechts zwei Spalten; *Verwerfen* und *Speichern* unten rechts. In der Hauptnavigation ist nichts markiert.
- **Startseite:** Schriftzug, vier Kacheln, zuletzt geöffnete Projekte als Kasten, Beispielkarten in vier Spalten.
- **Beispielkarten (Ist, bestätigt 2026-12-12, dev#60):** Jede Karte hat **Öffnen** (immer, auch bei schreibgeschützten Beispielen) und kleiner daneben **Kopieren …**; beide mit Tooltip („Öffnet eine Kopie in deinem Ordner“). Über den Karten steht eine ruhige Hinweiszeile (`.dim .small`), der Beispiel-Dialog trägt dieselbe. „Öffnen“ legt still eine Arbeitskopie in `<Projektordner>/Beispiele/<System>/<Name>` an und meldet **einmalig** als Meldung ([11.14](#1114-meldungen-toastssvelte)) „Beispiel in deinen Ordner kopiert: …“; keine Rückfrage. **Projekt ▸ Beispiel zurücksetzen …** (nur in einer Beispielkopie aktiv, sonst in der Befehlspalette gesperrt mit Grund) fragt nach ([11.13](#1113-rückfrage)): Bestätigungsknopf „Zurücksetzen“, der Text nennt die Sicherung `<Name>.sicherung-<Datum>`, die vorher neben der Kopie angelegt wird.
- **Geführte Tour (bestätigt, 2026-12-11; Ist):** auf der Startseite (rechts neben „Zuletzt geöffnet“, unter 760 px darunter) und in der Themenspalte der Hilfe ein Kasten *Touren* (`TourKasten.svelte`, [11.19](#1119-tour-karte-und-markierung-tourkartesvelte); bei unterbrochener Schnellübersicht *Fortsetzen* und *Von vorn*). Vor der ersten Tour auf der Startseite eine schmale, ruhige Hinweiszeile (`TourHinweis.svelte`; kein Dialog, kein Fokus) und ein Eintrag in der Statuszeile: *Schnellübersicht*, *Später* (höchstens dreimal, bis zum nächsten Start), *Nein danke*; nie neben Willkommensfenster oder Assistent. Befehle *Geführte Tour: Schnellübersicht* und *Geführte Tour: zur Karte* (Menü Hilfe und Palette, kein Kürzel). Kein „?“-Symbol in der Kopfzeile.

- **Hilfe (dev#116; Soll (Vorschlag), soweit nicht anders gekennzeichnet):** breit (ab 700 px) zwei Spalten: Themen 280 px, Text. Darunter (auch im Hauptfenster) und im eigenen Fenster eine Leiste über die ganze Breite: Schließen (nur Hauptfenster), **Themen**, Zurück, Herauslösen bzw. Ins Hauptfenster. Schmal verdeckt die Themenliste den Text, nicht daneben; ein gewähltes Thema schließt sie. **Soll (bestätigt, 2026-12-14):** diese schmale Fassung mit „Themen“ gilt auch im Hauptfenster unter 700 px. Im eigenen Fenster unter 340 px tragen alle Knöpfe der Leiste nur ihr Symbol; die Leiste bleibt einzeilig. **Soll (bestätigt, 2026-12-14):** Statt des Kastens *Touren* steht im Hilfefenster der Knopf „Geführte Tour im Hauptfenster starten“.

## 6. Farben

**Ist** (`ui/src/app.css`). Drei Schemata – **Dunkel** (Vorgabe), **Hell**, **Hoher Kontrast** – und „System“, das Dunkel oder Hell nach `prefers-color-scheme` wählt.
Das Schema steht als `data-theme` am Wurzelelement; bei „System“ fehlt das Attribut.

### 6.1 Rollen

| Variable | Dunkel | Hell | Hoher Kontrast | Verwendung |
|---|---|---|---|---|
| `--bg` | `#0b0c0f` | `#e4e5ea` | `#000000` | tiefster Grund |
| `--win` | `#101216` | `#f4f4f7` | `#000000` | Fensterfläche |
| `--card` | `#171a20` | `#ffffff` | `#000000` | Karten, Dialoge, Menüs |
| `--raise` | `#1e222a` | `#f1f2f6` | `#14141a` | Knöpfe, Eingaben, Kästen auf Karten |
| `--hover` | `#252a33` | `#e8eaf0` | `#26262e` | Zeiger darüber |
| `--canvas` | `#0a0b0e` | `#eceef3` | `#000000` | Arbeitsfläche hinter Zeichnungen |
| `--codebg` | `#12141a` | `#ffffff` | `#000000` | Fläche hinter Quelltext |
| `--line` | Weiß 7 % | Dunkel 8 % | Weiß 55 % | feine Rahmen und Trenner |
| `--line2` | Weiß 12 % | Dunkel 14 % | Weiß 75 % | Rahmen von Eingaben und Schwebendem |
| `--swborder` | Weiß 32 % | Dunkel 40 % | Weiß 90 % | Rand um Farbfelder |
| `--text` | `#e9ebef` | `#16181d` | `#ffffff` | Text |
| `--dim` | `#9097a3` | `#636a77` | `#e4e6ee` | Nebentext, Beschriftungen |
| `--faint` | `#5d6471` | `#9aa1ad` | `#c2c6d2` | Deaktiviertes, Zierde |
| `--accent` | `#8c7dff` | `#5b4bdb` | `#ffd400` | Hauptknopf, Auswahl, Fokus |
| `--accent2` | `#b3a8ff` | `#4636c4` | `#ffe45c` | Akzent als Schrift |
| `--accentbg` | Akzent 16 % | Akzent 11 % | Akzent 22 % | Füllung des Gewählten |
| `--selbg` | Akzent 42 % | Akzent 30 % | Akzent 50 % | Textauswahl |
| `--on-accent` | `#ffffff` | `#ffffff` | `#000000` | Schrift auf `--accent` |
| `--ok` | `#4ade80` | `#16a34a` | `#4cff7a` | Erfolg |
| `--warn` | `#fbbf24` | `#b45309` | `#ffb84d` | Warnung, ungespeichert |
| `--err` / `--errbg` | `#ff6b6b` | `#dc2626` | `#ff6b6b` | Fehler, Zerstörendes |
| `--check1` / `--check2` | `#14171c` / `#1a1e25` | `#e6e8ee` / `#f1f2f6` | `#1c1c22` / `#2c2c34` | Schachbrett für Durchsichtiges |
| `--shadow` | weich, 45 % | weich, 14 % | 2 px weißer Rand | Schwebendes |

Es gibt **eine** Akzentfarbe je Schema. Neue Farben werden als Rolle in `app.css` angelegt, für alle drei Schemata und den `prefers-color-scheme`-Block.

### 6.2 Syntaxfarben und Randmarken

| Variable | Dunkel | Hell | Bedeutung |
|---|---|---|---|
| `--tok-comment` | `#7d8590` | `#6b7280` | Kommentar (kursiv) |
| `--tok-string` | `#a5d6a7` | `#1f7a3a` | Zeichenkette |
| `--tok-number`, `-hex`, `-bin` | `#ffb86c` | `#b45309` | Zahlen |
| `--tok-directive`, `--tok-keyword` | `#f78fb3` | `#b0286a` | Direktive, BASIC-Schlüsselwort (getrennt einstellbar) |
| `--tok-mnemonic` | `#b3a8ff` | `#4636c4` | Mnemonic (600) |
| `--tok-label`, `--tok-register` | `#7cc4ff` | `#0b6bb5` | Label, Register |
| `--tok-symbol` | `#e9ebef` | `#16181d` | Bezeichner |
| `--tok-todo` | `#5eead4` | `#0f766e` | ToDo-Marke „Aufgabe“ (TODO, NOTE): fett, Hinterlegung 16 % |
| `--tok-fixme` | `#ff9e7a` | `#b4361b` | ToDo-Marke „Mangel“ (FIXME, HACK, XXX): fett, Hinterlegung 16 %, gepunktet unterstrichen |
| `--tok-bad` | `#ff6b6b` | `#dc2626` | unlesbar (Wellenlinie) |
| `--mk-bp` / `--mk-bm` | `#ff5d5d` / `#4ea8ff` | `#d93636` / `#1c7bd6` | Haltepunkt (Kapsel hinter der Zeilennummer) / Lesezeichen (Balken unter den Ziffern) |
| `--debug-pfeil` | `#facc15` | `#a16207` | Pfeil der aktuellen Debug-Zeile zwischen Nummer und Code (hell dunkler, damit er 3 : 1 erreicht) |

Suchtreffer: `--find-bg`, `--find-line`, `--find-sel`, `--find-sel-text`. Haltepunkt und Lesezeichen unterscheiden sich in der **Form**, nicht nur in der Farbe.
Im Hohen Kontrast gelten die Syntaxfarben von Dunkel.

**Syntaxfarben frei wählbar (Soll (bestätigt, 2026-12-15); gebaut, dev#115):** Einstellungsseite *Syntaxfarben* (zwischen Editor und Toolchain, `views/einst/Syntaxfarben.svelte`) überschreibt je Schema (Dunkel, Hell) die elf Rollen `comment`, `string`, `number`, `directive`, `keyword`, `mnemonic`, `label`, `register`, `symbol`, `todo`, `fixme` als CSS-Variablen `--tok-*` am Wurzelelement (`syntaxfarben.svelte.ts`); gespeichert wird nur Geändertes in der Einstellungsdatei (`syntax_colors`), nicht in `localStorage`, und an alle Fenster gemeldet (`fenster_design`). Nur die Farbe ist einstellbar, kein Schriftschnitt. Hoher Kontrast ist fest und gesperrt (Begründung steht auf der Seite). Jede Zeile zeigt den Kontrast zum Editorgrund als Zahl **mit** ✓/⚠ (nie Farbe allein); unter 4,5 : 1 warnt die Farbwahl und bietet die nächste lesbare Farbe an, gesperrt wird nichts. Zurücksetzen: ↺ je Rolle, *Dieses Schema zurücksetzen* und *Alle Farben zurücksetzen* (beide mit Rückfrage nach 11.13). *Darstellung zurücksetzen* lässt die Syntaxfarben stehen (die Beschriftung sagt es); *Konfiguration zurücksetzen* setzt sie mit zurück. Haben zwei Rollen nach einer Änderung dieselbe Farbe, steht ein Hinweis. Eine Vorschau mit Beispielzeilen steht auf der Seite.

**ToDo-Marken im Editor (Soll (bestätigt, 2026-12-15); gebaut, dev#112):** Zwei Farbrollen (Aufgabe, Mangel); die Form trägt den Unterschied zusätzlich (fett, Hinterlegung, FIXME gepunktet unterstrichen). Gerechnet gegen `--codebg`: `--tok-todo` 12,4 (Dunkel) · 5,5 (Hell), `--tok-fixme` 9,1 · 6,0.

**Rand des Code-Editors** (**Ist**, bestätigt 2026-12-11 mit Variante V1 der Mockups `assets/docs/mockups/layout-0.5.0/editor-platz/raender/`; Code `ui/src/lib/cm.ts`).
Anlass: Die Zeilennummer gehört zur Quelltextzeile; ein großer Abstand lässt das Auge den Bezug verlieren. Reihenfolge links nach rechts:
Zyklen (nur Assembler, nur auf Wunsch, feste Breite) · Faltpfeil (16 × 18 px, immer sichtbar, klickbar) · Zeilennummer (rechtsbündig, Tabellenziffern) · Code.
Die Zelle der Zeilennummer hat **4 px Innenabstand links und 6 px rechts** der Ziffern; ein reservierter Streifen für Zeichen links der Nummer entfällt (Entscheidung des Inhabers 2026-12-13, Grundregel „keinen Platz verschwenden“, [14](#14-fensterbreiten-und-anpassung)). Die Zustände tragen ihre Form an der Nummer selbst, nie nur die Farbe.
Zwischen letzter Ziffer und Code liegt **ein Zeichen der Editorschrift** (8 px bei 13 px Schrift; gemessen 8 px). Es gibt keinen eigenen Markierungsrand und keine Spalte für Diagnosepunkte mehr. Die Breite von Faltpfeilspalte plus Zeilennummer beträgt bei 13 px Schrift und 3-stelligen Nummern 49,4 px (vorher 63,4 px), bei 2 Stellen 41,6 px, bei 4 Stellen 57,2 px (je 7,8 px je Stelle).

| Zustand | Form (Farbe nie allein) | Rolle |
|---|---|---|
| Haltepunkt | gefüllte **Kapsel** hinter der Nummer, Nummer schwarz und halbfett | `--mk-bp` |
| Lesezeichen | **Balken** (2 px) unter den Ziffern, Nummer in Textfarbe | `--mk-bm` |
| beides | Kapsel mit **Ring** (2 px) | `--mk-bp`, `--mk-bm` |
| Fehler | **Wellenlinie** (2 px) unter den Ziffern, Ziffern in Textfarbe (auf der Haltepunkt-Kapsel in Ziffernfarbe) | `--err` |
| Warnung | **Doppellinie** (zwei 1-px-Linien) unter den Ziffern, Ziffern in Textfarbe | `--warn` |
| aktuelle Debug-Zeile | **Pfeil** (4 × 9 px) rechts der Nummer im Abstand zum Code, Ziffern halbfett, Fläche hinter der Zelle, das Zeilenband bleibt; mit Haltepunkt rückt die Kapsel 2 px weiter vom Pfeil ab | `--debug-pfeil`, `--debugzeile` |

Bedienung wie bisher: Klick auf die Nummer setzt oder entfernt den Haltepunkt, Umschalt-Klick das Lesezeichen, F9, Strg/Cmd+F2 und die Befehle der Befehlstabelle gelten unverändert; Faltpfeil per Klick und Tastatur (Falten/Entfalten).
Linienformen: fest, Welle, Doppel; die drei sind auch bei einstelliger Nummer (8 px breit) unterscheidbar. Fehler und Warnung mit Lesezeichen in einer Zeile zeigen beide Formen, das Lesezeichen darunter. Zeichen links der Ziffern gibt es nicht mehr: Bei der breitesten Nummer ist dort kein Platz, und Marken dürfen sich bei 4-stelligen Nummern nicht überlappen. Hinweis und Information (kein Fehler, keine Warnung) bekommen kein Randzeichen; ihre gepunktete Wellenlinie bleibt. Der Rand ist für Bildschirmleser verborgen (`aria-hidden`); die Zustände stehen als Text bereit
([15](#15-barrierefreiheit)). Die Quellansicht des Debuggers (`DebugQuelle.svelte`) trägt denselben Rand: Sie holt die Regeln der Zeilennummer aus `cm.ts` (`randRegeln`/`randCss`), zeigt also Kapsel, Balken und Debug-Pfeil mit denselben Formen und Rollen (ihre Nummernspalte ist `Stellen · 1ch + 10px` breit); einen Faltpfeil hat sie nicht (sie faltet nicht), Fehler und Warnung zeigt sie nicht (die Diagnosen gehören dem Editor). Der Disassembler daneben hat weiterhin seinen runden Haltepunkt-Knopf.

### 6.3 Kontrast

Gerechnet nach WCAG 2 aus den Werten oben (auf `--card` / auf `--raise`):

| Rolle | Dunkel | Hell | Hoher Kontrast |
|---|---|---|---|
| `--text` | 14,6 / 13,4 | 17,8 / 15,9 | 21,0 / 18,3 |
| `--dim` | 5,9 / 5,4 | 5,4 / 4,9 | 16,9 / 14,7 |
| `--faint` | 2,9 / 2,7 | 2,6 / 2,3 | 12,3 / 10,7 |
| `--accent` | 5,4 / 4,9 | 6,0 / 5,4 | 14,7 / 12,8 |
| `--ok` | 10,0 / 9,1 | 3,3 / 2,9 | 15,9 / 13,9 |
| `--warn` | 10,4 / 9,5 | 5,0 / 4,5 | 12,2 / 10,7 |
| `--err` | 6,3 / 5,7 | 4,8 / 4,3 | 7,6 / 6,6 |
| `--on-accent` auf `--accent` | 3,2 | 6,0 | 14,7 |

Rand des Code-Editors (gerechnet gegen `--codebg` bzw. die Kapsel): Schwarz auf der Haltepunkt-Kapsel `--mk-bp` dunkel 7,0 · hell 4,5 · Hoher Kontrast 7,0 (Hoher Kontrast erbt die Dunkel-Rolle); die Kapsel gegen den Editorgrund 6,1 · 4,6 · 7,0;
Lesezeichen-Balken 7,3 · 4,3 · 8,4; `--debug-pfeil` 12,0 · 4,9 · 13,7. Im Kontrastmodus des Systems (`forced-colors`) tragen Systemfarben die Zustände (Kapsel `Highlight`, Linien, Balken und Pfeil `CanvasText`); die Formen bleiben.

Regeln: Lesbarer Text braucht mindestens 4,5; große Schrift und Bedienzeichen mindestens 3.
`--faint` ist **nie** für Text, den man lesen muss. `--ok` im Hellen nur mit Zeichen oder Text daneben.
In 0.4.0 fehlte im Hohen Kontrast das eigene `--on-accent` (weiße Schrift auf Gelb, 1,4); nach 0.4.0 behoben.
Im Dunklen erreicht Weiß auf dem Akzent nur 3,2.
**Soll (bestätigt, 2026-12-11):** Flächen mit Schrift darauf (Hauptknopf, Startkachel „Neues Projekt“) bekommen im Dunklen eine eigene, dunklere Füllung `--accent-fill: #6a58e0` mit weißer Schrift (5,1).
Hell und Hoher Kontrast benutzen als `--accent-fill` ihren `--accent`. Rahmen, Auswahl, Fokus und Schalter bleiben bei `--accent`.

### 6.4 Feste dunkle Zeichenflächen

Zeichenfläche, Bilderliste und Vorschau der Sprite-Werkzeuge tragen `.festdunkel`: Sie bleiben in jedem Schema dunkel wie ein C64-Bildschirm, damit Weiß sichtbar ist.

### 6.5 Farben der Zielsysteme

Farben von C64, Atari, TED usw. kommen aus `data/palettes/*.json` und werden nie als Rolle der Oberfläche benutzt. Farbfelder bekommen `--swborder` als Rand.

## 7. Schrift

### 7.1 Schriftarten (Ist)

- **Oberfläche:** Schrift des Systems (`--font-ui`: SF Pro, Segoe UI, Noto Sans …). Nicht gebündelt.
- **Fest:** JetBrains Mono 2.304 (OFL 1.1), gebündelt, **ohne Ligaturen** (`--font-mono`, Klasse `.mono`, `code`, `pre`). Für Quelltext, Adressen, Hex, Register, Rasterzellen, Dateinamen in Tabellen.
- **Kürzel** (`kbd`) in der Systemschrift: ⌘ ⌥ ⇧ fehlen in JetBrains Mono.
- Grundschrift 13 px, Zeilenhöhe 1,35.
- **Editor (Quelltext):** Zeilenhöhe nach Einstellung „Zeilenabstand“ (Einstellungen ▸ Aussehen, Auswahlgruppe): **Locker** 1,55 (Stand bis 0.4.0), **Standard** 1,35 (Vorgabe), **Kompakt** 1,25; gemerkt (`ed-lh`), wirkt sofort in allen offenen Editoren (`--ed-lh`, `ui/src/lib/zeilenabstand.ts`). Schriftgröße einstellbar, Vorgabe 13.
- **Ränder des Editors (Quelltext), von links:** Zyklen (`cm-gutter-cyc`, nur bei Assembler-Quelltext und eingeschalteter Einstellung „Zyklen anzeigen“, rechtsbündig, `--faint`, 11 px, **feste Breite** für „00–00“ von Anfang an, auch vor dem ersten Build und bei Zeilen ohne Zyklen; bei Schalter aus oder anderen Dateitypen 0 px) · Faltpfeil (16 px) · Zeilennummern (4 px Innenabstand links, 6 px rechts; Haltepunkt, Lesezeichen, Fehler, Warnung und Debug-Zeile siehe [6.2](#62-syntaxfarben-und-randmarken)). Die Zyklen stehen links und haben feste Breite, damit der Codeanfang nach einem Build und beim Wechsel zwischen Assembler-Dateien nicht springt. Schalter „Zyklen anzeigen“ (Ansicht ▸ „Zyklen im Editor anzeigen“, Einstellungen ▸ Editor, **Vorgabe aus** (dem Wort des Inhabers nach: Platz sparen), gemerkt als `ed-cycles`: nur der ausdrücklich gespeicherte Wert „1“ schaltet ein, ohne Eintrag bleibt der Rand weg) wirkt sofort in allen offenen Editoren (`cycCompartment` in `ui/src/lib/cm.ts`), ohne Kürzel wie „Zeilenumbruch im Editor“.

### 7.2 Leiter

**Soll (bestätigt, 2026-12-11).**

| Variable | px | Strichstärke | Verwendung |
|---|---|---|---|
| `--fs-1` | 11 | 600, Versalien, 0,06 em | Überschrift im Kasten, Spaltenkopf, Marke |
| `--fs-2` | 12 | 400 | Standard: Knöpfe, Tabellen, Kästen, Statuszeile |
| `--fs-3` | 13 | 400 | Baum, Eingaben, Menüs, Lesetext |
| `--fs-4` | 15 | 600 | Titel einer Ansicht oder eines Dialogs |
| `--fs-5` | 18 | 600 | Seitenüberschrift, Leerzustand |

Strichstärken nur 400 und 600 (700 nur in Syntax und festen Zahlen). Nie kleiner als 11 px.
Ausnahmen: Hilfe und Markdown-Vorschau (Leiter in `em`), Schriftzug der Startseite, Code-Editor (einstellbar, Vorgabe 13).

**Ist (2026-12-11):** nur noch `--fs-1` … `--fs-5` und relative Angaben (`em`, z. B. im Markdown); die Zwischenwerte wurden auf die nächste Stufe gesetzt (10 bis 11,5 → 11, 12/12,5 → 12, 13 bis 14 → 13, 15 bis 17 → 15, 18 und mehr → 18).

### 7.3 Zahlen

Tabellenziffern (`font-variant-numeric: tabular-nums`) oder feste Schrift, wo Zahlen untereinander stehen oder sich ändern. Zahlenspalten rechtsbündig.
Hexwerte mit `$` und Großbuchstaben (`$D011`). Dezimalzeichen nach der Sprache der Oberfläche, nicht des Systems (`dezimal()` in `i18n.ts`).

## 8. Maße, Abstände, Ecken, Ebenen

### 8.1 Abstände

**Ist (2026-12-20, Etappe E):** `--gap: 10px` zwischen den Karten. In `ui/src` (`app.css`, `lib/components/`, `views/`) nehmen `gap` und `padding` (auch `padding-left/right/top/bottom`) nur noch **0 · 4 · 8 · 12 · 16** (`--s-1` bis `--s-4`) oder `--gap`; `tools/check_design.py` meldet jeden anderen Wert als Verstoß. Das Skript prüft nur `<style>` und `app.css`; Werte in `style="…"` und `margin` sind nicht Teil der Prüfung (die Ansichten sind von Hand durchgesehen; einzige Abweichung: die Herkunftsmarke `padding:1px 8px` in `CommandPalette`).
**Soll (bestätigt):** innerhalb von Karten nur **4 · 8 · 12 · 16** (`--s-1` bis `--s-4`). Zwischen den Karten bleibt `--gap`.

**Rundung (Entscheidung des Inhabers):** ein Wert außerhalb der Skala geht auf den nächsten Skalenwert, bei Gleichstand auf den kleineren (6 → 4, 10 → 8, 14 → 12, 18 und mehr → 16). Zwei Abweichungen davon, damit nichts kollabiert: 2 px werden 4 (nicht 0), 1 px wird 0; und der Abstand zwischen Symbol und Text steht auf 8 (Tabelle unten). Ändert die Rundung eine Mindesthöhe, trägt der Baustein sie selbst (Segment: `min-height` 28, klein 20 im Rahmen von 4); so auch in den Ansichten: die Zeile des Tracker-Rasters (`.zl`) hat `min-height: var(--zeile-ablage)` (22) statt 2 px Innenabstand, die Zeichensatz-Kachel (`.nbtn`) 4 px Innenabstand ohne `gap`, der Kopf der Spuren (`.kh`) keinen senkrechten Innenabstand.

**Ausnahme Marken, Chips, Zähler (bestätigt, 2026-12-20):** Werte von **1 bis 3 px** für `gap` und `padding` sind erlaubt, aber nur an kleinen Elementen: Tastenkürzel (`.kbd`, `.kbdgroup`, das Element `kbd`), Pillen (`.vc-pill`), Artmarken (`.artmarke`), Kapitelmarke der Tour (`.tk-kapitel`), `.marke`, `.chip` und Zähler. Andere Regeln tragen den Vermerk `design-ok: <Grund>` (heute: `.sys` in `RecentList` und `.state` in `TurboCard` als Marken, `.tkleiste` im Debugger als 1-px-Trennlinie zwischen Datenfarben). Der Vermerk gilt nur, wenn er in der Regel selbst oder in der Zeile ihres Selektors steht, nicht für Regeln hinter einem Kommentar einer früheren Zeile. Die Klassen stehen in `KLEIN_KLASSEN` in `tools/check_design.py`; alles andere unter 4 px ist ein Verstoß. Ebenfalls mit `design-ok`: der Platz der Fensterknöpfe links in der Kopfzeile am Mac (84 px, kein Abstand der Skala).
**Ist:** Schriftleiter, Ecken, Abstände und Höhen stehen als Variablen in `app.css`; ersetzt sind die festen Werte erst in den Bausteinen des Rahmens und in den Grafik-Ansichten (Sprites bis Palette).

| Wo | Soll (bestätigt) |
|---|---|
| Symbol zu Text | 8 (auch an `.btn`, `.lb`; vorher 6) |
| Knöpfe in einer Gruppe | 4 |
| Gruppen einer Leiste | 12, mit Trennstrich |
| Innenabstand eines Kastens | 12 |
| Kästen untereinander | 12 |
| Innenabstand eines Dialogs | 16 |
| **Ausnahme Editor-Rand** (benannt, nur `cm.ts`) | Innenabstand der Zeilennummer 4 px links und 6 px rechts, Zeilenanfang 2 px (rechts zusammen 8 px); Kapsel von 0 bis 2 px vor dem Rand der Zelle (Ring passt hinein); Debug-Pfeil 4 × 9 px; Linien 2 px (Welle, Balken) bzw. 1 px (Doppellinie); Faltpfeil 16 × 18 px. Gründe: die Nummer steht mit einem Zeichen Abstand am Code, links der Ziffern bleibt kein Platz verschwendet; 4 · 8 · 12 · 16 ergäben 20 px oder 12 px Abstand und verlören den Bezug. |

### 8.2 Ecken

| Soll (bestätigt) | px | Verwendung | Ist |
|---|---|---|---|
| `--r-sm` | 6 | Zeilen, Menüeinträge, Marken, Farbfelder | 2–7 px gemischt |
| `--r-ctl` | 8 | Knöpfe, Eingaben, Auswahlen | `--r-ctl: 8px`, oft fest geschrieben |
| `--r-card` | 12 | Karten, Kästen, Dialoge, Menüs | `--r-card: 14px`, daneben 10, 12, 16 |
| rund | 999 | Status-Chips, Schalter, Pillen | `--r-pill: 14px` |

**Ist:** 23 verschiedene Werte an 222 Stellen.

### 8.3 Höhen

| Element | Ist | Soll (bestätigt) |
|---|---|---|
| Knopf, Chip | 28 | 28 |
| Knopf der **Lauf-Gruppe** (Kopfzeile, [11.28](#1128-lauf-gruppe-laufgruppesvelte)) | 32 (Kasten 38) | 32; **einzige benannte Ausnahme** von „Knopf 28“, nur in der Kopfzeile des Hauptfensters |
| Symbolknopf | 30 × 30 | 28 × 28 |
| Eingabe | 28 (`.inp`, Mehrzeilenfeld mindestens 28) | 28 |
| Zeile im Baum | 29 | 28 |
| Tabellenzeile | 28 (`.tbl`, Etappe G) | 28 |
| Zeile der Debug-Ablage | 22 (`--zeile-ablage`, Etappe G) | 22 |
| Kopf einer Karte | 38 | 36 |
| Reiterleiste | 38 (Reiter 31) | bleibt |
| Fußzeile des Code-Fensters (2, N9) | 26 | 26 |

### 8.4 Ebenen (`z-index`)

| Ebene | Ist | Inhalt |
|---|---|---|
| in der Fläche | 1–5 | Trennlinien, feste Köpfe |
| überlagernde Seitenleiste | 20 | schmale Fenster |
| Tour-Karte | 300 | Karte und Markierung der geführten Tour, unter allen Menüs |
| Aufklappmenü | 400 | `.popup` |
| Kontextmenü, Schnellkorrektur | 1000 | |
| Tooltip | 1100 | |
| Befehlspalette | 1200 | |
| Meldungen | 1300 | |
| Ziehbild, Ablegeziele, Startbild | 9000–9999 | |

Modale Dialoge liegen als `<dialog>` in der obersten Schicht des Browsers. Neue Ebenen nur aus dieser Tabelle.

## 9. Bewegung

- **Ist:** wenige Übergänge: Schalter 0,12 s; Fortschrittsbalken 60 ms; Ausblenden des Startbilds 0,35 s.
- `prefers-reduced-motion: reduce` schaltet **alle** Übergänge und Animationen ab. Nichts darf nur durch Bewegung verständlich sein.
- **Soll (bestätigt):** Übergänge 120–180 ms, nur für Farbe, Deckkraft und Position kleiner Teile (Menü, Meldung, Schalter, Einklappen). Keine Bewegung in der Arbeitsfläche, keine Dauerschleifen.

## 10. Symbole

**Ist** (`components/Icon.svelte`): eigene SVG-Formen, 24er-Raster, Strich 1,2–1,8, Farbe `currentColor`, Vorgabegröße 16 (in Köpfen und Reitern 14).

Vorhanden: `code sprite music memory bug search side play chevd chevr home folder file x globe sun moon more close newfolder plus build max restore stop pen eraser pipette undo redo grid zoomin zoomout fill line rect select fliph flipv gear pause arrl disk chip popout popin`.

- Symbole sind dekorativ. Die Beschriftung steht als Text oder `aria-label` am Knopf.
- Ein Knopf nur mit Symbol hat **immer** Tooltip und `aria-label` mit demselben Wortlaut.
- Keine Emojis und keine Zeichen aus Systemschriften als Symbole; neue Formen kommen in `Icon.svelte`.
- Dasselbe Symbol bedeutet überall dasselbe.
- **Randzeichen des Code-Editors:** Nur der Debug-Pfeil ist eine Maske (`SIGN_DBG` in `cm.ts`, nicht in `Icon.svelte`, weil sie als CSS-Maske in der Zeilennummer sitzt); Farbe aus der Rolle `--debug-pfeil`. Fehler (Wellenlinie) und Warnung (Doppellinie) sind Textlinien der Zeilennummer, keine Zeichen mehr.

### Jahreszeitlicher Zierrat

**Soll (bestätigt, 2026-12-14; gebaut):** An einzelnen Tagen im Jahr darf unten rechts im Code-Editor eine kleine Zeichnung stehen: Umrisslinie im Raster 40 × 60, 20 × 30 px, **eine** Farbe (`--faint`, wie die Zeilennummern), Ortszeit des Rechners. Anlässe, Zeichnungen und Texte entscheidet der Inhaber; sie stehen bewusst nur kodiert im Code (`ui/src/lib/ecke.ts`, Zeichnung `components/Ecke.svelte`; auspacken und einpacken mit `tools/ecke.py`, die Klartextdatei wird nicht eingecheckt).

**Kärtchen:** Beim Überfahren mit der Maus erscheint der Tooltip ([11.11](#1111-tooltip)) mit Name und Datum in der ersten und einer kurzen Zeile in der zweiten (de und en, Anrede „du“). Ausnahme zu 11.11: nur für die Maus, nicht für Tastatur und Screenreader, weil der Zierrat keine Information trägt. Keine Logos, keine geschützten Zeichen.

**Darüber hinaus darf er keinerlei Einfluss haben:** außerhalb des Flusses (keine Größen, kein Bildlauf), am Editor selbst ändert sich nichts; er liegt oben, nimmt aber **keine** Zeiger-Ereignisse an (Klick, Markieren, Ziehen und Mausrad gehen an den Editor; das Überfahren wird nur beobachtet), kein Fokus, keine Tab-Reihenfolge, keine Tastatur, `aria-hidden`, ohne `z-index` (Vorschlags- und Hover-Kärtchen, Menüs und Dialoge liegen darüber), ohne Animation und ohne Arbeit beim Tippen oder Scrollen. Er hält Abstand zu den Bildlaufleisten; bei geteiltem Editor steht er nur rechts; er erscheint nur im Code-Editor (nicht in der Markdown-Vorschau). Keine Einstellung, keine Meldung. An allen anderen Tagen gibt es kein Element. Ein Fehler in Datum oder Inhalt bedeutet „nichts“ und stört den Editor nie. Der Tageswechsel gilt auch bei laufender App. Die Grenzen sind Tests (`ecke.test.ts`).

## 11. Bausteine

Vorhandene Bausteine benutzen. Fehlt etwas, wird es als Baustein ergänzt und hier eingetragen, nicht in einer Ansicht nachgebaut.

### 11.1 Knöpfe

| Art | Klasse | Wann |
|---|---|---|
| Hauptknopf | `.btn.pri` (Füllung `--accent-fill`, [6.3](#63-kontrast)) | höchstens **einer** je Kopfzeile oder Dialog |
| Knopf | `.btn` | alle übrigen Aktionen |
| Symbolknopf | `.ibtn` (`.on` = aktiv) | Werkzeuge, Köpfe, Schließen |
| Zerstörend | `.btn.danger` (`--err` als Rahmen und Schrift) | Löschen, Überschreiben |
| Ein/Aus als Textknopf | `.btn.tgl` (`.on` = aktiv) | Werkzeugleiste, z. B. Onion Skin |
| Umbrechend | `.btn.wrap` | lange Beschriftungen in schmalen Spalten |
| Lauf-Knopf | `.lb` (`.pri` Starten, `.stopp` Beenden, `.on` baut) | nur in der Lauf-Gruppe ([11.28](#1128-lauf-gruppe-laufgruppesvelte)); 32 px, Symbol 17 (Starten 18), Schrift 13/500 (Starten 13/600) |
| Gesperrt | `:disabled` oder `aria-disabled="true"` | 45 % Deckkraft; der Grund steht im Tooltip |

Höhe 28 (Ausnahme Lauf-Knopf: 32, [8.3](#83-höhen)), Schrift 12/500, Symbol und Text mit 8 px Abstand (`--s-2`). Beschriftung im Imperativ („Speichern“); „ …“ (mit Leerzeichen) nur, wenn noch etwas abgefragt wird.

### 11.2 Auswahlgruppe (`Segment.svelte`, `.seg`)

Für zwei bis etwa fünf sich ausschließende Möglichkeiten, die alle sichtbar sein sollen. `kind="radio"` für Werte, `kind="nav"` für Navigation; `small` innerhalb von Karten.
In der Kopfzeile ([3](#3-navigation)) kann ein `nav`-Eintrag ein Menü tragen (`menu`, `sub`): der aktive Hauptpunkt mit Unterseiten öffnet beim Klick ein Menü ([11.10](#1110-menüs)), die Pfeiltasten der Gruppe wechseln weiter zwischen den Hauptpunkten.
Pfeiltasten wechseln, Tab verlässt die Gruppe; ist nichts gewählt, ist der erste Eintrag der Tabstopp. Mehr als fünf Möglichkeiten: Auswahlliste.
**Ist (2026-12-19, Etappe D):** `<input type="radio">` gibt es nicht mehr (Prüfskript: verboten). Auch einzelne Wahlen mit langen Beschriftungen sind `Segment kind="radio"`: **`spalte`** stellt die Einträge untereinander über die ganze Breite, links bündig, mit Umbruch (Startziel in Einstellungen ▸ Ziele, Zusammenführen von USB- und Ethernet-Eintrag, Verkleinern im Turbo-Dialog); `data` am Eintrag setzt Attribute am Knopf (Ablauftests). Das „Standard“ je Emulator in Einstellungen ▸ Ziele ist eine Gruppe mit einem Eintrag je Karte (`small`), die Gruppen bilden zusammen die Einfachauswahl über die Karten.

### 11.3 Ein/Aus (`Switch.svelte`, `.sw`) und Ankreuzfeld (`Ankreuzfeld.svelte`)

34 × 20, Beschriftung rechts. **Soll (bestätigt):** Ein/Aus, das sofort wirkt, ist **immer** ein Schalter. Ankreuzfelder nur, um mehrere Einträge auszuwählen.
**Ankreuzfeld (Ist, 2026-12-19, Entscheidung des Inhabers: eigener Baustein, kein `accent-color`):** `Ankreuzfeld.svelte`, Eigenschaften wie `Switch` (`checked`, `label`, `onchange`, `hinweis`, `data`, `disabled`). Ein Knopf mit Rolle `checkbox` und `aria-checked`, 16 × 16, Ecke 3 px (Marke, [8.2](#82-ecken)), Rahmen 2 px `--swborder`; angekreuzt Füllung `--accent` mit Haken in `--on-accent` (Dunkel, Hell und Hoher Kontrast kommen aus den Rollen; bei `forced-colors` Systemfarben). Beschriftung rechts im Abstand 8, bricht um, `hinweis` gedämpft darunter. Die Leertaste schaltet um, Tab erreicht jedes Feld, der Fokusring ist `--focus`; gesperrt mit 45 % Deckkraft.
`<input type="checkbox">` ist **verboten** (`tools/check_design.py` meldet es als Verstoß). Zwei Eigenschaften für Tabellen und Listen: `versteckt` (die Beschriftung bleibt als Name für Hilfstechnik, steht aber nicht daneben) und `stopp` (der Klick erreicht die Zeile nicht).
**Ist (2026-12-19, Etappe D):** Ein/Aus, das sofort wirkt, ist überall ein Schalter, auch „Nur aktive“ im Projektbaum, „Nur Fehler“ in den Tests, „Groß/Klein“ in der Suche, die Schalter der Startparameter, je Editor in Projekt ▸ Einstellungen (`gesteuert`: der Schalter bleibt aus, solange ein Editor ungespeichert ist) und die Bestätigung im Export des Projektpakets. Ankreuzfelder stehen, wo mehrere Einträge ausgewählt werden: Umfang des Projektpakets, Änderungen und Beispiele im Einrichtungsassistenten, Zeilenliste der Hex-Vorschläge, Vormerken im Disk-Editor, Chip-Auswahl im Debugger, Importliste der ROMs und die Aufgabenfelder im Dokument (Markdown-Vorschau). Es gibt keine Systemfelder dieser Art mehr.

### 11.4 Eingaben

**Ist (2026-12-20, Etappe B): eine Eingabeform, die Klasse `.inp`** (global in `app.css`, kein Baustein-Wrapper: die Felder tragen `data-*`, `bind:`, `use:`-Aktionen und Ereignisse unmittelbar, und `Auswahl` und `Zahlenfeld` bauen auf derselben Klasse auf). Höhe 28 (`--h-ctl`; `textarea.inp`: mindestens 28, wächst mit den Zeilen, `resize: vertical`), Innenabstand 0 · 8 (Mehrzeilenfeld 8), Rahmen 1 px `--line2`, Ecke `--r-ctl`, Grund `--raise` (im Kasten `--card`), Schrift der Umgebung, `max-width: 100%`. **Platzhalter** `--faint` (ersetzt nie die Beschriftung); **Fokus** `--focus` (`:focus-visible`, kein eigener Umriss); **gesperrt** (`:disabled`) 45 % Deckkraft; **Fehler** `aria-invalid="true"` setzt den Rahmen `--err`, der Text dazu steht unter dem Feld (siehe unten). Breite, Flex, Schrift (`.mono`) und Grenzen (`min-width`, `max-width`) darf eine Ansicht lokal setzen, **nicht** Höhe, Innenabstand, Rahmen, Grund oder Fokus: `.pjin` und lokale Neudefinitionen von `.inp` sind verboten (`tools/check_design.py`). Einzige benannte Ausnahme: das Wertfeld in der Wertkarte des Register-Designers (rahmenlos, die Karte trägt Rahmen und Grund). **Auswahl und Zahl sind überall eigene Bausteine:** `<select>` und `<input type="number">` (auch als `type={…}`) gibt es nicht mehr; `tools/check_design.py` meldet beides wie Ankreuzfeld, Radio und Regler als Verstoß. Eigene Auswahlliste (`Auswahl.svelte`) und Zahlenfeld (`Zahlenfeld.svelte`) stehen in den Grafik-Ansichten, in allen Dialogen, in Einstellungen (Ziele, Startparameter, ROMs), in der Projekt-Ansicht (auch in Tabellenzellen, z. B. Typ je Diskeintrag), in den Tests, im Tracker-Import und im Debugger (Art und Bildquelle des Haltepunkts, Zeile, Raster, Zyklus, Ignorieren); im Dialog „Zeichensatz hinzufügen“ ist die Liste der Standardzeichensätze die `Mehrzeilenliste`, die Auswahl der ROM-Sätze eine `Auswahl`. Das Aufklappfenster der Auswahl ist `position: fixed` ([`popuppos.ts`](ui/src/lib/popuppos.ts)) und wird bei Zoom und am Fensterrand umgesetzt, in Tabellenzellen schneidet es nichts ab. `Auswahl` kennt gesperrte Einträge (`gesperrt`: Schrift `--faint`, `aria-disabled`, der Klick wirkt nicht).
**Zahlenfeld, Erweiterung (rückwärtskompatibel):** `breite` (Pixel, Vorgabe 64, oder `"voll"` für die ganze Breite des Behälters, z. B. in schmalen Seitenspalten mit langem Platzhalter), `platzhalter` (Hinweis im leeren Feld, ersetzt nie die Beschriftung), `onleer` (ein leeres Feld ist erlaubt und meldet sich hier, ohne Fehlertext; ohne `onleer` gilt es als ungültig), `onenter` (die Eingabetaste übernimmt zuerst den getippten Wert und ruft dann dies auf, z. B. „Hinzufügen“ im Haltepunkt-Formular) und `fokus()` am Baustein. Die Grenzen `min`/`max` begrenzen den Wert beim Übernehmen (zu große Eingabe wird auf `max` gesetzt, das Feld zeigt den begrenzten Wert); das Feld übernimmt beim Verlassen, mit Enter oder mit ▲▼, nicht bei jedem Tastendruck. Ablauftests bedienen es mit `zahlSetzen` aus `ui/tools/rahmen-pruefen.mjs` (statt `fill` allein), die Auswahl mit `auswahlSetzen`, `auswahlNr`, `auswahlText` und `auswahlEintraege`; der gewählte Wert steht am Knopf in `data-wert`.
**Soll (bestätigt, gebaut):** eine Eingabeform (Höhe 28, Rahmen `--line2`, Grund `--raise`, Ecke 8), eigene Auswahlliste und eigenes Zahlenfeld mit ▲▼, Pfeiltasten und Mausrad.

**Mehrzeilenliste (Ist, 2026-12-19, Entscheidung des Inhabers):** `Mehrzeilenliste.svelte` ersetzt `<select size=…>`: eine Liste mit mehreren sichtbaren Zeilen und **Einfachauswahl** (`role="listbox"`, Einträge `role="option"`, `aria-selected`; Eigenschaften `value`, `optionen`, `label`, `onchange`, `zeilen` (Vorgabe 8), `data`). Rahmen `--line2`, Grund `--raise`, Ecke 8, Innenabstand 4; Zeilen mindestens 28 hoch, Eintrag wie in `Auswahl` (Ecke 6, Innenabstand 4 · 12, ✓ vor dem gewählten Eintrag in `--accent`, Zeiger `--hover`), gewählt zusätzlich `--accentbg`; gesperrte Einträge in `--faint`. Lange Einträge brechen um, die Liste scrollt in sich. **Tastatur:** ein Tabstopp (der gewählte Eintrag), Pfeil auf/ab, Pos1 und Ende wählen und setzen den Fokus (die Auswahl folgt dem Fokus), Anfangsbuchstabe springt zum nächsten Eintrag; Tab verlässt die Liste; Fokusring innen (`--accent`, 2 px). Die Breite ist die des Behälters. Ablauftests bedienen sie mit `listeSetzen` und `listeEintraege` aus `ui/tools/rahmen-pruefen.mjs` (statt `selectOption`).

- Beschriftung über dem Feld oder links davon, nie nur als Platzhalter. **Bestätigte Ausnahme (2026-12-20):** Suchfelder, die in einer Kopfzeile neben einem benannten Reiter stehen (Speicheradresse und Variablensuche im Debugger), brauchen keine sichtbare Beschriftung. Der Name steht als Tooltip und als zugänglicher Name am Feld.
- Fehler stehen **unter** dem Feld in `--err` und sagen, was erwartet wird. Das Feld behält die Eingabe.
- Adressen nehmen `$hex`, dezimal und Symbole an, wo der Kern das kann.

### 11.5 Schieber und Farbwahl

`Slider.svelte`: Beschriftung, Regler (160 px), Wert in fester Schrift daneben. **Ist (2026-12-19, Etappe D):** `<input type="range">` steht nur noch in diesem Baustein (Prüfskript: sonst verboten); seine Regeln (Spur 4 px, Daumen 16 px, Fokusring `--focus`, gesperrt 45 %) stehen in `Slider.svelte`, nicht mehr in `app.css`. Er verhält sich wie der Systemregler (Werte, Grenzen, Schritte, Pfeile, Pos1/Ende, Bild auf/ab; `oninput` beim Ziehen, `onchange` beim Loslassen, `bind:value` oder `value` mit `oninput`). Eigenschaften: `nur` (nur der Regler, Beschriftung ist sein Name; Wert und Bezeichnung stehen beim Aufrufer, z. B. Tracker, Register, Palette), `breite` (Pixel, `"voll"` oder `"flex"`), `senkrecht` (stehende Regler der Hüllkurve), `farbe` (Spur von Schwarz zur Kanalfarbe: Datenfarbe der Palette), `valuetext`, `disabled`, `data` (Attribute für Ablauftests), `onkeydown`.
`ColorGrid.svelte`: Farbfelder der Zielpalette als Knopfgruppe; Name enthält Nummer, Hexnummer und Farbwert; das gewählte Feld trägt einen Akzentrahmen **und** `aria-pressed`.

`Farbwahl.svelte` (**Soll (bestätigt, 2026-12-15)**, nur der entschiedene Umfang): Farbfeld (Knopf mit der Farbe, Name und Hex im Namen), das ein Fenster öffnet (`position: fixed`, `popuppos.ts`): Schnellwahl mit 16 benannten Farben (Listbox, Pfeiltasten), Hex-Feld (28 px hoch nach 11.4, `#rgb` oder `#rrggbb`, Fehlertext bei Ungültigem), drei Regler (Farbton, Sättigung, Helligkeit), Kontrastzeile (`role="status"`, Zahl, ✓/⚠, Text), bei Kontrast unter 4,5 der Knopf *Lesbare Farbe vorschlagen*, *Vorgabe* und *Übernehmen*. Die Vorschau wirkt sofort; Esc nimmt sie zurück, Klick daneben übernimmt; Tab bleibt im Fenster.

### 11.6 Kasten (`Card`)

Zwei Ebenen, nicht mehr:

1. **Fläche** (`.card`, `Card.svelte`): schwebende Karte des Grundgerüsts, Kopf mit Überschrift in Versalien. Auch die Spalten der Hilfe, der Einstellungen und des Assistenten sind Flächen: `class="card col"` (Layout wie Innenabstand und Scrollen steht in der Ansicht, nie Rahmen, Grund und Ecke).
2. **Kasten darin** (`Kasten.svelte`, `.kasten`): Grund `--raise`, Rahmen `--line`, Ecke 12, Innenabstand 12, Abstand der Teile 8, Überschrift nach `--fs-1`; in der Seitenspalte mit der Marke *Werkzeug*, *Dokument* oder *Info*.

Kästen werden nicht geschachtelt. Innerhalb eines Kastens trennt eine Linie (`--line`), kein weiterer Rahmen.

**Eigenschaften von `Kasten`** (Etappe F, 2026-12-20): `titel` (Überschrift in Versalien; ohne `titel` trägt der Inhalt seine Überschrift selbst und `label` nennt den Namen für Hilfstechniken), `art` (Seitenspalte: zuklappbar, mit Marke), `seite` (Kasten auf einer Seite oder in einem Dialog: Fließtext `--fs-3`, Hinweise `.dim` und `.small`, Meldungen `.warn` und `.bad`, Überschriften im Inhalt in `--fs-3`), `data` (Prüfanker `data-…`, auch `role`), `tour`. Keine eigene Karte mit eigenem Rahmen, Grund und Ecke daneben.
**Ist:** Alle Seiten des Bereichs Projekt (Übersicht, Einstellungen, Ausgabe, Export, Editoren, Programme, ROMs, Erweitert), die BASIC-Karte, die Paket-Dialoge, die Einstellungen, der Assistent, die Startseite (Neues erkannt, Toolchain und Hardware, Schnellreferenz) und der Kasten „Touren“ benutzen `Kasten`; die frühere Karte `.pjc` ist entfernt. Die Projektstruktur nimmt Rahmen, Grund und Ecke von `.kasten` (`class="kasten haupt"`, `class="kasten streifen"`) und setzt nur Innenabstand und Füllung selbst.
**Prüfung:** `tools/check_design.py` meldet jede lokale Kastenregel (Rahmen, Grund und Ecke `--r-card` oder 10 bis 14 px in einer `<style>`-Regel oder in `app.css`), die weder die Codefläche ([11.29](#1129-codeflächen-des-debuggers)) noch eine benannte Form ([11.30](#1130-benannte-kastenformen)) mit dem Vermerk `design-ok` ist. Zahl am 2026-12-20: 18 Regeln mit Rahmen und Ecke ab 10 px in 11 Dateien (vorher 26 in 16): 6 Bausteine in `app.css`, 3 Codeflächen, 8 benannte Formen, 1 Farbfeld ohne Grund.

### 11.7 Tabellen

**Ist (Etappe G, 2026-12-20): eine Form, `.tbl` in `app.css`.** Der Baustein `DataTable.svelte` (Zeilen aus Text, `role="grid"`, Pfeiltasten) und jede Tabelle mit eigenem Zelleninhalt (Knöpfe, Eingaben, Auswahlen, Ziehgriffe) benutzen dieselbe Klasse: `<table class="tbl">`, bei waagrechtem Scrollen in `<div class="tblscroll">`.

| Eigenschaft | Wert |
|---|---|
| Zeilenhöhe | 28 px (`--zeile-tab`), Kopf und Zeilen gleich; Innenabstand seitlich `--s-2` (8) |
| Schrift | `--fs-2`; Kopf `--fs-1`, 600, Versalien, 0,06 em, `--dim` |
| Linien | Kopf unten `--line2`, jede Zeile unten `--line`; keine Gitterlinien zwischen den Spalten |
| Zahlen | Klasse `r` (rechtsbündig, Tabellenziffern) an Kopf- und Datenzelle; `num` zusätzlich ohne Umbruch; feste Schrift (`mono`) nur für Namen, Adressen und Hexwerte |
| Aktionen | Zelle `act`: rechtsbündig, Knöpfe `btn sm` mit `--s-1` Abstand |
| Auswahlzeile | `aria-selected="true"` mit `--accentbg`; Zeilen mit `aria-selected` zeigen beim Überfahren `--hover` und den Zeiger. Keine Zebrastreifen |
| Fokus | innerer Rahmen 2 px `--accent` (`:focus-visible` an der Zeile) |
| Kopf bleibt stehen | `kleb` (Disk-Verzeichnis); `--kleb-oben` gleicht den Innenabstand des Behälters aus |
| Umbruch | lange Inhalte brechen um; Dateinamen mit Auslassung tragen `design-ok` und den vollen Namen im Tooltip; Wörter und Dateinamen der Diskliste (`.wort`, `design-ok`) brechen nie mitten im Wort, ist die Spalte zu schmal, scrollt die Tabelle waagrecht (`tblscroll`) ; die Diskliste blendet unter 680 px Behälterbreite die Spalten „Eintrag“ und „Blöcke“ aus (Container Query auf `.tblscroll.disk`, Klasse `spz`), ihr Inhalt steht im Tooltip der Quelle, so liegen die Zeilenknöpfe bei 900 × 600 und Zoom 1,5 ohne waagrechtes Scrollen im Bild |

Ziehmarken (Einfügelinie beim Ordnen) sind Verhalten der Zeile, keine Tabellenform, und dürfen lokal stehen. Die Tabellenzeilen der Debug-Ablage (Speicher, Stack, Variablen, BASIC-Verlauf, Rückblick, [11.29](#1129-codeflächen-des-debuggers)) sind `div`-Raster mit `role="table"` und `--zeile-ablage` (22 px), keine `.tbl`.
**Ausnahmen (`design-ok`):** Markdown-Tabellen in `MdPreview` und Artikel der Hilfe (`.doc`, Leiter in `em`, [11.30](#1130-benannte-kastenformen)); das Feldraster zweidimensionaler BASIC-Felder in `DebugVariablen` (Gitter mit Zellenrand, kleiner als eine Zeile).
**Prüfung:** `tools/check_design.py` meldet `.pjt`/`.pjscroll`, ein `<table>` ohne Klasse `tbl` und jede Regel in einem `<style>` mit `table`, `th`, `td` oder `.tbl` im Selektor, wenn sie nicht `design-ok` trägt.

### 11.8 Baum

`ProjectTree.svelte`/`FileTree.svelte`, Klasse `.tree`: Zeile 29 px, Ecke 7, gewählt `--accentbg` mit Akzentsymbol, Dateiart rechts als Textmarke.
Der Baum zeigt das Verzeichnis, wie es ist. Kontextmenü auch über die Kontextmenütaste und Umschalt+F10.
**Ist (#50):** Jeder Ordner lässt sich zuklappen, auch mit der geöffneten Datei darin. Von selbst aufgeklappt wird nur beim Wechsel der Auswahl, nicht beim Wiedereinblenden des Baums.
Kontextmenü einer Datei: Öffnen, „Als Hex ansehen (nur Lesen)“ (fehlt, wenn die Hex-Ansicht nicht im Release oder im Projekt abgeschaltet ist), Neu, Umbenennen, Löschen, Als Include einfügen, „Mit Loader einfügen …“ (nur Sprite-, Player/Missile-, Zeichensatz-, Bildschirm- und Palettendateien; im Export-Dialog steht bei BASIC DATA der Schalter „Loader mitliefern“, wo es keinen Loader gibt, an derselben Stelle „Einleseroutine mitliefern“, nie ein gesperrter Schalter), dann **Programm-Einträge**, „In Projektstruktur zeigen“ (aktive Dateien, [11.22](#1122-projektstruktur-viewsprojektstruktursvelte-dev79)), Pfad kopieren, Im Ordner zeigen. Die Programm-Einträge gibt es nur bei Quelldateien
(`.asm`, `.s`, `.bas`, `.tur`, `.sbas`, `.lst`, nicht unter `build/`; `kannProgramm` in `lib/programme.ts`) und hängen vom Stand der Datei in der Projektdatei ab: noch kein Programm → „Als Programm aufnehmen“ und
„Als Start-Programm“ (nimmt auf und setzt `main`); Programm, nicht Start → „Als Start-Programm“; Start-Programm → gesperrter Eintrag „Ist das Start-Programm“ in `--faint` (der Text nennt den Grund, ein Klick meldet ihn).
**Symbolspalte (Ist, dev#133):** Den Platz für das Zustandssymbol gibt es nur in Ordnern mit mindestens einer Quelldatei; die Einrückung einer Ebene ändert sich durch lange Namen nie.
**Aktivzustand (Ist):** Jede Quelldatei (Art-Marke ASM oder BAS, also auch `.inc`; nicht unter `build/`) zeigt statt der Art-Marke zwei Hinweise, die ohne Farbe lesbar sind: ein Symbol vor dem Namen und eine Textmarke rechts
(Rahmen durchgezogen, gestrichelt, gepunktet). **★ START** Start-Programm (`mainEffective`, Rahmen und Text `--accent`), **▶ PRG** Programm in `sources`, **↳ INC** kein Programm, aber von einem Programm per `#include` eingebunden,
**○ AUS** weder noch (Name und Marke `--faint`). Dateien anderer Art behalten die Art-Marke und haben keinen Aktivzustand. Der Tooltip ([11.11](#1111-tooltip)) nennt den Zustand in einem Satz; bei AUS
steht dort „Rechtsklick ▸ Als Programm aufnehmen“, wenn die Datei ein Programm sein kann. „Eingebunden“ wird nie gespeichert: der Kern berechnet es aus den Include-Zeilen der Programme (`projekt_info.included`,
`dateien::eingebunden`, textlich und rekursiv). Ein Schalter **Nur aktive** unter dem Filterfeld (Suchen-Symbol im Baumkopf) blendet AUS-Dateien aus; Standard: alle anzeigen, die Wahl wird gemerkt (`tree-nur-aktive`).
Jeder Eintrag ist auch ein Befehl in `vc-commands` (`als_programm`, `als_start_programm`, Menü „Baum“) und steht in der Befehlspalette; das Ergebnis meldet ein Toast ([11.14](#1114-meldungen-toastssvelte)).

### 11.9 Reiter und Ablage

`TabBar.svelte`: Punkt = ungespeichert, ×/Mittelklick schließt, Ziehen ordnet um, Pfeiltasten wechseln, Entf schließt. **Soll (bestätigt, 2026-12-16; gebaut, E3a):** Rechts steht der Symbolknopf `popout` („Aktiven Reiter in eigenem Fenster öffnen“, im Code-Fenster `popin`), das Kontextmenü des Reiters hat **In eigenem Fenster öffnen** bzw. **Ins Hauptfenster** (nicht bei schreibgeschützten Reitern); siehe [Code-Fenster](#code-fenster-dev116-etappe-e3a).
**Reiter aus dem Fenster ziehen (Soll (bestätigt, 2026-12-16, Entscheidung 8); gebaut, E3b):** Ein Reiter lässt sich mit der Maus ab 6 px Weg ziehen; innerhalb der Leiste ordnet er um, über den Ablagezonen teilt er (wie bisher). Zieht der Zeiger **mehr als 8 px aus dem Fenster**, gilt der Zustand „außen“ ([11.27](#1127-zug-zwischen-fenstern-reiterleiste-e3b)); **Loslassen außerhalb schickt den Reiter immer ins jeweils andere Gefäß** (aus dem Hauptfenster ins Code-Fenster, aus dem Code-Fenster ins Hauptfenster; N4), unabhängig vom System, ohne Prüfung, über welchem Fenster der Zeiger liegt. Der Zeigerablauf liegt in `dragSource` (`dnd.svelte.ts`, Haken `aussen`/`losAussen`, `setPointerCapture` ab Beginn des Ziehens) mit `ausserhalb()` aus `herausziehen.ts`; es zählen nur `clientX/clientY`, nie `screenX/screenY` (unter Wayland nicht global). Zieh-Elemente tragen `-webkit-user-drag: none` und `user-select: none` (WebKitGTK). Reiter der Systembibliothek und erzeugte Dateien ziehen nicht hinaus; Mediendateien sind keine Reiter. Ein zweiter Zug desselben Reiters, solange er unterwegs ist, wird mit „Der Reiter ist unterwegs“ abgewiesen. Der Tooltip des Reiters nennt Pfad und Zugwirkung („Aus dem Fenster ziehen öffnet die Datei in einem eigenen Fenster.“).
`Dock.svelte`: Probleme, **ToDo**, Ausgabe, Tests, Suche, Gliederung; der aktive Reiter ist unterstrichen. Eingeklappt zeigt `Dock.svelte` den Streifen (`.dockstrip`, siehe [2](#bereiche-der-arbeitsfläche)).
**Soll (bestätigt, 2026-12-12; gebaut):** Eine Meldung unter „Probleme“ lässt sich kopieren: Rechtsklick auf die Zeile öffnet das Kontextmenü (Baustein `popupMenu`, siehe 11.10) mit „Problem: Zur Zeile springen“, „Problem: Meldung kopieren“ und „Alle Probleme kopieren“; die Befehle stehen in der Befehlstabelle (`problem_springen`, `problem_kopieren`, `probleme_alle_kopieren`). Kopiert wird eine Textzeile in der Reihenfolge der Liste, `Warnung B169: Text (main.bas, Zeile 3)` (Schweregrad-Wort, Code, Text, Datei, Zeile; ohne Code oder Zeile fällt der Teil weg), gebildet von `problemZeile` in `problemtext.ts`. Tastaturweg: **Cmd/Strg+C** auf der fokussierten Zeile kopiert deren Meldung (steht Text markiert, gilt die Markierung). Rückmeldung ist die Toast-Meldung „In die Zwischenablage kopiert.“ (siehe 11.14).

**Reiter ToDo (Soll (bestätigt, 2026-12-15); gebaut, dev#112):** nach „Probleme“, mit Zähler. Oben eine Auswahlgruppe (`Segment.svelte`, `small`, 11.2) je Marke mit Anzahl; bei schmaler Ablage scrollt sie waagerecht, der Schalter *Nur diese Datei* und der Knopf *ToDo-Datei erzeugen*; darunter die Summe (`role="status"`) und die Liste, nach Datei gruppiert (Marke als Textkasten, Text, Zeile). Leerzustände nach 11.16 (keine Treffer; ToDo aus mit Knopf zu den Einstellungen). Die Zahl steht auch in der Statuszeile und im Streifen der eingeklappten Ablage. ToDo-Anmerkungen sind keine Probleme.

**Reiter der Systembibliothek (Soll, Vorschlag; gebaut, dev#68):** Eine Datei aus `#include <system/datei>` (über *Gehe zu Definition* oder Cmd/Strg+Klick) öffnet sich als **schreibgeschützter** Reiter. Er heißt wie im Quelltext (`<mega65/gs4502.asm>`), trägt ein Schloss-Symbol vor dem Namen, und über dem Editor steht eine schmale Zeile „Systembibliothek …: schreibgeschützt“ (bricht um, nie abgeschnitten). Er gehört nicht zum Projekt: kein Punkt „ungespeichert“, nicht in der Sitzung, keine Auswahl im Baum, nicht gebaut, keine Haltepunkte; Befehle, die ändern würden, sagen das in einem Toast. Lesen, Suchen, Kopieren, Lesezeichen (nur bis zum Schließen) und die Sprachdienste gehen. Bei englischer Oberfläche wird die englisch kommentierte Kopie gezeigt.

**Systembibliothek öffnen und kopieren. Soll (bestätigt, 2026-12-15):** Ein **Doppelklick auf den Pfad** in `#include <system/datei>` (oder `.include <…>`) öffnet die Datei ebenfalls schreibgeschützt; das Kontextmenü auf dem Pfad bietet **Systembibliothek öffnen (schreibgeschützt)** und **Systembibliothek ins Projekt kopieren**. Das Kopieren legt die Datei unter `lib/<Pfad>` im Projekt an (überschreibt nie: gibt es sie schon mit gleichem Inhalt, wird sie weiterverwendet, mit anderem Inhalt kommt eine Meldung) und stellt die Include-Zeile auf den relativen Pfad der Kopie um; die Änderung ist rückgängig zu machen. In der Hinweiszeile eines Systembibliothek-Reiters steht rechts der Knopf **Ins Projekt kopieren** (`.btn`), der nur kopiert und die Include-Zeilen unverändert lässt. Schlüssel `include-system-*`, `system-kopier*`. Der Hover auf `#include` zeigt wie bei `.include` die Seite der Direktive.

**Reiter erzeugter Dateien (Soll, Vorschlag; gebaut, dev#109):** Die Seite *Projekt ▸ Ausgabe* listet neben Programmen und Abbildern die Textdateien aus `build/` (Listing, Symbole, Speicherbelegung, Labels, Variablen, Quelltext). Je Textdatei stehen dort **Öffnen** (`.btn.sm`) und ein Ordner-Symbolknopf mit Tooltip „Im Ordner zeigen“; denselben Symbolknopf haben das erste Programm und die Abbilder (vorher Textknopf). Schmal (Kartenbreite bis 640 px) bricht die Zeitspalte in Datum und Uhrzeit um, die Art bricht nie im Wort. „Öffnen“ zeigt die Datei in einem **schreibgeschützten** Reiter wie bei der Systembibliothek (Schloss, Zeile über dem Editor „Erzeugte Datei …: schreibgeschützt. Der nächste Build überschreibt sie.“, nicht in der Sitzung, nicht gebaut, keine Haltepunkte, ohne Sprachdienst); nach einem Build wird ein offener Reiter neu gelesen. Der Ordner `build/` bleibt aus dem Projektbaum heraus.

### 11.10 Menüs

`Menu.svelte` (`.popup`): öffnet unter dem Knopf, klappt am Fensterrand um, Pfeiltasten, Esc gibt den Fokus zurück, Klick daneben schließt.
Auswahlmenüs zeigen ✓ (`menuitemradio`). **Ist (2026-12-12):** Ein Menü kann Einträge in benannten Gruppen bündeln (`MenuItem.group`, `role="group"` mit Überschrift, Linie zwischen den Abschnitten) und Auswahl- mit einfachen Befehlseinträgen mischen (`MenuItem.kind`); das Menü „Weitere Funktionen“ der Kopfzeile ([14](#14-fensterbreiten-und-anpassung)) benutzt das. Das Menü der Unterseiten in der Kopfzeile ist ein solches Auswahlmenü; sein Knopf ist der aktive Hauptpunkt (`Menu` mit `plain`, ohne `.ibtn`). Gesperrte Einträge bleiben sichtbar (`--faint`). **Ist (2026-12-13, dev#90):** Ein gesperrter Eintrag nennt seinen Grund **im Eintrag selbst** als zweite, kleine Zeile (`MenuItem.grund`, `.mgrund`; Menü höchstens 340 px breit, der Grund bricht um, nichts wird abgeschnitten); die Leiste „Weitere Aktionen“ reicht `Aktion.grund` dorthin durch. Der Tooltip allein genügt im Menü nicht. **Ist (2026-12-13, dev#89):** Das Menü rechnet seine Lage mit dem Zoom um (`cssFaktor`, [14](#14-fensterbreiten-und-anpassung)). **Ist** im Kontextmenü des Baums (`.ctx button.gesperrt`): kein Tooltip nötig, wo der Eintragstext den Grund selbst nennt („Ist das Start-Programm“).
**Ist:** Auch das Startziel-Menü der Kopfzeile ist dieser Baustein (`plain`, Knopf `.chip`, Auswahlmenü mit ✓ am aktuellen Ziel).
**Soll (Vorschlag):** Kontextmenüs benutzen denselben Baustein (heute je Stelle eigene Regeln).

### 11.11 Tooltip

`Tooltip.svelte`: bei Zeiger **und** Tastaturfokus, Text hängt per `aria-describedby` am Inhalt, höchstens 320 px breit, weicht Fensterrändern aus, Esc schließt. **Ist (2026-12-13, dev#89):** Unter Zoom (CSS-`zoom` auf `<html>`) liefern `getBoundingClientRect`, `clientX/Y` und `innerWidth` Fensterpixel, `left/top` von `position: fixed` aber CSS-Pixel, die der Zoom nochmals vergrößert; beide Wege (Baustein und Aktion) setzen die Lage darum über `platziereTip` (`ui/src/lib/popuppos.ts`, Faktor gemessen, Kontrollmessung, Umklappen nach oben, Verschieben am Rand). Wer ein Popup selbst platziert, benutzt `platziere`/`platziereTip` und setzt nie Rechteckwerte unverändert als `left/top`. Die Schwelle für „hoher Auslöser“ (Tooltip am Zeiger statt am Rand, 48 px) gilt in **CSS-Pixeln** (`r.height / cssFaktor()`); in Fensterpixeln überschritten 28-px-Knöpfe sie ab Zoom 1,72 (dev#89, Windows-Messung 2026-12-13). Geprüft bei 900 × 600 und Zoom 1,0/1,5/1,75/2,0 (`ui/tools/e2e-tooltips-zoom.mjs`).
Inhalt: Name der Aktion, Kürzel, bei Sperre der Grund. **Soll (bestätigt):** Jeder Symbolknopf benutzt diesen Baustein; `title=` wird nicht mehr benutzt, außer für abgeschnittene Dateinamen und Pfade (mit `design-ok` markiert). **Ist (2026-12-11):** `Tooltip.svelte` für einzelne Knöpfe, die Aktion `use:hinweis` (`ui/src/lib/tip.ts`) für Raster, Zellen, Marken und Listeneinträge, an denen eine Hülle das Layout ändern würde: gleiche Darstellung (`.tip`), Verzögerung bei Zeiger, sofort bei Tastaturfokus (`:focus-visible`), Esc schließt, `aria-describedby`; der Text steht zusätzlich als `data-tip` am Element (für Ablauftests). `tools/check_design.py` lehnt neue `title=` ab.

### 11.12 Dialog

`Dialog.svelte` auf `<dialog>`: modal, Fokus bleibt innen, Esc schließt und gibt den Fokus zurück.

- Breite 360–560; breite Dialoge `wide` bis 1180, jeder Dialog höchstens 96 % der Fensterbreite; Höhe aus dem Inhalt bis 92 % der Fensterhöhe, **Titel und Fußknöpfe bleiben stehen, der Körper scrollt**.
- **Ist (2026-12-13, dev#100):** Unter Oberflächen-Zoom wachsen `vw`/`vh` mit, und Media-Abfragen sehen ihn nicht. Anteile vom Fenster stehen darum als Prozent (fest positionierte Elemente) oder als `var(--vw)`/`var(--vh)` (1 % des Fensters in CSS-Pixeln; `--zoom` setzt `setZoom`), Mindestbreiten im Inhalt eines Dialogs gedeckelt mit `100%` (breit) oder `var(--dlg-innen)` (schmal). Nie `vw`/`vh` in neuem Code. Eigene Popups rechnen Rechteckwerte mit `cssFaktor` um (`popuppos.ts`). Geprüft bei 900 × 600 mit Zoom 1,0 / 1,5 / 2,0 (`ui/tools/e2e-zoomdialoge.mjs`).
- Titel 15/600, Text 13 mit Zeilenhöhe 1,45, Fuß mit Knöpfen rechtsbündig: Abbrechen links vom Hauptknopf.
- **Ist (2026-12-16, dev#148):** Hat ein Dialog mehr Fußknöpfe, als bei Zoom 1,5 und 900 × 600 in eine Zeile passen (Export: Abbrechen, Im Emulator testen, In Projekt speichern, Als Include einfügen, In Quelltext kopieren), steht der Fuß in einer **Leiste** ([11.20](#1120-rahmen-und-leisten-rahmensvelte-leistesvelte)): eine Zeile, rechtsbündig; was nicht passt, weicht nach Rang ins Menü „⋯“ (zuerst „Als Include einfügen“, dann „Im Emulator testen“, zuletzt „In Projekt speichern“); „Abbrechen“ und der Hauptknopf haben keinen Rang und weichen nie. Der Fuß bricht nie in eine zweite Zeile um. Geprüft in `ui/tools/e2e-zoomdialoge.mjs` (Export, Zoom 1,0 / 1,5 / 2,0).
- Beim breiten Dialog hat der Körper `flex: 1 1 auto` und der Dialog `height: fit-content`. Mit `flex: 1` fällt der Körper unter WebKitGTK ab 2.52 zusammen.
- Während ein Dialog offen ist, drängt sich nichts davor (keine Einrichtung, kein Startbild).

### 11.13 Rückfrage

`fragen(titel, text, ok)` aus `rueckfrage.svelte.ts`: **Abbrechen steht zuerst und hat den Fokus**, Esc zählt als Nein, der Bestätigungsknopf ist als zerstörend gezeichnet
und nennt die Handlung („Endgültig löschen“), nie nur „OK“. Der Text sagt, was verloren geht und ob es zurückzuholen ist.
Rot ist nur für Zerstörendes. `waehlen(titel, text, ok, alt)` fragt dagegen zwischen zwei Handlungen, von denen keine etwas zerstört (Beispiel: Schreibgeschütztes Projekt: „Kopie anlegen …“ oder „Nur ansehen“): Abbrechen zuerst und mit Fokus, die zweite Handlung `alt` als normaler Knopf, der Bestätigungsknopf als **Primär** (`.btn.pri`), nie rot.
Beispiel: Bauen mit ungespeicherten Medien-Editoren (dev#124): „Speichern und bauen“ (Primär), „Ohne Speichern bauen“ (`alt`), Abbrechen. Zeilenumbrüche im Text bleiben erhalten (`white-space: pre-line`), lange Namen brechen um; eine Dateiliste steht als „• Name“ je Zeile, der Körper des Dialogs scrollt. Der Fokus liegt wie bei jeder Rückfrage auf Abbrechen, nicht auf dem Primärknopf.

### 11.14 Meldungen (`Toasts.svelte`)

Unten rechts über der Statuszeile, höchstens 420 px, mit Schließknopf, `aria-live="polite"`. Fehler mit `--err`-Rahmen und `--errbg`.
Meldungen bestätigen oder erklären; was eine Entscheidung braucht, ist ein Dialog, was zu einer Quelltextzeile gehört, steht unter „Probleme“.

### 11.15 Befehlspalette

`CommandPalette.svelte` (`.pal`): 640 px, 12 % vom oberen Rand, höchstens 66 % hoch, Gruppen, Kürzel je Eintrag, Gesperrtes sichtbar aber `--faint`.
Jeder neue Befehl steht in `crates/vc-commands` und damit in Menü und Palette.

### 11.16 Leerzustand

Mittig: Überschrift 18 („Kein Sprite geöffnet“), ein Satz, wie man weiterkommt, und die passenden Knöpfe. Schlüssel `<bereich>-leer-titel` und `<bereich>-leer-text`.
Eine leere Fläche ohne Erklärung gibt es nicht.

### 11.17 Chips, Marken, Kürzel

`.chip` (28 px, rund): Zustand und Zielsystem in der Kopfzeile. `.dot`: 7-px-Zustandspunkt, immer mit Text. `.kbd`/`Kbd.svelte`: ein Kasten je Taste. **Soll (bestätigt, 2026-12-16); gebaut:** Kürzel erscheinen auch in Knöpfen mit Text (Lauf-Gruppe, Debug-Leiste) und weichen dort als Erste; auf einem gefüllten Knopf stehen sie in `--on-accent` mit Rahmen in `--on-accent`. Die Anzeige folgt dem System (`taste()`: am Mac ⌘⌥O/I/U für die Debug-Schritte), je Taste ein Kasten.

### 11.18 Hover und Vervollständigung im Editor

Hover-Karte (`.vc-card`): höchstens 540 px breit und 60 % hoch, links Name und Art, rechts Erklärung und Tabellen, Fuß mit Kontext. Der Inhalt scrollt, wenn der Platz nicht reicht.
Diagnosen: Streifen links in `--err`/`--warn`, Stufe als Wort, Code in fester Schrift, Schnellkorrekturen als Knöpfe.
Wellenlinien: Fehler und Warnung durchgezogen farbig, Hinweis gepunktet, Veraltetes durchgestrichen.

**Befehlshilfe (Ist, 2026-12-11).** Wann die Karte mit Befehl, Opcode, Register oder Zahl beim Darüberfahren erscheint, steht unter Einstellungen ▸ Editor (Kasten „Befehlshilfe“, Auswahlgruppe nach [11.2](#11-bausteine)), gemerkt (`ed-hilfe`) und ohne Neuaufbau in allen offenen Editoren wirksam (`ui/src/lib/befehlshilfe.ts`, `cm-lsp.ts`):

| Stufe | Karte erscheint |
|---|---|
| **Mit Alt** (Mac: **Mit Option**; **Vorgabe**) | nur bei gedrückter Taste, nach kurzer Ruhe (100 ms). Wird die Taste bei ruhender Maus gedrückt, erscheint die Karte ohne Mausbewegung; beim Loslassen verschwindet sie wieder |
| Verzögert | nach 800 ms Ruhe |
| Sofort | nach 350 ms Ruhe (Stand bis 0.4.0) |
| Aus | beim Darüberfahren nie |

- **Fehler- und Warnungskarten** an Wellenlinien (mit „Korrigieren“) erscheinen **immer**, nach 350 ms und unabhängig von Stufe und Taste. Stehen Fehler und Hilfe an einer Stelle in einer Karte, zeigt die Karte ohne Taste (Stufe „Mit Alt“) nur den Fehler, mit Taste beides.
- Befehl **Hilfe zum Wort am Cursor** (`hilfe_am_cursor`, Bearbeiten, **⌘⌥.** / **Strg+Alt+.**) öffnet die Karte am Cursor, unabhängig von der Stufe (auch bei „Aus“); Esc, Cursorbewegung oder Tippen schließen sie. Das Kürzel liegt neben „Korrigieren“ (⌘.), beides sind Hinweise zur Cursorstelle; Cmd+Alt+. ist frei, ⌘⌥I, ⌘⌥H und andere Buchstaben sind belegt.

### 11.19 Tour-Karte und Markierung (`TourKarte.svelte`)

Bestätigt am 2026-12-11. Bilder `assets/docs/mockups/gefuehrte-tour/0.5.0/` (nur lokal). **Ist:** Schnellübersicht (7 Schritte), Bereichstouren (Aufbau, Projekt, Code, Grafik, Musik, Daten, Debug), *Alles* und *Neu in …*.

- **Nichts wird abgedunkelt oder gesperrt**; die Oberfläche bleibt bedienbar.
- **Markierung:** 2-px-Rahmen in `--accent` um die Stelle, mit der Schrittnummer als Marke (oben links außen; am oberen Fensterrand unten links, damit sie kein Symbol zudeckt; innen, wo außen abgeschnitten würde). Keine Bewegung, kein Blinken; nie nur Farbe; in `forced-colors` Systemfarbe.
- **Karte:** ein benannter, nicht modaler Dialog, 380 px, unten rechts; läge die Stelle darunter, unten links. Name der Tour und „Schritt n von m“, *Schließen*, Überschrift, kurzer Text, der die Stelle in Worten nennt, *Zur Stelle springen* (nach eigenem Weitergehen *Zur Stelle zurück*), *Später*, *Zurück*, *Weiter* bzw. *Fertig* (Hauptknopf).
- **Streifen:** unter 760 × 480 CSS-Punkten **oder** wenn beide Ecken die Stelle verdeckten (z. B. der Editor) steht die Karte als Streifen **im Layout** zwischen Arbeitsfläche und Statuszeile (die Fläche wird niedriger, nichts wird verdeckt): höchstens zwei Textzeilen, *Mehr* klappt auf. Meldungen (Toasts) rücken über den Streifen.
- **Tastatur:** beim Start Fokus in der Karte; ← → und Esc (= *Später*) wirken nur dort; Befehl *Geführte Tour: zur Karte* führt zurück.
- Während eines Dialogs, einer Rückfrage, der Befehlspalette oder des Willkommensfensters ist die Karte ausgeblendet.
- **Übungsprojekt:** die Tour läuft in einer gesperrten Kopie von `jumprun` (Statuszeile „Übungsprojekt · Speichern gesperrt“; Build geht, Emulator und Debugger nicht). Danach kommen Projekt, Reiter, Bereich und Layout zurück; wird ein anderes Projekt geöffnet, hält die Tour still an. **Ist (2026-12-14, Entscheidung des Inhabers):** Im Übungsprojekt ist der Hinweis „Einrichtung noch nicht gemacht“ der Statuszeile ausgeblendet, außerhalb der Tour und nach ihrem Ende steht er wie bisher.
- **Daten:** Schritte in `ui/src/lib/tour/stationen.json`, Texte in `catalog/*/tour.ftl`; eine neue Tour braucht nur Einträge dort (und einen Eintrag im Kasten). `version` ist die Ausgabe, in der das Gezeigte dazugekommen ist, nicht der Schritt: Vorhandenes trägt `"0.4.0"`, Neues `"next"` (vor dem Release setzt der Inhaber die Nummer; `tools/release.py manifest` erinnert daran).
- **Touren (Soll, Vorschlag):** *Schnellübersicht*, je ein **Bereich** (2 bis 7 Schritte), **Alles** (Aufbau einmal, dann alle Bereiche; in der Karte *Kapitel überspringen* oben rechts, die Kopfzeile nennt „Alles: Bereich“) und **Neu in …** (nur Schritte, deren `version` neuer ist als die zuletzt gesehene in `tour.json`). Befehle *Geführte Tour: zu dieser Ansicht* (beginnt bei der offenen Unterseite; ohne Bereich die Schnellübersicht) und *Geführte Tour: Neu in dieser Version* (Menü Hilfe und Palette). Ein abgeschalteter Editor nimmt seinen Schritt mit.
- **Neu in … (Soll, Vorschlag):** kein Fenster und keine Meldung, nur eine Zeile mit Punkt im Kasten *Touren* mit *Starten* und *Ausblenden*. Gesehen ist es nach *Fertig* (auch von *Alles*), *Schließen* oder *Ausblenden*, nicht nach *Später*. Neuinstallation: nichts ist neu; Update ohne `tour.json`: ab 0.4.0; ein Rückschritt der Version überschreibt nichts.
- **Kasten *Touren* (Soll, Vorschlag):** oben die Schnellübersicht mit Knopf, darunter nur bei Bedarf eine unterbrochene andere Tour und *Neu in …*, darunter die Bereiche und *Alles* als kleine Knöpfe (Chips) in umbrechender Reihe, ✓ bei schon angesehenen. Keine Liste mit einer Zeile je Tour.
- **Aufklappen (Soll, Vorschlag):** Was die Station braucht und gerade eingeklappt ist (Liste, Seitenspalte, Baum, Panel Maschine, Ablage), klappt die Tour auf und beim nächsten Schritt wieder zu. Liegt die Stelle in einer Spalte außerhalb des Ausschnitts (niedriges Fenster), rollt die Tour nur diese Spalte; die Ablage unter dem Editor wird niedriger, statt aus der Fläche zu ragen.
- **Debug ohne Debugger (Soll, Vorschlag):** die Schritte im Bereich Debug zeigen feste **Beispielwerte** (`lib/tour/beispielwerte.ts`), oben in der Fläche mit „Beispielwerte der Tour“ gekennzeichnet und als Ziel „Beispielwerte“ genannt; Knöpfe, die den Debugger bräuchten, sagen das in einer Meldung.
- **Anker:** nur `data-tour="kennung"` am Baustein, nie CSS-Klassen, Texte oder Positionen (Liste `ui/src/lib/tour/anker.ts`, `anker.test.ts`). Ist die Stelle nicht sichtbar, gilt `ersatz` (z. B. „⋯“ statt Suchknopf).

### 11.20 Rahmen und Leisten (`Rahmen.svelte`, `Leiste.svelte`)

`Rahmen` setzt die Teile ②–⑦ aus [4](#4-rahmen-der-arbeitsansichten); die Ansicht liefert Art, Name, Maße, die Aktionen der Kopf- und der Werkzeugleiste als Daten (`leiste.ts`) und die Inhalte von Liste, Fläche, Seitenspalte und Fußzeile.
Eine Aktion trägt Name, Symbol oder Text, Kürzel, Zustand, Sperre mit Grund und einen **Rang**: Reicht der Platz nicht, wandern die niedrigsten Ränge zuerst und gemeinsam in „⋯“; Aktionen ohne Rang bleiben immer stehen.
Eine Aktion mit `icon` **und** `text` ist ein beschrifteter Knopf; `kuerzel: true` zeigt das Kürzel im Knopf, `textRang` bestimmt, welcher Text nach dem Kürzel weicht (höher = bleibt länger), danach wirkt `rang` wie oben. `haupt` füllt den Knopf (Debug-Leiste: höchstens einer).
Breitenklassen nach [14](#14-fensterbreiten-und-anpassung), gemessen am Rahmen: mittel = Liste zum Aufklappen, schmal = auch die Seitenspalte (**Soll (Vorschlag)**, so gebaut).

### 11.21 Emulatorbild mit Strahl und Zeigerauskunft (`DebugBild.svelte`, Debugger)

Das Bild des Emulators steht klein im Kasten „Bildschirm“ der Seitenspalte und groß als Ansicht „Bild“ in der Fläche (Auswahlgruppe „Ansicht“ der Werkzeugleiste; Doppelklick auf das kleine Bild oder „Vergrößern“ öffnet, „Verkleinern“, „Code“ oder Esc schließt; Esc bricht zuerst eine festgehaltene Wahl ab).
Geräte ohne Bild: Die Ansicht ist **gesperrt mit Grund**, der Kasten zeigt ruhig „Kein Bild von diesem Gerät“ (Rolle Hinweis, kein Fehler); der Quelltext bleibt die Hauptansicht.
Die Strahllinie ist eine durchgezogene 2-px-Linie mit Punkt (Rolle `--accent2`), darunter ist das vorige Bild abgedunkelt; der Kasten „Strahl“ nennt Zeile, Zyklus und Bereich als Text, nie nur als Farbe.
Zeigen oder Pfeiltasten (8 px, mit Umschalt 1 px) wählen einen Bildpunkt; der Kasten „Unter dem Zeiger“ und die Fußzeile (`aria-live`) nennen Zelle, Code, Farbe, Sprite und Adresse. Klick oder Eingabe hält den Punkt fest (gestrichelte Marke) und bietet „Halte an, wenn das jemand ändert“ (Schreib-Beobachtungspunkte auf Bildschirm- und Farb-RAM).
Die Grenzen stehen offen im Kasten: gedeutet wird der Zustand von jetzt, Raster-Splits und Sprite-Multiplexer können abweichen. Nur C64/VIC-II mit VICE 3.10 (PAL, x64sc); Maße und Versatz stehen in `crates/vc-emu/src/bildgeo.rs`.

**Zeitlupe: aktuelle Zeile mitlaufen lassen (dev#158, Soll (bestätigt, 2026-12-21), gebaut):** Unter „Mehr“ im Kasten „Bildschirm“ steht neben „Live (Zeitlupe)“ ein Schalter (`Switch`, 11.3) „Aktuelle Zeile mitlaufen lassen“, vorgegeben **an**. Läuft die Maschine in der Zeitlupe, liest der Kern im selben Stillstand wie das Bild den Program Counter (und ein Fenster Speicher dahinter für das Disassembly); die Ansichten „Code“ und „Code + Disassembly“ zeigen die Stelle als **Stichprobe, nie als Halt**:
- **Marke:** gestrichelter Rahmen 1 px `--debugzeile-rand` (Quelle) bzw. `--accent` (Disassembly) mit Versatz −1 px, **ohne** Fläche, ohne Balken links und ohne Pfeil an der Zeilennummer (die tragen nur der echte Halt, 11.29). Form, nicht Farbe allein (1.6).
- **Beschriftung:** in der Kopfzeile der Quelle ein dämpfter Text „Zeitlupe: Stichprobe, kein Halt“ (`role="status"`). Liegt die Stelle in einer anderen Datei, bleibt die Quelle stehen (kein Dateiwechsel im Takt) und der Text nennt Datei und Zeile; ohne Quelltextzeile (KERNAL, ROM) nennt er den Program Counter.
- **Takt:** eine Stichprobe je Bild, die Oberfläche fragt höchstens alle 150 ms ab (unter 7 Hz): die Marke springt, zeigt nicht jeden Befehl und flackert nicht. Register, Stack und Speicher bleiben die des letzten Halts; Disassembly zeigt 18 Zeilen ab der Stichprobe.
- **Sperre:** der Schalter ist ohne „Live (Zeitlupe)“ gesperrt („Gilt nur mit „Live (Zeitlupe)““), bei Geräten, die den Program Counter nicht mit dem Bild liefern, und im BASIC-Debugger (dort zählt die BASIC-Zeile beim Halt); der Grund steht unter der Beschriftung (12, Gesperrt). Nur VICE kann es.
- Gilt nur bei laufender Maschine; bei Halt, Pause, Schalter aus oder Ende der Zeitlupe verschwindet die Marke sofort.

### 11.22 Projektstruktur (`views/projekt/Struktur.svelte`, dev#79)

Unterseite **Projektstruktur** im Bereich Projekt (Befehl `struktur_oeffnen`, Cmd/Strg+Alt+G; `struktur_gross`; `in_struktur_zeigen` im Menü „Baum“ und im Kontextmenü des Projektbaums). Daten liefert der Kern
(`projekt_struktur`: Programme als Wurzeln, Kanten mit Zeile, `fehlt`, `zyklus`; nur textliche Includes, `.incbin`, Systembibliotheken und Makropfade nicht). Die Ansicht füllt den Bereich (Abweichung von [5](#5-seitenaufbau): kein Scrollen der Seite,
nur die Fläche scrollt); links Liste oder Graph, rechts „Einzelheiten“. **Schmal** (Platz der Ansicht unter 700 px, etwa 900 px Fenster bei Zoom 1,5): Einzelheiten werden ein Streifen unter der Fläche, die Grenzen hinter einem Knopf.
Zustände wie im Baum ([11.8](#118-baum)), dazu **◆ MED** (Medium, Blatt), **✕ FEHLT** (Rolle `--err`, gepunktet) und **↻ ZYKLUS** (Rolle `--warn`, gestrichelt); immer Symbol und Wort, nie Farbe allein.
Graph: Spalten nach längstem Pfad, Rückkanten ignoriert, lange Spalten brechen nach Fläche um; Pfeiltasten verschieben, Plus/Minus/Mausrad zoomen, 0 passt ein, Tab springt zu den Knoten (dort Pfeile entlang der Kanten, Enter öffnet).
**Vergrößern** (Esc zurück) gibt der Struktur das ganze Fenster unter der Kopfzeile. Leerer Zustand: „Noch keine Programme im Projekt“ mit Weg zu den Projekt-Einstellungen. Die Grenzen stehen offen in der Fußzeile. Gemerkt werden Ansicht und „Nicht aktive zeigen“.

### 11.23 Rückblick und Takte (Debugger, E3, **Soll (Vorschlag)**) und Versionssperre

**Versionssperre (dev#83):** Eine Funktion, die eine Mindestversion einer Komponente (VICE, Xemu, Ultimate-Firmware …) braucht, steht in der gemeinsamen Tabelle des Kerns (`crates/vc-emu/src/versionen.rs`); die Befehlstabelle nennt je Befehl die Funktion (`SPERRE_FUNKTION`). Bei zu alter Version oder anderem Gerät ist die Aktion **sichtbar gesperrt** (Knopf, Ansicht, Befehlspalette: `gesperrt` mit `grund`, der Grund steht im Tooltip bzw. in der Palette) und der zugehörige Kasten nennt den Grund als Text („Braucht VICE 3.10 oder neuer (gefunden: 3.8).“) samt Hinweis, was weiter geht; nie nur durch Farbe oder Verschwinden. Ist die Version **unbekannt**, bleibt die Funktion offen, der Kasten weist darauf hin. Der Kasten ist ein gestrichelter Hinweiskasten (`.gesperrt`), keine Fehlermeldung.

**Rückblick (nur lesen):** Knopf (Symbol „Rückgängig“, `aria-pressed`) in der Gruppe „Schritte“; öffnet in der Ablage unter dem Quelltext den Reiter **Verlauf**: eine Zeile mit Schieber, Stand („jetzt“ oder „−4“) und „Zurück zum Jetzt“, ein Satz „Nur lesen: Register und Befehle von damals, Speicher und Bild von jetzt. Nichts wird zurückgespult.“, darunter die Tabelle (Schritt, Adresse, Befehl, A, Takt; neueste oben, höchstens 200 Zeilen, der Schieber reicht weiter zurück) und der Hinweis zur Puffergröße. Die gewählte Zeile trägt Balken und Fettschrift, nicht nur Farbe. Der Quelltext markiert die Zeile des gewählten Befehls (Beschriftung „Rückblick“), der Kasten „CPU damals“ zeigt die Register vor dem Befehl und die Änderungen („A $80 → $00 · Z 0 → 1“); der Kasten „Bildschirm“ heißt dann „Bildschirm (jetzt)“. Tasten: Pfeil hoch und runter (Bild hoch und runter: 10), Pos1 zum Halt, Esc erst zum Jetzt, dann schließt es den Rückblick. Ein Schritt oder neuer Halt beginnt wieder beim Halt. Die Fußzeile (`aria-live`) nennt „Rückblick 3 von 1.024“.

**Takte:** Ansicht „Takte“ (Auswahlgruppe „Ansicht“, Esc schließt): Kopfzeile mit Befehlen, Takten, Rasterzeilen und dem Schalter „Takte an der Zeile“, darunter ein Balken (Segmente mit Nummer, der Rest schraffiert; Namen, Zahlen und Anteile stehen in der Tabelle, nie nur Farbe), die Tabelle der Routinen (Nr., Routine, Aufrufe, Takte, Zeilen, Anteil; ein Klick springt zum Quelltext) und zwei Hinweise (wem die Takte gehören, Puffergröße). Der Kasten „Takte“ der Seitenspalte nennt die Takte seit dem vorigen Halt und den Taktzähler und sagt offen, wenn der letzte Befehl nur mit Tabellentakten gezählt ist (1 bis 2 Takte Toleranz).

**Rasterzeilen-Haltepunkt (Soll (Vorschlag), gebaut 2026-12-13):** Die Haltepunktliste kennt die Art **Rasterzeile** (Auswahl „Art“ im Formular unter der Liste, Befehl `debug_rasterhalt` „Haltepunkt auf Rasterzeile …“ öffnet das Formular mit Fokus auf der Zeile). Das Formular zeigt statt der Adresse zwei Zahlenfelder, „Rasterzeile (0–311)“ und „Ab Zyklus (optional, 0–62)“ (beide Obergrenzen laut Videonorm, vom Kern gemeldet; **gemessen** 2026-12-13 mit VICE x64sc 3.10 unter macOS: PAL 63 Zyklen × 312 Zeilen = 19 656 Takte je Bild, NTSC 65 × 263 = 17 095 (Zeilen 0–262, Zyklen 0–64), altes NTSC 64 × 262 = 16 768 (0–261, 0–63), PAL-N 65 × 312 = 20 280 (0–311, 0–64); in jeder Norm hält der Punkt genau einmal je Bild, die Zeile bzw. der Zyklus hinter der Grenze wird abgelehnt; Linux, Windows, x128, xplus4 und xvic ungemessen, dort gesperrt bzw. nicht geprüft), darunter in gedämpfter Schrift den ehrlichen Satz, dass der Punkt am Befehl hält, der in dieser Zeile läuft, nicht auf den Takt genau, je Bild einmal. Der Eintrag der Liste heißt „RASTERZEILE · Zeile 100“ bzw. „… ab Zyklus 30“; es gibt höchstens einen, ein neuer ersetzt ihn. Grenzen werden schon im Formular gemeldet (Rolle Warnung unter dem Formular, `role="alert"`). **Sperre** ([Versionssperre](#1123-rückblick-und-takte-debugger-e3-soll-vorschlag-und-versionssperre), Funktion `rasterhalt`): bei VICE vor 3.10 (3.9 stürzt bei Bedingungspunkten ab), anderen Geräten und Rechnern, für die nichts gemessen ist (nur C64 mit x64sc), ist die Art in der Auswahl gesperrt, und das Formular nennt den Grund in einem gestrichelten Hinweiskasten („Rasterzeile – nicht verfügbar“); der Befehl meldet denselben Grund. Bei unbekannter VICE-Version bleibt die Art offen und ein Satz weist darauf hin.

**Treffer in der Haltepunktliste (Ist, 2026-12-14, Entscheidung des Inhabers), alle Arten:** Unter den Angaben eines Punkts steht in eigener gedämpfter Zeile „Treffer n“ (nach „Ignorieren n“, gleiche Schreibweise, keine Kürzel wie `×3` oder `2×`), auch „Treffer 0“. Gezählt wird jedes Erreichen, auch übergangenes (Ignorieren, Bedingung nicht erfüllt); die Zahl wächst auch, während das Programm weiterläuft. Geänderte Bedingung oder geändertes Ignorieren zählt neu. **Wo keine belegte Zahl vorliegt, steht keine da:** ohne Sitzung, bei Fujisan, Xemu und MEGA65-Hardware (nicht gemessen) und bei einem Punkt, den ein Adapter mit nur einem Haltepunkt (atari800) verdrängt hat.

### 11.24 BASIC im Debugger (`DebugView.svelte`, `DebugVariablen.svelte`)

**Ist** (BASIC V2, C64 mit VICE). Liegt der Halt im BASIC, gelten Anweisungen statt Befehle; im eigenen Maschinencode (`SYS`, `#asm`) gilt die Ansicht wie bei Assembler, und „Code + Disassembly“ schaltet von selbst zu und wieder ab.

- **Kopf- und Fußzeile:** „BASIC angehalten · Zeile 30, Anweisung 2“; Sonderzustände als Text (mitten in der Anweisung, Maschinencode aus Zeile n, kein Programm läuft, Programm beendet).
- **Werkzeugleiste:** in der Gruppe „Schritte“ zwei Umschaltknöpfe **Anweisung | Zeile**. „Raus“ ist ohne offenes `GOSUB` gesperrt, Rückblick und Takte sind im BASIC gesperrt, jeweils mit Grund.
- **Quelltext:** die laufende Anweisung der Zeile trägt Rahmen und Unterstrich; Haltepunkte sitzen als Kapsel an der Zeilennummer wie überall.
- **Liste:** Aufrufkette aus den offenen `GOSUB` und `FOR` (mit Zeile und Anweisung), „Beobachten“ nur, wenn es Einträge gibt.
- **Seitenspalte:** Kasten **Variablen** (Name, Typ, Wert, Suchfeld); CPU und Chips hinter dem Knopf „CPU und Chips zeigen“, die Kästen Takte und Zugriffe entfallen.
- **Ablage:** Reiter **Variablen** (Vorgabe; Felder als Raster, Strings mit Länge und Speicherort) und **Verlauf** (nur lesen) neben Speicher und Stack.
- **Geändert** seit dem vorigen Halt: Punkt und Warnfarbe samt Fettschrift, nie nur Farbe.
- **Gesperrt und Deutung:** ohne BASIC-Ansicht (anderes Gerät, unbekanntes ROM) ein gestrichelter Hinweiskasten mit Grund; unbestätigtes ROM, nicht gemessene VICE-Version und abweichendes Programm als Hinweiszeile.

**Soll (Vorschlag)**, umgesetzt: Haltepunkte nach BASIC-Zeile mit Bedingung und Ignorieren.

- **Eintrag der Liste:** ohne Art-Spalte, damit die Angaben Platz haben: oben „Zeile n“, darunter `datei:zeile`, `if …`, „Ignorieren n“ und „Treffer n“. Vor dem Löschknopf ein Stiftknopf „Bedingung und Ignorieren ändern“, der das Formular mit den Werten des Punkts öffnet.
- **Formular:** Art **BASIC-Zeile** (nur in einer BASIC-Sitzung, dort Vorgabe, solange der Halt im BASIC liegt). Felder mit Beschriftung darüber: Zeilennummer, Bedingung (leer: immer), Ignorieren. Gibt es auf der Zeile schon einen Punkt, heißt der Knopf „Übernehmen“. Darunter ein Hinweissatz zur Schreibweise und zum Tempo; der Rasterzeilen-Kasten entfällt bei dieser Art.
- **Fehler:** in `--err` direkt unter dem Bedingungsfeld, die Eingabe bleibt stehen. Ein Fehler beim Auswerten während des Laufs hält an und steht unter der Liste.

### 11.25 Gelöst-Kasten (`Geloest.svelte`)

**Soll (bestätigt, 2026-12-14).** Steht an der Stelle eines Editors, der in seinem eigenen Fenster geöffnet ist. Aufbau wie ein [Leerzustand](#1116-leerzustand): Symbol `popout`, Überschrift „… ist in einem eigenen Fenster“, ein Satz, darunter **Fenster zeigen** (Primär) und **Zurück ins Hauptfenster**. Schlüssel `fenster-geloest-titel` und `-text`. Die Hilfe hat keinen: dort erscheint die Arbeit darunter. **Variante Code (Soll (bestätigt, 2026-12-16), `CodeLeer.svelte`):** Stehen alle Text-Reiter im Code-Fenster, ersetzt der Kasten den Leertext des Dokumentenfelds: Überschrift „n Dateien sind im Code-Fenster“, ein Satz, **Fenster zeigen** (Primär) und **Alle Reiter ins Hauptfenster**; Schlüssel `code-fenster-leer-*`. Hat das Hauptfenster noch einen Reiter, steht der Kasten nicht da. **Variante Debugger (Soll (bestätigt, 2026-12-16), E3c):** an der Stelle der Debug-Ansicht; Überschrift „Debugger ist in einem eigenen Fenster“, der Satz `fenster-geloest-text-debug`, darunter eine **Statuszeile** in `--mono` mit dem Stand der Sitzung („Angehalten bei $1A2B“, „Läuft“, „Debug: BASIC-Zeile …“; ohne Sitzung `fenster-geloest-debug-keine`, `data-geloest="status"`), dann **Fenster zeigen** (Primär) und **Zurück ins Hauptfenster**.

**Ablageziel beim Disk-Editor. Soll (bestätigt, 2026-12-14):** Dateien lassen sich aus dem Projektbaum auf den Kasten „Disk-Editor ist in einem eigenen Fenster“ ziehen und landen in der dort offenen Diskette; ins Fenster selbst wird nicht über die Fenstergrenze gezogen. Das Hauptfenster sagt, was hinzugefügt wurde oder warum nicht. **Soll (bestätigt, 2026-12-15):** Der Kasten nennt das in einem zweiten Satz (`fenster-geloest-disk`), beim Ziehen darüber trägt er den gestrichelten Akzentrahmen wie der Disk-Editor; ein Diskettenabbild wird wie dort geöffnet statt abgelegt. Befehlsform: **Dateien ablegen …** im Disk-Fenster.

### 11.26 Große und scrollende Maps (`KartenView.svelte`, `KartenUebersicht.svelte`, `KartenAnbauen.svelte`, `KartenScroll.svelte`)

**Soll (bestätigt, 2026-12-15).** „Groß“ heißt: breiter oder höher als das Sichtfenster (Vorgabe: ein Bildschirm des Zielsystems). Kleinere Maps sehen aus wie bisher, ohne Übersicht und ohne Sichtfenster.

- **Arbeitsfläche:** *Einpassen* zeigt ein Sichtfenster samt Rand, nicht die ganze Map; ein Rollbereich (⑤), ab 4 px je Zelle in ganzen Pixeln. Ohne senkrechten Rollweg rollt das Mausrad waagerecht; beim Ziehen am Rand und beim Bewegen des Cursors rollt die Fläche mit. Gezeichnet werden nur die Ausschnitte (32 × 32 Zellen) und Markierungen in der Nähe des Sichtbaren.
- **Übersicht:** die ganze Map als schmaler Streifen über der Arbeitsfläche (höchstens 72 px, in niedrigen Flächen 32 px), bei Maps, die vor allem hoch sind, rechts daneben. Sichtfenster durchgezogen im Akzent, gezeigter Teil gestrichelt. Klick und Ziehen springen, Pfeiltasten (Umschalt: ein Fenster), Pos1 und Ende.
- **Sichtfenster:** Rahmen im Akzent, außerhalb leicht abgedunkelt; verschoben wird nur an seinem Griff „40 × 25“ (Maus oder Pfeiltasten) und über die Übersicht, damit Zeichnen nie das Fenster verschiebt. Schalter *Sichtfenster* in der Werkzeugleiste (Ansicht); die Lage steht in der Fußzeile.
- **Fußzeile:** Ansage (Cursorzelle), Lage des Sichtfensters, Screen, Zahl der Hinweise. Die frühere Zeile über der Screen-Leiste entfällt. Unter 720 px Fußzeilenbreite stehen Ansage und Lage in Kurzform, „Screen n von m“ weicht dem Sichtfenster.
- **Screen-Leiste:** eine Zeile: Vorschaubilder, rechts Kopieren, Löschen, Ordnen als Symbolknöpfe mit Tooltip; bei niedriger (unter 340 px) oder schmaler Fläche (unter 640 px) nur Namen. *Neuer Screen* steht neben der Liste; der gewählte Screen ist immer ganz sichtbar. Vorschaubilder sehr großer Maps zeigen ihr erstes Sichtfenster.
- **Seitenspalte:** Größe in Zellen oder Bildschirmen und *Anbauen …* im Kasten Map; Kasten *Scrollen* (Dokument, mit der Datei gespeichert; ohne passende Bibliothek nur Sichtfenster und Grenze); Speicher mit Balken gegen die Grenze; *Prüfung* als Liste mit ⚠ und Knopf (*Stelle zeigen*, *Markieren*) direkt unter dem Satz. Abweichende Tiles sind schraffiert und tragen in der Liste ein „!“ (nie nur Farbe).
- **Anbauen:** Dialog ([11.12](#1112-dialog)) mit Seite, Menge in Zellen oder Bildschirmen und Fülltile; er nennt die neue Größe vorab.

### 11.27 Zug zwischen Fenstern (Reiterleiste, E3b)

**Soll (bestätigt, 2026-12-16); gebaut** (`TabBar.svelte`, `dnd.svelte.ts`, `herausziehen.ts`). Die Zeigererfassung gehört dem Quellfenster; die Rückmeldung entsteht dort.

| Zustand | Darstellung |
|---|---|
| ruht | Tooltip am Reiter (Pfad, darunter die Zugwirkung) |
| zieht, innen | Reiter gedämpft (55 %), Einfügemarke am Zielreiter; kein Streifen |
| zieht, **außen** (> 8 px) | Reiter mit **gestricheltem Akzentrahmen** und Symbol `popout` (Farbe ist nie der einzige Unterschied, 1.6); **Hinweisstreifen** (`role="status"`) rechts neben den Reitern: „Loslassen: eigenes Fenster · Esc bricht ab“, bei offenem Code-Fenster „… ins Code-Fenster …“, im Code-Fenster „… ins Hauptfenster …“, beim letzten Reiter dort „… · das Code-Fenster schließt sich · Esc bricht ab“. Für Hilfstechnik steht im Streifen ein verborgener ganzer Satz („core.asm wird gezogen. Loslassen: eigenes Fenster. Esc bricht ab.“) |
| losgelassen | Reiter verschwindet im Quellfenster, Meldung (`role="status"`, 11.14) „main.asm ist jetzt im Code-Fenster“ bzw. „… im Hauptfenster“; im Hauptfenster meldet auch das Ziel (mehrere Reiter auf einmal als „n Reiter sind jetzt im Hauptfenster“), damit die Meldung nicht mit einem sich schließenden Code-Fenster verschwindet; der Fokus bleibt im Editor des Zielfensters, im Quellfenster springt er auf den Nachbarreiter |
| abgebrochen | Esc oder Zurückziehen ins Fenster und Loslassen: alles zurück, **keine** Meldung; Esc schließt nie ein Fenster |

Der Streifen steht als Statusbereich immer in der Leiste (leer ohne Zug, ohne Platzbedarf), bricht um und wird **nie abgeschnitten**; er verdeckt keinen Reiter (die Reiter rollen weiter in ihrem Bereich). Ist die Leiste schmaler als 560 px, belegt er eine eigene Zeile unter den Reitern. Geprüft in `ui/tools/e2e-codefenster.mjs` bei 900 × 600 und 480 × 360, jeweils Zoom 1,0 und 1,5. Ein Zielhinweis im anderen Fenster (Stufe 2 des Nachtrags) entfällt.

### 11.28 Lauf-Gruppe (`Laufgruppe.svelte`)

**Soll (bestätigt, 2026-12-16); gebaut** (Hauptfenster, Kopfzeile; Logik in `ui/src/lib/lauf.ts`, Test `lauf.test.ts`). Ein Kasten `.lauf` (38 px, `--raise`, Rahmen `--line2`, Ecke `--r-ctl` + 3) mit drei Knöpfen `.lb` (32 px, [8.3](#83-höhen)): **Build** (F7), **Starten** (F5, Hauptknopf `--accent-fill`, der einzige der Kopfzeile) und **Debuggen** (F6). Jeder Knopf trägt Symbol, Text und Kürzel (`Kbd`). Ein Trennstrich (1 × 22 px, `--line2`) setzt die Gruppe vom Startziel und den Dauerknöpfen ab. Die Gruppe steht nur mit offenem Projekt.

| Zustand | Build | Starten | Debuggen | Kasten |
|---|---|---|---|---|
| bereit | Build `F7` | **Starten** `F5` (gefüllt) | Debuggen `F6` | Rahmen `--line2` |
| Build läuft | „Baut …“ (`.on`, drehendes Symbol; ruhig bei „Bewegung reduzieren“), gesperrt | gesperrt | gesperrt | – |
| Programm läuft | Build | wird **Beenden** (`.stopp`: Rahmen und Symbol `--err`, Quadrat statt Dreieck) `⇧F5` | gesperrt, Grund „Das Programm läuft …“ | – |
| Debug-Sitzung | gesperrt, Grund „Eine Debug-Sitzung läuft …“ | gesperrt, dieser Grund | wird **Beenden** `⇧F5` | Rahmen `--accent` und Ring |
| Startziel kann nicht debuggen, Turbo BASIC XL | – | – | gesperrt, Grund des Kerns (`debugGrund`) | – |

- **Nie nur Farbe:** der Zustand steht im Text („Baut …“, „Beenden“) und in der Form. Ein gesperrter Knopf ist **`aria-disabled`** (fokussierbar, 45 %), nicht `disabled`: **der Grund steht im Tooltip**, und Klick, F5, F6 und F7 melden ihn zusätzlich als Meldung (Grundsatz 4); es gibt kein Warnzeichen am Knopf. Ein Build lässt sich nicht abbrechen („Baut …“ ist nur Anzeige).
- **Umschalt+F5** („Beenden“, Befehl `starten_ende`, Menü Projekt ▸ Debuggen, Befehlspalette) beendet je nach Zustand das Programm oder die Debug-Sitzung. Die Gruppe ist `role="group"` mit dem Namen „Lauf“; der Zustand steht im Namen der Knöpfe (aria-label) und in der Statuszeile.
- **Startziel-Menü:** Ziele, mit denen sich nicht debuggen lässt, tragen die zweite Zeile „kein Debuggen“ (Feld `debug` je Ziel in `run_targets`, `crates/vc-shell/src/bau.rs`), damit der Grund vor der Wahl sichtbar ist.
- **Weichen** nach gemessener Breite (`data-lauf` am Kopf, `App.svelte`, Schritte in `KOPF_SCHRITTE`): **L0** alles; **L1** ohne Kürzel (Tooltip nennt es); **L2** Text nur an Starten/Beenden (Build und Debuggen nur Symbol; „Baut …“ und „Beenden“ behalten ihren Text); **L3** drei Symbole, Starten gefüllt (36 × 32); **L4** nur Starten/Beenden (bzw. „Baut“, bei Debug-Sitzung „Beenden“) mit einem **▾-Menü** daneben, das Build, Starten und Debuggen mit Kürzel und bei Sperre den Grund trägt. **Starten bzw. Beenden verschwindet auf keiner Stufe.** Die weichenden Teile bleiben im DOM (`display: none`), Befehle und Kürzel gelten auf jeder Stufe.
- **Gemessene Breiten** (Mac, Dunkel; Gruppe L0 384 px = Build 105 + Starten 130 + Debuggen 138; L1 290; L2 173; L3 110; L4 76): 1440 × 900 Zoom 1,0 → Stufe 2/L1; 1280 × 800 → 2/L3; 1100 × 700 und 1000 × 700 → 2/L2; 900 × 600 Zoom 1,0 → 2/L3, Zoom 1,25 → 5/L3, 1,5 und 1,75 → 6/L3, 2,0 → 7/L3. L4 wird erst unter etwa 450 CSS-Pixeln Breite gebraucht (das kleinste Fenster mit Zoom 2,0 reicht noch mit L3).
- **Nicht im Debugger-Fenster:** Dort gibt es keine Kopfzeile `.tb`; die Leiste ③ reicht zum Steuern, Debuggen starten geht im Hauptfenster.
- Prüfen: Dunkel, Hell, Hoher Kontrast; alle Zustände; 900 × 600 mit Zoom 1,0 bis 2,0 (`ui/tools/e2e-kopf.mjs`, `e2e-verdeckt.mjs`, `e2e-tooltips-zoom.mjs`).

### 11.29 Codeflächen des Debuggers

**Ist (Etappe F, 2026-12-20; vom Inhaber entschieden).** Die Flächen, auf denen Quelltext, Maschinencode und Speicher stehen, sind **Codeflächen**, keine Kästen: `.quelle` (`DebugQuelle.svelte`), `.dis` (`DebugDisasm.svelte`) und `.speicher` (die Ablage in `DebugView.svelte`). Sie teilen diese Werte:

| Eigenschaft | Wert |
|---|---|
| Grund | `--codebg` (wie der Editor, [6.1](#61-rollen)) |
| Rahmen | `1px solid var(--line)` |
| Ecke | `--r-card` (12) |
| Innenabstand | der Liste oben und unten `--s-1` (4), seitlich 0: die Zeilen reichen bis zum Rand, Marken und Balken liegen am Rand. Die Ablage trägt oben ihre Kopfzeile statt des Listenabstands |
| Zeilenhöhe | 22 px in Quelle (`.qz`) und Disassembler (`.dz`), Schrift `--fs-3`; die Zeilen der Ablage (Speicher, Stack, Variablen, BASIC-Verlauf, Rückblick, Takte) haben mindestens 22 px (`--zeile-ablage`, Etappe G) |
| Halt und Auswahl | Zeile hervorgehoben, Balken links 3 px (Form, nicht Farbe allein) |

Codeflächen werden nicht geschachtelt und tragen keine Kästen: Listen darin (Rückblick, Routinen der Takte) trennt eine Linie `--line` (oben), kein eigener Rahmen. Die **Arbeitsfläche ⑤ des Debuggers** (`.flaeche`, trägt Quelle, Disassembler und Ablage) hat keinen Rahmen und keine Ecke: Hintergrund der Ansicht, Innenabstand `--s-2`, Abstand der Teile `--s-2` (bei weniger als 160 px Höhe 2 px, `.niedrig`). Die Klassen der Ansicht dürfen nie die Namen von Bausteinen aus `app.css` tragen (`.seg`, `.card`, `.chip` …): ein gleicher Name zieht deren globale Regeln mit (Etappe H: `.fl` für Fläche und Flags, `.seg` für die Takte-Segmente). Kleine Codeblöcke (Vorschau im Export-Dialog, Quelltext im Register-Designer) sind keine Codeflächen: Ecke `--r-ctl`, Rahmen `--line2`.
**Seitenspalte des Debuggers (Etappe H):** Zeilen in den Kästen der Seitenspalte (Variablen, Register der Chips) haben wie die der Ablage mindestens 22 px (`--zeile-ablage`); die Registerliste eines Chips im Kasten „Chips“ ist durch eine Linie `--line` abgesetzt, nicht durch einen zweiten Rahmen ([11.6](#116-kasten-card)). Eingaben im Debugger tragen eine **sichtbare Beschriftung** über dem Feld (Haltepunkt: Adresse, Ende, Bedingung, Ignorieren, Rasterzeile, Zyklus; Beobachten; Text an den Emulator), der Platzhalter ersetzt sie nie ([11.4](#114-eingaben)). Der Dateiname der Quelle trägt seinen vollen Namen im Tooltip (`use:hinweis`), nicht als `title=`. **Fokus** in den Zeilen der Codeflächen: innerer Ring 2 px `--accent` (wie `.tbl`, `Mehrzeilenliste`), nicht `--accent2`. **Bestätigte Ausnahme (2026-12-20):** Die Stack-Zeilen im Kasten CPU (rund 16 px, höchstens 120 px hoch) sowie die Registerkacheln und Flags (`.rg`, `.fl`) sind kleine Marken und bleiben unter 22 px; auf 22 px blieben im Kasten nur 5 Stack-Zeilen sichtbar.
**Prüfung:** `tools/check_design.py` erlaubt `--codebg` mit Rahmen und Ecke `--r-card` nur in den drei genannten Dateien und nur mit Rahmen `1px solid var(--line)`; anderswo ist die Regel ein Verstoß.

### 11.30 Benannte Kastenformen

Bewusst eigene Formen mit Rahmen, Grund und Ecke 12, die weder `Kasten` noch `.card` sind. Jede trägt in ihrer Regel den Vermerk `design-ok: <Name>`; eine neue Form kommt erst hierher (und beim Inhaber), dann in den Code.

| Form | Ort | Warum eigen |
|---|---|---|
| Kachelknopf | `StartView` `.karte` | ganze Fläche ist ein Knopf (Aktion mit Symbol, Kürzel), Rahmen `--line2`, Hauptaktion `--accent-fill` |
| Filterchip | `StartView` `.fc` | Auswahlknopf in der Chip-Reihe, Rahmen `--line2`, gewählt `--accent` |
| Beispielkarte | `StartView` `.bk` | Bild oben (beschnitten), Text, Knöpfe; ein Kasten ohne Überschrift passt nicht |
| Projektkachel | `RecentList` `.proj` | Bild, Name, Stern und Menü in festem Raster; Zeile der Liste „Zuletzt“ |
| Hinweisband der Tour | `TourHinweis` `.th` | Band in `--accentbg` über der Arbeitsfläche, keine Überschrift |
| Überlagerung beim Ablegen | `DropLayer` `.box` | gestrichelter Rahmen als Ablegeziel, nur während des Ziehens |
| Popup der Farbwahl | `Farbwahl` `.fw` | schwebend, `position: fixed`, mit Schatten (wie Menü und Dialog) |
| Koordinatenanzeige | `PixelCanvas` `.cur` | Marke auf der Zeichenfläche, nur Anzeige |
| Bausteine | `.card`, `.seg`, `dialog`, `.pal`, `.stage`, `.kasten` | die Bausteine selbst ([11.2](#112-auswahlgruppe-segmentsvelte-seg), [11.6](#116-kasten-card), [11.12](#1112-dialog), [11.15](#1115-befehlspalette), [6.4](#64-feste-dunkle-zeichenflächen)) |

Die Tour-Karte ([11.19](#1119-tour-karte-und-markierung-tourkartesvelte)) und die Artikel der Hilfe (`.doc`) sind schwebende bzw. fließende Inhalte mit eigenen Regeln und tragen keine Kastenregel.

## 12. Zustände und Rückmeldung

| Zustand | Darstellung |
|---|---|
| Zeiger darüber | `--hover`; auf einer Zeilennummer im Code-Editor der **Umriss der Haltepunkt-Kapsel** (1 px `--mk-bp`, 70 %) als Vorschau |
| Tastaturfokus | `--focus`: 2 px Fensterfarbe, 2 px Akzent (nur `:focus-visible`) |
| Gewählt | `--accentbg`; bei Symbolen zusätzlich Akzentfarbe |
| Aktives Werkzeug | `.ibtn.on` |
| Gesperrt | gedämpft, Grund im Tooltip |
| Ungespeichert | Punkt am Reiter und in der Kopfzeile |
| Warnung / Fehler | Farbe **und** Zeichen oder Wort |
| Läuft | Knopf wird zum Abbrechen/Beenden (Lauf-Gruppe: Starten wird **Beenden** mit Quadrat und Text, nie nur Farbe, [11.28](#1128-lauf-gruppe-laufgruppesvelte)); Fortschrittsbalken bei bekannter Dauer; Statuszeile nennt den Schritt |
| Leer | [Leerzustand](#1116-leerzustand) |

- Fehlertexte nennen Ursache und nächsten Schritt. Kein Fehlercode ohne Satz.
- Fehlt ein Katalogschlüssel, erscheint sichtbar `⟦schlüssel⟧` statt eines Absturzes.
- Eine Aktion, die noch nicht gebaut ist, meldet das; sie tut nie still nichts.

## 13. Tastatur und Maus

- `Cmd` (Mac) bzw. `Strg` (Windows, Linux). Kürzel werden nach der **physischen** Taste erkannt (`KeyboardEvent.code`); die Beschriftung folgt dem erkannten Layout (QWERTZ).
- Anzeige Mac `⌥ ⇧ ⌘ S`, sonst `Strg + Alt + Umschalt + S`.
- Einzeltasten ohne Zusatztaste (Werkzeuge, Noten) sind abschaltbar (Einstellung „Einzeltasten“); `singleKeyOk()` benutzen. Cmd- und Alt-Kürzel gelten immer.
- In Textfeldern gehören Zwischenablage und Rückgängig dem Feld.
- `F5` und `Strg+R` laden nie die Seite neu.
- Unter Windows erreichen Tasten das native Menü nicht, solange die Oberfläche den Fokus hat: sie führt die Befehle selbst aus (`winTaste` in `keys.ts`).
- Gruppen (Segment, Reiter, Menü, Raster): ein Tabulatorstopp, darin Pfeiltasten.
- **Soll (bestätigt, 2026-12-14):** `Cmd/Strg+Alt+A` löst die sichtbare Ansicht heraus und holt sie zurück (beide Richtungen). **Soll (bestätigt, 2026-12-16):** In der Code-Ansicht und im Code-Fenster bewegt er den **aktiven Reiter** in das andere Gefäß. **Soll (Vorschlag):** In einem Zusatzfenster gelten Kürzel, die die Ansicht nicht selbst bedient, dem Hauptfenster; Esc schließt dort nie das Fenster. **Soll (bestätigt, 2026-12-16); gebaut (E3b):** Esc bricht das Ziehen eines Reiters ab, ohne Meldung und ohne etwas zu schließen; Ziehen hat die Befehlsform Cmd/Strg+Alt+A, den Eintrag im Kontextmenü des Reiters und den Knopf in der Leiste.
- Esc schließt das Oberste: Tooltip, Menü, Dialog, Maximierung.
- Im Editor erscheint die Befehlshilfe je nach Einstellung nur bei gedrückter **Alt**- (Mac: **Option**-)Taste ([11.18](#11-bausteine)); die Taste ändert sonst nichts an Klicks und Tippen.
- Maus: Klick wählt, Doppelklick öffnet, Rechtsklick zeigt das Kontextmenü; alles davon hat einen Tastaturweg. Ziehen hat immer auch eine Befehlsform. Cmd/Strg+C kopiert in Listen mit Meldungen (Probleme) die gewählte Zeile.
- Rückgängig und Wiederholen gelten je Dokument.

## 14. Fensterbreiten und Anpassung

**Ist** (`layout.ts`): Breitenklassen nach der Breite des **Dokumentenfelds**, nicht des Fensters:

| Klasse | Breite | Soll (Vorschlag) für den Rahmen |
|---|---|---|
| breit | ≥ 900 | Liste und Seitenspalte nebeneinander |
| mittel | 640–899 | Liste wird zur Zeile oder zum Menü, Seitenspalte bleibt |
| schmal | < 640 | Seitenspalte als einklappbare Überlagerung |

- Zwei Editorhälften nebeneinander erst ab 1000 px, darunter übereinander.
- Reicht der Platz nicht, liegen Seitenleiste und Panel **über** dem Dokumentenfeld (`.card.ovl`).
- Kopfzeile: unter 1100 px weicht der Zielname (der Projektpfad steht nicht mehr im Kopf, sondern in der Statuszeile und wird dort nach Breite gekürzt; der Projektname im Kopf folgt der Regel unten), unter 980 px (Mac 1180) zeigt nur der aktive Hauptbereich seinen Namen (samt Unterseite und Dreieck); für Hilfstechnik bleiben die Namen lesbar.
- **Kopfzeile nach gemessener Breite (Ist, 2026-12-12):** `App.svelte` misst im echten Layout (ResizeObserver am Kopf, Zoom und Fenstergröße zusammen, keine festen Schwellen) und setzt `data-stufe` am Kopf (`.tb`). Es wird von Stufe 0 an hochgezählt, bis die rechte Gruppe in den Kopf passt, die Navigation nicht berührt wird und links der Projektname noch 96 CSS-Pixel (oder seine ganze Breite, wenn er kürzer ist) hat (der Mac-Rand von 84 px zählt mit, weil gemessen wird). Stufen (**Soll (bestätigt, 2026-12-16); gebaut:** daneben gibt es die Stufen **L0–L4 der Lauf-Gruppe** ([11.28](#1128-lauf-gruppe-laufgruppesvelte)); beide zählen zusammen in der Reihe `KOPF_SCHRITTE`: 0/L0, 1, 2, 2/L1, 2/L2, 2/L3, 3, 4, 5, 6, 7, 7/L4, also zuerst Zielname und „⋯“, dann die Gruppe bis L3, dann Ziel und Navigation, zuletzt L4): **0** alles; **1** der Zielname im Ziel-Knopf weicht (voller Name im Tooltip); **2** Sprache, Farbschema und Suche stehen im gemeinsamen Menü **„Weitere Funktionen“** (Symbol ⋯, [11.10](#1110-menüs), zwei benannte Gruppen mit ✓, darunter der Befehl „Befehl oder Datei suchen …“); **3** Ziel-Knopf höchstens 84 px; **4** Ziel nur Symbol, der aktive Hauptpunkt ohne Unterseite im Knopf; **5** Hauptpunkte nur Symbole, engere Abstände, der Projektname darf ganz weichen; **6** (seit 2026-12-13) die Hauptnavigation ist **ein Menüknopf** (Symbol und Name des Bereichs; das Menü hat die Gruppe „Hauptbereiche“ und darunter die Unterseiten des aktuellen Bereichs, ✓ am aktuellen); **7** dieser Knopf zeigt nur sein Symbol (Stufen 6 und 7, die Hauptnavigation als ein Menüknopf bei großem Zoom: **Soll (bestätigt, 2026-12-14)**). **Starten (Beenden)**, Ziel und Einstellungen bleiben auf allen Stufen sichtbar; Build und Debuggen weichen zuletzt in das Menü am Starten-Knopf (L4). Die Messung rechnet Abstände mit dem Zoomfaktor um; der Seitenleistenknopf behält immer seine Breite. Die weichenden Knöpfe bleiben im DOM und sind nur ausgeblendet (`.kz-selten`, `.kz-mehr`), damit kein Menü und kein Fokus verloren geht. Befehle und Kürzel (Cmd/Strg+K, Befehlstabelle) hängen nicht an den Knöpfen und gelten auf jeder Stufe. Geprüft: 900 × 600 mit Zoom 1,0 (Stufe 2/L3), 1,25 (5/L3), 1,5 und 1,75 (6/L3), 2,0 (7/L3) auf dem Mac, dazu die Lauf-Gruppe in allen Zuständen (bereit, baut, läuft, Debug-Sitzung, Debuggen gesperrt) in Dunkel, Hell und Hoher Kontrast (`ui/tools/e2e-kopf.mjs`, `e2e-verdeckt.mjs` ohne Ausnahme für die Kopfzeile).
- **Projektname im Kopf (Ist, 2026-12-13):** Er steht **ganz** da, oder, solange mindestens 96 CSS-Pixel bleiben, mit „…“ und dem vollen Namen im Tooltip; bleibt weniger, **blendet er ganz aus** (für Hilfstechnik bleibt er lesbar), nie „Üb…“. Der Projektordner steht dann weiter im Pfad der Statuszeile (bei der Übungstour: „Übungsprojekt · Speichern gesperrt“). Geprüft in `ui/tools/e2e-kopf.mjs`.
- Oberflächen-Zoom 0,7–2,0, gemerkt (`setZoom`).
- Prüfen bei 900 × 600 (kleinstes Fenster) und mit Zoom 1,5: nichts abgeschnitten, kein Knopf unerreichbar.
- **Soll (Vorschlag):** In Zusatzfenstern gelten die Breitenklassen für die Breite dieses Fensters; geprüft wird zusätzlich 420 × 360 mit Zoom 1,0 und 1,5. **Soll (bestätigt, 2026-12-16):** Für das Code-Fenster sind es 900 × 600, 480 × 360 und jeweils Zoom 1,0 und 1,5 (`ui/tools/e2e-codefenster.mjs`); unter 600 px Breite steht die Fußzeile in der kurzen Fassung.
- **Grundregeln für jede Änderung (Soll, bestätigt 2026-12-13):** 1. keine abgeschnittenen Texte; 2. nichts ragt aus dem sichtbaren Bereich (Ausnahme: Editorzeilen bei ausgeschaltetem Wordwrap); 3. keinen Platz verschwenden; 4. möglichst wenig Leerflächen; 5. das Wichtigste bekommt den meisten Platz.
- **Ist (2026-12-13, dev#91):** Kopfzeile des Dokuments (② im Rahmen): Die Aktionen bekommen zuerst ihre volle Breite; reicht der Platz nicht, schrumpft zuerst der Statustext (die „Maße“, mit „…“, voller Text im Tooltip), dann weichen Aktionen nach Rang ins Menü „⋯“ (Rang 1 zuerst; Aktionen ohne Rang weichen nie). Im Debugger weicht „Snapshot …“ vor „Debuggen beenden“, das immer ganz sichtbar bleibt. Geprüft bei 900 × 600 mit Zoom 1,0 bis 1,75 (`ui/tools/e2e-debugkopf.mjs`).
- **Ist (2026-12-13, dev#92):** **Nichts rutscht unter die Statuszeile.** Debugger: Hinweise und Hauptfläche (Quelltext, Disassembly, Bild, Takte) liegen in einem gemeinsamen Rollbereich, der nur rollt, wenn die Höhe nicht reicht; die Ablage darunter ist kein Teil davon, ihre Kopfzeile bleibt immer sichtbar. Offen gibt die Ablage bei kleiner Höhe Platz ab (dem Quelltext bleiben bis zu 96 px); bricht ihre Kopfzeile um, rollt sie als Ganzes. Unter 160 px Flächenhöhe (900 × 600 mit Zoom 2,0) werden die Abstände eng, damit eine Zeile Quelltext sichtbar bleibt. Leerzustände (`.blank`) aller Ansichten rollen, statt überzustehen (`app.css`). Geprüft bei 900 × 600 mit Zoom 1,0 / 1,5 / 1,75 / 2,0 in allen Ansichten mit `elementFromPoint` (`ui/tools/e2e-verdeckt.mjs`, ohne Ausnahmen).
- **Ist (2026-12-13, dev#97):** Register-Ansicht, Werkzeugleiste: Reicht die Breite nicht, weichen die nicht gewählten Chips von hinten ins Menü „⋯“; der gewählte Chip und die Ausgabeart „Assembler/BASIC“ bleiben sichtbar.
- **Ist (2026-12-13):** **Ablage des Debuggers bei kleiner Höhe.** Unter **700 px wirksamer Höhe** (Fensterhöhe geteilt durch den Oberflächen-Zoom, zum Beispiel 900 × 600 bei jedem Zoom ab 1,0 oder 1440 × 900 ab Zoom 1,3) ist die Ablage der Debug-Ansicht zugeklappt, der Quelltext bekommt den Platz; darüber ist sie offen. Gilt für Assembler und BASIC. Sobald der Anwender sie selbst auf- oder zuklappt (Knopf, Reiter, Rückblick, „Im Speicher zeigen“), gilt seine Wahl bis zum Ende des Programms, auch bei geänderter Fenstergröße oder Zoom. Der Auf-Knopf bleibt immer sichtbar (dev#92).
- **Ist (2026-12-13, dev#84):** Angaben „Datei:Zeile“ in schmalen Listen (Haltepunkte, Aufrufkette des Debuggers): der Dateiname weicht mit „…“ (voller Name im Tooltip), die Zeilennummer bleibt immer lesbar.
- **Ist:** daneben Umbrüche je Ansicht bei 560, 640, 700, 760, 800, 900 und 1000 px. **Soll (Vorschlag):** nur die Breitenklassen.

## 15. Barrierefreiheit

- Jedes Bedienelement hat einen Namen (Text oder `aria-label`) und die passende Rolle (`switch`, `radiogroup`, `tablist`, `menu`, `separator`, `status`).
- Fokus ist immer sichtbar. `:focus` wird nur zusammen mit `:focus-visible` unterdrückt.
- Karten und Bereiche sind benannt (`aria-labelledby`).
- Der Rand des Code-Editors ist für Bildschirmleser verborgen. Seine Zustände sind als Text erreichbar: Diagnosen in der Problemliste (Schublade) und per F8; Haltepunkte und Lesezeichen setzen eine Statusmeldung („Haltepunkt in Zeile N gesetzt/entfernt“, `role=status`) bei Tastatur und Befehl, die Haltepunkte stehen in der Liste des Debuggers, Lesezeichen per „Nächstes/Voriges Lesezeichen“ (F2, Umschalt+F2); die Zeile steht in der Statuszeile.
- Projektpfad in der Statuszeile: Gruppe mit dem Namen „Projektpfad: …“ (voller Pfad, auch wenn der sichtbare Text gekürzt ist), voller Pfad im Tooltip.
- Hauptnavigation: der aktive Knopf mit Unterseiten ist ein Menüknopf (`aria-haspopup="menu"`, `aria-expanded`, `aria-current="page"`) mit dem Namen „Bereich, Unterseite“; das Menü ist `role="menu"` mit `menuitemradio` und `aria-checked`.
- Reiter ziehen (E3b, **Soll (bestätigt), gebaut**): Beim Zug nach außen sagt der Hinweisstreifen (`role="status"`) den Namen und was beim Loslassen geschieht; nach dem Umzug meldet eine Statusmeldung den neuen Ort; der Fokus bleibt im Editor des Zielfensters. Der Tastaturweg ist Cmd/Strg+Alt+A bzw. das Kontextmenü des Reiters. Mit VoiceOver, NVDA und Orca nicht von Hand geprüft.
- Zeichenflächen (Canvas) melden Position und Wert als Text (Fußzeile, `aria-live`) und sind mit Pfeiltasten bedienbar.
- Reine Bildschirmleser-Texte: `.sr-only`.
- `forced-colors` (Kontrastmodus des Systems): Karten, Knöpfe und Auswahlgruppen bekommen Rahmen.
- Kontrast nach [6.3](#63-kontrast); reduzierte Bewegung nach [9](#9-bewegung).
- Nicht geprüft: Bedienung mit VoiceOver, NVDA oder Orca als durchgehender Ablauf.

## 16. Sprache und Texte

- Deutsch und Englisch. Alle Texte stehen in `crates/vc-i18n/catalog/{de,en}/ui.ftl` (Fluent), Schlüssel `<bereich>-<ort>-<zweck>`. Keine festen Texte im Code.
- Deutsch duzt („Wähle eine Datei“). Englisch: „you“, einfache Sätze.
- Knöpfe und Menüs im Imperativ, Überschriften in Satzschreibweise.
- Pseudo-Sprache `xx` findet vergessene Texte und zu enge Stellen. Deutsch ist meist länger als Englisch: nichts auf feste Textbreite bauen.
- Anführung „…“ im Deutschen, “…” im Englischen; Auslassung als „…“, nicht drei Punkte.

**Feste Wörter** (vollständig in [docs/glossar-i18n.md](docs/glossar-i18n.md)):

| Richtig | Nie |
|---|---|
| Zeropage | jede deutsche Übersetzung |
| Stack, Stackpointer | Stapel, Stackzeiger |
| Carry, Label, Snapshot, Interrupt, Display List | deutsche Übersetzungen |
| Onion Skin | jede deutsche Übersetzung |
| BASIC | „Basic (ohne Zeilennummern)“ |
| Inline-Assembler | Inplace-Assembler |
| Disassemblierer (PRG → Quellprojekt) | Decompiler |
| Sprite-Editor, Disk, Tracker | … „-Studio“ |
| Zusatzfunktion | „Kil…lerfeature“ |
| Level (in Spielen) | Stufe |
| Build (der Build; „Build starten“, „Build läuft“, „Build fertig“) | Bau, bauen, gebaut als Begriff; „builden“ |
| Tile (das Tile), Tileset, Tilemap, Tile-Editor, Tile-Raster | Kachel, Kachelsatz, Kachelkarte im Sinn von Tile. „Kachel“ bleibt der Baustein der Oberfläche (Startseite, Zeichenübersicht) |
| Map (die Map, die Maps), Map-Editor, Map-Zeilen; Ort Grafik ▸ Maps | Karte, Karten-Editor, Kartenzeilen im Sinn der Tile-/Screen-Map. „Karte“ bleibt der Baustein der Oberfläche (Einstellungs-, Hover-, Tour-, Beispielkarten), die SD-Karte, Speicherkarte und Belegungskarte |
| VC-20 (deutsch), VIC-20 (englisch) | vertauscht |
| Ablage, Seitenleiste, Panel „Maschine“ | Schublade, linke Spalte, rechtes Panel |

## 17. Plattformen

| | macOS | Windows | Linux |
|---|---|---|---|
| Webansicht | WebKit | WebView2 | WebKitGTK |
| Menü | Leiste oben am Bildschirm | im Fenster; Kürzel führt die Oberfläche aus | im Fenster |
| Zusatztaste | ⌘ | Strg | Strg |
| Besonderheit | 84 px für Fensterknöpfe | `forced-colors` | Dialoghöhen messen (X11 und Wayland) |

### Debugger-Fenster (dev#116, Etappe E3c)

**Soll (bestätigt, 2026-12-16; gebaut, E3c).** Die **ganze Debug-Ansicht** zieht als eine Einheit in ein eigenes Fenster (Kennung `fenster-debugger`, höchstens eines).

- **Auslösen:** der Knopf `popout` ganz rechts in ② der Debug-Ansicht (Griff: Art-Marke und Name), `Cmd/Strg+Alt+A` in der Debug-Ansicht, Menü „Fenster“. Im Fenster steht an derselben Stelle `popin` („Ins Hauptfenster“). **Kleinste Größe 900 × 600**, Größe und Lage werden wie bei den anderen Zusatzfenstern gemerkt (nutzbarer Bereich, dev#145). Das Fenster öffnet nach dem Neustart **nicht** von selbst wieder (es gibt dann keine Sitzung).
- **Aufbau:** dieselbe Ansicht mit dem Rahmen aus Abschnitt 4 (Kopfzeile ② mit Status und „Debuggen beenden“, Werkzeugleiste, Liste, Fläche, Seitenspalte, Fußzeile), ohne Projektbaum, ① entfällt. **Alle Breiten- und Höhenregeln der Debug-Ansicht gelten unverändert** (siehe Abschnitt 14, 900 × 600 und Zoom 1,5).
- **Die Sitzung gehört dem Kern, nicht dem Fenster.** Schließen des Fensters beendet sie nie und fragt nichts; die Ansicht kehrt mit ihrem Anzeigezustand (Ansicht, Fokus, Beobachtungen, Rückblick) ins Hauptfenster zurück. Es fragt immer nur **ein** Fenster die Sitzung ab (das Debugger-Fenster, solange es offen ist); das Hauptfenster kennt dann nur den Kurzzustand (`debug:stand`: läuft, Halt, PC, BASIC-Zeile) für Statuszeile und Gelöst-Kasten.
- **Beim Halt holt sich kein Fenster von selbst nach vorn.** F5/F6/F7, Schritte und Menübefehle wirken aus jedem Fenster; **Debuggen** (Bauen, Start) läuft im Hauptfenster und lässt es hinten, solange das Debugger-Fenster die Ansicht hat. Schritte gehen aus allen Fenstern ans Debugger-Fenster, ohne ein Fenster nach vorn zu holen. „Zum Quelltext“ und „Im Code zeigen“ holen das Fenster der Datei nach vorn.
- **Haltepunkte und Ausführungszeile führt der Kern** (Marken aus E3a): ein Haltepunkt im Debugger-Fenster ändert die Marke, der Besitzer der Datei zeigt sie im Editor, und die Sitzung bekommt die Marken des Kerns. Die Ausführungszeile geht an beide Editorfenster (`text:zeile`).
- **Maschine-Panel im Hauptfenster (Soll (bestätigt, 2026-12-18); gebaut):** Solange das Debugger-Fenster die Sitzung abfragt, zeigt der Abschnitt „Debug-Sitzung“ des Panels nur den **Kurzzustand** (`data-mp="fern"`): „Läuft“, „Angehalten bei $0AAE“ (BASIC: „Angehalten in Zeile 120“), „Beendet“ oder „Keine Sitzung“, dazu den Satz „Das volle Panel … steht im Debugger-Fenster“ und **Debugger-Fenster zeigen**. Register, Flags und Bild bleiben im Fenster. Der Hinweis „Während einer Debug-Sitzung zeigt dieses Panel …“ entfällt dann.
- **Schrittwerte gehören zur Sitzung (Soll (bestätigt, 2026-12-18); gebaut):** Die Wirkung selbst gegangener Schritte an den Quelltextzeilen und die Zugriffe der eigenen Schritte hält der Kern (`debug_werte`, Ereignis `debug:werte`), nicht das Fenster. Ein Schritt aus dem Haupt- oder dem Debugger-Fenster verhält sich gleich; beim Wechsel des Abfragers und beim Öffnen des Fensters bleiben die Werte stehen. Mit der Sitzung enden sie.
- **Haltepunkte in unbekannten Dateien (Soll (bestätigt, 2026-12-18); gebaut):** In Dateien, die dem Debugger bekannt sind (Marken der Fenster, Projekt), bleibt ein Haltepunkt wie er ist (der Kern führt die Marke). In einer unbekannten Datei (nicht im Projekt) gilt der Haltepunkt nur für die Sitzung: in der Punktliste trägt er die Zeile „Nur in dieser Sitzung“ (`data-dbg="nur-sitzung"`, mit Tooltip), an der Zeilennummer der Quelltext-Ansicht eine gestrichelte Unterstreichung (`data-sitzung`) und im Tooltip und Namen denselben Hinweis (`dbgui-nur-sitzung*`).
- **Gesperrtes Debuggen** (Zielsystem ohne Debugger, Turbo BASIC XL): derselbe Hinweis mit Grund wie im Hauptfenster (`data-dbg="kein-debug-grund"`).
- **Gelöst-Kasten (11.25)** im Hauptfenster: siehe dort, Variante Debugger.

**Ist (2026-12-16, dev#145):** Größe und Lage eines Zusatzfensters (neu und gemerkt) werden auf den **nutzbaren Bereich** des Monitors begrenzt (`Monitor::work_area`: ohne Systemleiste, Dock und Menüleiste; fehlt die Angabe, gilt der ganze Monitor), die Höhe zusätzlich um 40 Punkte für die Titelleiste; die kleinste Größe der Fensterart hat Vorrang. Das gilt ohne Lageabhängigkeit auch unter Wayland, wo nur die Größe wirkt (`fenster::plan_zusatz`, Test `zusatz_bleibt_im_nutzbaren_bereich_eines_720er_schirms_dev145`).

Systemschrift und Systemelemente sehen je Plattform anders aus; auch deshalb eigene Auswahllisten (11.4). Änderungen an Dialogen und Layout auf Linux Mint mitprüfen.

**Soll (Vorschlag):** Unter Wayland legt das System die Fensterposition fest; gemerkt wird dort nur die Größe verlässlich, und „unter dem Zeiger“ sowie das Herausziehen sind von Hand zu prüfen.

### Daten-Ansichten im Fenster (dev#116, Etappe E4)

**Soll (bestätigt, 2026-12-20); gebaut.** Hex, Speicherkarte und Register-Designer sind Ansichten **ohne Dokument**: der Kern rechnet nur (`hex_*`, `speicher_info`, `regs_*`), der Anzeigezustand liegt in der Oberfläche. Beim Lösen zieht daher nur dieser **Stand** um (`fenster_oeffnen`, `fenster_bereit`, `fenster:zustand`), nichts wandert in den Kern; beim Zurückholen übernimmt das Hauptfenster den Stand des Fensters.

- **Aufbau:** dieselbe Ansicht wie im Hauptfenster, mit ihrer Kopfzeile aus `Rahmen` (Knopf „Ins Hauptfenster“ statt „In eigenem Fenster öffnen“); ohne Inhalt (keine Hex-Datei, kein Build, kein Register für das Ziel) steht eine schmale Kopfzeile mit Titel und „Ins Hauptfenster“. Kleinste Größe 640 × 480, Zoom bis 1,5 ohne abgeschnittene Knöpfe (geprüft).
- **Stand:** Hex: Datei, Seite, Breite, Auswahl, Suche. Speicherkarte: Bankumschaltung, Filter, gewählte Seite. Register: Chip, Register, bestimmte Bits, Reihenfolge, Optionen und Zieldatei. Er gilt nur im selben Projekt; ein Stand aus einem anderen Projekt wird verworfen.
- **Keine Rückfrage:** die Ansichten ändern nie eine Datei; der Registerstand lebt nur in der Sitzung. Schließen des Fensters oder Projektwechsel verlieren nichts Gespeichertes.
- **Quelltexte gehören dem Hauptfenster (oder dem Code-Fenster):** „Aus Quelltext lesen“, „Einfügen“ und „Ersetzen“ des Register-Designers laufen im Fenster über eine Anfrage an das Hauptfenster (Antwort innerhalb 8 s, sonst Meldung); die Zieldatei ist der aktive Reiter des Hauptfensters. Die Leerzustände „Projekt öffnen/neu/Einstellungen“ führen ihre Befehle im Hauptfenster aus.
- **Speicherkarte** folgt jedem Build, der im Hauptfenster läuft, und behält dabei die gewählte Seite; „Quelltext öffnen“ springt im Hauptfenster oder Code-Fenster zur Stelle.
- **Hex:** ein Klick auf eine Binärdatei im Projektbaum öffnet sie im Hex-Fenster, solange es offen ist.
- **Merken:** je Projekt (`fenster.json`): Hex mit Datei; Speicherkarte und Register ohne Datei. Ein Fenster, das du selbst ins Hauptfenster zurückholst, wird fürs Projekt vergessen.
- **Gelöst-Kasten (11.25)** im Hauptfenster: Texte `fenster-geloest-text-hex`, `-speicher`, `-register`.
- **Mockup:** keines; es sind die bestehenden Ansichten in einem anderen Fenster. Abweichung nach Abschnitt 0 hier vermerkt.

## 18. Prüfen

```bash
cd ui && npm run check && npm test
```

```bash
python3 tools/check_i18n.py
```

```bash
python3 tools/check_schreibweise.py
```

- Ablauftests: `ui/tools/e2e-*.mjs` (alle: `ui/tools/e2e-alle.sh`), darunter `e2e-tooltips.mjs`.
- Bilder und Überlaufprüfung in de, en, xx, hell und dunkel: `node ui/tools/shots.mjs <Ausgabe> <Projektkopie>`.
- Handbuchbilder (dunkles Schema): `ui/tools/handbuchbilder.sh`. Nach sichtbaren Änderungen neu aufnehmen und gegen den Text prüfen.
- Bauteilübersicht in der App: `GalleryView.svelte`. Neue Bausteine dort zeigen.
- Prüfungen laufen mit eigener Projektkopie und eigenem Benutzerordner, nie auf echten Dateien.
- **Soll (bestätigt):** `tools/check_design.py` lehnt feste Schriftgrößen, Radien, Farbwerte und `title=` in `ui/src` ab (mit benannter Ausnahmeliste).

## 19. Checkliste für neue Ansichten

- [ ] Rahmen nach [4](#4-rahmen-der-arbeitsansichten): Baum, Kopfzeile, eine Werkzeugleiste, Liste, Fläche, Seitenspalte, Fußzeile
- [ ] Datei-Aktionen nur in der Kopfzeile, Speichern als einziger Hauptknopf
- [ ] Seitenspalte in der Reihenfolge Werkzeug, Dokument, Info
- [ ] höchstens ein Scrollbereich in der Arbeitsfläche
- [ ] nur Bausteine aus [11](#11-bausteine), nur Variablen für Farbe, Schrift, Ecke, Abstand
- [ ] Leerzustand, Fehlerfall, Sperre mit Begründung
- [ ] alle Aktionen per Tastatur; Befehle in `vc-commands`
- [ ] Tooltips und Namen an allen Symbolknöpfen
- [ ] Texte deutsch und englisch, mit `xx` geprüft
- [ ] dunkel, hell, hoher Kontrast angesehen
- [ ] 900 × 600 und Zoom 1,5 angesehen
- [ ] abdockbar? Dann auch im Zusatzfenster (420 × 360, Zoom 1,5) angesehen (**Soll, Vorschlag**)
- [ ] Rückgängig, ungespeichert-Punkt, Nachfrage beim Schließen
- [ ] Ablauftest, Hilfe, Handbuch und Bilder ergänzt
- [ ] bei Änderung der Kopfzeile: Lauf-Gruppe in allen Zuständen und Stufen angesehen (Dunkel, Hell, Hoher Kontrast)
- [ ] Tour-Anker (`data-tour`) und Tour-Schritt angelegt ([11.19](#1119-tour-karte-und-markierung-tourkartesvelte)); `zsh ui/tools/e2e-tour.sh` läuft

## 20. Bekannte Abweichungen und Umstellung

Gezählt am 2026-12-11 in 99 Dateien von `ui/src` (Textsuche im Code, nicht am laufenden Programm); die Zeile der Systemfelder am 2026-12-19 neu.

| Abweichung | Umfang |
|---|---|
| Schriftgrößen | 22 Werte, 302 Stellen |
| Eckenradien | 23 Werte, 222 Stellen |
| `gap` / `padding` | **0** in `ui/src` (Stand 2026-12-20, Etappe E; vorher 191 Stellen in `app.css` und Bausteinen und 107 in 26 Dateien der Ansichten); `tools/check_design.py` prüft überall hart; benannte Ausnahmen: 1 bis 3 px an Marken, Chips, Zählern, Marken-`design-ok` und die Trennlinie der Takteleiste ([8.1](#81-abstände)) |
| umrandete Kästen | 18 Regeln mit Rahmen und Ecke ab 10 px in 11 Dateien (Stand 2026-12-20, Etappe F; vorher 26 in 16): 6 Bausteine, 3 Codeflächen ([11.29](#1129-codeflächen-des-debuggers)), 8 benannte Formen ([11.30](#1130-benannte-kastenformen)), 1 Farbfeld; `.pjc` entfernt; `tools/check_design.py` verbietet neue lokale Kastenregeln |
| System-Auswahlen, -Zahlenfelder, -Ankreuzfelder, -Radios, -Regler | 0 (Stand 2026-12-19, Etappen C und D); `tools/check_design.py` meldet jedes davon als Verstoß |
| `title=` statt Tooltip | 115 |
| Eingabeformen | 1 (`.inp`, Etappe B 2026-12-20; `.pjin` und 9 lokale Neudefinitionen entfernt); `tools/check_design.py` verbietet beides |
| Tabellenformen | 1 (`.tbl`, Etappe G 2026-12-20; `.pjt` und 5 lokale Tabellen entfernt, `DataTable` benutzt dieselbe Klasse); 4 `design-ok`-Ausnahmen (Markdown, Hilfe-Artikel, Feldraster, Wortumbruch der Diskliste); `tools/check_design.py` verbietet neue |
| Datei-Aktionen | je Ansicht an anderer Stelle |
| Debugger | **kein offener Rest** außer der bestätigten Ausnahme des Projektbaums (nächste Zeile); Etappe H 2026-12-20: Flächenrahmen und Takte-Segmente (Namenskollision mit `.fl` und `.seg`), geschachtelte Rahmen in Chips, Rückblick und Takten, Beschriftungen, Zeilenhöhe der Chip-Register, Fokus, Tooltip des Dateinamens |
| Projektbaum | im Debug-Bereich ein eingeklappter Streifen: **bestätigte Ausnahme** ([4](#4-rahmen-der-arbeitsansichten), 2026-12-19), kein Umstellungsposten |
| Schrift auf dem Hauptknopf im Dunklen | 3,2 : 1 |
| Lauf-Knöpfe der Kopfzeile | 32 px statt 28: benannte Ausnahme ([8.3](#83-höhen), [11.28](#1128-lauf-gruppe-laufgruppesvelte)), entschieden 2026-12-16, nur Kopfzeile des Hauptfensters |

**Reihenfolge der Umstellung** (in Version **0.5.0, vor den neuen Funktionen**; Aufwand ungeprüft geschätzt).
Stand (2026-12-11): Variablen, Bausteine, Rahmen und alle Ansichten sind gebaut; `tools/check_design.py` läuft in der CI und meldet 0 Verstöße (Schriftgrößen, Radien ab 4 px, Farbwerte und `title=` in `ui/src`, ohne Ausnahme für Dateien). Farbrollen für Abdunklung, Schatten und die Schwarz/Weiß-Flächen stehen in `app.css` (`--scrim`, `--schatten-*`, `--schwarz`, `--weiss*`, `--bildgrund`); bewusste Datenfarben (Tracker-Tasten, Speicherplan, DiskMap, PixelCanvas, Wortmarke, Platzhalterfarben) tragen den Vermerk `design-ok: <Grund>`. Der Debugger ist im Rahmen umgestellt (Kopfzeile, Leiste, Ablage); sein Projektbaum-Streifen ist eine bestätigte Ausnahme. `gap`/`padding` stehen überall auf der Skala (Etappe E); die Tabellenform ist vereinheitlicht (Etappe G); die Kastenformen sind vereinheitlicht (Etappe F); die Eingabeform ist vereinheitlicht (Etappe B). Auswahlen, Zahlenfelder (Etappe C), Ankreuzfelder, Radios und Regler (Etappe D) sind umgestellt. Der Debugger ist mit Etappe H (2026-12-20) auf Linie: Eingaben, Kästen, Tabellenzeilen, Beschriftungen und Fokus folgen den Bausteinen; für ihn ist nichts offen außer der bestätigten Ausnahme des Projektbaums.

1. Variablen (`--fs-*`, `--r-sm`, Abstände) und fehlende Bausteine (Kasten, Auswahlliste, Zahlenfeld).
2. Werte ersetzen, Prüfskript einschalten. Zusammen mit 1 etwa 5 Personentage.
3. Rahmen als gemeinsame Komponente; Ansichten einzeln, zuerst Sprites, Disk, Debug. Etwa 10 Personentage.
4. Handbuchbilder neu. Etwa 1 Personentag.

### Offene Entscheidungen

Zurzeit keine. Gezeichnet, aber nicht einzeln entschieden: die als **Soll (Vorschlag)** gekennzeichneten Punkte.

## 21. Wo steht was

| Thema | Ort |
|---|---|
| Variablen, gemeinsame Klassen | `ui/src/app.css` |
| Bausteine | `ui/src/lib/components/` |
| Ansichten | `ui/src/views/` |
| Navigation, Layoutregeln, Tasten | `ui/src/lib/nav.ts`, `layout.ts`, `keys.ts` |
| Befehle, Menü | `crates/vc-commands`, `crates/vc-shell/src/menu.rs` |
| Register-Designer | `ui/src/views/RegisterView.svelte`, `ui/src/lib/register.svelte.ts`, `registerwerte.ts`, `components/Farbtafel.svelte`; Kern `crates/vc-shell/src/register.rs` |
| Texte | `crates/vc-i18n/catalog/` |
| Aufbau der Technik | `docs/ui-aufbau.md`, `docs/architektur.md` |
| Entwürfe und Bilder | `assets/docs/` (nur lokal) |

Register-Designer (Ist, 2026-12-12): Daten ▸ Register im Rahmen; Werkzeugleiste Chip und Ausgabeart (Assembler/BASIC); Kopfzeile Zurücksetzen, Kopieren, **In den Editor einfügen** (Hauptknopf), „⋯“ Alle zurücksetzen. Geändert ist ein Bit, wenn der Nutzer es bestimmt hat (Rahmen und Punkt im Kästchen, Punkt und Text „geändert“ in Liste und Fläche, nie nur Farbe). Befehle: Ansicht ▸ Register.
Register-Designer, Ausgabeeinstellungen (Ist, 2026-12-14, Entscheidung des Inhabers): Ausgabeart, Variante, Zahlenschreibweise, Kommentare, Registernamen, „Andere Bits erhalten“, Atari-Schatten und „VIC-IV freischalten“ werden so gemerkt, wie sie zuletzt gewählt wurden, über Programmstarts hinweg im Benutzerbereich (nicht im Projekt), ohne eigene Einstellungsseite. „Gesperrte Register erzeugen“ und die Registerwerte werden nicht dauerhaft gemerkt; was die Übernahme aus dem Quelltext umstellt, ändert die Vorliebe nicht.
Register-Designer, Ergänzungen (Ist, 2026-12-13): **Farbtafel** (`ui/src/lib/components/Farbtafel.svelte`) für Register mit Farbton und Helligkeit: Atari Farbtöne als Zeilen, TED Farbtöne als Spalten; die Zellen teilen die Breite (höchstens 560 px), laufen nie über, ein Tabstopp, Pfeiltasten; die Auswahl trägt Rahmen und innere Linie, nicht nur Farbe. Die Wahl bestimmt das ganze Byte. Rückweg: Kontextmenü im Editor und Befehlspalette („Register aus dem Quelltext im Designer bearbeiten“); Ersetzen nur an einer eindeutigen Stelle, ein Rückgängig-Schritt.

Änderungen an Regeln: erst hier eintragen (mit Kennzeichen), dann bauen. Ein **Soll (Vorschlag)** wird erst durch eine Entscheidung des Inhabers zu **Soll (bestätigt)**.
