---
id: basic-debugger
titel: BASIC debuggen
reihenfolge: 9
stufe: Fortgeschritten
zeit: 20 Minuten
siehe_auch: [basic, debugger]
referenz: [basic-debug, debugger]
teil: Teil III: Prüfen
---

# BASIC debuggen

**Ziel:** Du lernst, ein BASIC-Programm für den C64 Anweisung für Anweisung zu verfolgen, seine Variablen zu lesen und genau dort anzuhalten, wo eine Bedingung zutrifft.

> **Info:** Der BASIC-Debugger ist **experimentell**: Er ist nur für den C64, BASIC V2 und VICE 3.10 unter macOS gebaut und gemessen. Die Bedienung ist noch nicht von Hand geprüft, und andere Systeme oder Versionen sind nicht untersucht. Die Assembler-Ansicht des Debuggers ist davon nicht betroffen.

Die BASIC-Ansicht gibt es für Programme in **BASIC V2** auf dem **C64** mit **VICE**. Bei anderen Zielsystemen und Geräten arbeitet der Debugger auf Maschinenebene und sagt, warum. Wie der Bereich **Debug** allgemein aufgebaut ist, steht im Kapitel [Der Debugger](kapitel:debugger).

## Das brauchst du

- VICE (x64sc), eingerichtet wie im Kapitel [Der Debugger](kapitel:debugger). Geprüft ist die BASIC-Ansicht mit VICE 3.10 unter macOS; bei älteren Versionen steht ein Hinweis in der Seitenspalte.
- Das Beispiel **basic_debug**: Öffne es über die Startseite unter **Alle Beispiele …**.

## Das Übungsprogramm

Das Programm wertet acht Runden eines Spiels aus. Das Unterprogramm ab Zeile 1000 läuft einmal je Runde:

```basic
10 dim p(7)
20 summe=0:best=0:runde=0
30 print "{clr}punkte je runde"
40 for r=0 to 7
50 gosub 1000
60 next r
70 print "summe:";summe
80 print "bestwert:";best;"in runde";runde
90 end
1000 rem ---
1010 p(r)=(r*37+11) and 63
1020 summe=summe+p(r)
1030 if p(r)>best then best=p(r):runde=r
1040 balken$=left$("************",p(r)/5)
1050 print r;p(r);balken$
1060 return
```

## Anhalten und schreiten

1. Klicke im Quelltext links neben Zeile **1020**, um einen Haltepunkt zu setzen.
2. Drücke **F6**. Das Programm wird gebaut, gestartet und hält an der ersten Anweisung von Zeile 1020.
3. Drücke **F10** (Schritt über): Die Anweisung ist ausgeführt, `summe` hat einen neuen Wert.
4. Drücke **Umschalt+F11** (Schritt hinaus): Das Unterprogramm läuft bis zum `RETURN`, und der Debugger hält hinter dem `GOSUB`.

Der Schalter **Anweisung | Zeile** in der Werkzeugleiste bestimmt, ob ein Schritt eine einzelne Anweisung oder die ganze Zeile geht. **Hinein** (F11) folgt einem `GOSUB`, **Über** (F10) führt es als Ganzes aus.

## Was du siehst

- Die **Aufrufkette** links zeigt die offenen `GOSUB` und `FOR`: hier das Unterprogramm und die Schleife über `r` mit ihrem Stand.
- Unter **Variablen** stehen Name, Typ und Wert. Das Feld `p` erscheint als Raster; was sich seit dem vorigen Halt geändert hat, trägt einen Punkt.
- Der **Verlauf** unter dem Quelltext listet die Anweisungen der bisherigen Halte, die neueste oben.

Die Werte lassen sich ansehen, aber nicht ändern.

## Bedingungen und Ignorieren

Ein Haltepunkt in einer Schleife hält oft viel häufiger, als du brauchst. Dafür gibt es die Bedingung und das Ignorieren.

1. Klicke in der Liste **Haltepunkte** auf den **Stift** am Punkt der Zeile 1020.
2. Schreibe bei **Bedingung** `r=3 or p(r)>50` und klicke auf **Übernehmen**.
3. Drücke **Alt+F5** (Weiter). Das Programm hält erst wieder in der Runde mit `r=3`; `p(r)` ist dann 58 und `summe` steht auf 80.

Mit **Ignorieren** überspringst du Durchläufe: Bei 4 und leerer Bedingung hält der Punkt erst beim fünften Durchlauf nach dem Übernehmen. Ein neuer Punkt entsteht auch über **+** in der Liste: Wähle **BASIC-Zeile**, gib die Zeilennummer ein und bei Bedarf Bedingung und Ignorieren. Bedingung und Ignorieren gelten für die laufende Sitzung; nach dem nächsten Start stehen nur die Haltepunkte aus dem Editor wieder da.

Probiere zum Schluss eine Bedingung mit einem String: Beende die Sitzung, entferne den Haltepunkt von Zeile 1020, setze einen auf Zeile **1040** und drücke **F6**. Gib dem Punkt mit dem Stift die Bedingung `best=58 and len(balken$)>5` und drücke **Alt+F5**: Der Debugger hält in der Runde mit `r=4`.

So schreibst du eine Bedingung:

- wie nach `IF`: Zahlen, Strings in `"…"`, Variablen, Feldelemente, `+ - * / ^`, Vergleiche, `and`, `or`, `not`
- die Funktionen `len`, `left$`, `right$`, `mid$`, `asc`, `abs`, `int`, `sgn` und `peek`
- lange Namen aus `#longnames` genau wie im Quelltext

`FN`, `TI`, `ST` und die übrigen Funktionen gehen nicht. Ob die Variablen im Programm vorkommen und die Typen passen, prüft VintageCoder schon beim Anlegen. Groß- und Kleinschreibung in Strings zählt nur, wenn dein Programm selbst Großbuchstaben in Strings verwendet. Lässt sich eine Bedingung beim Halt nicht auswerten, etwa bei einer Division durch 0, hält das Programm an und die Meldung steht unter der Liste.

> **Achtung:** Mit Bedingung oder Ignorieren hält der Emulator bei **jedem** Durchlauf der Zeile kurz an. Gemessen sind gut 20 ms je Durchlauf (VICE 3.10, macOS), bei 1000 Durchläufen also gut 20 Sekunden. Setze solche Punkte nicht in die innerste Schleife. Die Uhr `TI` des C64 läuft während der Halte nicht weiter.

## Grenzen

- Haltepunkte gelten für die erste Anweisung einer Zeile.
- Verändert das Programm sich selbst (`NEW`, `LOAD`, eingetippte Zeilen), stimmen die Quellzeilen nicht mehr; der Debugger meldet die Abweichung.
- Programme, die das BASIC-ROM ausblenden, halten in dieser Zeit nicht.
- Läuft eigener Maschinencode (`SYS`, `#asm`), schaltet die Disassembly dazu, und die Schritte gelten Befehlen.
- Beobachten von BASIC-Ausdrücken und Ändern von Variablen gibt es noch nicht.

Die Kurzfassung zum Nachschlagen steht in der Hilfeseite [BASIC debuggen](hilfe:basic-debug).
