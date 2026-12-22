---
id: disketten
titel: Disketten
reihenfolge: 18
stufe: Fortgeschritten
zeit: 45 Minuten
siehe_auch: [projekte, bauen-starten, hardware, weitergeben, systeme]
referenz: [disks, build, cli]
teil: Teil V: Disketten, Systeme, Hardware
---

# Disketten

**Ziel:** Du lässt dein Projekt beim Build eine oder mehrere Disketten schreiben, startest dein Programm von dort und weißt, wie du Disk-Images im Disk-Editor ansiehst, prüfst und änderst.

Dieses Kapitel gehört zur Stufe „Fortgeschritten“: Du solltest ein Projekt anlegen, den Build starten und das Programm ausführen können (siehe [Projekte und Dateien](kapitel:projekte) und [Build und Starten](kapitel:bauen-starten)).

## Das brauchst du

- VintageCoder mit eingerichtetem VICE für den C64 (alle Übungen laufen im Emulator, kein echtes Laufwerk nötig),
- die mitgelieferten Beispiele; die erste Übung arbeitet mit dem Spiel **Prallball** für den C64 (`examples/c64/prallball`),
- für die Atari-Abschnitte: atari800, nur wenn du dort selbst starten willst.

## Überblick

Ein **Disk-Image** (kurz: Abbild) ist eine Datei, die den Inhalt einer Diskette Sektor für Sektor enthält. Emulatoren legen sie wie eine echte Diskette in ein Laufwerk ein.

In VintageCoder begegnen dir Disketten an zwei Stellen. Sie tun Verschiedenes:

| Stelle | Wo | Wozu |
|---|---|---|
| **Disketten des Projekts** | Hauptbereich **Projekt**, Seite **Ausgabe**, Karte **Disketten** | festlegen, welche Abbilder beim Build entstehen und was darauf steht |
| **Disk-Editor** | Hauptbereich **Daten**, Menü **Disk** | ein beliebiges Abbild öffnen, ansehen, prüfen, ändern und Dateien daraus holen |

> **Achtung:** Die Abbilder des Projekts sind **Build-Ergebnisse**. Jeder Build (**F7** und auch **F5**) schreibt sie neu aus der Liste in der Projektdatei. Was du mit dem Disk-Editor in ein solches Abbild legst oder was dein Programm beim Laufen darauf speichert, ist nach dem nächsten Build weg. Willst du es behalten, kopiere die Abbilddatei vorher an eine andere Stelle oder speichere sie im Disk-Editor mit **Speichern unter …**.

### Wichtige Begriffe

- **Spur und Sektor:** Ringe und Abschnitte der Diskette. Ein Sektor ist die kleinste Einheit; bei Commodore heißt er auch **Block**.
- **Verzeichnis:** die Liste der Dateien auf der Diskette.
- **BAM / VTOC:** die Belegungstabelle (BAM bei Commodore, VTOC beim Atari). Sie sagt, welche Sektoren frei sind.
- **Dateikette:** Eine Datei ist eine Folge von Sektoren, die jeweils auf den nächsten zeigen.
- **PRG, SEQ, USR:** Dateitypen bei Commodore. PRG ist ein Programm (die ersten zwei Byte sind die Ladeadresse), SEQ eine Folge von Daten, USR ein freier Typ.
- **Startdiskette:** die erste Diskette eines Projekts. Von ihr startet dein Programm.

### Welches Format für welches System?

| Format | Typisch für | Aufbau |
|---|---|---|
| D64 | C64, C128, Plus/4, C16, VC-20 (Laufwerk 1541) | 35 Spuren, 683 Sektoren |
| D71 | C64, C128 (Laufwerk 1571) | 70 Spuren auf 2 Seiten, 1366 Sektoren |
| D81 | C64, C128, MEGA65 (Laufwerk 1581) | 80 Spuren zu 40 Sektoren, 3200 Sektoren |
| ATR | Atari 8 Bit, DOS 2.0S | 720 Sektoren zu 128 Byte |
| ATR | Atari 8 Bit, DOS 2.5 (erweiterte Dichte) | 1040 Sektoren zu 128 Byte |
| ATR | Atari 8 Bit, MyDOS | 720 bis 65535 Sektoren, auch mit 256 Byte, mit Unterordnern |

Die mitgelieferten Beispiele mit Diskette (Prallball für C64, C128, Plus/4 und VC-20, beim C128 auch die VDC-Fassung) verwenden alle D64.

Die Namensregeln unterscheiden sich:

| | Commodore | Atari |
|---|---|---|
| Dateiname | bis 16 Zeichen, ohne `" * ? , :` | 8 Zeichen plus 3 Zeichen Endung; erlaubt sind A bis Z, Ziffern und `_`, am Anfang ein Buchstabe |
| Dateitypen | PRG, SEQ, USR | keine |

## Schritt für Schritt: Die Diskette eines Beispiels ansehen

Prallball speichert seine Bestenliste auf Diskette und eignet sich deshalb gut zum Kennenlernen.

> **Beispiel:** Im Build von `prallball` (C64) entsteht das Disk-Image jedes Mal neu.

### Das Beispiel kopieren und den Build starten

1. Wähle auf der Startseite unter den Beispielen das Beispiel Prallball für den C64 (**Alle Beispiele …** zeigt die ganze Liste) und dort **Kopieren …**. Gib als **Namen der Kopie** `prallball-disk` ein, setze das Häkchen **Danach die Kopie öffnen** und klicke auf **Kopieren**.
2. Drücke **F7**. *Erwartet:* Der Reiter **Ausgabe** meldet das Programm und danach eine Zeile „Diskette build/prallball-disk.d64 (174848 Bytes): …“. Die vielen Warnungen `W203` („Sprung zu weit …“) sind bei diesem Beispiel normal.
3. Öffne im Hauptbereich **Projekt** die Seite **Ausgabe** (**Cmd/Strg+Alt+0**, dann **Ausgabe**). *Erwartet:* Die Karte **Erzeugte Dateien** nennt Programm, Listing, Symbole und Disk-Image; **Im Ordner zeigen** öffnet den Ordner. Darunter zeigt die Karte **Disketten** einen Reiter mit der Marke **Startdiskette**.

### Das Abbild im Disk-Editor öffnen

1. Klicke im Projektbaum auf `build/prallball-disk.d64`. *Erwartet:* Der Disk-Editor öffnet sich.
2. Sieh dir die Mitte an. *Erwartet:* Im **Verzeichnis** steht eine Datei `PRALLBALL` vom Typ PRG mit 103 Blöcken. Links unter **Belegung** sind noch 561 Blöcke frei.
3. Klicke auf die Zeile der Datei und schalte **Kette zeigen** ein. *Erwartet:* Die **Belegungskarte** färbt alle Sektoren der Datei.
4. Klicke in der Karte rechts mehrmals auf **Folgen ▶**. *Erwartet:* Du wanderst Sektor für Sektor durch die Datei; am Ende steht „Kettenende“. **Zurück** geht den Weg zurück.
5. Klicke links auf **Prüfen**. *Erwartet:* Der **Prüfbericht** sagt „Keine Probleme gefunden.“

### Von der Diskette spielen

1. Drücke **F5**. *Erwartet:* VICE startet Prallball von der Diskette. Gespielt wird mit dem Joystick in Port 2 oder mit den Tasten Z, X, Leertaste und RUN/STOP.
2. Speichert das Spiel seine Bestenliste, schreibt es die Datei `PRALL.HS` auf die Startdiskette. Beende danach den Emulator und öffne das Abbild erneut im Disk-Editor. *Erwartet:* `PRALL.HS` steht im Verzeichnis.
3. Drücke **F7** und öffne das Abbild noch einmal. *Erwartet:* `PRALL.HS` ist verschwunden, denn der Build hat das Abbild neu geschrieben.

> **Tipp:** Willst du eine Bestenliste oder einen Spielstand zum Testen immer dabeihaben, hole die Datei aus einem gespeicherten Abbild ins Projekt (siehe „Dateien ins Projekt übernehmen“) und setze sie als **Projektdatei** auf die Diskette.

## Der Disk-Editor

Der Disk-Editor läuft auch ohne Projekt. Nur zum Übernehmen von Dateien in ein Projekt muss eines geöffnet sein. Es ist immer nur ein Abbild geöffnet.

### Ein Abbild öffnen oder anlegen

Ohne offenes Abbild zeigt der Editor „Keine Diskette geöffnet“ mit den Knöpfen **Diskette öffnen …** und **Neue Diskette …**; bei geöffnetem Projekt zusätzlich die Liste „Disketten dieses Projekts“ (ein noch fehlendes Abbild trägt den Vermerk „noch kein Build (F7)“).

Weitere Wege zum Öffnen:

- Klick auf das Abbild im Projektbaum,
- das Abbild aus Finder oder Explorer auf das Fenster ziehen,
- die Befehlspalette (**Cmd/Strg+K**) mit dem Befehl **Diskette öffnen …**.

So legst du ein leeres Abbild an:

1. Klicke auf **Neue Diskette …**.
2. Wähle das **Format**. Bei D64, D71 und D81 gibst du den **Namen der Diskette** (bis 16 Zeichen) und die **Kennung (2 Zeichen)** ein. Bei ATR wählst du unter **DOS** zwischen **DOS 2.0S** (Vorgabe), **DOS 2.5 (erweiterte Dichte)** und **MyDOS**; bei MyDOS zusätzlich die **Sektoren (720 bis 65535)**.
3. Klicke auf **Anlegen** und speichere das Abbild mit **Speichern**. *Erwartet:* Das Verzeichnis ist leer, die Belegungskarte zeigt nur die Verwaltungssektoren als belegt.

![Der Dialog „Neue Diskette“ über dem Disk-Editor: Format D64, D71, D81 oder ATR, Name der Diskette und Kennung, unten „Abbrechen“ und „Anlegen“.](bild:disk-neu "Neue Diskette: im Disk-Editor „Neue Diskette …“ wählen, Format, Name und Kennung angeben.")

### Der Aufbau

![Der Bereich „Daten“ mit der Seite „Disk“ und dem Diskettenabbild beispiel.d64. Links die Liste „DISKETTEN DES PROJEKTS“, in der Mitte das Verzeichnis mit den drei Dateien HUGO, GUMBO und MUSIK und die Belegungskarte, rechts die Karten „ÜBERNAHME“, „DISKETTE“, „BELEGUNG“ und „SEKTOR 18/0“ als Hexdump.](bild:disk-studio "Der Disk-Editor mit Verzeichnis, Belegungskarte und Sektoranzeige.")

| Bereich | Inhalt |
|---|---|
| links: **Diskette** | Format, **Belegung** („… Blöcke belegt · … frei“) und die **Aktionen**; darunter bei Bedarf **Prüfbericht** und **Übernahme** |
| Mitte oben: **Verzeichnis** | Spalten Name, Typ, Blöcke, Größe, Start; ein Schloss bedeutet „Datei geschützt“, **Autostart** markiert die Startdatei |
| Mitte unten: **Belegungskarte** | eine Zeile je Spur, ein Kästchen je Sektor; Farben für Gewählte Datei, Belegt, Verzeichnis und Kopf/BAM; fehlerhafte Sektoren sind rot |
| rechts: Sektor | die Bytes des gewählten Sektors in Hex und als Zeichen; Zeigerbytes sind hervorgehoben |

Die Knöpfe der Karte **Diskette**:

| Knopf | Wirkung |
|---|---|
| **Im Emulator einlegen** | startet den Emulator mit diesem Abbild (Commodore: Laufwerk 8; Atari: D1:, von dort wird gebootet). Erst nach dem Speichern möglich |
| **Dateien ablegen …** | legt Dateien deines Rechners auf die Diskette (beim Atari ins Hauptverzeichnis) |
| **Prüfen** | prüft Belegungstabelle, Verzeichnis und Dateiketten |
| **Ins Projekt übernehmen** | kopiert die vorgemerkten Dateien ins Projekt |
| **Speichern** (**Cmd/Strg+S**) | schreibt das Abbild |
| **Speichern unter …** | schreibt eine Kopie unter neuem Namen |
| **Diskette öffnen …**, **Neue Diskette …** | anderes Abbild |
| **Diskette schließen** | schließt das Abbild; bei ungespeicherten Änderungen kommt die Rückfrage |

**Eine Diskette prüfen:** Nach **Prüfen** steht im Feld **Prüfbericht** „Keine Probleme gefunden.“ oder je Befund eine Zeile.

![Der Disk-Editor nach dem Prüfen: In der rechten Spalte unter „BELEGUNG“ meldet der „PRÜFBERICHT“ „Keine Probleme gefunden.“](bild:disk-validieren "Prüfen untersucht BAM, Verzeichnis und Dateiketten und meldet die Befunde.")

### Dateien hinzufügen, ordnen, löschen

1. **Hinzufügen:** Klicke auf **Dateien ablegen …** oder ziehe eine Datei aus dem Projektbaum oder dem Dateimanager auf den Disk-Editor. Steht der Disk-Editor in einem eigenen Fenster, ziehst du eine Datei aus dem Projektbaum im Hauptfenster auf den Hinweis „Disk-Editor ist in einem eigenen Fenster“; sie kommt auf die dort offene Diskette. *Erwartet:* Die Datei steht im Verzeichnis, oben erscheint „Image ungespeichert“.
2. **Ordnen:** Ziehe eine Zeile an die gewünschte Stelle, benutze **Nach oben** und **Nach unten** oder **Alt+Pfeil hoch/runter**.
3. **Löschen:** Wähle die Zeile und drücke **Datei löschen** (Taste **Entf**). Geschützte Dateien, Partitionen und MyDOS-Ordner mit Inhalt bleiben stehen.
4. **Zurücknehmen:** **Rückgängig** und **Wiederholen**.
5. **Speichern:** Erst jetzt ändert sich die Abbilddatei.

Beim Wechsel zu einem anderen Abbild mit offenen Änderungen fragt der Dialog „Ungespeicherte Diskette“: **Speichern**, **Verwerfen** oder **Abbrechen**.

Beim Ordnen wandern nur die Verzeichniseinträge, die Dateien selbst bleiben unverändert. Beim Atari geht das innerhalb eines Verzeichnisses (DOS 2.0S, DOS 2.5, MyDOS; ein MyDOS-Ordner wandert samt Inhalt). Bei einem schreibgeschützten Abbild ist das Ordnen gesperrt.

### Dateien ins Projekt übernehmen

1. Setze in der Spalte **Vormerken** das Häkchen bei den gewünschten Dateien. **Alle**, **Keine**, **Programme** und **BASIC** wählen mehrere auf einmal. *Erwartet:* Links erscheint das Feld **Übernahme**.
2. Trage den **Zielordner im Projekt** ein. Er muss innerhalb des Projekts liegen.
3. Wähle die Optionen:

| Option | Wirkung |
|---|---|
| **BASIC als Quelltext** | ein tokenisiertes BASIC-Programm wird als lesbarer, nummerierter Text geschrieben |
| **Originaldatei behalten** | zusätzlich die unveränderte Datei |
| **Auch als Assembler** | Maschinenprogramme als Quelltext. Das ist rein mechanisch: Daten erscheinen als Befehle und müssen von Hand geprüft werden |

4. Klicke auf **Ins Projekt übernehmen**.

![Der Disk-Editor nach dem Klick auf „Ins Projekt übernehmen“: die Liste Übernahme zeigt, welche Dateien ins Projekt geschrieben wurden.](bild:disk-editor-uebernahme "Die Liste Übernahme nach dem Übernehmen ins Projekt.")

## Die Disketten eines Projekts

Du richtest sie im Hauptbereich **Projekt** auf der Seite **Ausgabe** in der Karte **Disketten** ein. Änderungen werden sofort in der Projektdatei gespeichert. Beim Anlegen eines Projekts kannst du die erste Diskette auch gleich unter **Weitere Einstellungen ▸ Diskette** wählen.

Hat das Projekt noch keine Diskette, steht dort „Es wird kein Diskettenabbild erzeugt.“ mit je einem Knopf zum Erzeugen eines D64-, D71-, D81- oder ATR-Abbilds.

### Die Felder einer Diskette

| Feld oder Knopf | Bedeutung |
|---|---|
| **Format** | D64, D71, D81 oder ATR. Beim Wechsel bleibt der Dateiname, die Endung ändert sich |
| **Diskettenname** | der Name im Kopf der Diskette |
| **Abbilddatei** | Vorgabe: `build/<Ordner>.<format>`, für weitere `build/<Ordner>-2.<format>`, `-3` und so weiter. Die Endung muss zum Format passen |
| **Belegung (letzter Build)** | wie voll das Abbild ist („… von … Blöcken“, beim Atari Sektoren); „–“ vor dem ersten Build |
| **Beim Start einlegen** | nur bei weiteren Disketten: **nicht**, Laufwerk 9, 10, 11 (Atari: D2:, D3:, D4:) |
| **Als Startdiskette** | nur bei weiteren Disketten: tauscht sie mit der ersten |
| **Diskette entfernen** | nimmt sie aus dem Projekt; die Datei aus dem Build bleibt liegen |

### Die Inhaltsliste

Unter den Feldern steht, was beim Build auf die Diskette geschrieben wird, in genau dieser Reihenfolge.

| Spalte | Bedeutung |
|---|---|
| **Nr.** | Position; am Griff **⠿** lässt sich der Eintrag ziehen |
| **Eintrag** | **Programm aus dem Build**, **Projektdatei** oder **Editor-Daten** |
| **Quelle** | die Datei im Projekt; ▲ zeigt, dass sie fehlt |
| **Name auf der Diskette** | so heißt der Eintrag für dein Programm |
| **Ladeadresse** | nur bei Editor-Daten; leer bedeutet „unverändert“ |
| **Typ** | PRG, SEQ oder USR (nicht beim Atari) |
| **Blöcke** / **Sektoren** | Platzbedarf; „–“, solange es für ein Programm noch keinen Build gibt |
| **Reihenfolge** | **↑**, **↓** und **✕** zum Entfernen |

Mit **+ Programm aus dem Build** und **+ Projektdatei …** fügst du Einträge hinzu.

- Ein **Programm aus dem Build** ist das Ergebnis einer Quelldatei des Projekts.
- Eine **Projektdatei** wird Byte für Byte kopiert, auch ein Text. Vorgeschlagen wird PRG bei Quellen, `.prg`-Dateien und Dateien mit Ladeadresse, sonst SEQ.
- **Editor-Daten** sind Dateien aus den Editoren (Zeichensatz, Sprites, Bildschirm, Tiles, Palette, Song). Sie werden beim Build in eine Binärdatei übersetzt; mit einer **Ladeadresse** wie `$3000` wird die Adresse vorangestellt.

Solange eine Diskette noch keine eigene Liste hat, stehen alle Programme des Projekts darauf. Dieselbe Datei darf auf mehrere Disketten, auch unter anderem Namen; die Liste weist mit „schon auf …“ darauf hin. Eine leere Liste ist nicht erlaubt: Willst du keine Diskette, nimm **Diskette entfernen**.

### Mehrere Disketten

Jede Diskette hat einen Reiter mit Name, Format und bei der ersten der Marke **Startdiskette**. Ein ▲ am Reiter zeigt ein Problem; die Pfeiltasten wechseln die Reiter. **+ Diskette** legt eine weitere an, zunächst im Format der ersten.

Was bei **Als Startdiskette** geschieht: Die beiden Disketten tauschen den Platz. Jede behält ihre Abbilddatei. Die Einstellung **Beim Start einlegen** gehört zum Platz; die bisherige Startdiskette übernimmt also die Laufwerksnummer der neuen. Entfernst du die erste Diskette, rückt die nächste nach.

### Was beim Starten eingelegt wird

| Start mit | Startdiskette | Weitere Disketten |
|---|---|---|
| **VICE** (C64, C128, Plus/4, C16, VC-20) | liegt in Laufwerk 8, das Programm wird von ihr gestartet | in Laufwerk 9, 10 oder 11, wie eingestellt |
| **atari800** | liegt in D1:; das Programm wird wie ohne Diskette gestartet | D2: bis D4:, ohne Lücke (D3: nur, wenn auch D2: belegt ist) |
| **Altirra** | wird nicht eingelegt, nur das Programm startet (mit Hinweis) | werden nicht eingelegt |
| **Xemu** (MEGA65) | wird nicht eingelegt, nur das Programm startet (mit Hinweis) | nur Laufwerk 9 (D81 oder D64) |
| echter MEGA65 | siehe [Echte Hardware](kapitel:hardware) | nur Laufwerk 9 (Ethernet, eigene Übertragung) |
| andere echte Geräte | siehe [Echte Hardware](kapitel:hardware) | werden nicht eingelegt |
| Debuggen (**F6**) | nur das Programm, ohne Diskette | werden nicht eingelegt |

Steht das gestartete Programm nicht auf der Startdiskette, lädt VICE es direkt in den Speicher und legt die Diskette trotzdem in Laufwerk 8. Projekte mit Turbo BASIC XL booten ihre eigene Diskette, und Module (Cartridges) starten ohne Projektdiskette.

> **Info:** Das ATR-Abbild aus dem Build enthält ein Dateisystem, aber kein DOS. Es lässt sich nicht booten, und ein Programm kann es ohne DOS nur sektorweise (SIO) lesen. Brauchst du eine startfähige Atari-Diskette, siehe die Kommandozeile unten (`--boot`, `--base`).

## Übung: Ein Programm, zwei Disketten

Du schreibst ein kleines BASIC-Programm, das auf der Startdiskette liegt und einen Text von einer zweiten Diskette in Laufwerk 9 liest.

### 1. Das Projekt anlegen

1. Lege ein neues Projekt an: Zielsystem C64, Sprache BASIC, Name `zweidisk`. Wähle unter **Weitere Einstellungen** bei **Diskette** das Format D64 und klicke auf **Projekt erstellen und öffnen**.
2. Ersetze den Inhalt von `main.bas` durch:

```
print chr$(147)
print "lese von laufwerk 9 ..."
open 2,9,2,"gruss,s,r"
@lesen:
get#2,a$:s=st
print a$;
if s=0 then @lesen
close 2
print
print "fertig."
```

`open 2,9,2,"gruss,s,r"` öffnet auf Gerät 9 die sequentielle Datei `GRUSS` zum Lesen. `st` wird ungleich 0, sobald das letzte Zeichen gelesen ist.

### 2. Die Textdatei anlegen

1. Lege im Projektbaum mit **Neue Datei** eine Datei `gruss.txt` an (Art **Text (.txt)**).
2. Schreibe eine einzige Zeile in Großbuchstaben hinein und speichere:

```
HALLO VON DER ZWEITEN DISKETTE!
```

Die Datei wird Byte für Byte auf die Diskette kopiert. Großbuchstaben erscheinen im Grundzeichensatz des C64 wie erwartet.

### 3. Die zweite Diskette einrichten

1. Öffne im Hauptbereich **Projekt** die Seite **Ausgabe** und klicke in der Karte **Disketten** auf **+ Diskette**. *Erwartet:* Ein zweiter Reiter. Seine Liste nennt zunächst das Programm des Projekts.
2. Gib als **Diskettenname** `DATEN` ein.
3. Klicke auf **+ Projektdatei …** und wähle `gruss.txt`. *Erwartet:* Ein Eintrag mit dem Namen `GRUSS` und dem Typ SEQ.
4. Entferne danach den Eintrag `main.bas` von dieser Diskette mit **✕**. (Erst hinzufügen, dann entfernen: Die Liste darf nicht leer werden.)
5. Stelle **Beim Start einlegen** auf **Laufwerk 9**.

![Die Karte Disketten mit den zwei Reitern der Übung zweidisk: gewählt ist die zweite Diskette DATEN mit der Datei GRUSS als SEQ und Laufwerk 9.](bild:disketten-zwei-reiter "Zwei Disketten im Projekt.")

### 4. Build und starten

1. Drücke **F7**. *Erwartet:* Im Reiter **Ausgabe** stehen zwei Diskettenzeilen, `build/zweidisk.d64` mit `MAIN` und `build/zweidisk-2.d64` mit `GRUSS`.
2. Drücke **F5**. *Erwartet:* In VICE erscheint

```
LESE VON LAUFWERK 9 ...
HALLO VON DER ZWEITEN DISKETTE!
FERTIG.
```

3. Gegenprobe: Stelle **Beim Start einlegen** auf **nicht** und starte erneut. *Erwartet:* Ohne eingerichtetes Laufwerk 9 bricht BASIC mit `?DEVICE NOT PRESENT  ERROR` ab. (Ist in deinem VICE ohnehin ein Laufwerk 9 eingeschaltet, kommt stattdessen eine andere Meldung oder gar kein Text.) Stelle den Wert danach wieder auf **Laufwerk 9**.

### 5. Das Ergebnis prüfen

1. Öffne `build/zweidisk-2.d64` im Disk-Editor. *Erwartet:* Diskette `DATEN` mit einer Datei `GRUSS` (SEQ, 1 Block), 663 Blöcke frei.
2. Klicke auf **Prüfen**. *Erwartet:* „Keine Probleme gefunden.“

## Disketten auf der Kommandozeile

`vcc disk` erzeugt und liest Abbilder ohne die Oberfläche. Das ist nützlich für Bauskripte und für das, was die Karte **Disketten** nicht anbietet (MyDOS, Bootprogramm, Unterordner).

| Aufruf | Wirkung |
|---|---|
| `vcc disk d64 -o spiel.d64 --add prog.prg:SPIEL` | D64 mit einer Datei (auch `d71`, `d81`, `atr`) |
| `--add datei:NAME:SEQ` | Name und Typ festlegen (PRG ist Vorgabe, außerdem SEQ und USR) |
| `vcc disk atr -o x.atr --boot prog.xex` | Atari-Boot-Diskette |
| `--format sd`, `ed`, `mydos`, `mydos:SEKTOREN` | DOS und Größe eines ATR |
| `--mkdir NAME` | Unterordner anlegen (MyDOS) |
| `--base alt.atr`, `--delete NAME` | ein vorhandenes ATR als Grundlage nehmen, Dateien entfernen |
| `vcc disk list spiel.d64` | Verzeichnis anzeigen |
| `vcc disk extract spiel.d64 NAME -o datei` | eine Datei herausholen |

## Die Projektdatei

In der Projektdatei steht die erste Diskette unter `disk`, alle weiteren unter `disks`. VintageCoder bis 0.3.x schreibt nur die erste und lässt `disks` beim Speichern stehen. Ältere Fassungen verlieren beim Speichern die eigene Inhaltsliste (`entries`).

## Fehlerfälle

Solange eine Diskette ein Problem hat, steht in der Karte **Disketten** ein Hinweis mit ▲ und dem Satz „So wird beim Build kein Abbild geschrieben; die vorhandenen bleiben erhalten.“ Das Programm startet dann ohne Diskette.

### Beim Einrichten und Build

| Meldung | Abhilfe |
|---|---|
| „Diskette ist voll: … von … Blöcken.“ | Einträge auf eine weitere Diskette verteilen oder ein größeres Format wählen |
| „Diskette: Datei fehlt: …“ | Datei wiederherstellen oder den Eintrag mit **✕** entfernen |
| „Diskette: Der Name „…“ kommt mehrfach vor.“ | einen der beiden **Namen auf der Diskette** ändern |
| „Diskette: „…“ ist kein zulässiger Dateiname (…).“ | Namensregeln oben beachten (beim Atari 8+3) |
| „Diskette: Zu … gibt es kein Programm aus dem Build.“ | die Quelldatei gehört nicht (mehr) zum Projekt; Eintrag neu setzen |
| „Diskette: Die Ausgabedatei … wird mehrfach geschrieben. Jede Diskette braucht eine eigene Datei.“ | **Abbilddatei** ändern; Groß- und Kleinschreibung zählt dabei nicht als Unterschied |
| „… gehört zu den Eingaben des Projekts und würde überschrieben.“ | als **Abbilddatei** eine Datei unter `build/` wählen |
| „Die Abbilddatei muss auf .… enden.“ | Endung an das Format anpassen |
| „… gibt es schon. Außerhalb von build/ wird keine vorhandene Datei überschrieben.“ | anderen Namen oder `build/` verwenden |
| „Laufwerk … ist schon an eine andere Diskette vergeben.“ | jedes Laufwerk nur einmal vergeben |
| „Die Diskette braucht mindestens einen Eintrag.“ | erst den neuen Eintrag hinzufügen, dann den alten entfernen, oder **Diskette entfernen** |
| „Diskette nicht erstellt: nicht für alle Programme des Projekts liegt ein Build vor“ | zuerst die Fehler im Reiter **Probleme** beheben |

### Beim Starten

| Meldung (Anfang) | Bedeutung |
|---|---|
| „Die Diskette … wurde bei diesem Build nicht geschrieben; gestartet wird nur das Programm.“ | Build- oder Diskettenfehler, siehe oben |
| „Auf der Diskette … steht kein ladbares Programm zu …“ | das Programm fehlt in der Liste; es wird direkt geladen, die Diskette liegt in Laufwerk 8 |
| „Die Diskette … wird nicht eingelegt (bei … geht das nicht)“ | dieser Emulator bekommt nur das Programm |
| „Die Diskette … passt nicht zum Zielsystem“ | Format der Diskette ändern |
| „Laufwerk …: … liegt noch nicht vor (kein Build)“ | mit **F7** den Build starten |
| „… wird nicht in … eingelegt: atari800 füllt die Laufwerke ohne Lücke“ | zuerst das niedrigere Laufwerk belegen |

### Im Disk-Editor

| Meldung oder Beobachtung | Bedeutung |
|---|---|
| „… belegt, aber in der BAM frei“ oder „in der BAM belegt, gehört aber zu keiner Datei“ | die Belegungstabelle passt nicht zu den Dateien; sichere die Dateien, die du brauchst, und lege die Diskette neu an |
| „Sektor … doppelt belegt“ | zwei Dateiketten überschneiden sich; Inhalt der Dateien prüfen |
| „Diskette voll: …“ | beim Ablegen fehlt Platz |
| „Verzeichnis voll (64 Dateien)“ | Grenze von Atari DOS 2 |
| „Das Abbild ist schreibgeschützt (Kennzeichen im ATR-Kopf)“ | VintageCoder ändert ein solches Abbild nicht |
| **Dateien ablegen …** ist gesperrt | Boot-Diskette ohne Dateisystem |
| „nur D64 mit 35 Spuren ohne Fehlerinfo … unterstützt“ | Sonderformate mit 40 Spuren oder angehängter Fehlerinfo werden nicht geöffnet |

## Wie geht es weiter?

- Disketten auf echter Hardware: [Echte Hardware](kapitel:hardware)
- Nachschlagen: [Disk-Editor](hilfe:disks), [Build und Starten](hilfe:build), [Kommandozeile](hilfe:cli)
- Speicher aufteilen: [Assembler](kapitel:assembler); ROM-Dateien: [ROM-Dateien und Emulatoren unter Linux](kapitel:emulatoren-roms)
