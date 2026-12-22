# Register-Designer

Der **Register-Designer** (Hauptbereich **Daten ▸ Register**) erzeugt Code für die Hardwareregister des Zielsystems. Du stellst Bits, Felder und Farben ein, und der Code erscheint rechts; du musst die Bitlagen nicht auswendig kennen. Die Daten kommen aus den Chipbeschreibungen von VintageCoder; der Designer richtet sich nach dem Zielsystem deines Projekts.

## Welche Chips es gibt
| Zielsystem | Chips |
|---|---|
| C64, C128 | VIC-II, SID, CIA 1, CIA 2 |
| Atari 800 XL / XE | ANTIC, GTIA, POKEY |
| Plus/4, C16 | TED |
| VC-20 | VIC-I |
| MEGA65 | VIC-II, VIC-IV, SID, CIA 1, CIA 2 |

Für andere Ziele (zum Beispiel PET) zeigt die Ansicht den Hinweis „Keine Registerdaten für dieses Ziel“. Hat dein Projekt mehrere Zielsysteme, wählst du im Kasten **Ziel** das **Zielsystem**.

> **Nicht alles ist belegt:** Die Registerdaten sind gegen Datenblätter und Handbücher abgeglichen; die Quellen stehen unten in der Seitenspalte unter **Quellen der Daten**. Einzelne Angaben bei TED, VIC-I und VIC-IV sind durch keine Quelle belegt. Solche Stellen zeigt der Designer mit der Warnung „Nicht gegen die Quelle geprüft“, ein einzelnes Feld mit der Marke „nicht geprüft“. Prüfe sie vor dem Einsatz am Gerät oder im Emulator.

## Bedienung
- **Chip und Register wählen:** In der Werkzeugleiste wählst du den **Chip**, links das Register. Die Liste ist nach Gruppen geordnet (zum Beispiel Bildschirm, Sprites, Farben) und zeigt Adresse, Name, Zugriff und den gewählten Wert. Das Suchfeld findet nach Name, Adresse oder Text. Ein Punkt hinter dem Namen zeigt, dass du das Register geändert hast.
- **Bits und Felder:** Oben stehen Hex-, Dezimal- und Binärwert des Registers; die Felder nehmen auch `$3B`, `0x3B` und `%00111011` an. Darunter stehen acht Bitkästchen: ein Klick schaltet das Bit, Bits ohne Beschreibung bleiben ohne Namen, lassen sich aber setzen. Die Felder des Registers haben je nach Art Schalter, Auswahl, Regler mit Zahlenfeld oder eine Farbwahl mit der Palette des Systems.
- **Farbtafel (Atari und Plus/4/C16):** Bei Registern mit Farbton und Helligkeit steht über den Feldern eine Tafel aller Farben. Ein Klick (oder die Pfeiltasten) wählt beides auf einmal und bestimmt das ganze Byte. Die Regler **HUE** und **LUM** darunter ändern nur ihren Teil.
- **Werte über mehrere Register:** Manche Werte sind breiter als ein Byte, zum Beispiel die X-Position eines Sprites (9 Bit) oder die Frequenz einer SID-Stimme (16 Bit). Am unteren Register erscheint dann der **Gesamtwert** mit Regler und Zahlenfeld; er verteilt sich selbst auf die Register.
- **Nur bestimmte Bits:** Erst ein Bit, das du selbst gesetzt hast, kommt in den Code. Die übrigen Bits zeigen den Standardwert und bleiben unberührt. Gibst du den Wert als Ganzes in Hex, Dezimal oder Binär ein, gilt das ganze Byte.
- **Hinweise am Register:** Die Karte nennt Besonderheiten, wenn die Daten sie kennen: Register, die du nur lesen kannst (dafür entsteht kein Code); **Nebenwirkung**, wenn schon das Lesen Bits löscht oder eine 1 zu schreiben das Flag löscht; **Gesperrt** mit Grund; ein anderes Lesen als Schreiben an derselben Adresse; **Siehe auch** mit Sprungknöpfen zu verwandten Registern.
- **Zurücksetzen** nimmt das gewählte Register aus dem Code, **Alle Register zurücksetzen** (Menü „⋯“) alle. Die eingestellten Registerwerte bleiben, solange VintageCoder läuft und dasselbe Projekt offen ist; sie werden nicht im Projekt gespeichert.

## Ausgabe
- **Assembler** oder **BASIC** (Werkzeugleiste). Bei BASIC steht zusätzlich die Variante **Tabelle mit Schleife**: Die Werte stehen als `DATA`, ein Unterprogramm `@load_<Name>` schreibt sie mit einer Schleife (wie der DATA-Loader); Register mit hintereinanderliegenden Adressen bilden einen Block. Nur ganze Bytes; ein Register, dessen übrige Bits erhalten bleiben sollen, bleibt gesperrt. Der Kasten **Ausgabe** bietet je Art eine **Variante**, die **Zahlen**schreibweise und Schalter.
- **Assembler:** Varianten **Einzeln**, **Mit Konstanten** (Feldwerte als benannte Konstanten), **Tabelle mit Schleife** und **Routine mit rts**; Zahlen dezimal, hex oder binär. Mit **Registernamen** steht `vic2.ctrl1` statt der Hexadresse; die Namen kennt VCASM ohne `#include`. Die Kommentare tragen die Kennung `designer:`. Unter dem Code stehen Bytes und Takte. Ist das ganze Byte bestimmt, entsteht zum Beispiel `lda #%00000110` und `sta vic2.border`; ist nur ein Bit bestimmt, `lda vic2.ctrl1`, `ora #%00100000` und `sta vic2.ctrl1`.
- **BASIC:** Varianten **Einzeln**, **Mit Variable**, **Routine mit rts** (hier ein Unterprogramm mit dem Label `@regs:` bzw. Zeilennummern und `return`, das du mit `gosub` aufrufst) und **Inline-Assembler (#asm)**; Zahlen dezimal oder hex. Die Variante mit Inline-Assembler erzeugt einen Block `#asm regs … #endasm` samt Aufruf (`gosub @asm_regs`, dann `sys`; beim Atari `usr`). Dazu muss dein Ziel Inline-Assembler im BASIC unterstützen ([BASIC-Direktiven](help:basic-directives)). Der Dialekt folgt dem Zielsystem. Aus einem einzelnen Bit wird zum Beispiel `poke 53265, peek(53265) or 32`. Unter dem Code steht die Zeilenzahl. Ist ein Label oder ein Blockname `regs` in der Zieldatei schon vergeben, heißt der neue `regs2` und so weiter.
- **Atari, Schatten beschreiben:** Das Betriebssystem kopiert Schattenregister wie `os.color4` (712) in jedem Bild in die Hardware. Deshalb schreibt der Code standardmäßig den Schatten, in Assembler und BASIC. Schaltest du **Schatten beschreiben** aus, schreibt er das Hardwareregister; der Wert hält dann nur bis zum nächsten Bild, wenn das Betriebssystem läuft. Nach längerer Zeit ohne Tastendruck verändert das Betriebssystem die Farben (Attract-Modus).
- **MEGA65, VIC-IV freischalten:** Die VIC-IV-Register sind erst nach der Schlüsselfolge zugänglich. Der Code schreibt deshalb vorher `$47` und `$53` nach `$D02F`; mit dem Schalter **VIC-IV freischalten** lässt du das weg, wenn dein Programm es schon getan hat.
- **Andere Bits erhalten** liest das Register zurück (`lda`, `and`, `ora`, `sta` bzw. `peek`), wo das gefahrlos geht. Bei Registern, die sich nicht gefahrlos lesen lassen (Schreibregister, Lesen löscht etwas, Lese- und Schreibwert verschieden), schreibt der Designer einen Absolutwert: die nicht gewählten Bits bekommen den Standardwert aus den Daten, ohne Standardwert 0, und ein Hinweis unter dem Code sagt es.
- **Gesperrte Register:** Register, die laut Daten gesperrt sind, erzeugt der Designer nicht und nennt sie unter **Hinweise**. Der Schalter **Gesperrte Register erzeugen** (er erscheint nur, wenn es solche Register gibt) nimmt sie doch in den Code.
- **Kommentare** schaltet die Kommentare im Code ein und aus.
- **Gemerkt:** Ausgabeart, Variante, Zahlenschreibweise, **Kommentare**, **Registernamen**, **Andere Bits erhalten**, **Schatten beschreiben** und **VIC-IV freischalten** bleiben auch nach einem Neustart so, wie du sie zuletzt gewählt hast, in jedem Projekt. **Gesperrte Register erzeugen** und die Registerwerte merkt sich VintageCoder nicht.
- Der Kasten **Vergleich** zeigt den Standardwert des Registers (mit Herkunft, zum Beispiel „nach dem Start des KERNAL“), den gewählten Wert und, nach einer Übernahme aus dem Quelltext, den Wert dort.

## Einfügen und Kopieren
**In den Editor einfügen** setzt den Code vor die Zeile mit der Schreibmarke in der zuletzt aktiven Quelldatei der gewählten Ausgabeart (Assembler oder BASIC); im Kasten **Ziel** siehst du die Datei und kannst eine andere Datei wählen. Gibt es keine passende geöffnete Datei, ist das Einfügen gesperrt und der Grund steht am Knopf; **Kopieren** geht trotzdem. Die Datei wird dabei nicht gespeichert. Rückgängig machst du mit Cmd/Strg+Z im Editor. **Kopieren** legt den Code in die Zwischenablage.

Der Befehl **Register-Designer öffnen** steht in der Befehlspalette (Cmd/Strg+K); dort gibt es auch **Register: Code einfügen**, **Register: Code kopieren** und **Register: Alle zurücksetzen**. Ein festes Tastenkürzel gibt es nicht; du kannst eines vergeben ([Tastenkürzel](help:shortcuts)).

## Vom Quelltext in den Designer
Setze im Editor die Schreibmarke in eine Zeile mit einem Registerzugriff (oder markiere mehrere Zeilen) und wähle im Kontextmenü **Register aus dem Quelltext im Designer bearbeiten** (auch in der Befehlspalette). Der Designer übernimmt die erkannten Register; vorher eingestellte Werte verwirft er.

- **Erkannt wird nur Konstantes.** In Assembler: `lda`, `ldx` oder `ldy` mit einem Zahlenwert oder Konstanten, dazwischen höchstens `and`, `ora` oder `eor` mit festem Wert, dann `sta`, `stx` oder `sty`. In BASIC: `poke` mit Zahlen, `peek(…) or`/`and` in den Dialekten, die bitweise rechnen, und Variablen, die kurz davor eine feste Zahl bekommen haben. Alles andere meldet der Designer als „berechnet, nicht erkannt“; er rät nicht. Die Rechenform des Atari BASIC erkennt er nicht.
- **Im Quelltext ersetzen:** Steht der ganze Wert als eine Zahl an genau einer Stelle (zum Beispiel `lda #$06`), kannst du im Kasten **Vergleich** den neuen Wert an diese Stelle schreiben. Schreibweise (`$`, `%`, dezimal) und der Rest der Zeile bleiben, Cmd/Strg+Z macht es rückgängig. Sonst fügst du den neuen Code ein.

## Hover im Editor
Die Register stehen auch im Editor bereit: Fährst du in einer Assembler-Datei mit der Maus über ein Register oder eine Registeradresse, zeigt die Karte Bitfelder, Standardwert, Hinweise und die Quelle. Steht unmittelbar vor einem `sta`, `stx` oder `sty` das passende `lda #n`, `ldx #n` oder `ldy #n`, zerlegt die Karte den Wert in seine Felder. In BASIC zeigt der Hover das Register zur Adresse samt Bitfeldern und zerlegt den Wert hinter `poke`.

## Was der Designer nicht kann
Der Designer schreibt nichts in ein laufendes Programm und versteht keinen berechneten Code. Der Register-Inhalt des laufenden Programms steht im Bereich **Debug** ([Debugger](help:debugger)).

## Im eigenen Fenster
Den Register-Designer kannst du in ein eigenes Fenster legen, etwa auf den zweiten Bildschirm: mit dem Knopf **In eigenem Fenster öffnen** in der Kopfzeile, mit Cmd/Strg+Alt+A oder indem du die Überschrift aus dem Fenster ziehst. Gesetzte Bits, Auswahl und Optionen ziehen mit. **Aus Quelltext lesen**, **Einfügen** und **Ersetzen** arbeiten weiter auf den Quelltexten des Hauptfensters; die Zieldatei ist dessen aktiver Reiter. **Ins Hauptfenster** oder das Schließen des Fensters bringt den Designer samt Stand zurück. Es fragt nichts, denn der Designer ändert keine Datei von selbst.
