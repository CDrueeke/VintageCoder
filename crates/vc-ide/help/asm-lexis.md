# Assembler: Quelltext und Lexik

**Lexik** heißt: aus welchen Zeichen ein Programm besteht und wie der Assembler sie zu Wörtern zusammensetzt. Die Regeln hier gelten für jede Zeile.

## Die Datei

Quelltext ist reiner Text, am besten in **UTF-8 ohne BOM** mit dem Zeilenende LF. So speichert die Entwicklungsumgebung. Beim Lesen sind auch eine BOM, die Zeilenenden CR LF und CR und Dateien in Windows-1252 erlaubt. UTF-16 wird als Binärdatei abgelehnt.

Die Endung ist üblicherweise `.asm`, für eingebundene Teile auch `.inc`.

## Eine Zeile

```text
[label:]  [befehl oder direktive  [operand]]  [; kommentar]
```

- Auf einer Zeile steht höchstens **ein** Label und **ein** Befehl. Einen Trenner für mehrere Befehle gibt es nicht.
- Eine Fortsetzungszeile gibt es nicht; jede Zeile ist für sich vollständig.
- Die Einrückung ist frei. Leerzeichen und Tabulatoren sind gleich viel wert.
- Zwischen Befehl und Operand muss mindestens ein Leerzeichen stehen: `lda#5` ist ein unbekannter Befehl (**E205**).
- Direktiven beginnen mit einem Punkt. `{` und `}` öffnen und schließen einen [Scope](help:asm-macros); hinter `{` darf nichts mehr stehen.

```asm
start:  lda #5          ; Label, Befehl, Operand, Kommentar
        sta $d020       // auch so geht ein Kommentar
loop:dex                ; nach dem Doppelpunkt ist kein Leerzeichen nötig
        bne loop
;= a9 05 8d 20 d0 ca d0 fd
```

## Kommentare

Ein Kommentar beginnt mit `;` oder `//` und reicht bis zum Zeilenende. Innerhalb von Anführungszeichen sind beide Zeichen normaler Text. Blockkommentare wie `/* … */` gibt es nicht.

```asm
        .byte "a;b//c"  ; fünf Zeichen Text und ein Semikolon
;= 61 3b 62 2f 2f 63
```

## Namen

Namen von Labels, Konstanten, Variablen und Makros bestehen aus Buchstaben, Ziffern, `_` und `.`. Sie beginnen nicht mit einer Ziffer. Auch Buchstaben wie `ä` oder `é` sind erlaubt; für Quelltext, den andere lesen, sind `a` bis `z` die sichere Wahl.

| Was | Groß-/Kleinschreibung |
|---|---|
| Befehle (`lda` = `LDA`) | egal |
| Direktiven (`.byte` = `.BYTE`) | egal |
| Makronamen | egal |
| eingebaute Funktionen (`abs` = `ABS`) | egal |
| Labels, Konstanten, Variablen, eigene Funktionen | **wird unterschieden** |

```asm
start:  nop
Start:  nop
        jmp Start           ; nicht dasselbe Label wie start
;= ea ea 4c 01 c0
```

Ein Punkt am Anfang macht aus einem Label ein **lokales** Label, ein Punkt in der Mitte trennt Scope und Name (`init.loop`), siehe [Labels und Scopes](help:asm-macros). Der Name eines Befehls ist als Label erlaubt, wenn der Doppelpunkt folgt (`lda:`); verwirrend ist es trotzdem.

Die Namen `a` und `q` haben eine Sonderrolle: als Operand bedeutet `a` das Register A. Ein Label namens `a` kann also nicht als Operand von Befehlen ohne Akkumulator-Form stehen (**E206**). Dasselbe gilt für `q` auf dem 45GS02 (MEGA65). Auf den anderen CPUs gibt es kein Q-Register: dort ist `q` ein gewöhnlicher Name, `asl q` meint also die Adresse `q`. Ist kein `q` definiert, meldet der Assembler **E206**.

```asm fehler
a = 1
 lda a
```

```text
error[E206]: „a“ ist hier das Register A
```

## Zuweisungen

`name = ausdruck` steht allein auf der Zeile (ohne Label davor) und definiert eine Konstante. Derselbe Name darf mit demselben Wert ein zweites Mal definiert werden, mit einem anderen Wert meldet der Assembler **E204**. `*= adresse` setzt den Program Counter, ist also eine andere Schreibweise für `.org`.

Die zusammengesetzten Formen `+= -= *= /= %= &= |= ^= <<= >>=` sind für Variablen aus `.var` gedacht, siehe [Direktiven](help:asm-directives):

```asm
.var n = 3
n += 2
n <<= 1
        .byte n
;= 0a
```

## Zahlen und Zeichen

Die Schreibweisen für Zahlen (`255`, `$ff`, `0xff`, `%1010`, Kommazahlen) stehen bei [Ausdrücke](help:asm-expr). Eine führende Null macht eine Zahl **nicht** oktal: `010` ist zehn.

Ein Zeichen in einfachen Anführungszeichen ist eine Zahl, nämlich sein Unicode-Codepunkt. Für ASCII-Zeichen ist das der ASCII-Wert.

```asm
        .byte 'a', ';', '"', '''
;= 61 3b 22 27
```

## Zeichenketten

Zeichenketten stehen in doppelten Anführungszeichen und kommen nur bei Daten- und Textdirektiven vor, nicht in Ausdrücken. Sie enthalten **keine** Fluchtfolgen: `"\n"` sind die zwei Zeichen `\` und `n`. Ein Anführungszeichen selbst schreibst du als Zahl 34. Steht eines in der Kette (`"a""b"`, oder `"a" "b"` ohne Komma), meldet der Assembler **E208**.

```asm
        .byte "sag ", 34, "a\n", 34
;= 73 61 67 20 22 61 5c 6e 22
```

Zeichen außerhalb von ASCII werden in `.byte` als ihre UTF-8-Bytes abgelegt, `ä` ergibt also zwei Bytes. Für die Zeichensätze der Rechner und Steuerzeichen wie `{clr}` gibt es die [Textdirektiven](help:asm-text).

## Operanden und Kommas

Mehrere Werte trennst du mit Kommas. Kommas in Klammern oder in Anführungszeichen trennen nicht. Ein Komma am Zeilenende ist ein Fehler (**E202**). Die Formen der Befehlsoperanden beschreibt [Adressierungsarten](help:assembler).

```asm
        .byte 1, max(2, 3), "x,y"
;= 01 03 78 2c 79
```

Siehe auch: [Ausdrücke](help:asm-expr), [Direktiven](help:asm-directives), [Fehler und Warnungen](help:asm-errors).
