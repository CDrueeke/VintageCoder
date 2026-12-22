# Assembler: Fehler und Warnungen

Jede Meldung des Assemblers trägt einen Code, eine Datei und eine Zeile: `error[E…]` bricht den Build ab, `warning[W…]` nicht. Diese Seite nennt zu jedem Code Ursache und Abhilfe mit je einem fehlerhaften und einem richtigen Beispiel. Alle Beispiele sind mit dem Assembler geprüft. Sie stehen ab `$C000` auf dem C64, wenn das Beispiel selbst nichts anderes festlegt. Warnungen schaltest du mit `--no-warn W218,W219` ab (im Projekt `"assembler": { "no_warn": [...] }`), Fehler nie.

Die Kurzfassung aller Codes steht im [Spickzettel](help:asm-index).

## Fehler

### E101: Zeile lässt sich nicht lesen

**Ursache:** Dieser Code ist für Zeilen vorgesehen, die sich nicht zerlegen lassen. In der aktuellen Fassung melden fehlerhafte Operanden stattdessen E202 oder E206.

**Abhilfe:** Sieh unter E202 und E206 nach.

### E201: Opcode nicht erlaubt

**Ursache:** Der Befehl ist ein undokumentierter Opcode, und `illegals` steht auf `deny`, oder die CPU des Zielsystems kennt ihn nicht.

**Abhilfe:** Erlaube undokumentierte Befehle im `.cpu`-Kopf oder nimm offizielle Befehle.

So entsteht die Meldung:

```asm fehler code=E201
.cpu 6510 { illegals = deny }
        lax $fb
```

So ist es richtig:

```asm
.cpu 6510 { illegals = allow }
        lax $fb
```

### E202: Fehler in einem Ausdruck

**Ursache:** Ein Name ist unbekannt, eine Klammer fehlt, es wird durch 0 geteilt, eine Funktion bekommt falsche Argumente oder eine Liste steht, wo eine Zahl stehen muss.

**Abhilfe:** Lies den genannten Ausdruck. Schreibweise und Groß- und Kleinschreibung von Labels und Konstanten müssen stimmen.

So entsteht die Meldung:

```asm fehler code=E202
        lda #breite
```

So ist es richtig:

```asm
breite = 40
        lda #breite
```

### E203: Wert außerhalb des Bereichs

**Ursache:** Ein Wert passt nicht in ein Byte oder Wort, eine Adresse liegt außerhalb von `$0000`–`$FFFF` oder ein Sprung ist zu weit.

**Abhilfe:** Nimm mit `<` und `>` das Low- oder High-Byte. Bei weiten Sprüngen hilft `.branchlong auto` oder ein `jmp` hinter einem umgekehrten Branch.

So entsteht die Meldung:

```asm fehler code=E203
        lda #$1234
```

So ist es richtig:

```asm
        lda #<$1234
```

### E204: Name doppelt definiert

**Ursache:** Zwei Labels oder Konstanten haben denselben Namen, oder ein Label steht in einer Schleife ohne eigenen Scope.

**Abhilfe:** Benenne eines um oder nimm lokale (`.name`) oder anonyme Labels.

So entsteht die Meldung:

```asm fehler code=E204
start:  rts
start:  rts
```

So ist es richtig:

```asm
start:  rts
ende:   rts
```

### E205: unbekannter Befehl

**Ursache:** Ein Tippfehler im Befehl, ein Label ohne Doppelpunkt oder ein nicht definiertes Makro.

**Abhilfe:** Setze hinter Labels einen Doppelpunkt und definiere Makros mit `.macro`.

So entsteht die Meldung:

```asm fehler code=E205
        lad #1
```

So ist es richtig:

```asm
        lda #1
```

### E206: Operand passt nicht zum Befehl

**Ursache:** Der Befehl braucht einen Operanden oder kennt die verwendete Adressierungsart nicht.

**Abhilfe:** Sieh in der [Befehlsreferenz](help:asm-op-6502) nach, welche Arten der Befehl hat.

So entsteht die Meldung:

```asm fehler code=E206
        sta #1
```

So ist es richtig:

```asm
        sta $d020
```

### E207: Prüfung fehlgeschlagen

**Ursache:** Ein `.assert` ist falsch, oder der Assembler erreicht `.error`.

**Abhilfe:** Das ist eine Prüfung aus deinem Quelltext. Behebe die Ursache, die die Meldung nennt.

So entsteht die Meldung:

```asm fehler code=E207
        nop
.assert * == $c000, "Code verschoben"
```

So ist es richtig:

```asm
        nop
.assert * == $c001, "Code verschoben"
```

### E208: falsche Schreibweise

**Ursache:** Eine Direktive ist unbekannt oder unvollständig, Anführungszeichen fehlen, eine Zeichenkette enthält ein Anführungszeichen (`"a""b"`), oder ein Sonderzeichen `{…}` ist unbekannt.

**Abhilfe:** Die Schreibweise aller Direktiven steht auf der Seite [Direktiven](help:asm-directives).

So entsteht die Meldung:

```asm fehler code=E208
        .byte
        .gibtsnicht 1
```

So ist es richtig:

```asm
        .byte 1
```

### E209: Makro falsch benutzt

**Ursache:** Ein Makro bekommt eine falsche Zahl von Argumenten oder heißt wie ein Befehl.

**Abhilfe:** Passe Aufruf und Parameterliste an.

So entsteht die Meldung:

```asm fehler code=E209
.macro rahmen(farbe)
        lda #farbe
        sta $d020
.endmacro
        rahmen 1, 2
```

So ist es richtig:

```asm
.macro rahmen(farbe)
        lda #farbe
        sta $d020
.endmacro
        rahmen 1
```

### E210: Blockstruktur fehlerhaft

**Ursache:** Ein Block ist nicht geschlossen (`.if` ohne `.endif`), ein Ende steht allein, oder `.break` steht außerhalb einer Schleife.

**Abhilfe:** Schließe jeden Block mit seiner Ende-Direktive.

So entsteht die Meldung:

```asm fehler code=E210
.if 1
        nop
```

So ist es richtig:

```asm
.if 1
        nop
.endif
```

### E211: zu tief verschachtelt

**Ursache:** Ein Makro ruft sich selbst auf, oder Dateien binden einander im Kreis ein.

**Abhilfe:** Beende die Rekursion mit einer Bedingung oder löse den Kreis der `.include`.

So entsteht die Meldung:

```asm fehler code=E211
.macro wieder()
        wieder
.endmacro
        wieder
```

So ist es richtig:

```asm
.macro einmal()
        nop
.endmacro
        einmal
```

### E212: Datei nicht gefunden

**Ursache:** Der Pfad bei `.include`, `.incbin` oder `.encoding` stimmt nicht.

**Abhilfe:** Gib den Pfad relativ zur Quelldatei an oder ergänze mit `-I` einen Suchordner.

So entsteht die Meldung:

```asm fehler code=E212
        .incbin "fehlt.bin"
```

So ist es richtig:

```asm
        .byte 1
```

### E213: Scope-Fehler

**Ursache:** Eine schließende Klammer hat keinen Anfang, ein Scope wird nicht geschlossen, oder sein Name enthält einen Punkt.

**Abhilfe:** Zähle die geschweiften Klammern und lass den Punkt im Namen weg.

So entsteht die Meldung:

```asm fehler code=E213
        nop
}
```

So ist es richtig:

```asm
init: {
        nop
}
```

### E214: anonymes Label fehlt

**Ursache:** Ein Sprung auf `-` oder `+` findet kein passendes anonymes Label davor oder dahinter.

**Abhilfe:** Setze das Label `-` vor und `+` hinter den Sprung.

So entsteht die Meldung:

```asm fehler code=E214
        bne -
```

So ist es richtig:

```asm
-       dex
        bne -
```

### E215: Suffix passt nicht

**Ursache:** Ein Adressmodus-Suffix (`.z`, `.a`) verlangt eine Form, die der Befehl nicht hat.

**Abhilfe:** Lass das Suffix weg oder wähle eine vorhandene Form.

So entsteht die Meldung:

```asm fehler code=E215
        jmp.z $10
```

So ist es richtig:

```asm
        jmp $10
```

### E216: `.set` ohne Variable

**Ursache:** `.set` ändert nur Variablen, die mit `.var` angelegt sind, keine Konstanten.

**Abhilfe:** Lege den Namen mit `.var` an.

So entsteht die Meldung:

```asm fehler code=E216
zahl = 1
.set zahl = 2
        nop
```

So ist es richtig:

```asm
.var zahl = 1
.set zahl = 2
        .byte zahl
```

### E217: Schleife läuft zu lange

**Ursache:** Eine `.for`-Schleife hat mehr als 65536 Durchläufe, meist weil sich die Bedingung nie ändert.

**Abhilfe:** Prüfe Anfang, Bedingung und Schritt.

So entsteht die Meldung:

```asm fehler code=E217
.for i = 0, i >= 0, i += 1
.endfor
```

So ist es richtig:

```asm
.for i = 0, i < 4, i += 1
        .byte i
.endfor
```

### E218: `.basicstub` zu spät

**Ursache:** Vor `.basicstub` wurden schon Bytes ausgegeben.

**Abhilfe:** Setze `.basicstub` an den Anfang, vor Code und Daten.

So entsteht die Meldung:

```asm fehler code=E218 roh
*= $0801
        nop
.basicstub start
start:  rts
```

So ist es richtig:

```asm roh
.basicstub start
start:  rts
```

### E219: Medium nicht einbindbar

**Ursache:** Die Mediendatei gehört zu einem anderen Zielsystem oder ist nicht lesbar.

**Abhilfe:** Öffne die Datei im zugehörigen Editor und speichere sie, oder binde das Medium des richtigen Zielsystems ein.

So entsteht die Meldung:

```asm fehler code=E219 roh datei=kaputt.vcsprite
*= $c000
.include "kaputt.vcsprite"
```

So ist es richtig:

```asm roh datei=kaputt.vcsprite
*= $c000
        nop
```

### E300: Code oder Label ohne Adresse

**Ursache:** Vor dem ersten Code fehlt `.org`, `*=` oder `.basicstub`, oder die Adressen kommen auch nach vielen Durchläufen nicht zur Ruhe.

**Abhilfe:** Lege zuerst die Adresse fest. Hängt eine Bedingung von einer Adresse ab, die sie selbst verschiebt, löse diese Abhängigkeit.

So entsteht die Meldung:

```asm fehler code=E300 roh
        nop
```

So ist es richtig:

```asm roh
*= $c000
        nop
```

### E301: Segmente passen nicht

**Ursache:** Zwei Segmente überlappen, ein Segment verlässt seinen Bereich oder reicht über `$FFFF`.

**Abhilfe:** Verschiebe eine `.org`-Adresse oder vergrößere den Bereich von `.segment`.

So entsteht die Meldung:

```asm fehler code=E301 roh
*= $c000
        .fill 8, 0
*= $c004
        nop
```

So ist es richtig:

```asm roh
*= $c000
        .fill 8, 0
*= $c008
        nop
```

## Warnungen

### W104: undokumentierter Opcode

**Ursache:** Bei `illegals = warn` meldet der Assembler jeden undokumentierten Befehl.

**Abhilfe:** Ist der Befehl gewollt, stelle `allow` ein.

So entsteht die Meldung:

```asm warnung code=W104
.cpu 6510 { illegals = warn }
        lax $fb
```

So ist es richtig:

```asm
.cpu 6510 { illegals = allow }
        lax $fb
```

### W105: instabiler Opcode

**Ursache:** `xaa`, `lxa` und ähnliche Befehle verhalten sich je nach Chip verschieden. Diese Warnung kommt auch bei `allow`.

**Abhilfe:** Ersetze den Befehl durch offizielle Befehle oder schalte die Warnung bewusst mit `--no-warn W105` ab.

So entsteht die Meldung:

```asm warnung code=W105
.cpu 6510 { illegals = allow }
        lxa #$00
```

So ist es richtig:

```asm
        lda #$00
        tax
```

### W200: eigene Warnung

**Ursache:** Der Assembler erreicht eine `.warning` im Quelltext.

**Abhilfe:** Die Meldung stammt aus deinem Programm. Prüfe die Bedingung davor.

So entsteht die Meldung:

```asm warnung code=W200
        .warning "Testfassung"
        nop
```

So ist es richtig:

```asm
        nop
```

### W201: Zyklenbudget überschritten

**Ursache:** Der Block zwischen `.cycles` und `.endcycles` braucht im ungünstigsten Fall mehr Zyklen als `max`.

**Abhilfe:** Kürze den Code oder erhöhe das Budget.

So entsteht die Meldung:

```asm warnung code=W201
.cycles "irq", max=2
        inc $d020
.endcycles
```

So ist es richtig:

```asm
.cycles "irq", max=6
        inc $d020
.endcycles
```

### W202: Kommazahl abgeschnitten

**Ursache:** Ein Ergebnis mit Nachkommastellen wurde in ein Byte oder Wort gesetzt.

**Abhilfe:** Runde mit `int()`, `round()` oder `floor()`.

So entsteht die Meldung:

```asm warnung code=W202
        .byte 7 / 2.0
```

So ist es richtig:

```asm
        .byte int(7 / 2.0)
```

### W203: Sprung verlängert

**Ursache:** Mit `.branchlong auto` hat der Assembler einen zu weiten Sprung durch die lange Form ersetzt.

**Abhilfe:** Meist ist nichts zu tun. Zählst du Zyklen, stelle den Code so um, dass das Ziel näher liegt.

So entsteht die Meldung:

```asm warnung code=W203
.branchlong auto
start:  .fill 200, 0
        bne start
```

So ist es richtig:

```asm
start:  dex
        bne start
```

### W204: `.basicstub` an ungewohnter Adresse

**Ursache:** Der Stub liegt nicht an der BASIC-Startadresse des Zielsystems, BASIC findet die Zeile dort nicht.

**Abhilfe:** Lass das `.org` vor `.basicstub` weg.

So entsteht die Meldung:

```asm warnung code=W204 roh
.target c128
*= $0801
.basicstub start
start:  rts
```

So ist es richtig:

```asm roh
.target c128
.basicstub start
start:  rts
```

### W205: `.basicstub` ohne Wirkung

**Ursache:** Auf dem Atari gibt es kein BASIC mit `SYS`.

**Abhilfe:** Lege den Start mit `.run` fest.

So entsteht die Meldung:

```asm warnung code=W205 roh
.target atari8
*= $2000
.basicstub start
start:  rts
.run start
```

So ist es richtig:

```asm roh
.target atari8
*= $2000
start:  rts
.run start
```

### W206: `.run` ohne Wirkung

**Ursache:** Ein PRG hat keinen Startvektor.

**Abhilfe:** Nimm `.basicstub`.

So entsteht die Meldung:

```asm warnung code=W206 roh
*= $c000
start:  rts
.run start
```

So ist es richtig:

```asm roh
*= $c000
start:  rts
```

### W207: kein Startvektor

**Ursache:** Ein Atari-Programm ohne `.run` wird geladen, aber nicht gestartet.

**Abhilfe:** Ergänze `.run` mit dem Einsprung.

So entsteht die Meldung:

```asm warnung code=W207 roh format=xex
.target atari8
*= $2000
start:  rts
```

So ist es richtig:

```asm roh format=xex
.target atari8
*= $2000
start:  rts
.run start
```

### W208: alter Include-Pfad

**Ursache:** Der Quelltext bindet eine früher erzeugte Datei unter `build/export/` ein.

**Abhilfe:** Binde die Mediendatei selbst ein, zum Beispiel `.include "graphics/hero.vcsprite"`. `vcc migrate includes` stellt ein Projekt um.

So entsteht die Meldung:

```asm warnung code=W208 projekt=examples/c64/figur datei=build/export/bit.asm
.include "build/export/bit.asm"
```

So ist es richtig:

```asm projekt=examples/c64/figur
.include "graphics/bit.vcsprite"
```

### W215: Zielsystem widerspricht

**Ursache:** `.target` im Quelltext nennt ein anderes System als `--target` auf der Kommandozeile.

**Abhilfe:** Lass `--target` weg oder passe `.target` an.

So entsteht die Meldung:

```asm warnung code=W215 roh args=--target,c64
.target mega65
*= $2001
        nop
```

So ist es richtig:

```asm roh args=--target,c64
.target c64
*= $c000
        nop
```

### W216: CPU widerspricht

**Ursache:** `.cpu` im Quelltext passt nicht zur CPU des Zielsystems oder zu `--cpu`.

**Abhilfe:** Die CPU bestimmt das Zielsystem. Entferne `.cpu` oder wähle das passende Ziel.

So entsteht die Meldung:

```asm warnung code=W216 roh
.target c64
.cpu 45gs02
*= $c000
        nop
```

So ist es richtig:

```asm roh
.target c64
*= $c000
        nop
```

### W217: unbekanntes Zielsystem

**Ursache:** `.target` nennt ein System, das es nicht gibt.

**Abhilfe:** Schreibe die Kennung richtig, zum Beispiel `c64`, `mega65` oder `atari8`.

So entsteht die Meldung:

```asm warnung code=W217 roh
.target c65x
*= $c000
        nop
```

So ist es richtig:

```asm roh
.target c64
*= $c000
        nop
```

### W218: große Lücke

**Ursache:** Zwischen zwei Segmenten liegen mehr als 4096 Byte, die PRG, BIN und Diskettenabbild mit Nullbytes füllen.

**Abhilfe:** Rücke die Segmente zusammen oder lade den zweiten Teil getrennt.

So entsteht die Meldung:

```asm warnung code=W218 roh
*= $2001
        nop
*= $c000
        nop
```

So ist es richtig:

```asm roh
*= $2001
        nop
*= $2100
        nop
```

### W219: Register nach `ldq` alt

**Ursache:** `ldq` überschreibt A, X, Y und Z. Danach wird X, Y oder Z als Index oder Zähler benutzt, ohne neu gesetzt zu sein.

**Abhilfe:** Lade das Register nach dem `ldq` neu.

So entsteht die Meldung:

```asm warnung code=W219 roh
.target mega65
*= $2001
        ldq $10
        inx
```

So ist es richtig:

```asm roh
.target mega65
*= $2001
        ldq $10
        ldx #0
        inx
```

### W220: unbekannter Code im Filter

**Ursache:** `--no-warn` oder `no_warn` nennt einen Warnungscode, den es nicht gibt.

**Abhilfe:** Berichtige die Schreibweise.

So entsteht die Meldung:

```asm warnung code=W220 args=--no-warn,W21
        nop
```

So ist es richtig:

```asm args=--no-warn,W218
        nop
```

### W221: zweites `.else`

**Ursache:** Ein `.if` hat ein zweites `.else`, oder `.elseif` folgt auf `.else`. Der Zweig wird nie übersetzt.

**Abhilfe:** Fasse die Zweige zusammen oder ordne `.elseif` vor `.else`.

So entsteht die Meldung:

```asm warnung code=W221
.if 0
.else
        nop
.else
        brk
.endif
```

So ist es richtig:

```asm
.if 0
.else
        nop
.endif
```

### W222: veralteter Name

**Ursache:** Nur mit `--warn-deprecated`: eine Direktive wird unter ihrem alten Namen geschrieben.

**Abhilfe:** Nimm den Namen, den die Meldung nennt.

So entsteht die Meldung:

```asm warnung code=W222 roh args=--warn-deprecated
*= $c000
ziel:   rts
        .rta ziel
```

So ist es richtig:

```asm roh args=--warn-deprecated
*= $c000
ziel:   rts
        .word ziel - 1
```

### W223: `.pc =` setzt keine Adresse

**Ursache:** `.pc = …` legt nur einen Wert namens `.pc` an, der Code bleibt an der bisherigen Stelle.

**Abhilfe:** Nimm `.org` oder `*=`.

So entsteht die Meldung:

```asm warnung code=W223
.pc = $2000
        nop
```

So ist es richtig:

```asm
*= $2000
        nop
```
