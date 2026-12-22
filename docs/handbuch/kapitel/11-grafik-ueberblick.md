---
id: grafik-ueberblick
titel: Grafik und Klang im Überblick
reihenfolge: 11
stufe: Einsteiger
zeit: 15 Minuten
siehe_auch: [zeichensatz, sprites, bildschirm-kacheln, paletten, tracker]
referenz: [graphics, export]
teil: Teil IV: Grafik und Klang
---

# Grafik und Klang im Überblick

**Ziel:** Du weißt, welche Zeichen-Werkzeuge („Editoren“) VintageCoder hat, wie du eine Grafikdatei öffnest und anlegst und wie ihr Inhalt vom Editor in dein Programm kommt. Mit diesem Kapitel verstehst du den Weg, den alle folgenden Kapitel (13 bis 18) jeweils im Detail gehen.

## Das brauchst du

- ein geöffnetes Projekt (siehe [Dein erstes Projekt](kapitel:erstes-projekt)),
- für das letzte Beispiel den Emulator des Zielsystems.

## Überblick

### Was sind Assets?

Alles, was nicht Programmtext ist, nennen wir **Assets** (englisch für „Bestände“): ein Sprite, ein Zeichensatz, ein Bildschirm, eine Palette, ein Song. Jedes Asset liegt als **kleine Textdatei** in deinem Projekt, zum Beispiel `graphics/hero.vcsprite`. Der Inhalt sind Hex-Zeilen, die Pixel beschreiben. Das hat zwei Vorteile: Du kannst die Dateien mit Versionsverwaltung wie Git sinnvoll vergleichen, und der Editor und der Build lesen dieselbe Quelle.

| Endung | Art | Editor | Kapitel |
|---|---|---|---|
| `.vcchar` | Zeichensatz | Zeichensatz-Editor | [Zeichensatz-Editor](kapitel:zeichensatz) |
| `.vcsprite` | Sprites (C64, MEGA65) | Sprite-Editor | [Sprite- und PMG-Editor](kapitel:sprites) |
| `.vcpmg` | Player/Missiles (Atari) | PMG-Editor | [Sprite- und PMG-Editor](kapitel:sprites) |
| `.vcscreen` | Textbildschirm oder Screen-Bank | Bildschirm-Editor | [Bildschirm- und Tile-Editor](kapitel:bildschirm-kacheln) |
| `.vctiles` | Tileset | Tile-Editor | [Bildschirm- und Tile-Editor](kapitel:bildschirm-kacheln) |
| `.vcpal` | Palette (MEGA65) | Paletten-Editor | [Paletten](kapitel:paletten) |
| `.vcsong` | Song (SID, POKEY und andere) | Tracker (Hauptbereich **Musik**) | [Der Tracker](kapitel:tracker) |
| `.vcplay` | PLAY-Song (MEGA65) | PLAY-Tracker (Hauptbereich **Musik**) | [PLAY-Tracker (MEGA65)](kapitel:play-tracker) |

> **Info:** Jedes Asset gehört zu einem **Profil**. Das Profil legt fest, wie das Asset aufgebaut ist, etwa `c64.sprite.multicolor` (C64-Sprite, mehrfarbig, 12×21 Punkte) oder `atari.char.antic2` (Atari-Zeichensatz mit 128 Zeichen). Das Profil wählst du beim Anlegen.

Gebaut sind der Sprite-Editor (mit PMG), der Zeichensatz-Editor, der Paletten-Editor, der Tile-Editor, der Bildschirm-Editor, der Map-Editor und der Tracker (mit dem PLAY-Tracker).

Brauchst du einen Editor in einem Projekt nicht, schaltest du ihn im Bereich **Projekt** auf der Seite **Einstellungen** in der Karte **Editoren** ab. Er verschwindet dann aus der Navigation, und seine Dateien öffnen sich als Text im Code-Editor (siehe [Projekte und Dateien](kapitel:projekte)). Fehlt dir hier ein Editor, sieh zuerst dort nach.

## Schritt für Schritt: ein Asset anlegen und öffnen

1. Wähle in der Kopfzeile den Hauptbereich **Grafik**. Im Menü des Knopfs stehen **Sprites**, **Zeichensatz**, **Tiles**, **Bildschirm**, **Maps** und **Palette**. Songs bearbeitest du im Hauptbereich **Musik**.
2. Ist noch keine Datei offen, zeigt der Editor die passenden Dateien des Projekts als Knöpfe; ein Klick öffnet die Datei. Mit **Öffnen …** wählst du eine andere Datei aus dem Projekt. Ein **Doppelklick** auf die Datei im Projektbaum öffnet sie genauso im passenden Editor.
3. Eine neue Datei legst du im Editor selbst an: im Sprite-Editor mit **Neue Sprite-Datei …**, im Zeichensatz-Editor mit **Neuer Zeichensatz …**. Im Dialog wählst du unter **Art und System** das **Profil** (die passende Variante), gibst den **Namen** ein (Buchstaben, Ziffern, `_` und `-`), prüfst den **Ordner im Projekt** (Vorgabe `graphics`) und klickst auf **Anlegen**. Die Datei öffnet sich gleich. Der Dialog **Neue Datei** (Seitenleiste oder **Datei ▸ Neue Datei …**) legt dagegen nur Quelltexte und Notizen an. Für Tilesets, Bildschirme, Paletten und Songs gibt es keinen eigenen Anlegen-Dialog; du öffnest sie aus dem Projekt, sie liegen zum Beispiel schon in den Beispielprojekten.

![Der Bereich „Grafik“ mit der Seite „Sprites“ und der Datei bit.vcsprite: links die vier Bilder (Frames) und die Liste der Animationen (noch leer), in der Mitte das 12x21 Pixel große Multicolor-Sprite einer Roboterfigur in Blau und Weiß, rechts die Karten „ZEICHENFARBE“, „SPRITE“ (Mehrfarbig an) und „VORSCHAU UND SPEICHER“. Unter der Zeichenfläche steht der Hinweis „Keine Animation“.](bild:sprite-c64 "Der Sprite-Editor mit einem Multicolor-Sprite.")

## Der gemeinsame Aufbau der Editoren

Sprite-, Zeichensatz-, Paletten-, Tile- und Bildschirm-Editor sehen sich bewusst ähnlich. Wenn du einen kennst, findest du dich in den anderen zurecht. Sie liegen im Hauptbereich **Grafik** und zeigen immer eine Datei. Ist sie geändert, steht in der Fußzeile „● ungespeichert“.

1. **Links** die Liste: im Sprite-Editor die Sprite-Dateien und die Bilder (Frames), im Zeichensatz-Editor die Zeichenübersicht, im Paletten-Editor das Farbraster, im Tile-Editor das Tileset, im Bildschirm-Editor die Zeichentafel.
2. **In der Mitte** die Zeichenfläche mit der **Werkzeugleiste** darüber: Zeichenwerkzeuge, Rückgängig und Wiederholen, Spiegeln, **Raster**, Zoom und, im Sprite-Editor, **Onion Skin**. Rechts in der Leiste stehen die Dateiknöpfe **Exportieren …** und **Speichern** (im Sprite- und im Zeichensatz-Editor auch **PNG laden …**). Der Tile- und der Bildschirm-Editor ordnen ihre Werkzeuge in eigener Weise an; siehe [Bildschirm- und Tile-Editor](kapitel:bildschirm-kacheln).
3. **Rechts** die Karten mit den Pixelwerten, Farben und Eigenschaften.
4. **Fußzeile:** Name, Maße, Zellposition und Meldungen.

Im Sprite- und im Zeichensatz-Editor passt die Zeichenfläche ihren Zoom automatisch an den freien Platz an. Willst du selbst bestimmen, nutze in der Werkzeugleiste **−** und **+** oder **Cmd/Strg + Mausrad**. Die Tasten **+** und **−** wirken ebenso, **0** passt die Fläche wieder ein (Knopf **Einpassen**).

Sinnvolle Grundregeln für die Editoren:

- **Cmd/Strg+S** speichert, **Cmd/Strg+Z** macht rückgängig, **Cmd/Strg+Umschalt+Z** wiederholt.
- Mit der **rechten Maustaste** radierst du auf der Zeichenfläche (Sprite-, Zeichensatz-Editor).
- Die Farben richten sich nach dem Zielsystem. Beim Atari wählst du rechts außerdem die **Ansicht** (Projekt, PAL oder NTSC).
- Die Einzeltasten der Werkzeuge (im Sprite- und Zeichensatz-Editor D, E, I, F, L, R, S, X, Y und die Ziffern für den Pixelwert; im Bildschirm-Editor D, T, F, R, I, E) gelten, wenn die Zeichenfläche den Fokus hat. Die Tabellen stehen in den Kapiteln zum [Sprite-Editor](kapitel:sprites) und zum [Zeichensatz-Editor](kapitel:zeichensatz) und in [Tastenkürzel, FAQ, Fehlersuche](kapitel:kuerzel-faq).

## Vom Editor ins Programm: der Export

Dein Programm kann die Textdatei nicht lesen, es braucht **Bytes**. Der **Export** wandelt ein Asset um, zum Beispiel in eine Assembler-Datei mit einem Label und `.byte`-Zeilen. Zum Einbinden brauchst du den Export nicht: Der Assembler wandelt die Datei beim `.include` selbst um.

Es gibt zwei Wege:

- **Automatisch:** Du bindest die Datei des Assets im Quelltext ein, zum Beispiel `.include "graphics/bit.vcsprite"`. Beim **Build** (F7) wandelt VintageCoder sie selbst um; ein Zwischenspeicher (`build/.media-cache/`) hält das Ergebnis aktuell.
- **Von Hand:** Der Knopf **Exportieren …** in der Werkzeugleiste des Editors (oder **Cmd/Strg+Umschalt+E**, auch im Menü **Datei**) öffnet den Export-Dialog.

### Der Export-Dialog

Das **Format** wählst du oben:

| Format | Datei | Wofür |
|---|---|---|
| Assembler | `<name>.asm` | Daten als `.byte`-Zeilen mit Labels und Konstanten; der Normalfall |
| Konstanten | `<name>.inc` | nur die Größen (`<name>_len`) und optional die Adresse |
| Binär | `<name>.bin` | Rohdaten, zum Beispiel zum Nachladen |
| PRG | `<name>.prg` | Rohdaten mit Ladeadresse (die gibst du im Feld **Ladeadresse** an) |
| BASIC DATA | `<name>.data.bas` | `DATA`-Zeilen für BASIC-Programme, je nach System und Medium auf Wunsch mit **Loader mitliefern**, sonst mit **Einleseroutine mitliefern** |

Im Feld **Name** steht das Label, das als Vorsilbe aller Namen im Export dient. Die **Vorschau** zeigt den aktuellen Stand, auch ungespeicherte Änderungen, ohne etwas im Projekt anzulegen (Reiter **Text** und **Hex**). Darunter steht, wie viele Dateien und Bytes entstehen, und bei **Ziel im Quelltext** wählst du den geöffneten Quelltext, in den eingefügt werden soll. Unten stehen die Aktionen:

- **Im Emulator testen:** speichert, exportiert, startet den Build deines Projekts und das Programm wie F5.
- **In Projekt speichern:** schreibt die Dateien nach `build/export/`.
- **Als Include einfügen** (nur bei Assembler und BASIC DATA): speichert, exportiert und setzt eine `.include`-Zeile in den gewählten Quelltext.
- **In Quelltext kopieren** (nur bei Assembler und BASIC DATA): schreibt den erzeugten Text selbst an die Cursorzeile des gewählten Quelltexts, ohne Include.

![Der Dialog „Exportieren“ über dem Sprite-Editor für graphics/bit.vcsprite. Oben die Formate Assembler, Konstanten, Binär, PRG und BASIC DATA (Assembler gewählt), darunter das Feld Name mit „bit“ und der erzeugte Assembler-Text. Unten stehen die bereiten Dateien, die Auswahl „Ziel im Quelltext“ mit figur.asm und die Knöpfe „Abbrechen“, „Im Emulator testen“, „In Projekt speichern“, „Als Include einfügen“ und „In Quelltext kopieren“.](bild:grafik-exportieren "Der Export-Dialog mit Format, Name, erzeugtem Text und Zielwahl.")

> **Tipp:** Brauchst du nur die Daten im Programm, lass den automatischen Export arbeiten. Der Dialog lohnt sich, wenn du ein anderes Format brauchst oder die Bytes einmal ansehen möchtest.

## Beispiel zum Nachmachen: ein Sprite auf den Bildschirm

Das Projekt `examples/c64/figur` zeigt eine Figur aus zwei Sprites, die in `graphics/bit.vcsprite` liegen. Eingebaut wird die Datei am Ende von `figur.asm`:

```asm
; Sprite-Daten auf einer 64-Byte-Grenze. .include mit einer .vcsprite-Datei legt das Label "bit" an.
.org $0c00
.include "graphics/bit.vcsprite"
```

1. Öffne das Projekt `examples/c64/figur` (auf der Startseite bei den Beispielen).
2. Drücke **F7** (Build starten). Dabei wandelt VintageCoder `graphics/bit.vcsprite` beim `.include` automatisch um.
3. Drücke **F5** (Startprogramm starten). Im Emulator steht die kleine Figur; du steuerst sie mit dem Joystick oder den Tasten Z, X, Q und A.

Die letzten beiden Zeilen sind der ganze „Einbau“: `.org $0c00` legt die Adresse fest, `.include` holt die exportierten Bytes dorthin. Wie das Sprite entsteht, lernst du in [Sprite- und PMG-Editor](kapitel:sprites).

## Fehlerfälle

- **„Label nicht gefunden“ beim Build:** Der Name nach dem Export (`bit`, `font`, …) richtet sich nach dem Namen im Asset, nicht nach dem Dateinamen. Im Export-Dialog siehst du den Namen im Feld **Name**.
- **Änderungen erscheinen nicht im Programm:** Dann wurde nach deiner Änderung nicht neu exportiert. Starte den Build mit F7 oder nutze **Exportieren …**. Speichere vorher mit Cmd/Strg+S.
- **Ein Editor zeigt „Keine … geöffnet“:** Er braucht ein geöffnetes Projekt und eine Datei des passenden Typs. Wähle eine Datei aus der Liste oder öffne sie mit einem Doppelklick im Projektbaum.

## Wie geht es weiter?

Als Nächstes lernst du den einfachsten Editor kennen: den [Zeichensatz-Editor](kapitel:zeichensatz). Ausführliche Nachschlagetexte: [Editoren im Überblick](hilfe:graphics) und [Export](hilfe:export).
