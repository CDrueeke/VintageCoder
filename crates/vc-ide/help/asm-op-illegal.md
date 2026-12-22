# Undokumentierte Befehle (6502-Familie)

Diese Befehle hat der Hersteller nicht beschrieben, die NMOS-Prozessoren führen sie trotzdem aus. Mit `illegals = allow` im `.cpu`-Kopf übersetzt VCASM sie ohne Meldung, mit `illegals = warn` und ebenso ohne `.cpu`-Kopf mit der Warnung **W104**, mit `illegals = deny` gar nicht. Die Varianten `6510`, `7501`, `8502` und `sally` kennen sie; `nmos6502` und der 45GS02 lehnen sie ab.

Diese Seite wird aus den Befehlstabellen des Assemblers erzeugt. Sie zeigt damit genau das, was VCASM übersetzt.

Weitere Seiten: [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [Opcode-Matrizen](help:asm-op-matrix) und [Assembler](help:assembler).

Spalte „Zyklen“: `+1` bei Seitenüberschreitung, `+1/+2` bei genommenem Sprung (+2, wenn das Ziel in einer anderen Seite liegt), `–` ohne feste Angabe. Spalte „Flags“ nennt die betroffenen Flags: N Negativ, V Overflow, B Break, D Dezimalmodus, I Interrupt Disable, Z Null, C Carry, E Stackerweiterung (nur 45GS02).

## Übersicht

| Befehl | Bedeutung |
|---|---|
| `ALR` | AND, dann LSR (undokumentiert) |
| `ANC` | AND, Bit 7 nach Carry (undokumentiert) |
| `ARR` | AND, dann ROR (undokumentiert) |
| `AXS` | (A AND X) minus Operand nach X (undokumentiert) |
| `DCP` | DEC, dann CMP (undokumentiert) |
| `ISC` | INC, dann SBC (undokumentiert) |
| `JAM` | Prozessor bleibt stehen (undokumentiert) |
| `LAS` | Speicher AND Stackpointer nach A, X, SP (undokumentiert) |
| `LAX` | A und X laden (undokumentiert) |
| `LXA` | instabil: A und X laden (undokumentiert) |
| `NOP` | Keine Operation |
| `RLA` | ROL, dann AND (undokumentiert) |
| `RRA` | ROR, dann ADC (undokumentiert) |
| `SAX` | A AND X speichern (undokumentiert) |
| `SBC` | Subtraktion mit Borgen |
| `SHA` | instabil: A AND X AND (H+1) speichern (undokumentiert) |
| `SHX` | instabil: X AND (H+1) speichern (undokumentiert) |
| `SHY` | instabil: Y AND (H+1) speichern (undokumentiert) |
| `SLO` | ASL, dann ORA (undokumentiert) |
| `SRE` | LSR, dann EOR (undokumentiert) |
| `TAS` | instabil: A UND X nach SP, speichert zusätzlich A UND X UND (High-Byte + 1) (undokumentiert) |
| `XAA` | instabil: (A ODER chipabhängiger Wert) UND X UND Operand nach A (undokumentiert) |

## Formen im Einzelnen

### ALR

AND, dann LSR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Verknüpft A mit dem Operanden (UND) und schiebt A dann nach rechts, wie `and #` gefolgt von `lsr a`. N ist danach immer 0.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `alr #$nn` | `$4B` | 2 | 2 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt A, C)

**Beispiel:** Bit 0 ausblenden und halbieren

```asm
        lda $fb
        alr #$fe
```

### ANC

AND, Bit 7 nach Carry (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Verknüpft A mit dem Operanden (UND) und setzt zusätzlich das Carry auf den Wert von Bit 7 des Ergebnisses.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `anc #$nn` | `$0B` | 2 | 2 | NZC |
| Sofortwert (imm) | `anc #$nn` | `$2B` | 2 | 2 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Bit 7 des Ergebnisses gesetzt ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt A, C)

Die beiden Opcodes `$0B` und `$2B` wirken gleich; VCASM erzeugt `$0B`.

**Beispiel:** Bit 7 ins Carry holen

```asm
        lda $fb
        anc #$80
```

### ARR

AND, dann ROR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Verknüpft A mit dem Operanden (UND) und rotiert das Ergebnis dann nach rechts durch das Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `arr #$nn` | `$6B` | 2 | 2 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Bit 6 XOR Bit 5 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: Bit 6 des Ergebnisses

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A, C; schreibt A, C)

C und V entstehen nicht wie bei `ror`: C ist Bit 6, V ist Bit 6 XOR Bit 5 des Ergebnisses. Im Dezimalmodus verhält sich der Befehl anders, nutze ihn deshalb nur mit `cld`.

**Beispiel:** AND und Rotation in einem Schritt

```asm
        sec
        lda $fb
        arr #$ff
```

### AXS

(A AND X) minus Operand nach X (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Verknüpft A und X (UND), zieht den Operanden ab und legt das Ergebnis in X ab. Das Carry wirkt nicht als Eingang und zeigt wie bei `cmp` an, ob nicht geborgt werden musste.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `axs #$nn` | `$CB` | 2 | 2 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn kein Borgen nötig war

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A, X; schreibt X, C)

A bleibt unverändert, V ändert sich nicht, der Dezimalmodus spielt keine Rolle.

**Beispiel:** zählen mit Maske

```asm
        lda #$0f
        ldx $fb
        axs #$01
```

### DCP

DEC, dann CMP (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Zählt den Speicherwert um 1 herunter und vergleicht ihn anschließend mit A, wie `dec` gefolgt von `cmp`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `dcp ($nn,x)` | `$C3` | 2 | 8 | NZC |
| Zeropage (zp) | `dcp $nn` | `$C7` | 2 | 5 | NZC |
| Absolut (abs) | `dcp $nnnn` | `$CF` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `dcp ($nn),y` | `$D3` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `dcp $nn,x` | `$D7` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `dcp $nnnn,y` | `$DB` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `dcp $nnnn,x` | `$DF` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand; schreibt Operand, C)

**Beispiel:** herunterzählen und gleich vergleichen

```asm
        lda #$00
        dcp $fb
        beq fertig
fertig:
        rts
```

### ISC

INC, dann SBC (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Zählt den Speicherwert um 1 hoch und zieht ihn anschließend von A ab, wie `inc` gefolgt von `sbc`. Carry und Dezimalmodus wirken wie bei `sbc`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `isc ($nn,x)` | `$E3` | 2 | 8 | NVZC |
| Zeropage (zp) | `isc $nn` | `$E7` | 2 | 5 | NVZC |
| Absolut (abs) | `isc $nnnn` | `$EF` | 3 | 6 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `isc ($nn),y` | `$F3` | 2 | 8 | NVZC |
| Zeropage, X-indiziert (zpx) | `isc $nn,x` | `$F7` | 2 | 6 | NVZC |
| Absolut, Y-indiziert (aby) | `isc $nnnn,y` | `$FB` | 3 | 7 | NVZC |
| Absolut, X-indiziert (abx) | `isc $nnnn,x` | `$FF` | 3 | 7 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn kein Borgen nötig war

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand, C, D; schreibt A, Operand)

**Beispiel:** erhöhen und abziehen

```asm
        sec
        lda #100
        isc $fb
```

### JAM

Prozessor bleibt stehen (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Der Prozessor hält an und reagiert weder auf IRQ noch auf NMI. Nur ein Reset holt ihn zurück.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `jam` | `$02` | 1 | – | – |
| Implizit (imp) | `jam` | `$12` | 1 | – | – |
| Implizit (imp) | `jam` | `$22` | 1 | – | – |
| Implizit (imp) | `jam` | `$32` | 1 | – | – |
| Implizit (imp) | `jam` | `$42` | 1 | – | – |
| Implizit (imp) | `jam` | `$52` | 1 | – | – |
| Implizit (imp) | `jam` | `$62` | 1 | – | – |
| Implizit (imp) | `jam` | `$72` | 1 | – | – |
| Implizit (imp) | `jam` | `$92` | 1 | – | – |
| Implizit (imp) | `jam` | `$B2` | 1 | – | – |
| Implizit (imp) | `jam` | `$D2` | 1 | – | – |
| Implizit (imp) | `jam` | `$F2` | 1 | – | – |

**Flags:** keine

**Zugriff:** hält den Prozessor an

VCASM erzeugt für `jam` den Opcode `$02`; die übrigen elf Opcodes wirken gleich. Als „instabil“ ist `jam` hier nur eingeordnet, weil es den Prozessor anhält; der Halt selbst ist bei allen NMOS-Chips derselbe.

**Beispiel:** absichtlich anhalten (nur im Test)

```asm
        jam
```

### LAS

Speicher AND Stackpointer nach A, X, SP (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Verknüpft den Speicherwert mit dem Stackpointer (UND) und schreibt das Ergebnis nach A, X und in den Stackpointer.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `las $nnnn,y` | `$BB` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand, SP; schreibt A, X, SP)

Danach ist der Stackpointer in der Regel nicht mehr der alte. Nutze den Befehl nur, wenn du das beabsichtigst.

**Beispiel:** der Befehl ändert den Stackpointer

```asm
        ldy #0
        las $0400,y
```

### LAX

A und X laden (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Lädt denselben Wert gleichzeitig in A und X, wie `lda` und `ldx` in einem Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `lax ($nn,x)` | `$A3` | 2 | 6 | NZ |
| Zeropage (zp) | `lax $nn` | `$A7` | 2 | 3 | NZ |
| Absolut (abs) | `lax $nnnn` | `$AF` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `lax ($nn),y` | `$B3` | 2 | 5+1 | NZ |
| Zeropage, Y-indiziert (zpy) | `lax $nn,y` | `$B7` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `lax $nnnn,y` | `$BF` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand; schreibt A, X)

Die Sofortform mit demselben Verhalten gibt es nicht; `lxa #` ist instabil.

**Beispiel:** zwei Register mit einem Zugriff laden

```asm
        lax $fb
        sta $d020
        stx $d021
```

### LXA

instabil: A und X laden (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Verknüpft A mit einem chipabhängigen Wert (ODER), dann mit dem Operanden (UND), und schreibt das Ergebnis nach A und X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `lxa #$nn` | `$AB` | 2 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt A, X)

Der chipabhängige Wert hängt von Exemplar und Temperatur ab. Vorhersagbar ist das Ergebnis nur beim Operanden 0 (A und X werden 0) oder wenn A vorher `$FF` ist (A und X werden gleich dem Operanden).

**Beispiel:** Operand 0 ergibt sicher A = X = 0

```asm
        lxa #$00
```

### NOP

Keine Operation

Verhält sich auf den üblichen Chips gleich.

Weitere Opcodes, die nichts verändern. Die Formen mit Operand lesen den Operanden trotzdem.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `nop $nn` | `$04` | 2 | 3 | – |
| Absolut (abs) | `nop $nnnn` | `$0C` | 3 | 4 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$14` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$1A` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$1C` | 3 | 4+1 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$34` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$3A` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$3C` | 3 | 4+1 | – |
| Zeropage (zp) | `nop $nn` | `$44` | 2 | 3 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$54` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$5A` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$5C` | 3 | 4+1 | – |
| Zeropage (zp) | `nop $nn` | `$64` | 2 | 3 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$74` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$7A` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$7C` | 3 | 4+1 | – |
| Sofortwert (imm) | `nop #$nn` | `$80` | 2 | 2 | – |
| Sofortwert (imm) | `nop #$nn` | `$82` | 2 | 2 | – |
| Sofortwert (imm) | `nop #$nn` | `$89` | 2 | 2 | – |
| Sofortwert (imm) | `nop #$nn` | `$C2` | 2 | 2 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$D4` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$DA` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$DC` | 3 | 4+1 | – |
| Sofortwert (imm) | `nop #$nn` | `$E2` | 2 | 2 | – |
| Zeropage, X-indiziert (zpx) | `nop $nn,x` | `$F4` | 2 | 4 | – |
| Implizit (imp) | `nop` | `$FA` | 1 | 2 | – |
| Absolut, X-indiziert (abx) | `nop $nnnn,x` | `$FC` | 3 | 4+1 | – |

**Flags:** keine

**Zugriff:** liest den Operanden (liest Operand)

Ein Lesezugriff kann bei Hardwareregistern Wirkung haben. Mit `nop $nnnn` liest der Prozessor die Adresse also wirklich. Für `nop` ohne Operand erzeugt VCASM immer den dokumentierten Opcode `$EA`.

**Beispiel:** lesen ohne Ziel, zum Beispiel Zeit verbrauchen

```asm
        nop $d019
        nop $fb
        nop #$00
```

### RLA

ROL, dann AND (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Rotiert den Speicherwert nach links durch das Carry und verknüpft ihn anschließend mit A (UND), wie `rol` gefolgt von `and`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `rla ($nn,x)` | `$23` | 2 | 8 | NZC |
| Zeropage (zp) | `rla $nn` | `$27` | 2 | 5 | NZC |
| Absolut (abs) | `rla $nnnn` | `$2F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `rla ($nn),y` | `$33` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `rla $nn,x` | `$37` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `rla $nnnn,y` | `$3B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `rla $nnnn,x` | `$3F` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand, C; schreibt A, Operand, C)

**Beispiel:** rotieren und maskieren

```asm
        clc
        lda #$ff
        rla $fb
```

### RRA

ROR, dann ADC (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Rotiert den Speicherwert nach rechts durch das Carry und addiert ihn anschließend zu A, wie `ror` gefolgt von `adc`. Das Carry der Rotation ist das Eingangs-Carry der Addition.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `rra ($nn,x)` | `$63` | 2 | 8 | NVZC |
| Zeropage (zp) | `rra $nn` | `$67` | 2 | 5 | NVZC |
| Absolut (abs) | `rra $nnnn` | `$6F` | 3 | 6 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `rra ($nn),y` | `$73` | 2 | 8 | NVZC |
| Zeropage, X-indiziert (zpx) | `rra $nn,x` | `$77` | 2 | 6 | NVZC |
| Absolut, Y-indiziert (aby) | `rra $nnnn,y` | `$7B` | 3 | 7 | NVZC |
| Absolut, X-indiziert (abx) | `rra $nnnn,x` | `$7F` | 3 | 7 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1 bei einem Übertrag (vorzeichenlos über 255)

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand, C, D; schreibt A, Operand, C)

Im Dezimalmodus rechnet der Additionsteil wie `adc` in BCD.

**Beispiel:** rotieren und addieren

```asm
        clc
        lda #$00
        rra $fb
```

### SAX

A AND X speichern (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Speichert A UND X im Speicher. A, X und die Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sax ($nn,x)` | `$83` | 2 | 6 | – |
| Zeropage (zp) | `sax $nn` | `$87` | 2 | 3 | – |
| Absolut (abs) | `sax $nnnn` | `$8F` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `sax $nn,y` | `$97` | 2 | 4 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest A, X; schreibt Operand)

**Beispiel:** nur die gemeinsamen Bits ablegen

```asm
        lda #$f0
        ldx #$3c
        sax $fb
```

### SBC

Subtraktion mit Borgen

Verhält sich auf den üblichen Chips gleich.

Zweiter Opcode (`$EB`) mit derselben Wirkung wie `sbc #`. VCASM erzeugt für `sbc #` immer den dokumentierten Opcode `$E9`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `sbc #$nn` | `$EB` | 2 | 2 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn kein Borgen nötig war

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A, C, D; schreibt A)

**Beispiel:** die Schreibweise ergibt den dokumentierten Opcode

```asm
        sec
        lda $fb
        sbc #1
```

### SHA

instabil: A AND X AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Speichert A UND X UND (High-Byte der Zieladresse + 1).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, Y-nachindiziert (izy) | `sha ($nn),y` | `$93` | 2 | 6 | – |
| Absolut, Y-indiziert (aby) | `sha $nnnn,y` | `$9F` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest A, X; schreibt Operand)

Überschreitet der Index eine Seitengrenze oder hält die Hardware den Prozessor im Befehl an (DMA), kommt ein anderer Wert oder eine andere Adresse heraus. Nicht für zuverlässigen Code verwenden.

**Beispiel:** Ziel ohne Seitenüberschreitung wählen

```asm
        ldy #0
        sha $0400,y
```

### SHX

instabil: X AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Speichert X UND (High-Byte der Zieladresse + 1).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `shx $nnnn,y` | `$9E` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest X; schreibt Operand)

Für Seitenüberschreitung und DMA gilt dasselbe wie bei `sha`.

**Beispiel:** Ziel ohne Seitenüberschreitung wählen

```asm
        ldy #0
        shx $0400,y
```

### SHY

instabil: Y AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Speichert Y UND (High-Byte der Zieladresse + 1).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, X-indiziert (abx) | `shy $nnnn,x` | `$9C` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest Y; schreibt Operand)

Für Seitenüberschreitung und DMA gilt dasselbe wie bei `sha`.

**Beispiel:** Ziel ohne Seitenüberschreitung wählen

```asm
        ldx #0
        shy $0400,x
```

### SLO

ASL, dann ORA (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Schiebt den Speicherwert nach links und verknüpft ihn anschließend mit A (ODER), wie `asl` gefolgt von `ora`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `slo ($nn,x)` | `$03` | 2 | 8 | NZC |
| Zeropage (zp) | `slo $nn` | `$07` | 2 | 5 | NZC |
| Absolut (abs) | `slo $nnnn` | `$0F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `slo ($nn),y` | `$13` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `slo $nn,x` | `$17` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `slo $nnnn,y` | `$1B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `slo $nnnn,x` | `$1F` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand; schreibt A, Operand, C)

**Beispiel:** verdoppeln und übernehmen

```asm
        lda #$00
        slo $fb
```

### SRE

LSR, dann EOR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

Schiebt den Speicherwert nach rechts und verknüpft ihn anschließend mit A (exklusives ODER), wie `lsr` gefolgt von `eor`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sre ($nn,x)` | `$43` | 2 | 8 | NZC |
| Zeropage (zp) | `sre $nn` | `$47` | 2 | 5 | NZC |
| Absolut (abs) | `sre $nnnn` | `$4F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `sre ($nn),y` | `$53` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `sre $nn,x` | `$57` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `sre $nnnn,y` | `$5B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `sre $nnnn,x` | `$5F` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand; schreibt A, Operand, C)

**Beispiel:** halbieren und verknüpfen

```asm
        lda #$00
        sre $fb
```

### TAS

instabil: A UND X nach SP, speichert zusätzlich A UND X UND (High-Byte + 1) (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Setzt den Stackpointer auf A UND X und speichert diesen Wert UND (High-Byte der Zieladresse + 1).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `tas $nnnn,y` | `$9B` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest A, X; schreibt SP, Operand)

Er überschreibt den Stackpointer. Für Seitenüberschreitung und DMA gilt dasselbe wie bei `sha`.

**Beispiel:** der Befehl ändert den Stackpointer

```asm
        ldy #0
        tas $0400,y
```

### XAA

instabil: (A ODER chipabhängiger Wert) UND X UND Operand nach A (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

Verknüpft A mit einem chipabhängigen Wert (ODER), dann mit X und dem Operanden (UND), und schreibt das Ergebnis nach A.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `xaa #$nn` | `$8B` | 2 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A, X; schreibt A)

Der chipabhängige Wert hängt von Exemplar und Temperatur ab. Vorhersagbar ist das Ergebnis nur, wenn A vorher `$FF` ist (dann X UND Operand) oder wenn X oder der Operand 0 ist. Für zuverlässigen Code ungeeignet.

**Beispiel:** mit A = $FF ergibt sich X UND Operand

```asm
        lda #$ff
        ldx #$0f
        xaa #$3c
```
