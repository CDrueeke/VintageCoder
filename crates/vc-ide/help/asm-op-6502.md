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

### AND

UND mit Akkumulator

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

### ASL

Arithmetisch links schieben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `asl $nn` | `$06` | 2 | 5 | NZC |
| Akkumulator (acc) | `asl a` | `$0A` | 1 | 2 | NZC |
| Absolut (abs) | `asl $nnnn` | `$0E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

### BCC

Verzweigen, wenn Carry gelöscht

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcc ziel` | `$90` | 2 | 2+1/+2 | – |

### BCS

Verzweigen, wenn Carry gesetzt

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcs ziel` | `$B0` | 2 | 2+1/+2 | – |

### BEQ

Verzweigen, wenn gleich (Z=1)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `beq ziel` | `$F0` | 2 | 2+1/+2 | – |

### BIT

Bits testen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `bit $nn` | `$24` | 2 | 3 | NVZ |
| Absolut (abs) | `bit $nnnn` | `$2C` | 3 | 4 | NVZ |

### BMI

Verzweigen, wenn negativ

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bmi ziel` | `$30` | 2 | 2+1/+2 | – |

### BNE

Verzweigen, wenn ungleich (Z=0)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bne ziel` | `$D0` | 2 | 2+1/+2 | – |

### BPL

Verzweigen, wenn positiv

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bpl ziel` | `$10` | 2 | 2+1/+2 | – |

### BRK

Software-Interrupt

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `brk` | `$00` | 1 | 7 | BI |

### BVC

Verzweigen, wenn kein Overflow

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvc ziel` | `$50` | 2 | 2+1/+2 | – |

### BVS

Verzweigen bei Overflow

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvs ziel` | `$70` | 2 | 2+1/+2 | – |

### CLC

Carry löschen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clc` | `$18` | 1 | 2 | C |

### CLD

Dezimalmodus aus

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cld` | `$D8` | 1 | 2 | D |

### CLI

Interrupts freigeben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cli` | `$58` | 1 | 2 | I |

### CLV

Overflow löschen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clv` | `$B8` | 1 | 2 | V |

### CMP

Akkumulator vergleichen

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

### CPX

X-Register vergleichen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpx $nn` | `$E4` | 2 | 3 | NZC |
| Absolut (abs) | `cpx $nnnn` | `$EC` | 3 | 4 | NZC |

### CPY

Y-Register vergleichen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpy $nn` | `$C4` | 2 | 3 | NZC |
| Absolut (abs) | `cpy $nnnn` | `$CC` | 3 | 4 | NZC |

### DEC

Speicher dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `dec $nn` | `$C6` | 2 | 5 | NZ |
| Absolut (abs) | `dec $nnnn` | `$CE` | 3 | 6 | NZ |
| Zeropage, X-indiziert (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

### DEX

X dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dex` | `$CA` | 1 | 2 | NZ |

### DEY

Y dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dey` | `$88` | 1 | 2 | NZ |

### EOR

Exklusiv-ODER mit Akkumulator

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

### INC

Speicher inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `inc $nn` | `$E6` | 2 | 5 | NZ |
| Absolut (abs) | `inc $nnnn` | `$EE` | 3 | 6 | NZ |
| Zeropage, X-indiziert (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

### INX

X inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inx` | `$E8` | 1 | 2 | NZ |

### INY

Y inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `iny` | `$C8` | 1 | 2 | NZ |

### JMP

Sprung

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jmp $nnnn` | `$4C` | 3 | 3 | – |
| Indirekt (ind) | `jmp ($nnnn)` | `$6C` | 3 | 5 | – |

### JSR

Unterprogramm aufrufen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jsr $nnnn` | `$20` | 3 | 6 | – |

### LDA

Akkumulator laden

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

### LDX

X-Register laden

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zeropage (zp) | `ldx $nn` | `$A6` | 2 | 3 | NZ |
| Absolut (abs) | `ldx $nnnn` | `$AE` | 3 | 4 | NZ |
| Zeropage, Y-indiziert (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ldx $nnnn,y` | `$BE` | 3 | 4+1 | NZ |

### LDY

Y-Register laden

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zeropage (zp) | `ldy $nn` | `$A4` | 2 | 3 | NZ |
| Absolut (abs) | `ldy $nnnn` | `$AC` | 3 | 4 | NZ |
| Zeropage, X-indiziert (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldy $nnnn,x` | `$BC` | 3 | 4+1 | NZ |

### LSR

Logisch rechts schieben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsr $nn` | `$46` | 2 | 5 | NZC |
| Akkumulator (acc) | `lsr a` | `$4A` | 1 | 2 | NZC |
| Absolut (abs) | `lsr $nnnn` | `$4E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

### NOP

Keine Operation

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `nop` | `$EA` | 1 | 2 | – |

### ORA

ODER mit Akkumulator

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

### PHA

Akkumulator auf den Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pha` | `$48` | 1 | 3 | – |

### PHP

Statusregister auf den Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `php` | `$08` | 1 | 3 | – |

### PLA

Akkumulator vom Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pla` | `$68` | 1 | 4 | NZ |

### PLP

Statusregister vom Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

### ROL

Rotieren links

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rol $nn` | `$26` | 2 | 5 | NZC |
| Akkumulator (acc) | `rol a` | `$2A` | 1 | 2 | NZC |
| Absolut (abs) | `rol $nnnn` | `$2E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

### ROR

Rotieren rechts

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ror $nn` | `$66` | 2 | 5 | NZC |
| Akkumulator (acc) | `ror a` | `$6A` | 1 | 2 | NZC |
| Absolut (abs) | `ror $nnnn` | `$6E` | 3 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

### RTI

Rückkehr vom Interrupt

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

### RTS

Rückkehr vom Unterprogramm

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rts` | `$60` | 1 | 6 | – |

### SBC

Subtraktion mit Borgen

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

### SEC

Carry setzen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sec` | `$38` | 1 | 2 | C |

### SED

Dezimalmodus an

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sed` | `$F8` | 1 | 2 | D |

### SEI

Interrupts sperren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sei` | `$78` | 1 | 2 | I |

### STA

Akkumulator speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Zeropage (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolut (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirekt, Y-nachindiziert (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Zeropage, X-indiziert (zpx) | `sta $nn,x` | `$95` | 2 | 4 | – |
| Absolut, Y-indiziert (aby) | `sta $nnnn,y` | `$99` | 3 | 5 | – |
| Absolut, X-indiziert (abx) | `sta $nnnn,x` | `$9D` | 3 | 5 | – |

### STX

X-Register speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolut (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `stx $nn,y` | `$96` | 2 | 4 | – |

### STY

Y-Register speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolut (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zeropage, X-indiziert (zpx) | `sty $nn,x` | `$94` | 2 | 4 | – |

### TAX

A nach X

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tax` | `$AA` | 1 | 2 | NZ |

### TAY

A nach Y

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tay` | `$A8` | 1 | 2 | NZ |

### TSX

Stackpointer nach X

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsx` | `$BA` | 1 | 2 | NZ |

### TXA

X nach A

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txa` | `$8A` | 1 | 2 | NZ |

### TXS

X nach Stackpointer

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txs` | `$9A` | 1 | 2 | – |

### TYA

Y nach A

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tya` | `$98` | 1 | 2 | NZ |
