# Befehle des 45GS02 (MEGA65)

Alle Befehle des 45GS02. Die Zyklenangaben gelten für den MEGA65 bei 40 MHz und stammen aus den Tabellen des Xemu-Projekts. Gleichnamige Befehle der 6502-Familie haben hier teils andere Zyklenzahlen und zusätzliche Adressierungsarten.

Diese Seite wird aus den Befehlstabellen des Assemblers erzeugt. Sie zeigt damit genau das, was VCASM übersetzt.

Weitere Seiten: [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [Opcode-Matrizen](help:asm-op-matrix) und [Assembler](help:assembler).

Spalte „Zyklen“: `+1` bei Seitenüberschreitung, `+1/+2` bei genommenem Sprung (+2, wenn das Ziel in einer anderen Seite liegt), `–` ohne feste Angabe. Spalte „Flags“ nennt die betroffenen Flags: N Negativ, V Overflow, B Break, D Dezimalmodus, I Interrupt Disable, Z Null, C Carry, E Stackerweiterung (nur 45GS02).

## Übersicht

| Befehl | Bedeutung |
|---|---|
| `ADC` | Addition mit Carry |
| `AND` | UND mit Akkumulator |
| `ASL` | Arithmetisch links schieben |
| `ASR` | Arithmetisch rechts schieben, Vorzeichen bleibt (45GS02) |
| `ASW` | 16-Bit-Wert im Speicher links schieben (45GS02) |
| `BBR0` | Verzweigen, wenn Bit 0 des Zeropage-Bytes gelöscht (45GS02; BBR1 bis BBR7 entsprechend) |
| `BBR1` | Verzweigen, wenn Bit 1 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR2` | Verzweigen, wenn Bit 2 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR3` | Verzweigen, wenn Bit 3 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR4` | Verzweigen, wenn Bit 4 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR5` | Verzweigen, wenn Bit 5 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR6` | Verzweigen, wenn Bit 6 des Zeropage-Bytes gelöscht (45GS02) |
| `BBR7` | Verzweigen, wenn Bit 7 des Zeropage-Bytes gelöscht (45GS02) |
| `BBS0` | Verzweigen, wenn Bit 0 des Zeropage-Bytes gesetzt (45GS02; BBS1 bis BBS7 entsprechend) |
| `BBS1` | Verzweigen, wenn Bit 1 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS2` | Verzweigen, wenn Bit 2 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS3` | Verzweigen, wenn Bit 3 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS4` | Verzweigen, wenn Bit 4 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS5` | Verzweigen, wenn Bit 5 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS6` | Verzweigen, wenn Bit 6 des Zeropage-Bytes gesetzt (45GS02) |
| `BBS7` | Verzweigen, wenn Bit 7 des Zeropage-Bytes gesetzt (45GS02) |
| `BCC` | Verzweigen, wenn Carry gelöscht |
| `BCS` | Verzweigen, wenn Carry gesetzt |
| `BEQ` | Verzweigen, wenn gleich (Z=1) |
| `BIT` | Bits testen |
| `BMI` | Verzweigen, wenn negativ |
| `BNE` | Verzweigen, wenn ungleich (Z=0) |
| `BPL` | Verzweigen, wenn positiv |
| `BRA` | Immer verzweigen (45GS02) |
| `BRK` | Software-Interrupt |
| `BSR` | Unterprogramm per 16-Bit-Sprung relativ aufrufen (45GS02) |
| `BVC` | Verzweigen, wenn kein Overflow |
| `BVS` | Verzweigen bei Overflow |
| `CLC` | Carry löschen |
| `CLD` | Dezimalmodus aus |
| `CLE` | Erweitertes Stack-Flag löschen: 16-Bit-Stackpointer (45GS02) |
| `CLI` | Interrupts freigeben |
| `CLV` | Overflow löschen |
| `CMP` | Akkumulator vergleichen |
| `CPX` | X-Register vergleichen |
| `CPY` | Y-Register vergleichen |
| `CPZ` | Z-Register vergleichen (45GS02) |
| `DEC` | Speicher dekrementieren |
| `DEW` | 16-Bit-Wert in der Zeropage dekrementieren (45GS02) |
| `DEX` | X dekrementieren |
| `DEY` | Y dekrementieren |
| `DEZ` | Z dekrementieren (45GS02) |
| `EOM` | Keine Operation ($EA); auch Präfix für 32-Bit-Zeiger (45GS02) |
| `EOR` | Exklusiv-ODER mit Akkumulator |
| `INC` | Speicher inkrementieren |
| `INW` | 16-Bit-Wert in der Zeropage inkrementieren (45GS02) |
| `INX` | X inkrementieren |
| `INY` | Y inkrementieren |
| `INZ` | Z inkrementieren (45GS02) |
| `JMP` | Sprung |
| `JSR` | Unterprogramm aufrufen |
| `LBCC` | Lange Verzweigung (16 Bit), wenn Carry gelöscht (45GS02) |
| `LBCS` | Lange Verzweigung (16 Bit), wenn Carry gesetzt (45GS02) |
| `LBEQ` | Lange Verzweigung (16 Bit), wenn gleich (45GS02) |
| `LBMI` | Lange Verzweigung (16 Bit), wenn negativ (45GS02) |
| `LBNE` | Lange Verzweigung (16 Bit), wenn ungleich (45GS02) |
| `LBPL` | Lange Verzweigung (16 Bit), wenn positiv (45GS02) |
| `LBRA` | Lange Verzweigung (16 Bit), immer (45GS02) |
| `LBVC` | Lange Verzweigung (16 Bit), wenn kein Overflow (45GS02) |
| `LBVS` | Lange Verzweigung (16 Bit), bei Overflow (45GS02) |
| `LDA` | Akkumulator laden |
| `LDX` | X-Register laden |
| `LDY` | Y-Register laden |
| `LDZ` | Z-Register laden (45GS02) |
| `LSR` | Logisch rechts schieben |
| `MAP` | Speicherabbild aus A, X, Y, Z setzen (45GS02) |
| `NEG` | Akkumulator negieren, Zweierkomplement (45GS02) |
| `ORA` | ODER mit Akkumulator |
| `PHA` | Akkumulator auf den Stack |
| `PHP` | Statusregister auf den Stack |
| `PHW` | 16-Bit-Wert (Konstante oder Speicher) auf den Stack (45GS02) |
| `PHX` | X auf den Stack (45GS02) |
| `PHY` | Y auf den Stack (45GS02) |
| `PHZ` | Z auf den Stack (45GS02) |
| `PLA` | Akkumulator vom Stack |
| `PLP` | Statusregister vom Stack |
| `PLX` | X vom Stack (45GS02) |
| `PLY` | Y vom Stack (45GS02) |
| `PLZ` | Z vom Stack (45GS02) |
| `RMB0` | Bit 0 im Zeropage-Byte löschen (45GS02; RMB1 bis RMB7 entsprechend) |
| `RMB1` | Bit 1 im Zeropage-Byte löschen (45GS02) |
| `RMB2` | Bit 2 im Zeropage-Byte löschen (45GS02) |
| `RMB3` | Bit 3 im Zeropage-Byte löschen (45GS02) |
| `RMB4` | Bit 4 im Zeropage-Byte löschen (45GS02) |
| `RMB5` | Bit 5 im Zeropage-Byte löschen (45GS02) |
| `RMB6` | Bit 6 im Zeropage-Byte löschen (45GS02) |
| `RMB7` | Bit 7 im Zeropage-Byte löschen (45GS02) |
| `ROL` | Rotieren links |
| `ROR` | Rotieren rechts |
| `ROW` | 16-Bit-Wert im Speicher links rotieren (45GS02) |
| `RTI` | Rückkehr vom Interrupt |
| `RTS` | Rückkehr vom Unterprogramm |
| `SBC` | Subtraktion mit Borgen |
| `SEC` | Carry setzen |
| `SED` | Dezimalmodus an |
| `SEE` | Erweitertes Stack-Flag setzen: 8-Bit-Stackpointer (45GS02) |
| `SEI` | Interrupts sperren |
| `SMB0` | Bit 0 im Zeropage-Byte setzen (45GS02; SMB1 bis SMB7 entsprechend) |
| `SMB1` | Bit 1 im Zeropage-Byte setzen (45GS02) |
| `SMB2` | Bit 2 im Zeropage-Byte setzen (45GS02) |
| `SMB3` | Bit 3 im Zeropage-Byte setzen (45GS02) |
| `SMB4` | Bit 4 im Zeropage-Byte setzen (45GS02) |
| `SMB5` | Bit 5 im Zeropage-Byte setzen (45GS02) |
| `SMB6` | Bit 6 im Zeropage-Byte setzen (45GS02) |
| `SMB7` | Bit 7 im Zeropage-Byte setzen (45GS02) |
| `STA` | Akkumulator speichern |
| `STX` | X-Register speichern |
| `STY` | Y-Register speichern |
| `STZ` | Z-Register speichern (45GS02) |
| `TAB` | A nach B, dem Basisseitenregister (45GS02) |
| `TAX` | A nach X |
| `TAY` | A nach Y |
| `TAZ` | A nach Z (45GS02) |
| `TBA` | B (Basisseitenregister) nach A (45GS02) |
| `TRB` | Bits des Akkumulators im Speicher löschen und testen (45GS02) |
| `TSB` | Bits des Akkumulators im Speicher setzen und testen (45GS02) |
| `TSX` | Stackpointer nach X |
| `TSY` | High-Byte des Stackpointers nach Y (45GS02) |
| `TXA` | X nach A |
| `TXS` | X nach Stackpointer |
| `TYA` | Y nach A |
| `TYS` | Y in das High-Byte des Stackpointers (45GS02) |
| `TZA` | Z nach A (45GS02) |

## Formen im Einzelnen

### ADC

Addition mit Carry

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `adc ($nn,x)` | `$61` | 2 | 7 | NVZC |
| Zeropage (zp) | `adc $nn` | `$65` | 2 | 4 | NVZC |
| Sofortwert (imm) | `adc #$nn` | `$69` | 2 | 2 | NVZC |
| Absolut (abs) | `adc $nnnn` | `$6D` | 3 | 5 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `adc ($nn),y` | `$71` | 2 | 7 | NVZC |
| Indirekt, Z-nachindiziert (izz) | `adc ($nn),z` | `$72` | 2 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `adc $nn,x` | `$75` | 2 | 4 | NVZC |
| Absolut, Y-indiziert (aby) | `adc $nnnn,y` | `$79` | 3 | 5 | NVZC |
| Absolut, X-indiziert (abx) | `adc $nnnn,x` | `$7D` | 3 | 5 | NVZC |

### AND

UND mit Akkumulator

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `and ($nn,x)` | `$21` | 2 | 7 | NZ |
| Zeropage (zp) | `and $nn` | `$25` | 2 | 4 | NZ |
| Sofortwert (imm) | `and #$nn` | `$29` | 2 | 2 | NZ |
| Absolut (abs) | `and $nnnn` | `$2D` | 3 | 5 | NZ |
| Indirekt, Y-nachindiziert (izy) | `and ($nn),y` | `$31` | 2 | 7 | NZ |
| Indirekt, Z-nachindiziert (izz) | `and ($nn),z` | `$32` | 2 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `and $nn,x` | `$35` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `and $nnnn,y` | `$39` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `and $nnnn,x` | `$3D` | 3 | 5 | NZ |

### ASL

Arithmetisch links schieben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `asl $nn` | `$06` | 2 | 6 | NZC |
| Akkumulator (acc) | `asl a` | `$0A` | 1 | 1 | NZC |
| Absolut (abs) | `asl $nnnn` | `$0E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

### ASR

Arithmetisch rechts schieben, Vorzeichen bleibt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `asr` | `$43` | 1 | 1 | NZC |
| Zeropage (zp) | `asr $nn` | `$44` | 2 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `asr $nn,x` | `$54` | 2 | 6 | NZC |

### ASW

16-Bit-Wert im Speicher links schieben (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `asw $nnnn` | `$CB` | 3 | 9 | NZC |

### BBR0

Verzweigen, wenn Bit 0 des Zeropage-Bytes gelöscht (45GS02; BBR1 bis BBR7 entsprechend)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr0 $nn,ziel` | `$0F` | 3 | 5 | – |

### BBR1

Verzweigen, wenn Bit 1 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr1 $nn,ziel` | `$1F` | 3 | 5 | – |

### BBR2

Verzweigen, wenn Bit 2 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr2 $nn,ziel` | `$2F` | 3 | 5 | – |

### BBR3

Verzweigen, wenn Bit 3 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr3 $nn,ziel` | `$3F` | 3 | 5 | – |

### BBR4

Verzweigen, wenn Bit 4 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr4 $nn,ziel` | `$4F` | 3 | 5 | – |

### BBR5

Verzweigen, wenn Bit 5 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr5 $nn,ziel` | `$5F` | 3 | 5 | – |

### BBR6

Verzweigen, wenn Bit 6 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr6 $nn,ziel` | `$6F` | 3 | 5 | – |

### BBR7

Verzweigen, wenn Bit 7 des Zeropage-Bytes gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr7 $nn,ziel` | `$7F` | 3 | 5 | – |

### BBS0

Verzweigen, wenn Bit 0 des Zeropage-Bytes gesetzt (45GS02; BBS1 bis BBS7 entsprechend)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs0 $nn,ziel` | `$8F` | 3 | 5 | – |

### BBS1

Verzweigen, wenn Bit 1 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs1 $nn,ziel` | `$9F` | 3 | 5 | – |

### BBS2

Verzweigen, wenn Bit 2 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs2 $nn,ziel` | `$AF` | 3 | 5 | – |

### BBS3

Verzweigen, wenn Bit 3 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs3 $nn,ziel` | `$BF` | 3 | 5 | – |

### BBS4

Verzweigen, wenn Bit 4 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs4 $nn,ziel` | `$CF` | 3 | 5 | – |

### BBS5

Verzweigen, wenn Bit 5 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs5 $nn,ziel` | `$DF` | 3 | 5 | – |

### BBS6

Verzweigen, wenn Bit 6 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs6 $nn,ziel` | `$EF` | 3 | 5 | – |

### BBS7

Verzweigen, wenn Bit 7 des Zeropage-Bytes gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs7 $nn,ziel` | `$FF` | 3 | 5 | – |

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
| Zeropage (zp) | `bit $nn` | `$24` | 2 | 4 | NVZ |
| Absolut (abs) | `bit $nnnn` | `$2C` | 3 | 5 | NVZ |
| Zeropage, X-indiziert (zpx) | `bit $nn,x` | `$34` | 2 | 4 | NVZ |
| Absolut, X-indiziert (abx) | `bit $nnnn,x` | `$3C` | 3 | 5 | NVZ |
| Sofortwert (imm) | `bit #$nn` | `$89` | 2 | 2 | NVZ |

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

### BRA

Immer verzweigen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bra ziel` | `$80` | 2 | 4+1/+2 | – |

### BRK

Software-Interrupt

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `brk` | `$00` | 1 | 9 | BI |

### BSR

Unterprogramm per 16-Bit-Sprung relativ aufrufen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `bsr ziel (16 bit)` | `$63` | 3 | 5 | – |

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
| Implizit (imp) | `clc` | `$18` | 1 | 1 | C |

### CLD

Dezimalmodus aus

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cld` | `$D8` | 1 | 1 | D |

### CLE

Erweitertes Stack-Flag löschen: 16-Bit-Stackpointer (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cle` | `$02` | 1 | 3 | E |

### CLI

Interrupts freigeben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cli` | `$58` | 1 | 3 | I |

### CLV

Overflow löschen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clv` | `$B8` | 1 | 1 | V |

### CMP

Akkumulator vergleichen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `cmp ($nn,x)` | `$C1` | 2 | 7 | NZC |
| Zeropage (zp) | `cmp $nn` | `$C5` | 2 | 4 | NZC |
| Sofortwert (imm) | `cmp #$nn` | `$C9` | 2 | 2 | NZC |
| Absolut (abs) | `cmp $nnnn` | `$CD` | 3 | 5 | NZC |
| Indirekt, Y-nachindiziert (izy) | `cmp ($nn),y` | `$D1` | 2 | 7 | NZC |
| Indirekt, Z-nachindiziert (izz) | `cmp ($nn),z` | `$D2` | 2 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `cmp $nn,x` | `$D5` | 2 | 4 | NZC |
| Absolut, Y-indiziert (aby) | `cmp $nnnn,y` | `$D9` | 3 | 5 | NZC |
| Absolut, X-indiziert (abx) | `cmp $nnnn,x` | `$DD` | 3 | 5 | NZC |

### CPX

X-Register vergleichen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpx $nn` | `$E4` | 2 | 4 | NZC |
| Absolut (abs) | `cpx $nnnn` | `$EC` | 3 | 5 | NZC |

### CPY

Y-Register vergleichen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpy $nn` | `$C4` | 2 | 4 | NZC |
| Absolut (abs) | `cpy $nnnn` | `$CC` | 3 | 5 | NZC |

### CPZ

Z-Register vergleichen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpz #$nn` | `$C2` | 2 | 2 | NZC |
| Zeropage (zp) | `cpz $nn` | `$D4` | 2 | 4 | NZC |
| Absolut (abs) | `cpz $nnnn` | `$DC` | 3 | 5 | NZC |

### DEC

Speicher dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dec` | `$3A` | 1 | 1 | NZ |
| Zeropage (zp) | `dec $nn` | `$C6` | 2 | 6 | NZ |
| Absolut (abs) | `dec $nnnn` | `$CE` | 3 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

### DEW

16-Bit-Wert in der Zeropage dekrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `dew $nn` | `$C3` | 2 | 8 | NZ |

### DEX

X dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dex` | `$CA` | 1 | 1 | NZ |

### DEY

Y dekrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dey` | `$88` | 1 | 1 | NZ |

### DEZ

Z dekrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dez` | `$3B` | 1 | 1 | NZ |

### EOM

Keine Operation ($EA); auch Präfix für 32-Bit-Zeiger (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `eom` | `$EA` | 1 | 1 | – |

### EOR

Exklusiv-ODER mit Akkumulator

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `eor ($nn,x)` | `$41` | 2 | 7 | NZ |
| Zeropage (zp) | `eor $nn` | `$45` | 2 | 4 | NZ |
| Sofortwert (imm) | `eor #$nn` | `$49` | 2 | 2 | NZ |
| Absolut (abs) | `eor $nnnn` | `$4D` | 3 | 5 | NZ |
| Indirekt, Y-nachindiziert (izy) | `eor ($nn),y` | `$51` | 2 | 7 | NZ |
| Indirekt, Z-nachindiziert (izz) | `eor ($nn),z` | `$52` | 2 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `eor $nn,x` | `$55` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `eor $nnnn,y` | `$59` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `eor $nnnn,x` | `$5D` | 3 | 5 | NZ |

### INC

Speicher inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inc` | `$1A` | 1 | 1 | NZ |
| Zeropage (zp) | `inc $nn` | `$E6` | 2 | 6 | NZ |
| Absolut (abs) | `inc $nnnn` | `$EE` | 3 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

### INW

16-Bit-Wert in der Zeropage inkrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `inw $nn` | `$E3` | 2 | 8 | NZ |

### INX

X inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inx` | `$E8` | 1 | 1 | NZ |

### INY

Y inkrementieren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `iny` | `$C8` | 1 | 1 | NZ |

### INZ

Z inkrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inz` | `$1B` | 1 | 1 | NZ |

### JMP

Sprung

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jmp $nnnn` | `$4C` | 3 | 5 | – |
| Indirekt (ind) | `jmp ($nnnn)` | `$6C` | 3 | 7 | – |
| Absolut indirekt, X-indiziert (iax) | `jmp ($nnnn,x)` | `$7C` | 3 | 7 | – |

### JSR

Unterprogramm aufrufen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jsr $nnnn` | `$20` | 3 | 5 | – |
| Indirekt (ind) | `jsr ($nnnn)` | `$22` | 3 | 8 | – |
| Absolut indirekt, X-indiziert (iax) | `jsr ($nnnn,x)` | `$23` | 3 | 8 | – |

### LBCC

Lange Verzweigung (16 Bit), wenn Carry gelöscht (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbcc ziel (16 bit)` | `$93` | 3 | 4 | – |

### LBCS

Lange Verzweigung (16 Bit), wenn Carry gesetzt (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbcs ziel (16 bit)` | `$B3` | 3 | 4 | – |

### LBEQ

Lange Verzweigung (16 Bit), wenn gleich (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbeq ziel (16 bit)` | `$F3` | 3 | 4 | – |

### LBMI

Lange Verzweigung (16 Bit), wenn negativ (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbmi ziel (16 bit)` | `$33` | 3 | 4 | – |

### LBNE

Lange Verzweigung (16 Bit), wenn ungleich (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbne ziel (16 bit)` | `$D3` | 3 | 4 | – |

### LBPL

Lange Verzweigung (16 Bit), wenn positiv (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbpl ziel (16 bit)` | `$13` | 3 | 4 | – |

### LBRA

Lange Verzweigung (16 Bit), immer (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbra ziel (16 bit)` | `$83` | 3 | 5 | – |

### LBVC

Lange Verzweigung (16 Bit), wenn kein Overflow (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbvc ziel (16 bit)` | `$53` | 3 | 4 | – |

### LBVS

Lange Verzweigung (16 Bit), bei Overflow (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbvs ziel (16 bit)` | `$73` | 3 | 4 | – |

### LDA

Akkumulator laden

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `lda ($nn,x)` | `$A1` | 2 | 7 | NZ |
| Zeropage (zp) | `lda $nn` | `$A5` | 2 | 4 | NZ |
| Sofortwert (imm) | `lda #$nn` | `$A9` | 2 | 2 | NZ |
| Absolut (abs) | `lda $nnnn` | `$AD` | 3 | 5 | NZ |
| Indirekt, Y-nachindiziert (izy) | `lda ($nn),y` | `$B1` | 2 | 7 | NZ |
| Indirekt, Z-nachindiziert (izz) | `lda ($nn),z` | `$B2` | 2 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `lda $nn,x` | `$B5` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `lda $nnnn,y` | `$B9` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `lda $nnnn,x` | `$BD` | 3 | 5 | NZ |
| Stack-relativ indirekt, Y-nachindiziert (isy) | `lda ($nn,sp),y` | `$E2` | 2 | 8 | NZ |

### LDX

X-Register laden

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zeropage (zp) | `ldx $nn` | `$A6` | 2 | 4 | NZ |
| Absolut (abs) | `ldx $nnnn` | `$AE` | 3 | 5 | NZ |
| Zeropage, Y-indiziert (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ldx $nnnn,y` | `$BE` | 3 | 5 | NZ |

### LDY

Y-Register laden

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zeropage (zp) | `ldy $nn` | `$A4` | 2 | 4 | NZ |
| Absolut (abs) | `ldy $nnnn` | `$AC` | 3 | 5 | NZ |
| Zeropage, X-indiziert (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldy $nnnn,x` | `$BC` | 3 | 5 | NZ |

### LDZ

Z-Register laden (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldz #$nn` | `$A3` | 2 | 2 | NZ |
| Absolut (abs) | `ldz $nnnn` | `$AB` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `ldz $nnnn,x` | `$BB` | 3 | 5 | NZ |

### LSR

Logisch rechts schieben

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsr $nn` | `$46` | 2 | 6 | NZC |
| Akkumulator (acc) | `lsr a` | `$4A` | 1 | 1 | NZC |
| Absolut (abs) | `lsr $nnnn` | `$4E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

### MAP

Speicherabbild aus A, X, Y, Z setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `map` | `$5C` | 1 | 3 | – |

### NEG

Akkumulator negieren, Zweierkomplement (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `neg` | `$42` | 1 | 1 | NZ |

### ORA

ODER mit Akkumulator

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `ora ($nn,x)` | `$01` | 2 | 7 | NZ |
| Zeropage (zp) | `ora $nn` | `$05` | 2 | 4 | NZ |
| Sofortwert (imm) | `ora #$nn` | `$09` | 2 | 2 | NZ |
| Absolut (abs) | `ora $nnnn` | `$0D` | 3 | 5 | NZ |
| Indirekt, Y-nachindiziert (izy) | `ora ($nn),y` | `$11` | 2 | 7 | NZ |
| Indirekt, Z-nachindiziert (izz) | `ora ($nn),z` | `$12` | 2 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `ora $nn,x` | `$15` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ora $nnnn,y` | `$19` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `ora $nnnn,x` | `$1D` | 3 | 5 | NZ |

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

### PHW

16-Bit-Wert (Konstante oder Speicher) auf den Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert, 16 Bit (imw) | `phw #$nnnn` | `$F4` | 3 | 6 | – |
| Absolut (abs) | `phw $nnnn` | `$FC` | 3 | 9 | – |

### PHX

X auf den Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phx` | `$DA` | 1 | 3 | – |

### PHY

Y auf den Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phy` | `$5A` | 1 | 3 | – |

### PHZ

Z auf den Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phz` | `$DB` | 1 | 3 | – |

### PLA

Akkumulator vom Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pla` | `$68` | 1 | 4 | NZ |

### PLP

Statusregister vom Stack

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plp` | `$28` | 1 | 4 | NVBDIZC |

### PLX

X vom Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plx` | `$FA` | 1 | 4 | NZ |

### PLY

Y vom Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `ply` | `$7A` | 1 | 4 | NZ |

### PLZ

Z vom Stack (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plz` | `$FB` | 1 | 4 | NZ |

### RMB0

Bit 0 im Zeropage-Byte löschen (45GS02; RMB1 bis RMB7 entsprechend)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb0 $nn` | `$07` | 2 | 6 | – |

### RMB1

Bit 1 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb1 $nn` | `$17` | 2 | 6 | – |

### RMB2

Bit 2 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb2 $nn` | `$27` | 2 | 6 | – |

### RMB3

Bit 3 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb3 $nn` | `$37` | 2 | 6 | – |

### RMB4

Bit 4 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb4 $nn` | `$47` | 2 | 6 | – |

### RMB5

Bit 5 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb5 $nn` | `$57` | 2 | 6 | – |

### RMB6

Bit 6 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb6 $nn` | `$67` | 2 | 6 | – |

### RMB7

Bit 7 im Zeropage-Byte löschen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb7 $nn` | `$77` | 2 | 6 | – |

### ROL

Rotieren links

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rol $nn` | `$26` | 2 | 6 | NZC |
| Akkumulator (acc) | `rol a` | `$2A` | 1 | 1 | NZC |
| Absolut (abs) | `rol $nnnn` | `$2E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

### ROR

Rotieren rechts

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ror $nn` | `$66` | 2 | 6 | NZC |
| Akkumulator (acc) | `ror a` | `$6A` | 1 | 1 | NZC |
| Absolut (abs) | `ror $nnnn` | `$6E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

### ROW

16-Bit-Wert im Speicher links rotieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `row $nnnn` | `$EB` | 3 | 9 | NZC |

### RTI

Rückkehr vom Interrupt

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rti` | `$40` | 1 | 6 | NVBDIZC |

### RTS

Rückkehr vom Unterprogramm

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rts` | `$60` | 1 | 5 | – |
| Sofortwert (imm) | `rts #$nn` | `$62` | 2 | 5 | – |

### SBC

Subtraktion mit Borgen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sbc ($nn,x)` | `$E1` | 2 | 7 | NVZC |
| Zeropage (zp) | `sbc $nn` | `$E5` | 2 | 4 | NVZC |
| Sofortwert (imm) | `sbc #$nn` | `$E9` | 2 | 2 | NVZC |
| Absolut (abs) | `sbc $nnnn` | `$ED` | 3 | 5 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `sbc ($nn),y` | `$F1` | 2 | 7 | NVZC |
| Indirekt, Z-nachindiziert (izz) | `sbc ($nn),z` | `$F2` | 2 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `sbc $nn,x` | `$F5` | 2 | 4 | NVZC |
| Absolut, Y-indiziert (aby) | `sbc $nnnn,y` | `$F9` | 3 | 5 | NVZC |
| Absolut, X-indiziert (abx) | `sbc $nnnn,x` | `$FD` | 3 | 5 | NVZC |

### SEC

Carry setzen

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sec` | `$38` | 1 | 1 | C |

### SED

Dezimalmodus an

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sed` | `$F8` | 1 | 1 | D |

### SEE

Erweitertes Stack-Flag setzen: 8-Bit-Stackpointer (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `see` | `$03` | 1 | 1 | E |

### SEI

Interrupts sperren

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sei` | `$78` | 1 | 1 | I |

### SMB0

Bit 0 im Zeropage-Byte setzen (45GS02; SMB1 bis SMB7 entsprechend)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb0 $nn` | `$87` | 2 | 6 | – |

### SMB1

Bit 1 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb1 $nn` | `$97` | 2 | 6 | – |

### SMB2

Bit 2 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb2 $nn` | `$A7` | 2 | 6 | – |

### SMB3

Bit 3 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb3 $nn` | `$B7` | 2 | 6 | – |

### SMB4

Bit 4 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb4 $nn` | `$C7` | 2 | 6 | – |

### SMB5

Bit 5 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb5 $nn` | `$D7` | 2 | 6 | – |

### SMB6

Bit 6 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb6 $nn` | `$E7` | 2 | 6 | – |

### SMB7

Bit 7 im Zeropage-Byte setzen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb7 $nn` | `$F7` | 2 | 6 | – |

### STA

Akkumulator speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Stack-relativ indirekt, Y-nachindiziert (isy) | `sta ($nn,sp),y` | `$82` | 2 | 7 | – |
| Zeropage (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolut (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirekt, Y-nachindiziert (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Indirekt, Z-nachindiziert (izz) | `sta ($nn),z` | `$92` | 2 | 6 | – |
| Zeropage, X-indiziert (zpx) | `sta $nn,x` | `$95` | 2 | 3 | – |
| Absolut, Y-indiziert (aby) | `sta $nnnn,y` | `$99` | 3 | 4 | – |
| Absolut, X-indiziert (abx) | `sta $nnnn,x` | `$9D` | 3 | 4 | – |

### STX

X-Register speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolut (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `stx $nn,y` | `$96` | 2 | 3 | – |
| Absolut, Y-indiziert (aby) | `stx $nnnn,y` | `$9B` | 3 | 4 | – |

### STY

Y-Register speichern

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolut, X-indiziert (abx) | `sty $nnnn,x` | `$8B` | 3 | 4 | – |
| Absolut (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zeropage, X-indiziert (zpx) | `sty $nn,x` | `$94` | 2 | 3 | – |

### STZ

Z-Register speichern (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stz $nn` | `$64` | 2 | 3 | – |
| Zeropage, X-indiziert (zpx) | `stz $nn,x` | `$74` | 2 | 3 | – |
| Absolut (abs) | `stz $nnnn` | `$9C` | 3 | 4 | – |
| Absolut, X-indiziert (abx) | `stz $nnnn,x` | `$9E` | 3 | 4 | – |

### TAB

A nach B, dem Basisseitenregister (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tab` | `$5B` | 1 | 1 | – |

### TAX

A nach X

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tax` | `$AA` | 1 | 1 | NZ |

### TAY

A nach Y

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tay` | `$A8` | 1 | 1 | NZ |

### TAZ

A nach Z (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `taz` | `$4B` | 1 | 1 | NZ |

### TBA

B (Basisseitenregister) nach A (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tba` | `$7B` | 1 | 1 | NZ |

### TRB

Bits des Akkumulators im Speicher löschen und testen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `trb $nn` | `$14` | 2 | 6 | Z |
| Absolut (abs) | `trb $nnnn` | `$1C` | 3 | 7 | Z |

### TSB

Bits des Akkumulators im Speicher setzen und testen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `tsb $nn` | `$04` | 2 | 6 | Z |
| Absolut (abs) | `tsb $nnnn` | `$0C` | 3 | 7 | Z |

### TSX

Stackpointer nach X

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsx` | `$BA` | 1 | 1 | NZ |

### TSY

High-Byte des Stackpointers nach Y (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsy` | `$0B` | 1 | 1 | NZ |

### TXA

X nach A

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txa` | `$8A` | 1 | 1 | NZ |

### TXS

X nach Stackpointer

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txs` | `$9A` | 1 | 1 | – |

### TYA

Y nach A

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tya` | `$98` | 1 | 1 | NZ |

### TYS

Y in das High-Byte des Stackpointers (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tys` | `$2B` | 1 | 1 | – |

### TZA

Z nach A (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tza` | `$6B` | 1 | 1 | NZ |

## Q-Befehle (32 Bit)

Q-Befehle arbeiten auf dem 32-Bit-Register Q aus A, X, Y und Z. Der Maschinencode ist der des Grundbefehls mit dem Präfix `$42 $42` davor. Mit `[$nn],z` kommt zusätzlich das Präfix `$EA` hinzu. Die Zyklenspalte nennt den Wert des Grundbefehls.

### ADCQ

Q mit Carry addieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `adcq $nn` | `$42 $42 $65` | 4 | 4 | NVZC |
| Absolut (abs) | `adcq $nnnn` | `$42 $42 $6D` | 5 | 5 | NVZC |
| Indirekt, Z-nachindiziert (izz) | `adcq ($nn),z` | `$42 $42 $72` | 4 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `adcq $nn,x` | `$42 $42 $75` | 4 | 4 | NVZC |
| Absolut, X-indiziert (abx) | `adcq $nnnn,x` | `$42 $42 $7D` | 5 | 5 | NVZC |

### ANDQ

Q UND Speicher (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `andq $nn` | `$42 $42 $25` | 4 | 4 | NZ |
| Absolut (abs) | `andq $nnnn` | `$42 $42 $2D` | 5 | 5 | NZ |
| Indirekt, Z-nachindiziert (izz) | `andq ($nn),z` | `$42 $42 $32` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `andq $nn,x` | `$42 $42 $35` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `andq $nnnn,x` | `$42 $42 $3D` | 5 | 5 | NZ |

### ASLQ

Q links schieben (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `aslq $nn` | `$42 $42 $06` | 4 | 6 | NZC |
| Akkumulator (acc) | `aslq q` | `$42 $42 $0A` | 3 | 1 | NZC |
| Absolut (abs) | `aslq $nnnn` | `$42 $42 $0E` | 5 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `aslq $nn,x` | `$42 $42 $16` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `aslq $nnnn,x` | `$42 $42 $1E` | 5 | 7 | NZC |

### ASRQ

Q arithmetisch rechts schieben (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `asrq` | `$42 $42 $43` | 3 | 1 | NZC |
| Zeropage (zp) | `asrq $nn` | `$42 $42 $44` | 4 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `asrq $nn,x` | `$42 $42 $54` | 4 | 6 | NZC |

### BITQ

Bits von Q testen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `bitq $nn` | `$42 $42 $24` | 4 | 4 | NVZ |
| Absolut (abs) | `bitq $nnnn` | `$42 $42 $2C` | 5 | 5 | NVZ |
| Zeropage, X-indiziert (zpx) | `bitq $nn,x` | `$42 $42 $34` | 4 | 4 | NVZ |
| Absolut, X-indiziert (abx) | `bitq $nnnn,x` | `$42 $42 $3C` | 5 | 5 | NVZ |

### CPQ

Q vergleichen (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `cpq $nn` | `$42 $42 $C5` | 4 | 4 | NZC |
| Absolut (abs) | `cpq $nnnn` | `$42 $42 $CD` | 5 | 5 | NZC |
| Indirekt, Z-nachindiziert (izz) | `cpq ($nn),z` | `$42 $42 $D2` | 4 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `cpq $nn,x` | `$42 $42 $D5` | 4 | 4 | NZC |
| Absolut, X-indiziert (abx) | `cpq $nnnn,x` | `$42 $42 $DD` | 5 | 5 | NZC |

### DEQ

Q dekrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `deq` | `$42 $42 $3A` | 3 | 1 | NZ |
| Zeropage (zp) | `deq $nn` | `$42 $42 $C6` | 4 | 6 | NZ |
| Absolut (abs) | `deq $nnnn` | `$42 $42 $CE` | 5 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `deq $nn,x` | `$42 $42 $D6` | 4 | 6 | NZ |
| Absolut, X-indiziert (abx) | `deq $nnnn,x` | `$42 $42 $DE` | 5 | 7 | NZ |

### EORQ

Q Exklusiv-ODER Speicher (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `eorq $nn` | `$42 $42 $45` | 4 | 4 | NZ |
| Absolut (abs) | `eorq $nnnn` | `$42 $42 $4D` | 5 | 5 | NZ |
| Indirekt, Z-nachindiziert (izz) | `eorq ($nn),z` | `$42 $42 $52` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `eorq $nn,x` | `$42 $42 $55` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `eorq $nnnn,x` | `$42 $42 $5D` | 5 | 5 | NZ |

### INQ

Q inkrementieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inq` | `$42 $42 $1A` | 3 | 1 | NZ |
| Zeropage (zp) | `inq $nn` | `$42 $42 $E6` | 4 | 6 | NZ |
| Absolut (abs) | `inq $nnnn` | `$42 $42 $EE` | 5 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `inq $nn,x` | `$42 $42 $F6` | 4 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inq $nnnn,x` | `$42 $42 $FE` | 5 | 7 | NZ |

### LDQ

32-Bit-Wert Q (Z:Y:X:A) laden (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ldq $nn` | `$42 $42 $A5` | 4 | 4 | NZ |
| Absolut (abs) | `ldq $nnnn` | `$42 $42 $AD` | 5 | 5 | NZ |
| Indirekt, Z-nachindiziert (izz) | `ldq ($nn),z` | `$42 $42 $B2` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `ldq $nn,x` | `$42 $42 $B5` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldq $nnnn,x` | `$42 $42 $BD` | 5 | 5 | NZ |

### LSRQ

Q logisch rechts schieben (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsrq $nn` | `$42 $42 $46` | 4 | 6 | NZC |
| Akkumulator (acc) | `lsrq q` | `$42 $42 $4A` | 3 | 1 | NZC |
| Absolut (abs) | `lsrq $nnnn` | `$42 $42 $4E` | 5 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `lsrq $nn,x` | `$42 $42 $56` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsrq $nnnn,x` | `$42 $42 $5E` | 5 | 7 | NZC |

### NEGQ

Q negieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `negq` | `$42 $42 $42` | 3 | 1 | NZ |

### ORQ

Q ODER Speicher (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `orq $nn` | `$42 $42 $05` | 4 | 4 | NZ |
| Absolut (abs) | `orq $nnnn` | `$42 $42 $0D` | 5 | 5 | NZ |
| Indirekt, Z-nachindiziert (izz) | `orq ($nn),z` | `$42 $42 $12` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `orq $nn,x` | `$42 $42 $15` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `orq $nnnn,x` | `$42 $42 $1D` | 5 | 5 | NZ |

### ROLQ

Q links rotieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rolq $nn` | `$42 $42 $26` | 4 | 6 | NZC |
| Akkumulator (acc) | `rolq q` | `$42 $42 $2A` | 3 | 1 | NZC |
| Absolut (abs) | `rolq $nnnn` | `$42 $42 $2E` | 5 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `rolq $nn,x` | `$42 $42 $36` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rolq $nnnn,x` | `$42 $42 $3E` | 5 | 7 | NZC |

### RORQ

Q rechts rotieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rorq $nn` | `$42 $42 $66` | 4 | 6 | NZC |
| Akkumulator (acc) | `rorq q` | `$42 $42 $6A` | 3 | 1 | NZC |
| Absolut (abs) | `rorq $nnnn` | `$42 $42 $6E` | 5 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `rorq $nn,x` | `$42 $42 $76` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rorq $nnnn,x` | `$42 $42 $7E` | 5 | 7 | NZC |

### SBCQ

Q mit Borgen subtrahieren (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sbcq $nn` | `$42 $42 $E5` | 4 | 4 | NVZC |
| Absolut (abs) | `sbcq $nnnn` | `$42 $42 $ED` | 5 | 5 | NVZC |
| Indirekt, Z-nachindiziert (izz) | `sbcq ($nn),z` | `$42 $42 $F2` | 4 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `sbcq $nn,x` | `$42 $42 $F5` | 4 | 4 | NVZC |
| Absolut, X-indiziert (abx) | `sbcq $nnnn,x` | `$42 $42 $FD` | 5 | 5 | NVZC |

### STQ

32-Bit-Wert Q speichern (45GS02)

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stq $nn` | `$42 $42 $85` | 4 | 3 | – |
| Absolut (abs) | `stq $nnnn` | `$42 $42 $8D` | 5 | 4 | – |
| Indirekt, Z-nachindiziert (izz) | `stq ($nn),z` | `$42 $42 $92` | 4 | 6 | – |
| Zeropage, X-indiziert (zpx) | `stq $nn,x` | `$42 $42 $95` | 4 | 3 | – |
| Absolut, X-indiziert (abx) | `stq $nnnn,x` | `$42 $42 $9D` | 5 | 4 | – |
