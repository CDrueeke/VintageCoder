# Befehle der 6502-Familie

Die 56 dokumentierten Befehle der 6502-Familie. Sie gelten für 6502, 6510 (C64), 8502 (C128), 7501/8501 (Plus/4, C16) und Sally (Atari) mit denselben Opcodes, Längen und Zyklen.

Diese Seite wird aus den Befehlstabellen des Assemblers erzeugt. Sie zeigt damit genau das, was VCASM übersetzt.

Weitere Seiten: [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [Opcode-Matrizen](help:asm-op-matrix) und [Assembler](help:assembler).

Spalte „Zyklen“: `+1` bei Seitenüberschreitung, `+1/+2` bei genommenem Sprung (+2, wenn das Ziel in einer anderen Seite liegt), `–` ohne feste Angabe. Spalte „Flags“ nennt die betroffenen Flags: N Negativ, V Overflow, B Break, D Dezimalmodus, I Interrupt Disable, Z Null, C Carry, E Stackerweiterung (nur 45GS02).

## Übersicht

| Befehl | Bedeutung |
|---|---|
| `ADC` | Addition mit Carry |
| `AND` | UND mit Akkumulator |
| `ASL` | Arithmetisch links schieben |
| `BCC` | Verzweigen, wenn Carry gelöscht |
| `BCS` | Verzweigen, wenn Carry gesetzt |
| `BEQ` | Verzweigen, wenn gleich (Z=1) |
| `BIT` | Bits testen |
| `BMI` | Verzweigen, wenn negativ |
| `BNE` | Verzweigen, wenn ungleich (Z=0) |
| `BPL` | Verzweigen, wenn positiv |
| `BRK` | Software-Interrupt |
| `BVC` | Verzweigen, wenn kein Overflow |
| `BVS` | Verzweigen bei Overflow |
| `CLC` | Carry löschen |
| `CLD` | Dezimalmodus aus |
| `CLI` | Interrupts freigeben |
| `CLV` | Overflow löschen |
| `CMP` | Akkumulator vergleichen |
| `CPX` | X-Register vergleichen |
| `CPY` | Y-Register vergleichen |
| `DEC` | Speicher dekrementieren |
| `DEX` | X dekrementieren |
| `DEY` | Y dekrementieren |
| `EOR` | Exklusiv-ODER mit Akkumulator |
| `INC` | Speicher inkrementieren |
| `INX` | X inkrementieren |
| `INY` | Y inkrementieren |
| `JMP` | Sprung |
| `JSR` | Unterprogramm aufrufen |
| `LDA` | Akkumulator laden |
| `LDX` | X-Register laden |
| `LDY` | Y-Register laden |
| `LSR` | Logisch rechts schieben |
| `NOP` | Keine Operation |
| `ORA` | ODER mit Akkumulator |
| `PHA` | Akkumulator auf den Stack |
| `PHP` | Statusregister auf den Stack |
| `PLA` | Akkumulator vom Stack |
| `PLP` | Statusregister vom Stack |
| `ROL` | Rotieren links |
| `ROR` | Rotieren rechts |
| `RTI` | Rückkehr vom Interrupt |
| `RTS` | Rückkehr vom Unterprogramm |
| `SBC` | Subtraktion mit Borgen |
| `SEC` | Carry setzen |
| `SED` | Dezimalmodus an |
| `SEI` | Interrupts sperren |
| `STA` | Akkumulator speichern |
| `STX` | X-Register speichern |
| `STY` | Y-Register speichern |
| `TAX` | A nach X |
| `TAY` | A nach Y |
| `TSX` | Stackpointer nach X |
| `TXA` | X nach A |
| `TXS` | X nach Stackpointer |
| `TYA` | Y nach A |

## Formen im Einzelnen

### ADC

Addition mit Carry

Addiert den Operanden und das Carry zum Akkumulator. Das Ergebnis steht in A.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `adc ($nn,x)` | `$61` | 2 | 6 | NVZC |
| Zeropage (zp) | `adc $nn` | `$65` | 2 | 3 | NVZC |
| Sofortwert (imm) | `adc #$nn` | `$69` | 2 | 2 | NVZC |
| Absolut (abs) | `adc $nnnn` | `$6D` | 3 | 4 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `adc ($nn),y` | `$71` | 2 | 5+1 | NVZC |
| Zeropage, X-indiziert (zpx) | `adc $nn,x` | `$75` | 2 | 4 | NVZC |
| Absolut, Y-indiziert (aby) | `adc $nnnn,y` | `$79` | 3 | 4+1 | NVZC |
| Absolut, X-indiziert (abx) | `adc $nnnn,x` | `$7D` | 3 | 4+1 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1 bei einem Übertrag (vorzeichenlos über 255)

**Zugriff:** liest den Operanden (liest A, Operand, C, D; schreibt A)

Eine Addition ohne Carry gibt es nicht: setze vorher `clc`. Im Dezimalmodus (`sed`) rechnet `adc` mit gepackten BCD-Zahlen; N, V und Z sind dann auf NMOS-Prozessoren nicht verlässlich.

**Beispiel:** 16 zu einem Wert in der Zeropage addieren

```asm
        clc
        lda $fb
        adc #16
        sta $fb
```

### AND

UND mit Akkumulator

Verknüpft den Akkumulator bitweise mit UND mit dem Operanden. Ein Bit bleibt nur 1, wenn es in beiden 1 ist.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `and ($nn,x)` | `$21` | 2 | 6 | NZ |
| Zeropage (zp) | `and $nn` | `$25` | 2 | 3 | NZ |
| Sofortwert (imm) | `and #$nn` | `$29` | 2 | 2 | NZ |
| Absolut (abs) | `and $nnnn` | `$2D` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `and ($nn),y` | `$31` | 2 | 5+1 | NZ |
| Zeropage, X-indiziert (zpx) | `and $nn,x` | `$35` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `and $nnnn,y` | `$39` | 3 | 4+1 | NZ |
| Absolut, X-indiziert (abx) | `and $nnnn,x` | `$3D` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest A, Operand; schreibt A)

**Beispiel:** ein einzelnes Bit löschen (hier Bit 7)

```asm
        lda $d011
        and #$7f
        sta $d011
```

### ASL

Arithmetisch links schieben

Schiebt den Wert um ein Bit nach links. Bit 0 wird 0, das bisherige Bit 7 landet im Carry. Ohne Carry ist das eine Multiplikation mit 2.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `asl $nn` | `$06` | 2 | 5 | NZC |
| Akkumulator (acc) | `asl a` | `$0A` | 1 | 2 | NZC |
| Absolut (abs) | `asl $nnnn` | `$0E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand, C)

Auf Speicher ist `asl` ein Read-Modify-Write-Befehl: NMOS-Prozessoren schreiben erst den alten und dann den neuen Wert. Bei Hardwareregistern wirkt jeder der beiden Schreibzugriffe.

**Beispiel:** einen Wert mit 4 multiplizieren

```asm
        lda $fb
        asl a
        asl a
        sta $fc
```

### BCC

Verzweigen, wenn Carry gelöscht

Verzweigt, wenn das Carry gelöscht ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcc ziel` | `$90` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest C; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** 16-Bit-Zähler erhöhen: High-Byte nur bei Übertrag

```asm
        clc
        lda $fb
        adc #1
        bcc fertig
        inc $fc
fertig:
        rts
```

### BCS

Verzweigen, wenn Carry gesetzt

Verzweigt, wenn das Carry gesetzt ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcs ziel` | `$B0` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest C; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** auf eine Rasterzeile ab 100 reagieren

```asm
        lda $d012
        cmp #100
        bcs unten
        lda #0
unten:
        rts
```

### BEQ

Verzweigen, wenn gleich (Z=1)

Verzweigt, wenn Z gesetzt ist (Ergebnis gleich 0 oder Werte gleich), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `beq ziel` | `$F0` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest Z; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** nur zählen, solange der Wert nicht 10 ist

```asm
        lda $fb
        cmp #10
        beq zehn
        inc $fb
zehn:
        rts
```

### BIT

Bits testen

Prüft Bits, ohne A oder den Speicher zu ändern. N und V kommen aus Bit 7 und Bit 6 des Speicherwerts; Z zeigt, ob A und Speicherwert gemeinsame Bits haben.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `bit $nn` | `$24` | 2 | 3 | NVZ |
| Absolut (abs) | `bit $nnnn` | `$2C` | 3 | 4 | NVZ |

**Flags:** N: Bit 7 des Speicherwerts; V: Bit 6 des Speicherwerts; Z: 1, wenn die UND-Verknüpfung mit A 0 ergibt

**Zugriff:** liest den Operanden (liest A, Operand)

**Beispiel:** ein Interrupt-Bit mit einer Maske abfragen

```asm
        lda #$01
        bit $dc0d
        beq keiner
        inc $fb
keiner:
        rts
```

### BMI

Verzweigen, wenn negativ

Verzweigt, wenn N gesetzt ist (Bit 7 des Ergebnisses ist 1), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bmi ziel` | `$30` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest N; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** Bit 7 eines Registers prüfen

```asm
        bit $d019
        bmi interrupt
        rts
interrupt:
        rts
```

### BNE

Verzweigen, wenn ungleich (Z=0)

Verzweigt, wenn Z gelöscht ist (Ergebnis ungleich 0 oder Werte verschieden), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bne ziel` | `$D0` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest Z; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** Schleife mit zehn Durchläufen

```asm
        ldx #10
schleife:
        dex
        bne schleife
        rts
```

### BPL

Verzweigen, wenn positiv

Verzweigt, wenn N gelöscht ist (Bit 7 des Ergebnisses ist 0), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bpl ziel` | `$10` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest N; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** 40 Zeichen rückwärts schreiben

```asm
        ldy #39
        lda #$20
schleife:
        sta $0400,y
        dey
        bpl schleife
```

### BRK

Software-Interrupt

Software-Interrupt: legt die Adresse zwei Bytes hinter dem Befehl und den Status mit gesetztem B-Bit auf den Stack, sperrt den IRQ und springt über den Vektor `$FFFE`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `brk` | `$00` | 1 | 7 | BI |

**Flags:** B: 1 in der auf den Stack gelegten Kopie; I: wird gesetzt

**Zugriff:** legt Program Counter und Status auf den Stack und springt über den Vektor (liest PC, P; schreibt PC, SP, I)

Das B-Bit steht nur in der Kopie auf dem Stack. So unterscheidet die Interrupt-Routine `brk` von einem echten IRQ.

**Beispiel:** Aufruf eines Debuggers oder Monitors; das Byte hinter `brk` wird beim Rücksprung übersprungen

```asm
        lda #$01
        brk
        nop
        rts
```

### BVC

Verzweigen, wenn kein Overflow

Verzweigt, wenn V gelöscht ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvc ziel` | `$50` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest V; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** nur bei Overflow zusätzlich zählen

```asm
        clc
        lda #$50
        adc #$10
        bvc ohne
        inc $fb
ohne:
        rts
```

### BVS

Verzweigen bei Overflow

Verzweigt, wenn V gesetzt ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvs ziel` | `$70` | 2 | 2+1/+2 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest V; schreibt PC)

Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl. Weiter entfernte Ziele erreichst du mit dem umgekehrten Sprung über ein `jmp`; mit `.branchlong auto` erledigt VCASM das selbst (Warnung W203).

**Beispiel:** Bit 6 eines Werts prüfen

```asm
        bit $fb
        bvs gesetzt
        rts
gesetzt:
        rts
```

### CLC

Carry löschen

Löscht das Carry, vor allem vor einer Addition.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clc` | `$18` | 1 | 2 | C |

**Flags:** C: wird gelöscht

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt C)

**Beispiel:** zwei Werte addieren

```asm
        clc
        lda $fb
        adc $fc
        sta $fd
```

### CLD

Dezimalmodus aus

Schaltet den Dezimalmodus aus; `adc` und `sbc` rechnen danach binär.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cld` | `$D8` | 1 | 2 | D |

**Flags:** D: wird gelöscht

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt D)

**Beispiel:** Anfang eines Programms: Zustand des Prozessors festlegen

```asm
        sei
        cld
        ldx #$ff
        txs
```

### CLI

Interrupts freigeben

Gibt den IRQ frei. Der NMI ist davon nie betroffen.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cli` | `$58` | 1 | 2 | I |

**Flags:** I: wird gelöscht

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt I)

**Beispiel:** IRQ-Vektor des C64 umstellen

```asm
        sei
        lda #<irq
        sta $0314
        lda #>irq
        sta $0315
        cli
        rts
irq:
        jmp $ea31
```

### CLV

Overflow löschen

Löscht das Overflow-Flag. Einen Befehl zum Setzen von V gibt es nicht.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clv` | `$B8` | 1 | 2 | V |

**Flags:** V: wird gelöscht

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt V)

**Beispiel:** unbedingter Sprung mit relativem Ziel

```asm
        clv
        bvc immer
        nop
immer:
        rts
```

### CMP

Akkumulator vergleichen

Vergleicht den Akkumulator mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `cmp ($nn,x)` | `$C1` | 2 | 6 | NZC |
| Zeropage (zp) | `cmp $nn` | `$C5` | 2 | 3 | NZC |
| Sofortwert (imm) | `cmp #$nn` | `$C9` | 2 | 2 | NZC |
| Absolut (abs) | `cmp $nnnn` | `$CD` | 3 | 4 | NZC |
| Indirekt, Y-nachindiziert (izy) | `cmp ($nn),y` | `$D1` | 2 | 5+1 | NZC |
| Zeropage, X-indiziert (zpx) | `cmp $nn,x` | `$D5` | 2 | 4 | NZC |
| Absolut, Y-indiziert (aby) | `cmp $nnnn,y` | `$D9` | 3 | 4+1 | NZC |
| Absolut, X-indiziert (abx) | `cmp $nnnn,x` | `$DD` | 3 | 4+1 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

**Zugriff:** liest den Operanden (liest A, Operand)

V bleibt unverändert. Ein Vergleich vorzeichenbehafteter Zahlen braucht deshalb `sec`/`sbc` und die Auswertung von N und V.

**Beispiel:** Rasterzeile unter 50 erkennen

```asm
        lda $d012
        cmp #50
        bcc oben
        inc $fb
oben:
        rts
```

### CPX

X-Register vergleichen

Vergleicht das X-Register mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpx $nn` | `$E4` | 2 | 3 | NZC |
| Absolut (abs) | `cpx $nnnn` | `$EC` | 3 | 4 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

**Zugriff:** liest den Operanden (liest X, Operand)

**Beispiel:** 40 Bytes kopieren

```asm
        ldx #0
schleife:
        lda $0400,x
        sta $0500,x
        inx
        cpx #40
        bne schleife
```

### CPY

Y-Register vergleichen

Vergleicht das Y-Register mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpy $nn` | `$C4` | 2 | 3 | NZC |
| Absolut (abs) | `cpy $nnnn` | `$CC` | 3 | 4 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

**Zugriff:** liest den Operanden (liest Y, Operand)

**Beispiel:** 16 Bytes kopieren

```asm
        ldy #0
schleife:
        lda $0400,y
        sta $0500,y
        iny
        cpy #16
        bne schleife
```

### DEC

Speicher dekrementieren

Zieht 1 vom Speicherwert ab. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `dec $nn` | `$C6` | 2 | 5 | NZ |
| Absolut (abs) | `dec $nnnn` | `$CE` | 3 | 6 | NZ |
| Zeropage, X-indiziert (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand)

Auf Speicher ist `dec` ein Read-Modify-Write-Befehl, NMOS-Prozessoren schreiben zweimal.

**Beispiel:** 16-Bit-Zähler herunterzählen

```asm
        dec $fb
        bne weiter
        dec $fc
weiter:
        rts
```

### DEX

X dekrementieren

Zählt X um 1 herunter. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dex` | `$CA` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest X; schreibt X)

**Beispiel:** rückwärts über eine Tabelle laufen

```asm
        ldx #9
schleife:
        lda $0400,x
        sta $0500,x
        dex
        bpl schleife
```

### DEY

Y dekrementieren

Zählt Y um 1 herunter. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dey` | `$88` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Y; schreibt Y)

**Beispiel:** Zeichen rückwärts löschen

```asm
        lda #$20
        ldy #39
schleife:
        sta $0400,y
        dey
        bpl schleife
```

### EOR

Exklusiv-ODER mit Akkumulator

Verknüpft den Akkumulator bitweise mit exklusivem ODER mit dem Operanden. Ein Bit wird 1, wenn es genau in einem von beiden 1 ist; mit `eor #$ff` kehrst du alle Bits um.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `eor ($nn,x)` | `$41` | 2 | 6 | NZ |
| Zeropage (zp) | `eor $nn` | `$45` | 2 | 3 | NZ |
| Sofortwert (imm) | `eor #$nn` | `$49` | 2 | 2 | NZ |
| Absolut (abs) | `eor $nnnn` | `$4D` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `eor ($nn),y` | `$51` | 2 | 5+1 | NZ |
| Zeropage, X-indiziert (zpx) | `eor $nn,x` | `$55` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `eor $nnnn,y` | `$59` | 3 | 4+1 | NZ |
| Absolut, X-indiziert (abx) | `eor $nnnn,x` | `$5D` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest A, Operand; schreibt A)

**Beispiel:** Farbbits umschalten

```asm
        lda $d020
        eor #$07
        sta $d020
```

### INC

Speicher inkrementieren

Zählt den Speicherwert um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `inc $nn` | `$E6` | 2 | 5 | NZ |
| Absolut (abs) | `inc $nnnn` | `$EE` | 3 | 6 | NZ |
| Zeropage, X-indiziert (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand)

Auf Speicher ist `inc` ein Read-Modify-Write-Befehl, NMOS-Prozessoren schreiben zweimal.

**Beispiel:** 16-Bit-Zeiger weiterstellen

```asm
        inc $fb
        bne weiter
        inc $fc
weiter:
        rts
```

### INX

X inkrementieren

Zählt X um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inx` | `$E8` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest X; schreibt X)

**Beispiel:** Speicher ab einer Adresse füllen

```asm
        ldx #0
        lda #$20
schleife:
        sta $0400,x
        inx
        bne schleife
```

### INY

Y inkrementieren

Zählt Y um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `iny` | `$C8` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Y; schreibt Y)

**Beispiel:** Bytes über einen Zeiger lesen

```asm
        ldy #0
schleife:
        lda ($fb),y
        beq ende
        iny
        bne schleife
ende:
        rts
```

### JMP

Sprung

Setzt den Programmablauf an der Zieladresse fort. Die indirekte Form `($nnnn)` holt die Zieladresse aus dem Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jmp $nnnn` | `$4C` | 3 | 3 | – |
| Indirekt (ind) | `jmp ($nnnn)` | `$6C` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** setzt den Program Counter (schreibt PC)

Auf NMOS-Prozessoren liest `jmp ($xxFF)` das High-Byte aus `$xx00` derselben Seite statt aus der nächsten. Lege einen Vektor deshalb nie auf eine Adresse, die auf `$FF` endet.

**Beispiel:** endlos die Rahmenfarbe ändern

```asm
start:
        inc $d020
        jmp start
```

### JSR

Unterprogramm aufrufen

Ruft ein Unterprogramm auf. Vorher legt der Befehl die Rücksprungadresse minus 1 auf den Stack (erst High-, dann Low-Byte).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jsr $nnnn` | `$20` | 3 | 6 | – |

**Flags:** keine

**Zugriff:** legt die Rücksprungadresse auf den Stack und springt (liest PC, SP; schreibt SP, PC)

**Beispiel:** Unterprogramm aufrufen

```asm
        jsr unter
        rts
unter:
        lda #0
        rts
```

### LDA

Akkumulator laden

Lädt den Akkumulator mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `lda ($nn,x)` | `$A1` | 2 | 6 | NZ |
| Zeropage (zp) | `lda $nn` | `$A5` | 2 | 3 | NZ |
| Sofortwert (imm) | `lda #$nn` | `$A9` | 2 | 2 | NZ |
| Absolut (abs) | `lda $nnnn` | `$AD` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `lda ($nn),y` | `$B1` | 2 | 5+1 | NZ |
| Zeropage, X-indiziert (zpx) | `lda $nn,x` | `$B5` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `lda $nnnn,y` | `$B9` | 3 | 4+1 | NZ |
| Absolut, X-indiziert (abx) | `lda $nnnn,x` | `$BD` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand; schreibt A)

**Beispiel:** Rahmenfarbe setzen

```asm
        lda #$01
        sta $d020
```

### LDX

X-Register laden

Lädt das X-Register mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zeropage (zp) | `ldx $nn` | `$A6` | 2 | 3 | NZ |
| Absolut (abs) | `ldx $nnnn` | `$AE` | 3 | 4 | NZ |
| Zeropage, Y-indiziert (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ldx $nnnn,y` | `$BE` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand; schreibt X)

**Beispiel:** Stack einrichten

```asm
        ldx #$ff
        txs
```

### LDY

Y-Register laden

Lädt das Y-Register mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zeropage (zp) | `ldy $nn` | `$A4` | 2 | 3 | NZ |
| Absolut (abs) | `ldy $nnnn` | `$AC` | 3 | 4 | NZ |
| Zeropage, X-indiziert (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldy $nnnn,x` | `$BC` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand; schreibt Y)

**Beispiel:** über einen Zeiger lesen

```asm
        ldy #0
        lda ($fb),y
```

### LSR

Logisch rechts schieben

Schiebt den Wert um ein Bit nach rechts. Bit 7 wird 0, das bisherige Bit 0 landet im Carry. Ohne Carry ist das eine Division durch 2.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsr $nn` | `$46` | 2 | 5 | NZC |
| Akkumulator (acc) | `lsr a` | `$4A` | 1 | 2 | NZC |
| Absolut (abs) | `lsr $nnnn` | `$4E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

**Flags:** N: wird gelöscht; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand, C)

Auf Speicher ist `lsr` ein Read-Modify-Write-Befehl, NMOS-Prozessoren schreiben zweimal. N ist danach immer 0.

**Beispiel:** die oberen vier Bits nach unten holen

```asm
        lda $fb
        lsr a
        lsr a
        lsr a
        lsr a
        sta $fc
```

### NOP

Keine Operation

Tut nichts außer Zeit zu verbrauchen.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `nop` | `$EA` | 1 | 2 | – |

**Flags:** keine

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher

**Beispiel:** kurze Verzögerung

```asm
        sei
        nop
        nop
        cli
```

### ORA

ODER mit Akkumulator

Verknüpft den Akkumulator bitweise mit ODER mit dem Operanden. Ein Bit wird 1, wenn es in mindestens einem von beiden 1 ist.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `ora ($nn,x)` | `$01` | 2 | 6 | NZ |
| Zeropage (zp) | `ora $nn` | `$05` | 2 | 3 | NZ |
| Sofortwert (imm) | `ora #$nn` | `$09` | 2 | 2 | NZ |
| Absolut (abs) | `ora $nnnn` | `$0D` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `ora ($nn),y` | `$11` | 2 | 5+1 | NZ |
| Zeropage, X-indiziert (zpx) | `ora $nn,x` | `$15` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ora $nnnn,y` | `$19` | 3 | 4+1 | NZ |
| Absolut, X-indiziert (abx) | `ora $nnnn,x` | `$1D` | 3 | 4+1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest A, Operand; schreibt A)

**Beispiel:** ein einzelnes Bit setzen (hier Bit 4)

```asm
        lda $d011
        ora #$10
        sta $d011
```

### PHA

Akkumulator auf den Stack

Legt den Akkumulator auf den Stack.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pha` | `$48` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest A, SP; schreibt SP)

**Beispiel:** A über einen Unterprogrammaufruf retten

```asm
        pha
        jsr unter
        pla
        rts
unter:
        rts
```

### PHP

Statusregister auf den Stack

Legt das Statusregister auf den Stack. In der abgelegten Kopie sind das B-Bit und Bit 5 gesetzt.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `php` | `$08` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest P, SP; schreibt SP)

**Beispiel:** Interrupt-Zustand sichern und wiederherstellen

```asm
        php
        sei
        inc $d020
        plp
        rts
```

### PLA

Akkumulator vom Stack

Holt einen Wert vom Stack in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pla` | `$68` | 1 | 4 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** holt vom Stack (liest SP; schreibt A, SP)

**Beispiel:** A zwischendurch benutzen und zurückholen

```asm
        pha
        lda #0
        pla
        rts
```

### PLP

Statusregister vom Stack

Holt das Statusregister vom Stack. Alle Flags kommen aus diesem Byte; B und Bit 5 sind kein Teil des Registers.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

**Flags:** N: aus dem Statusbyte vom Stack; V: aus dem Statusbyte vom Stack; D: aus dem Statusbyte vom Stack; I: aus dem Statusbyte vom Stack; Z: aus dem Statusbyte vom Stack; C: aus dem Statusbyte vom Stack

**Zugriff:** holt vom Stack (liest SP; schreibt P, SP)

**Beispiel:** Flags nach einer BCD-Rechnung wiederherstellen

```asm
        php
        sed
        clc
        lda #$05
        adc #$05
        plp
        rts
```

### ROL

Rotieren links

Rotiert den Wert durch das Carry um ein Bit nach links: das Carry wird Bit 0, das bisherige Bit 7 wird Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rol $nn` | `$26` | 2 | 5 | NZC |
| Akkumulator (acc) | `rol a` | `$2A` | 1 | 2 | NZC |
| Absolut (abs) | `rol $nnnn` | `$2E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand, C; schreibt Operand, C)

Auf Speicher ist `rol` ein Read-Modify-Write-Befehl, NMOS-Prozessoren schreiben zweimal.

**Beispiel:** einen 16-Bit-Wert verdoppeln

```asm
        asl $fb
        rol $fc
```

### ROR

Rotieren rechts

Rotiert den Wert durch das Carry um ein Bit nach rechts: das Carry wird Bit 7, das bisherige Bit 0 wird Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ror $nn` | `$66` | 2 | 5 | NZC |
| Akkumulator (acc) | `ror a` | `$6A` | 1 | 2 | NZC |
| Absolut (abs) | `ror $nnnn` | `$6E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand, C; schreibt Operand, C)

Auf Speicher ist `ror` ein Read-Modify-Write-Befehl, NMOS-Prozessoren schreiben zweimal.

**Beispiel:** einen 16-Bit-Wert halbieren

```asm
        lsr $fc
        ror $fb
```

### RTI

Rückkehr vom Interrupt

Kehrt aus einem Interrupt zurück: holt erst das Statusregister, dann den Program Counter vom Stack. Anders als bei `rts` wird nicht 1 addiert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

**Flags:** N: aus dem Statusbyte vom Stack; V: aus dem Statusbyte vom Stack; D: aus dem Statusbyte vom Stack; I: aus dem Statusbyte vom Stack; Z: aus dem Statusbyte vom Stack; C: aus dem Statusbyte vom Stack

**Zugriff:** holt Werte vom Stack und springt zurück (liest SP; schreibt P, PC, SP)

**Beispiel:** Handler über den Vektor $FFFE, der A selbst rettet und den VIC-II quittiert

```asm
irq:
        pha
        lda #$ff
        sta $d019
        pla
        rti
```

### RTS

Rückkehr vom Unterprogramm

Kehrt aus einem Unterprogramm zurück: holt die Adresse vom Stack und setzt den Program Counter auf den Wert plus 1.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rts` | `$60` | 1 | 6 | – |

**Flags:** keine

**Zugriff:** holt Werte vom Stack und springt zurück (liest SP; schreibt PC, SP)

**Beispiel:** ein Unterprogramm beenden

```asm
        jsr unter
        rts
unter:
        rts
```

### SBC

Subtraktion mit Borgen

Zieht den Operanden vom Akkumulator ab, dazu 1, wenn das Carry gelöscht ist. Das Ergebnis steht in A.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sbc ($nn,x)` | `$E1` | 2 | 6 | NVZC |
| Zeropage (zp) | `sbc $nn` | `$E5` | 2 | 3 | NVZC |
| Sofortwert (imm) | `sbc #$nn` | `$E9` | 2 | 2 | NVZC |
| Absolut (abs) | `sbc $nnnn` | `$ED` | 3 | 4 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `sbc ($nn),y` | `$F1` | 2 | 5+1 | NVZC |
| Zeropage, X-indiziert (zpx) | `sbc $nn,x` | `$F5` | 2 | 4 | NVZC |
| Absolut, Y-indiziert (aby) | `sbc $nnnn,y` | `$F9` | 3 | 4+1 | NVZC |
| Absolut, X-indiziert (abx) | `sbc $nnnn,x` | `$FD` | 3 | 4+1 | NVZC |

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn kein Borgen nötig war

**Zugriff:** liest den Operanden (liest A, Operand, C, D; schreibt A)

Setze vor der ersten Subtraktion `sec`. Im Dezimalmodus (`sed`) stammen die Flags auf NMOS-Prozessoren aus der Binärrechnung; nur das Ergebnis in A ist dezimal. Die Flags passen deshalb nicht zum BCD-Ergebnis.

**Beispiel:** 16 von einem Wert abziehen

```asm
        sec
        lda $fb
        sbc #16
        sta $fb
```

### SEC

Carry setzen

Setzt das Carry, vor allem vor einer Subtraktion.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sec` | `$38` | 1 | 2 | C |

**Flags:** C: wird gesetzt

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt C)

**Beispiel:** 1 von einem Wert abziehen

```asm
        sec
        lda $fb
        sbc #1
        sta $fb
```

### SED

Dezimalmodus an

Schaltet den Dezimalmodus ein; `adc` und `sbc` rechnen danach in gepacktem BCD.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sed` | `$F8` | 1 | 2 | D |

**Flags:** D: wird gesetzt

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt D)

**Beispiel:** 19 + 1 = 20 in BCD

```asm
        sed
        clc
        lda #$19
        adc #$01
        sta $fb
        cld
```

### SEI

Interrupts sperren

Sperrt den IRQ, zum Beispiel während du einen Vektor änderst. Der NMI bleibt möglich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sei` | `$78` | 1 | 2 | I |

**Flags:** I: wird gesetzt

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt I)

**Beispiel:** Speicherbelegung des C64 ungestört umschalten

```asm
        sei
        lda #$35
        sta $01
        cli
```

### STA

Akkumulator speichern

Speichert A im Speicher. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Zeropage (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolut (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirekt, Y-nachindiziert (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Zeropage, X-indiziert (zpx) | `sta $nn,x` | `$95` | 2 | 4 | – |
| Absolut, Y-indiziert (aby) | `sta $nnnn,y` | `$99` | 3 | 5 | – |
| Absolut, X-indiziert (abx) | `sta $nnnn,x` | `$9D` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest A; schreibt Operand)

Indizierte Formen brauchen immer den Zusatzzyklus, der schon in der Zyklenzahl steckt.

**Beispiel:** Rahmenfarbe auf Schwarz

```asm
        lda #$00
        sta $d020
```

### STX

X-Register speichern

Speichert X im Speicher. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolut (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `stx $nn,y` | `$96` | 2 | 4 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest X; schreibt Operand)

**Beispiel:** Rasterzeile merken

```asm
        ldx $d012
        stx $fb
```

### STY

Y-Register speichern

Speichert Y im Speicher. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolut (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zeropage, X-indiziert (zpx) | `sty $nn,x` | `$94` | 2 | 4 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest Y; schreibt Operand)

**Beispiel:** Rasterzeile merken

```asm
        ldy $d012
        sty $fb
```

### TAX

A nach X

Kopiert den Akkumulator nach X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tax` | `$AA` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt X)

**Beispiel:** Tabellenindex aus dem Speicher holen

```asm
        lda $fb
        tax
        lda $0400,x
```

### TAY

A nach Y

Kopiert den Akkumulator nach Y.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tay` | `$A8` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt Y)

**Beispiel:** Index für einen Zeiger setzen

```asm
        lda $fb
        tay
        lda ($fd),y
```

### TSX

Stackpointer nach X

Kopiert den Stackpointer nach X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsx` | `$BA` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest SP; schreibt X)

**Beispiel:** den obersten Stackeintrag lesen

```asm
        tsx
        lda $0101,x
```

### TXA

X nach A

Kopiert X in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txa` | `$8A` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest X; schreibt A)

**Beispiel:** X über einen Aufruf retten

```asm
        txa
        pha
        jsr unter
        pla
        tax
        rts
unter:
        rts
```

### TXS

X nach Stackpointer

Setzt den Stackpointer auf den Wert in X. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txs` | `$9A` | 1 | 2 | – |

**Flags:** keine

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest X; schreibt SP)

**Beispiel:** Stack leeren

```asm
        ldx #$ff
        txs
```

### TYA

Y nach A

Kopiert Y in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tya` | `$98` | 1 | 2 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Y; schreibt A)

**Beispiel:** Y über einen Aufruf retten

```asm
        tya
        pha
        jsr unter
        pla
        tay
        rts
unter:
        rts
```
