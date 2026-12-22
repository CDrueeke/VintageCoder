# Befehle des 45GS02 (MEGA65)

Alle Befehle des 45GS02. Die Zyklenangaben gelten für den MEGA65 bei 40 MHz. Sie stammen aus den Tabellen des Xemu-Projekts und sind für Sprünge, BBR/BBS und die Q-Befehle durch Messungen am MEGA65 (ROM 920413) berichtigt. Bei Sprüngen und BBR/BBS steht `a/b` für „nicht genommen/genommen“; auf dem 45GS02 kostet ein genommener Sprung immer gleich viel, die Seitengrenze spielt keine Rolle. Gleichnamige Befehle der 6502-Familie haben hier teils andere Zyklenzahlen und zusätzliche Adressierungsarten.

Befehle, die es auch beim 6502 gibt, zeigen hier Wirkung und Flags; Beispiele stehen bei der 6502-Familie. Wo „Zeropage“ steht, ist die Seite gemeint, die das B-Register wählt (nach dem Start Seite 0). Mit gesetztem E-Flag liegt der Stack wie beim 6502 in einer einzigen Seite, sonst ist der Stackpointer 16 Bit breit.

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

Addiert den Operanden und das Carry zum Akkumulator. Das Ergebnis steht in A.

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

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1 bei einem Übertrag (vorzeichenlos über 255)

Zusätzlich gibt es die Formen `adc ($nn),z` und, mit 32-Bit-Zeiger, `adc [$nn],z`.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### AND

UND mit Akkumulator

Verknüpft den Akkumulator bitweise mit UND mit dem Operanden. Ein Bit bleibt nur 1, wenn es in beiden 1 ist.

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

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### ASL

Arithmetisch links schieben

Schiebt den Wert um ein Bit nach links. Bit 0 wird 0, das bisherige Bit 7 landet im Carry. Ohne Carry ist das eine Multiplikation mit 2.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `asl $nn` | `$06` | 2 | 6 | NZC |
| Akkumulator (acc) | `asl a` | `$0A` | 1 | 1 | NZC |
| Absolut (abs) | `asl $nnnn` | `$0E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### ASR

Arithmetisch rechts schieben, Vorzeichen bleibt (45GS02)

Schiebt nach rechts und behält dabei das Vorzeichen: Bit 7 bleibt, wie es war, Bit 0 geht ins Carry. Ohne Operand wirkt der Befehl auf A.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `asr` | `$43` | 1 | 1 | NZC |
| Zeropage (zp) | `asr $nn` | `$44` | 2 | 6 | NZC |
| Zeropage, X-indiziert (zpx) | `asr $nn,x` | `$54` | 2 | 6 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand, C)

**Beispiel:** -128 halbieren ergibt -64

```asm
        lda #$80
        asr
```

### ASW

16-Bit-Wert im Speicher links schieben (45GS02)

Schiebt ein 16-Bit-Wort im Speicher um ein Bit nach links. Das bisherige Bit 15 geht ins Carry, Bit 0 wird 0.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `asw $nnnn` | `$CB` | 3 | 9 | NZC |

**Flags:** N: Bit 15 des 16-Bit-Ergebnisses; Z: 1, wenn alle 16 Bits 0 sind; C: das hinausgeschobene Bit 15

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand, C)

**Beispiel:** ein Wort verdoppeln

```asm
        asw $c100
```

### BBR0

Verzweigen, wenn Bit 0 des Zeropage-Bytes gelöscht (45GS02; BBR1 bis BBR7 entsprechend)

Verzweigt, wenn Bit 0 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr0 $nn,ziel` | `$0F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr0 $fb, frei
        rts
frei:
        rts
```

### BBR1

Verzweigen, wenn Bit 1 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 1 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr1 $nn,ziel` | `$1F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr1 $fb, frei
        rts
frei:
        rts
```

### BBR2

Verzweigen, wenn Bit 2 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 2 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr2 $nn,ziel` | `$2F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr2 $fb, frei
        rts
frei:
        rts
```

### BBR3

Verzweigen, wenn Bit 3 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 3 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr3 $nn,ziel` | `$3F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr3 $fb, frei
        rts
frei:
        rts
```

### BBR4

Verzweigen, wenn Bit 4 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 4 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr4 $nn,ziel` | `$4F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr4 $fb, frei
        rts
frei:
        rts
```

### BBR5

Verzweigen, wenn Bit 5 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 5 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr5 $nn,ziel` | `$5F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr5 $fb, frei
        rts
frei:
        rts
```

### BBR6

Verzweigen, wenn Bit 6 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 6 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr6 $nn,ziel` | `$6F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr6 $fb, frei
        rts
frei:
        rts
```

### BBR7

Verzweigen, wenn Bit 7 des Zeropage-Bytes gelöscht (45GS02)

Verzweigt, wenn Bit 7 des Zeropage-Bytes 0 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbr7 $nn,ziel` | `$7F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbr7 $fb, frei
        rts
frei:
        rts
```

### BBS0

Verzweigen, wenn Bit 0 des Zeropage-Bytes gesetzt (45GS02; BBS1 bis BBS7 entsprechend)

Verzweigt, wenn Bit 0 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs0 $nn,ziel` | `$8F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs0 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS1

Verzweigen, wenn Bit 1 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 1 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs1 $nn,ziel` | `$9F` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs1 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS2

Verzweigen, wenn Bit 2 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 2 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs2 $nn,ziel` | `$AF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs2 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS3

Verzweigen, wenn Bit 3 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 3 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs3 $nn,ziel` | `$BF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs3 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS4

Verzweigen, wenn Bit 4 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 4 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs4 $nn,ziel` | `$CF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs4 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS5

Verzweigen, wenn Bit 5 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 5 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs5 $nn,ziel` | `$DF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs5 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS6

Verzweigen, wenn Bit 6 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 6 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs6 $nn,ziel` | `$EF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs6 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS7

Verzweigen, wenn Bit 7 des Zeropage-Bytes gesetzt (45GS02)

Verzweigt, wenn Bit 7 des Zeropage-Bytes 1 ist. Der erste Operand ist die Adresse, der zweite das Ziel im Bereich -128 bis +127 Bytes ab dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage + relativer Sprung (zpr) | `bbs7 $nn,ziel` | `$FF` | 3 | 5/6 | – |

**Flags:** keine

**Zugriff:** liest ein Byte der Zeropage und verzweigt abhängig von einem Bit (liest Operand; schreibt PC)

**Beispiel:** ein Bit prüfen und verzweigen

```asm
        bbs7 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BCC

Verzweigen, wenn Carry gelöscht

Verzweigt, wenn das Carry gelöscht ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcc ziel` | `$90` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BCS

Verzweigen, wenn Carry gesetzt

Verzweigt, wenn das Carry gesetzt ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bcs ziel` | `$B0` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BEQ

Verzweigen, wenn gleich (Z=1)

Verzweigt, wenn Z gesetzt ist (Ergebnis gleich 0 oder Werte gleich), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `beq ziel` | `$F0` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BIT

Bits testen

Prüft Bits, ohne A oder den Speicher zu ändern. N und V kommen aus Bit 7 und Bit 6 des Speicherwerts; Z zeigt, ob A und Speicherwert gemeinsame Bits haben.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `bit $nn` | `$24` | 2 | 4 | NVZ |
| Absolut (abs) | `bit $nnnn` | `$2C` | 3 | 5 | NVZ |
| Zeropage, X-indiziert (zpx) | `bit $nn,x` | `$34` | 2 | 4 | NVZ |
| Absolut, X-indiziert (abx) | `bit $nnnn,x` | `$3C` | 3 | 5 | NVZ |
| Sofortwert (imm) | `bit #$nn` | `$89` | 2 | 2 | NVZ |

**Flags:** N: Bit 7 des Speicherwerts; V: Bit 6 des Speicherwerts; Z: 1, wenn die UND-Verknüpfung mit A 0 ergibt

Zusätzlich gibt es `bit $nn,x`, `bit $nnnn,x` und `bit #$nn`. Bei der Sofortform kommen N und V wie bei `bit $nn` aus dem Operanden (am MEGA65 gemessen, ROM 920413); anders als auf dem 65C02 ändert sie also nicht nur Z.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BMI

Verzweigen, wenn negativ

Verzweigt, wenn N gesetzt ist (Bit 7 des Ergebnisses ist 1), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bmi ziel` | `$30` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BNE

Verzweigen, wenn ungleich (Z=0)

Verzweigt, wenn Z gelöscht ist (Ergebnis ungleich 0 oder Werte verschieden), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bne ziel` | `$D0` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BPL

Verzweigen, wenn positiv

Verzweigt, wenn N gelöscht ist (Bit 7 des Ergebnisses ist 0), sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bpl ziel` | `$10` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BRA

Immer verzweigen (45GS02)

Verzweigt immer. Das Ziel liegt höchstens 127 Bytes hinter oder 128 Bytes vor dem nächsten Befehl.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bra ziel` | `$80` | 2 | 4 | – |

**Flags:** keine

**Zugriff:** setzt den Program Counter (schreibt PC)

**Beispiel:** Daten im Code überspringen

```asm
        bra weiter
        .byte $ff
weiter:
        rts
```

### BRK

Software-Interrupt

Software-Interrupt: legt die Adresse zwei Bytes hinter dem Befehl und den Status mit gesetztem B-Bit auf den Stack, sperrt den IRQ und springt über den Vektor `$FFFE`.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `brk` | `$00` | 1 | 9 | BI |

**Flags:** B: 1 in der auf den Stack gelegten Kopie; I: wird gesetzt

Am MEGA65 (ROM 920413) gemessen: `brk` legt die Adresse des Befehls plus 2 und den Status mit gesetzten Bits 4 und 5 auf den Stack und setzt I. Anders als der 65C02 löscht es das D-Flag nicht (Xemu löscht es). In der Interrupt-Routine solltest du deshalb selbst `cld` ausführen.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BSR

Unterprogramm per 16-Bit-Sprung relativ aufrufen (45GS02)

Ruft ein Unterprogramm wie `jsr` auf, gibt das Ziel aber als 16-Bit-Abstand an. Der Aufruf bleibt damit verschiebbar.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `bsr ziel (16 bit)` | `$63` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** legt die Rücksprungadresse auf den Stack und springt (liest PC, SP; schreibt SP, PC)

**Beispiel:** Unterprogramm relativ aufrufen

```asm
        bsr unter
        rts
unter:
        rts
```

### BVC

Verzweigen, wenn kein Overflow

Verzweigt, wenn V gelöscht ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvc ziel` | `$50` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### BVS

Verzweigen bei Overflow

Verzweigt, wenn V gesetzt ist, sonst geht es beim nächsten Befehl weiter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ (rel) | `bvs ziel` | `$70` | 2 | 2/4 | – |

**Flags:** keine

Für weiter entfernte Ziele gibt es lange Sprünge mit 16-Bit-Abstand (`lbne`, `lbeq` …). Mit `.branchlong auto` setzt VCASM sie selbst ein (Warnung W203).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CLC

Carry löschen

Löscht das Carry, vor allem vor einer Addition.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clc` | `$18` | 1 | 1 | C |

**Flags:** C: wird gelöscht

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CLD

Dezimalmodus aus

Schaltet den Dezimalmodus aus; `adc` und `sbc` rechnen danach binär.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cld` | `$D8` | 1 | 1 | D |

**Flags:** D: wird gelöscht

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CLE

Erweitertes Stack-Flag löschen: 16-Bit-Stackpointer (45GS02)

Löscht das E-Flag. Der Stackpointer ist dann 16 Bit breit, und der Stack darf über Seitengrenzen wachsen.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cle` | `$02` | 1 | 3 | E |

**Flags:** E: wird gelöscht

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt E)

**Beispiel:** 16-Bit-Stack bei $7FFF einrichten

```asm
        sei
        cle
        ldx #$ff
        ldy #$7f
        txs
        tys
```

### CLI

Interrupts freigeben

Gibt den IRQ frei. Der NMI ist davon nie betroffen.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `cli` | `$58` | 1 | 3 | I |

**Flags:** I: wird gelöscht

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CLV

Overflow löschen

Löscht das Overflow-Flag. Einen Befehl zum Setzen von V gibt es nicht.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `clv` | `$B8` | 1 | 1 | V |

**Flags:** V: wird gelöscht

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CMP

Akkumulator vergleichen

Vergleicht den Akkumulator mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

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

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CPX

X-Register vergleichen

Vergleicht das X-Register mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpx $nn` | `$E4` | 2 | 4 | NZC |
| Absolut (abs) | `cpx $nnnn` | `$EC` | 3 | 5 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CPY

Y-Register vergleichen

Vergleicht das Y-Register mit dem Operanden, indem er intern subtrahiert; das Ergebnis wird verworfen. Danach gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zeropage (zp) | `cpy $nn` | `$C4` | 2 | 4 | NZC |
| Absolut (abs) | `cpy $nnnn` | `$CC` | 3 | 5 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### CPZ

Z-Register vergleichen (45GS02)

Vergleicht das Z-Register mit dem Operanden wie `cmp`, ohne es zu ändern.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `cpz #$nn` | `$C2` | 2 | 2 | NZC |
| Zeropage (zp) | `cpz $nn` | `$D4` | 2 | 4 | NZC |
| Absolut (abs) | `cpz $nnnn` | `$DC` | 3 | 5 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn das Register größer oder gleich dem Operanden ist (vorzeichenlos)

**Zugriff:** liest den Operanden (liest Z, Operand)

**Beispiel:** höchstens 40 Zeichen lesen

```asm
        ldz #0
schleife:
        lda ($fb),z
        beq ende
        inz
        cpz #40
        bne schleife
ende:
        rts
```

### DEC

Speicher dekrementieren

Zieht 1 vom Speicherwert ab. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dec` | `$3A` | 1 | 1 | NZ |
| Zeropage (zp) | `dec $nn` | `$C6` | 2 | 6 | NZ |
| Absolut (abs) | `dec $nnnn` | `$CE` | 3 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Ohne Operand (`dec`) wirkt der Befehl auf A.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### DEW

16-Bit-Wert in der Zeropage dekrementieren (45GS02)

Zählt ein 16-Bit-Wort in der Zeropage um 1 herunter.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `dew $nn` | `$C3` | 2 | 8 | NZ |

**Flags:** N: Bit 15 des 16-Bit-Ergebnisses; Z: 1, wenn alle 16 Bits 0 sind

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand)

**Beispiel:** Zähler herunterzählen

```asm
        dew $fb
```

### DEX

X dekrementieren

Zählt X um 1 herunter. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dex` | `$CA` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### DEY

Y dekrementieren

Zählt Y um 1 herunter. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dey` | `$88` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### DEZ

Z dekrementieren (45GS02)

Zählt das Z-Register um 1 herunter. Aus 0 wird `$FF`; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `dez` | `$3B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Z; schreibt Z)

**Beispiel:** 10 Bytes rückwärts kopieren

```asm
        ldz #9
schleife:
        lda ($fb),z
        sta ($fd),z
        dez
        bpl schleife
```

### EOM

Keine Operation ($EA); auch Präfix für 32-Bit-Zeiger (45GS02)

Entspricht `nop` (`$EA`) und beendet nach `map` die Interrupt-Sperre.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `eom` | `$EA` | 1 | 1 | – |

**Flags:** keine

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher

`$EA` vor einem Befehl mit `($nn),z` macht den Zeiger 32 Bit breit. Setze deshalb kein `nop` als Füllbyte vor einen solchen Befehl.

**Beispiel:** Ende einer `map`-Folge

```asm
        eom
```

### EOR

Exklusiv-ODER mit Akkumulator

Verknüpft den Akkumulator bitweise mit exklusivem ODER mit dem Operanden. Ein Bit wird 1, wenn es genau in einem von beiden 1 ist; mit `eor #$ff` kehrst du alle Bits um.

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

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### INC

Speicher inkrementieren

Zählt den Speicherwert um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inc` | `$1A` | 1 | 1 | NZ |
| Zeropage (zp) | `inc $nn` | `$E6` | 2 | 6 | NZ |
| Absolut (abs) | `inc $nnnn` | `$EE` | 3 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Ohne Operand (`inc`) wirkt der Befehl auf A.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### INW

16-Bit-Wert in der Zeropage inkrementieren (45GS02)

Zählt ein 16-Bit-Wort in der Zeropage um 1 hoch.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `inw $nn` | `$E3` | 2 | 8 | NZ |

**Flags:** N: Bit 15 des 16-Bit-Ergebnisses; Z: 1, wenn alle 16 Bits 0 sind

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand; schreibt Operand)

**Beispiel:** Zeiger weiterstellen

```asm
        inw $fb
```

### INX

X inkrementieren

Zählt X um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inx` | `$E8` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### INY

Y inkrementieren

Zählt Y um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `iny` | `$C8` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### INZ

Z inkrementieren (45GS02)

Zählt das Z-Register um 1 hoch. Aus `$FF` wird 0; das Carry bleibt unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inz` | `$1B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Z; schreibt Z)

**Beispiel:** 16 Bytes über einen Zeiger lesen

```asm
        ldz #0
schleife:
        lda ($fb),z
        sta $0800,y
        iny
        inz
        cpz #16
        bne schleife
```

### JMP

Sprung

Setzt den Programmablauf an der Zieladresse fort. Die indirekte Form `($nnnn)` holt die Zieladresse aus dem Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jmp $nnnn` | `$4C` | 3 | 5 | – |
| Indirekt (ind) | `jmp ($nnnn)` | `$6C` | 3 | 7 | – |
| Absolut indirekt, X-indiziert (iax) | `jmp ($nnnn,x)` | `$7C` | 3 | 7 | – |

**Flags:** keine

Zusätzlich gibt es `jmp ($nnnn,x)` für Sprungtabellen.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### JSR

Unterprogramm aufrufen

Ruft ein Unterprogramm auf. Vorher legt der Befehl die Rücksprungadresse minus 1 auf den Stack (erst High-, dann Low-Byte).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `jsr $nnnn` | `$20` | 3 | 5 | – |
| Indirekt (ind) | `jsr ($nnnn)` | `$22` | 3 | 8 | – |
| Absolut indirekt, X-indiziert (iax) | `jsr ($nnnn,x)` | `$23` | 3 | 8 | – |

**Flags:** keine

Zusätzlich gibt es die indirekten Formen `jsr ($nnnn)` und `jsr ($nnnn,x)`.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### LBCC

Lange Verzweigung (16 Bit), wenn Carry gelöscht (45GS02)

Verzweigt wie `bcc`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbcc ziel (16 bit)` | `$93` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest C; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbcc weit
        rts
weit:
        rts
```

### LBCS

Lange Verzweigung (16 Bit), wenn Carry gesetzt (45GS02)

Verzweigt wie `bcs`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbcs ziel (16 bit)` | `$B3` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest C; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbcs weit
        rts
weit:
        rts
```

### LBEQ

Lange Verzweigung (16 Bit), wenn gleich (45GS02)

Verzweigt wie `beq`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbeq ziel (16 bit)` | `$F3` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest Z; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbeq weit
        rts
weit:
        rts
```

### LBMI

Lange Verzweigung (16 Bit), wenn negativ (45GS02)

Verzweigt wie `bmi`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbmi ziel (16 bit)` | `$33` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest N; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbmi weit
        rts
weit:
        rts
```

### LBNE

Lange Verzweigung (16 Bit), wenn ungleich (45GS02)

Verzweigt wie `bne`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbne ziel (16 bit)` | `$D3` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest Z; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbne weit
        rts
weit:
        rts
```

### LBPL

Lange Verzweigung (16 Bit), wenn positiv (45GS02)

Verzweigt wie `bpl`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbpl ziel (16 bit)` | `$13` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest N; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbpl weit
        rts
weit:
        rts
```

### LBRA

Lange Verzweigung (16 Bit), immer (45GS02)

Verzweigt immer, mit 16-Bit-Abstand. Der Code bleibt damit verschiebbar.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbra ziel (16 bit)` | `$83` | 3 | 5 | – |

**Flags:** keine

**Zugriff:** setzt den Program Counter (schreibt PC)

**Beispiel:** weit entferntes Ziel relativ anspringen

```asm
        lbra weit
        .fill 200
weit:
        rts
```

### LBVC

Lange Verzweigung (16 Bit), wenn kein Overflow (45GS02)

Verzweigt wie `bvc`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbvc ziel (16 bit)` | `$53` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest V; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbvc weit
        rts
weit:
        rts
```

### LBVS

Lange Verzweigung (16 Bit), bei Overflow (45GS02)

Verzweigt wie `bvs`, aber mit 16-Bit-Abstand. Damit erreichst du jedes Ziel im 64-KB-Adressraum.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Relativ, 16 Bit (rl) | `lbvs ziel (16 bit)` | `$73` | 3 | 4/5 | – |

**Flags:** keine

**Zugriff:** verzweigt, wenn die Bedingung gilt (liest V; schreibt PC)

**Beispiel:** langer bedingter Sprung

```asm
        lbvs weit
        rts
weit:
        rts
```

### LDA

Akkumulator laden

Lädt den Akkumulator mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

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

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Zusätzlich gibt es `lda ($nn),z`, `lda [$nn],z` (32-Bit-Zeiger) und `lda ($nn,sp),y` (stackrelativ).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### LDX

X-Register laden

Lädt das X-Register mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zeropage (zp) | `ldx $nn` | `$A6` | 2 | 4 | NZ |
| Absolut (abs) | `ldx $nnnn` | `$AE` | 3 | 5 | NZ |
| Zeropage, Y-indiziert (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `ldx $nnnn,y` | `$BE` | 3 | 5 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### LDY

Y-Register laden

Lädt das Y-Register mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zeropage (zp) | `ldy $nn` | `$A4` | 2 | 4 | NZ |
| Absolut (abs) | `ldy $nnnn` | `$AC` | 3 | 5 | NZ |
| Zeropage, X-indiziert (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldy $nnnn,x` | `$BC` | 3 | 5 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### LDZ

Z-Register laden (45GS02)

Lädt das Z-Register mit dem Operanden. N und Z richten sich nach dem geladenen Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `ldz #$nn` | `$A3` | 2 | 2 | NZ |
| Absolut (abs) | `ldz $nnnn` | `$AB` | 3 | 5 | NZ |
| Absolut, X-indiziert (abx) | `ldz $nnnn,x` | `$BB` | 3 | 5 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** liest den Operanden (liest Operand; schreibt Z)

**Beispiel:** Z auf 0 setzen, dann `($fb),z` wie `($fb)` benutzen

```asm
        ldz #0
        lda ($fb),z
```

### LSR

Logisch rechts schieben

Schiebt den Wert um ein Bit nach rechts. Bit 7 wird 0, das bisherige Bit 0 landet im Carry. Ohne Carry ist das eine Division durch 2.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsr $nn` | `$46` | 2 | 6 | NZC |
| Akkumulator (acc) | `lsr a` | `$4A` | 1 | 1 | NZC |
| Absolut (abs) | `lsr $nnnn` | `$4E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

**Flags:** N: wird gelöscht; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### MAP

Speicherabbild aus A, X, Y, Z setzen (45GS02)

Stellt die Speicherzuordnung aus A, X, Y und Z ein. Bis zum nächsten `eom` sind alle Interrupts gesperrt, auch der NMI.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `map` | `$5C` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** ändert die Speicherzuordnung (liest A, X, Y, Z)

`map` ändert, was der Prozessor liest und ausführt. Führe den Befehl nur aus Code aus, der danach noch eingeblendet ist.

**Beispiel:** Mapping aufheben

```asm
        lda #0
        tax
        tay
        taz
        map
        eom
```

### NEG

Akkumulator negieren, Zweierkomplement (45GS02)

Bildet das Zweierkomplement von A, also 0 minus A.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `neg` | `$42` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt A)

Zwei `neg` hintereinander (`$42 $42`) sind das Präfix der Q-Befehle.

**Beispiel:** aus 1 wird $FF

```asm
        lda #$01
        neg
```

### ORA

ODER mit Akkumulator

Verknüpft den Akkumulator bitweise mit ODER mit dem Operanden. Ein Bit wird 1, wenn es in mindestens einem von beiden 1 ist.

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

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### PHA

Akkumulator auf den Stack

Legt den Akkumulator auf den Stack.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pha` | `$48` | 1 | 3 | – |

**Flags:** keine

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### PHP

Statusregister auf den Stack

Legt das Statusregister auf den Stack. In der abgelegten Kopie sind das B-Bit und Bit 5 gesetzt.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `php` | `$08` | 1 | 3 | – |

**Flags:** keine

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### PHW

16-Bit-Wert (Konstante oder Speicher) auf den Stack (45GS02)

Legt ein 16-Bit-Wort auf den Stack, als Konstante (`phw #$1234`) oder aus dem Speicher (`phw $1234`). Zuerst wird das Low-Byte abgelegt, sodass das Wort auf dem Stack mit dem High-Byte an der niedrigeren Adresse liegt.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert, 16 Bit (imw) | `phw #$nnnn` | `$F4` | 3 | 6 | – |
| Absolut (abs) | `phw $nnnn` | `$FC` | 3 | 9 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest Operand, SP; schreibt SP)

**Beispiel:** Wort ablegen und in zwei Register zurückholen

```asm
        phw #$1234
        plz
        plx
```

### PHX

X auf den Stack (45GS02)

Legt X auf den Stack.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phx` | `$DA` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest X, SP; schreibt SP)

**Beispiel:** X über einen Aufruf retten

```asm
        phx
        jsr unter
        plx
        rts
unter:
        rts
```

### PHY

Y auf den Stack (45GS02)

Legt Y auf den Stack.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phy` | `$5A` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest Y, SP; schreibt SP)

**Beispiel:** Y über einen Aufruf retten

```asm
        phy
        jsr unter
        ply
        rts
unter:
        rts
```

### PHZ

Z auf den Stack (45GS02)

Legt das Z-Register auf den Stack.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `phz` | `$DB` | 1 | 3 | – |

**Flags:** keine

**Zugriff:** legt auf den Stack (liest Z, SP; schreibt SP)

**Beispiel:** Z über einen Aufruf retten

```asm
        phz
        jsr unter
        plz
        rts
unter:
        rts
```

### PLA

Akkumulator vom Stack

Holt einen Wert vom Stack in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `pla` | `$68` | 1 | 4 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### PLP

Statusregister vom Stack

Holt das Statusregister vom Stack. Alle Flags kommen aus diesem Byte; B und Bit 5 sind kein Teil des Registers.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

**Flags:** N: aus dem Statusbyte vom Stack; V: aus dem Statusbyte vom Stack; D: aus dem Statusbyte vom Stack; I: aus dem Statusbyte vom Stack; Z: aus dem Statusbyte vom Stack; C: aus dem Statusbyte vom Stack

Laut MEGA65 Book stellt `plp` die Flags E und B nicht wieder her.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### PLX

X vom Stack (45GS02)

Holt einen Wert vom Stack nach X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plx` | `$FA` | 1 | 4 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** holt vom Stack (liest SP; schreibt X, SP)

**Beispiel:** X zurückholen

```asm
        phx
        ldx #0
        plx
```

### PLY

Y vom Stack (45GS02)

Holt einen Wert vom Stack nach Y.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `ply` | `$7A` | 1 | 4 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** holt vom Stack (liest SP; schreibt Y, SP)

**Beispiel:** Y zurückholen

```asm
        phy
        ldy #0
        ply
```

### PLZ

Z vom Stack (45GS02)

Holt einen Wert vom Stack in das Z-Register.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `plz` | `$FB` | 1 | 4 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** holt vom Stack (liest SP; schreibt Z, SP)

**Beispiel:** Z zurückholen

```asm
        phz
        ldz #0
        plz
```

### RMB0

Bit 0 im Zeropage-Byte löschen (45GS02; RMB1 bis RMB7 entsprechend)

Löscht Bit 0 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb0 $nn` | `$07` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb0 $fb
```

### RMB1

Bit 1 im Zeropage-Byte löschen (45GS02)

Löscht Bit 1 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb1 $nn` | `$17` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb1 $fb
```

### RMB2

Bit 2 im Zeropage-Byte löschen (45GS02)

Löscht Bit 2 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb2 $nn` | `$27` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb2 $fb
```

### RMB3

Bit 3 im Zeropage-Byte löschen (45GS02)

Löscht Bit 3 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb3 $nn` | `$37` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb3 $fb
```

### RMB4

Bit 4 im Zeropage-Byte löschen (45GS02)

Löscht Bit 4 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb4 $nn` | `$47` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb4 $fb
```

### RMB5

Bit 5 im Zeropage-Byte löschen (45GS02)

Löscht Bit 5 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb5 $nn` | `$57` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb5 $fb
```

### RMB6

Bit 6 im Zeropage-Byte löschen (45GS02)

Löscht Bit 6 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb6 $nn` | `$67` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb6 $fb
```

### RMB7

Bit 7 im Zeropage-Byte löschen (45GS02)

Löscht Bit 7 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rmb7 $nn` | `$77` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit löschen

```asm
        rmb7 $fb
```

### ROL

Rotieren links

Rotiert den Wert durch das Carry um ein Bit nach links: das Carry wird Bit 0, das bisherige Bit 7 wird Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rol $nn` | `$26` | 2 | 6 | NZC |
| Akkumulator (acc) | `rol a` | `$2A` | 1 | 1 | NZC |
| Absolut (abs) | `rol $nnnn` | `$2E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 7

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### ROR

Rotieren rechts

Rotiert den Wert durch das Carry um ein Bit nach rechts: das Carry wird Bit 7, das bisherige Bit 0 wird Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ror $nn` | `$66` | 2 | 6 | NZC |
| Akkumulator (acc) | `ror a` | `$6A` | 1 | 1 | NZC |
| Absolut (abs) | `ror $nnnn` | `$6E` | 3 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolut, X-indiziert (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist; C: das hinausgeschobene Bit 0

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### ROW

16-Bit-Wert im Speicher links rotieren (45GS02)

Rotiert ein 16-Bit-Wort im Speicher durch das Carry um ein Bit nach links: das Carry wird Bit 0, das bisherige Bit 15 wird Carry.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut (abs) | `row $nnnn` | `$EB` | 3 | 9 | NZC |

**Flags:** N: Bit 15 des 16-Bit-Ergebnisses; Z: 1, wenn alle 16 Bits 0 sind; C: das hinausgeschobene Bit 15

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Operand, C; schreibt Operand, C)

**Beispiel:** ein Wort rotieren

```asm
        clc
        row $c100
```

### RTI

Rückkehr vom Interrupt

Kehrt aus einem Interrupt zurück: holt erst das Statusregister, dann den Program Counter vom Stack. Anders als bei `rts` wird nicht 1 addiert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

**Flags:** N: aus dem Statusbyte vom Stack; V: aus dem Statusbyte vom Stack; D: aus dem Statusbyte vom Stack; I: aus dem Statusbyte vom Stack; Z: aus dem Statusbyte vom Stack; C: aus dem Statusbyte vom Stack

Laut MEGA65 Book setzt `rti` weder B noch E.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### RTS

Rückkehr vom Unterprogramm

Kehrt aus einem Unterprogramm zurück: holt die Adresse vom Stack und setzt den Program Counter auf den Wert plus 1.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `rts` | `$60` | 1 | 5 | – |
| Sofortwert (imm) | `rts #$nn` | `$62` | 2 | 5 | – |

**Flags:** keine

Mit `rts #$nn` entfernt der Befehl nach der Rückkehr zusätzlich `nn` Bytes vom Stack, etwa übergebene Parameter.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### SBC

Subtraktion mit Borgen

Zieht den Operanden vom Akkumulator ab, dazu 1, wenn das Carry gelöscht ist. Das Ergebnis steht in A.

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

**Flags:** N: Bit 7 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn das Ergebnis 0 ist; C: 1, wenn kein Borgen nötig war

Zusätzlich gibt es die Formen `sbc ($nn),z` und, mit 32-Bit-Zeiger, `sbc [$nn],z`.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### SEC

Carry setzen

Setzt das Carry, vor allem vor einer Subtraktion.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sec` | `$38` | 1 | 1 | C |

**Flags:** C: wird gesetzt

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### SED

Dezimalmodus an

Schaltet den Dezimalmodus ein; `adc` und `sbc` rechnen danach in gepacktem BCD.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sed` | `$F8` | 1 | 1 | D |

**Flags:** D: wird gesetzt

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### SEE

Erweitertes Stack-Flag setzen: 8-Bit-Stackpointer (45GS02)

Setzt das E-Flag. Der Stack liegt dann wie beim 6502 in einer Seite; welche Seite, bestimmt das High-Byte des Stackpointers (`tys`).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `see` | `$03` | 1 | 1 | E |

**Flags:** E: wird gesetzt

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (schreibt E)

**Beispiel:** Stack wie beim 6502 in Seite 1

```asm
        see
        ldy #$01
        tys
        ldx #$ff
        txs
```

### SEI

Interrupts sperren

Sperrt den IRQ, zum Beispiel während du einen Vektor änderst. Der NMI bleibt möglich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `sei` | `$78` | 1 | 1 | I |

**Flags:** I: wird gesetzt

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### SMB0

Bit 0 im Zeropage-Byte setzen (45GS02; SMB1 bis SMB7 entsprechend)

Setzt Bit 0 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb0 $nn` | `$87` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb0 $fb
```

### SMB1

Bit 1 im Zeropage-Byte setzen (45GS02)

Setzt Bit 1 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb1 $nn` | `$97` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb1 $fb
```

### SMB2

Bit 2 im Zeropage-Byte setzen (45GS02)

Setzt Bit 2 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb2 $nn` | `$A7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb2 $fb
```

### SMB3

Bit 3 im Zeropage-Byte setzen (45GS02)

Setzt Bit 3 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb3 $nn` | `$B7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb3 $fb
```

### SMB4

Bit 4 im Zeropage-Byte setzen (45GS02)

Setzt Bit 4 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb4 $nn` | `$C7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb4 $fb
```

### SMB5

Bit 5 im Zeropage-Byte setzen (45GS02)

Setzt Bit 5 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb5 $nn` | `$D7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb5 $fb
```

### SMB6

Bit 6 im Zeropage-Byte setzen (45GS02)

Setzt Bit 6 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb6 $nn` | `$E7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb6 $fb
```

### SMB7

Bit 7 im Zeropage-Byte setzen (45GS02)

Setzt Bit 7 im Zeropage-Byte. Die anderen Bits und die Register bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `smb7 $nn` | `$F7` | 2 | 6 | – |

**Flags:** keine

**Zugriff:** liest, ändert und schreibt ein Byte der Zeropage (liest Operand; schreibt Operand)

**Beispiel:** ein einzelnes Bit setzen

```asm
        smb7 $fb
```

### STA

Akkumulator speichern

Speichert A im Speicher. Flags bleiben unverändert.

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

**Flags:** keine

Zusätzlich gibt es `sta ($nn),z`, `sta [$nn],z` (32-Bit-Zeiger) und `sta ($nn,sp),y` (stackrelativ).

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### STX

X-Register speichern

Speichert X im Speicher. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolut (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `stx $nn,y` | `$96` | 2 | 3 | – |
| Absolut, Y-indiziert (aby) | `stx $nnnn,y` | `$9B` | 3 | 4 | – |

**Flags:** keine

Zusätzlich gibt es `stx $nnnn,y`.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### STY

Y-Register speichern

Speichert Y im Speicher. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolut, X-indiziert (abx) | `sty $nnnn,x` | `$8B` | 3 | 4 | – |
| Absolut (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zeropage, X-indiziert (zpx) | `sty $nn,x` | `$94` | 2 | 3 | – |

**Flags:** keine

Zusätzlich gibt es `sty $nnnn,x`.

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### STZ

Z-Register speichern (45GS02)

Speichert das Z-Register. Der Befehl schreibt nicht immer 0, sondern den Inhalt von Z.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stz $nn` | `$64` | 2 | 3 | – |
| Zeropage, X-indiziert (zpx) | `stz $nn,x` | `$74` | 2 | 3 | – |
| Absolut (abs) | `stz $nnnn` | `$9C` | 3 | 4 | – |
| Absolut, X-indiziert (abx) | `stz $nnnn,x` | `$9E` | 3 | 4 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest Z; schreibt Operand)

Beim 65C02 schreibt `stz` die feste 0. Setze auf dem 45GS02 vorher `ldz #0`, wenn du Nullen brauchst.

**Beispiel:** mit Z = 0 zwei Adressen löschen

```asm
        ldz #0
        stz $d020
        stz $d021
```

### TAB

A nach B, dem Basisseitenregister (45GS02)

Kopiert den Akkumulator in das B-Register. B wählt die Seite, die die kurzen Adressen (Zeropage) verwenden.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tab` | `$5B` | 1 | 1 | – |

**Flags:** keine

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt B)

KERNAL-Aufrufe erwarten B = 0. Stelle B vor dem Aufruf zurück.

**Beispiel:** Basisseite umschalten und zurück

```asm
        lda #$16
        tab
        lda $00
        lda #$00
        tab
```

### TAX

A nach X

Kopiert den Akkumulator nach X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tax` | `$AA` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TAY

A nach Y

Kopiert den Akkumulator nach Y.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tay` | `$A8` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TAZ

A nach Z (45GS02)

Kopiert den Akkumulator nach Z.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `taz` | `$4B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest A; schreibt Z)

**Beispiel:** Z auf 0 setzen

```asm
        lda #0
        taz
```

### TBA

B (Basisseitenregister) nach A (45GS02)

Kopiert das B-Register in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tba` | `$7B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest B; schreibt A)

**Beispiel:** B sichern

```asm
        tba
        pha
```

### TRB

Bits des Akkumulators im Speicher löschen und testen (45GS02)

Löscht im Speicher alle Bits, die in A gesetzt sind (M UND NICHT A). Z zeigt, ob A und der alte Speicherwert gemeinsame Bits hatten.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `trb $nn` | `$14` | 2 | 6 | Z |
| Absolut (abs) | `trb $nnnn` | `$1C` | 3 | 7 | Z |

**Flags:** Z: 1, wenn die UND-Verknüpfung mit A 0 ergibt

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand; schreibt Operand)

Auf `$00` und `$01` funktionieren `trb` und `tsb` nicht, weil diese Adressen nur beschreibbar sind.

**Beispiel:** Rasterinterrupt abschalten

```asm
        lda #$01
        trb $d01a
```

### TSB

Bits des Akkumulators im Speicher setzen und testen (45GS02)

Setzt im Speicher alle Bits, die in A gesetzt sind (M ODER A). Z zeigt, ob A und der alte Speicherwert gemeinsame Bits hatten.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `tsb $nn` | `$04` | 2 | 6 | Z |
| Absolut (abs) | `tsb $nnnn` | `$0C` | 3 | 7 | Z |

**Flags:** Z: 1, wenn die UND-Verknüpfung mit A 0 ergibt

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest A, Operand; schreibt Operand)

**Beispiel:** Rasterinterrupt einschalten

```asm
        lda #$01
        tsb $d01a
```

### TSX

Stackpointer nach X

Kopiert den Stackpointer nach X.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsx` | `$BA` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TSY

High-Byte des Stackpointers nach Y (45GS02)

Kopiert das High-Byte des Stackpointers nach Y.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tsy` | `$0B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest SP; schreibt Y)

**Beispiel:** Stack-Seite ablegen

```asm
        tsy
        sty $fb
```

### TXA

X nach A

Kopiert X in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txa` | `$8A` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TXS

X nach Stackpointer

Setzt den Stackpointer auf den Wert in X. Flags bleiben unverändert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `txs` | `$9A` | 1 | 1 | – |

**Flags:** keine

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TYA

Y nach A

Kopiert Y in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tya` | `$98` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

Beispiel, Zugriff und Register stehen unter [Befehle der 6502-Familie](help:asm-op-6502).

### TYS

Y in das High-Byte des Stackpointers (45GS02)

Setzt das High-Byte des Stackpointers auf den Wert in Y.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tys` | `$2B` | 1 | 1 | – |

**Flags:** keine

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Y; schreibt SP)

**Beispiel:** Stack-Seite wählen

```asm
        ldy #$01
        tys
```

### TZA

Z nach A (45GS02)

Kopiert Z in den Akkumulator.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `tza` | `$6B` | 1 | 1 | NZ |

**Flags:** N: Bit 7 des Ergebnisses; Z: 1, wenn das Ergebnis 0 ist

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Z; schreibt A)

**Beispiel:** Z auf den Stack retten

```asm
        tza
        pha
```

## Q-Befehle (32 Bit)

Q-Befehle arbeiten auf dem 32-Bit-Register Q aus A, X, Y und Z. Der Maschinencode ist der des Grundbefehls mit dem Präfix `$42 $42` davor. Mit `[$nn],z` kommt zusätzlich das Präfix `$EA` hinzu. Die Zyklenspalte nennt die am MEGA65 gemessenen Zyklen samt Präfix; für Formen, die nicht gemessen sind, steht der Wert des Grundbefehls. Bei allen Q-Befehlen außer `ldq` wird Z nicht zur Zeigeradresse addiert; `($nn)` und `($nn),z` ergeben dieselben Bytes, die Tabellen führen die Form deshalb als `($nn)`. Die Formen mit `,x` (zum Beispiel `adcq $nn,x`) führt das MEGA65 Book als reserviert; am MEGA65 arbeiten sie als 32-Bit-Befehle, Xemu führt sie dagegen wie 8-Bit-Befehle aus. Die 32-Bit-Zeigerform `[$nn],z` (Präfix `$EA`) gilt für `ldq` und die übrigen Q-Befehle ebenso, mit denselben Regeln für Z.

### ADCQ

Q mit Carry addieren (45GS02)

Addiert einen 32-Bit-Wert und das Carry zu Q.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `adcq $nn` | `$42 $42 $65` | 4 | 11 | NVZC |
| Absolut (abs) | `adcq $nnnn` | `$42 $42 $6D` | 5 | 12 | NVZC |
| Indirekt (ind) | `adcq ($nn)` | `$42 $42 $72` | 4 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `adcq $nn,x` | `$42 $42 $75` | 4 | 4 | NVZC |
| Absolut, X-indiziert (abx) | `adcq $nnnn,x` | `$42 $42 $7D` | 5 | 5 | NVZC |

**Flags:** N: Bit 31 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn alle 32 Bits 0 sind; C: 1 bei einem Übertrag aus Bit 31

**Zugriff:** liest den Operanden (liest Q, Operand, C, D; schreibt Q)

Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`. Im Dezimalmodus ist das Ergebnis der Q-Befehle laut Quellen nicht festgelegt. Schalte ihn mit `cld` aus.

**Beispiel:** zwei 32-Bit-Zahlen addieren

```asm
        clc
        ldq $fb
        adcq $f7
        stq $fb
```

### ANDQ

Q UND Speicher (45GS02)

Verknüpft Q bitweise mit UND mit einem 32-Bit-Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `andq $nn` | `$42 $42 $25` | 4 | 11 | NZ |
| Absolut (abs) | `andq $nnnn` | `$42 $42 $2D` | 5 | 12 | NZ |
| Indirekt (ind) | `andq ($nn)` | `$42 $42 $32` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `andq $nn,x` | `$42 $42 $35` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `andq $nnnn,x` | `$42 $42 $3D` | 5 | 5 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest den Operanden (liest Q, Operand; schreibt Q)

Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`.

**Beispiel:** 32 Bits verknüpfen

```asm
        ldq $fb
        andq $f7
        stq $fb
```

### ASLQ

Q links schieben (45GS02)

Schiebt einen 32-Bit-Wert um ein Bit nach links, Bit 31 geht ins Carry. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `aslq $nn` | `$42 $42 $06` | 4 | 17 | NZC |
| Akkumulator (acc) | `aslq q` | `$42 $42 $0A` | 3 | 4 | NZC |
| Absolut (abs) | `aslq $nnnn` | `$42 $42 $0E` | 5 | 18 | NZC |
| Zeropage, X-indiziert (zpx) | `aslq $nn,x` | `$42 $42 $16` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `aslq $nnnn,x` | `$42 $42 $1E` | 5 | 7 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: das hinausgeschobene Bit 31

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q; schreibt Q, C)

**Beispiel:** eine 32-Bit-Zahl verdoppeln

```asm
        ldq $fb
        aslq
        stq $fb
```

### ASRQ

Q arithmetisch rechts schieben (45GS02)

Schiebt nach rechts und behält Bit 31 (das Vorzeichen), Bit 0 geht ins Carry. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `asrq` | `$42 $42 $43` | 3 | 4 | NZC |
| Zeropage (zp) | `asrq $nn` | `$42 $42 $44` | 4 | 17 | NZC |
| Zeropage, X-indiziert (zpx) | `asrq $nn,x` | `$42 $42 $54` | 4 | 6 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q; schreibt Q, C)

**Beispiel:** eine negative 32-Bit-Zahl halbieren

```asm
        ldq $fb
        asrq
        stq $fb
```

### BITQ

Bits von Q testen (45GS02)

Prüft 32 Bits wie `bit`, ohne Q oder den Speicher zu ändern.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `bitq $nn` | `$42 $42 $24` | 4 | 11 | NVZ |
| Absolut (abs) | `bitq $nnnn` | `$42 $42 $2C` | 5 | 12 | NVZ |
| Zeropage, X-indiziert (zpx) | `bitq $nn,x` | `$42 $42 $34` | 4 | 4 | NVZ |
| Absolut, X-indiziert (abx) | `bitq $nnnn,x` | `$42 $42 $3C` | 5 | 5 | NVZ |

**Flags:** N: Bit 31 des Speicherwerts; V: Bit 30 des Speicherwerts; Z: 1, wenn die UND-Verknüpfung mit Q 0 ergibt

**Zugriff:** liest den Operanden (liest Q, Operand)

**Beispiel:** prüfen, ob Bit 0 eines 32-Bit-Werts gesetzt ist

```asm
        lda #1
        ldx #0
        ldy #0
        ldz #0
        bitq $fb
```

### CPQ

Q vergleichen (45GS02)

Vergleicht Q mit einem 32-Bit-Wert wie `cmp`, ohne Q zu ändern.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `cpq $nn` | `$42 $42 $C5` | 4 | 11 | NZC |
| Absolut (abs) | `cpq $nnnn` | `$42 $42 $CD` | 5 | 12 | NZC |
| Indirekt (ind) | `cpq ($nn)` | `$42 $42 $D2` | 4 | 7 | NZC |
| Zeropage, X-indiziert (zpx) | `cpq $nn,x` | `$42 $42 $D5` | 4 | 4 | NZC |
| Absolut, X-indiziert (abx) | `cpq $nnnn,x` | `$42 $42 $DD` | 5 | 5 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: 1, wenn Q größer oder gleich dem Speicherwert ist (vorzeichenlos)

**Zugriff:** liest den Operanden (liest Q, Operand)

Das MEGA65 Book nennt den Befehl `cmpq`; VCASM nimmt beide Schreibweisen. Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`.

**Beispiel:** zwei 32-Bit-Zahlen vergleichen

```asm
        ldq $fb
        cpq $f7
        beq gleich
        rts
gleich:
        rts
```

### DEQ

Q dekrementieren (45GS02)

Zählt einen 32-Bit-Wert um 1 herunter. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `deq` | `$42 $42 $3A` | 3 | 4 | NZ |
| Zeropage (zp) | `deq $nn` | `$42 $42 $C6` | 4 | 17 | NZ |
| Absolut (abs) | `deq $nnnn` | `$42 $42 $CE` | 5 | 18 | NZ |
| Zeropage, X-indiziert (zpx) | `deq $nn,x` | `$42 $42 $D6` | 4 | 6 | NZ |
| Absolut, X-indiziert (abx) | `deq $nnnn,x` | `$42 $42 $DE` | 5 | 7 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q; schreibt Q)

**Beispiel:** eine 32-Bit-Zahl herunterzählen

```asm
        ldq $fb
        deq
        stq $fb
```

### EORQ

Q Exklusiv-ODER Speicher (45GS02)

Verknüpft Q bitweise mit exklusivem ODER mit einem 32-Bit-Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `eorq $nn` | `$42 $42 $45` | 4 | 11 | NZ |
| Absolut (abs) | `eorq $nnnn` | `$42 $42 $4D` | 5 | 12 | NZ |
| Indirekt (ind) | `eorq ($nn)` | `$42 $42 $52` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `eorq $nn,x` | `$42 $42 $55` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `eorq $nnnn,x` | `$42 $42 $5D` | 5 | 5 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest den Operanden (liest Q, Operand; schreibt Q)

Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`.

**Beispiel:** 32 Bits verknüpfen

```asm
        ldq $fb
        eorq $f7
        stq $fb
```

### INQ

Q inkrementieren (45GS02)

Zählt einen 32-Bit-Wert um 1 hoch. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `inq` | `$42 $42 $1A` | 3 | 4 | NZ |
| Zeropage (zp) | `inq $nn` | `$42 $42 $E6` | 4 | 17 | NZ |
| Absolut (abs) | `inq $nnnn` | `$42 $42 $EE` | 5 | 18 | NZ |
| Zeropage, X-indiziert (zpx) | `inq $nn,x` | `$42 $42 $F6` | 4 | 6 | NZ |
| Absolut, X-indiziert (abx) | `inq $nnnn,x` | `$42 $42 $FE` | 5 | 7 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q; schreibt Q)

**Beispiel:** eine 32-Bit-Zahl hochzählen

```asm
        ldq $fb
        inq
        stq $fb
```

### LDQ

32-Bit-Wert Q (Z:Y:X:A) laden (45GS02)

Lädt 4 Bytes in Q: A bekommt das niederwertigste Byte, dann X, Y und Z das höchstwertige.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `ldq $nn` | `$42 $42 $A5` | 4 | 10 | NZ |
| Absolut (abs) | `ldq $nnnn` | `$42 $42 $AD` | 5 | 11 | NZ |
| Indirekt, Z-nachindiziert (izz) | `ldq ($nn),z` | `$42 $42 $B2` | 4 | 13 | NZ |
| Zeropage, X-indiziert (zpx) | `ldq $nn,x` | `$42 $42 $B5` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `ldq $nnnn,x` | `$42 $42 $BD` | 5 | 5 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest den Operanden (liest Operand; schreibt Q)

Anders als bei den anderen Q-Befehlen wird bei `ldq ($nn),z` und `ldq [$nn],z` das Z-Register zum Zeiger addiert.

**Beispiel:** 4 Bytes ab $FB laden

```asm
        ldq $fb
```

### LSRQ

Q logisch rechts schieben (45GS02)

Schiebt einen 32-Bit-Wert um ein Bit nach rechts, Bit 0 geht ins Carry, Bit 31 wird 0. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `lsrq $nn` | `$42 $42 $46` | 4 | 17 | NZC |
| Akkumulator (acc) | `lsrq q` | `$42 $42 $4A` | 3 | 4 | NZC |
| Absolut (abs) | `lsrq $nnnn` | `$42 $42 $4E` | 5 | 18 | NZC |
| Zeropage, X-indiziert (zpx) | `lsrq $nn,x` | `$42 $42 $56` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `lsrq $nnnn,x` | `$42 $42 $5E` | 5 | 7 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q; schreibt Q, C)

**Beispiel:** eine 32-Bit-Zahl halbieren

```asm
        ldq $fb
        lsrq
        stq $fb
```

### NEGQ

Q negieren (45GS02)

Von VCASM angenommene Schreibweise für `neg` mit Q-Präfix (`$42 $42 $42`).

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Implizit (imp) | `negq` | `$42 $42 $42` | 3 | 3 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** nur Register und Flags, kein Datenzugriff auf den Speicher (liest Q; schreibt Q)

Weder das MEGA65 Book noch die 45GS02 Quick Reference beschreiben `negq`. Am MEGA65 (ROM 920413) negiert `negq` nur A, wie drei `neg` hintereinander; X, Y und Z bleiben. Xemu rechnet dagegen eine 32-Bit-Negation. Verlasse dich nicht darauf.

**Beispiel:** Schreibweise ansehen, nicht verlassen

```asm
        ldq $fb
        negq
        stq $fb
```

### ORQ

Q ODER Speicher (45GS02)

Verknüpft Q bitweise mit ODER mit einem 32-Bit-Wert.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `orq $nn` | `$42 $42 $05` | 4 | 11 | NZ |
| Absolut (abs) | `orq $nnnn` | `$42 $42 $0D` | 5 | 12 | NZ |
| Indirekt (ind) | `orq ($nn)` | `$42 $42 $12` | 4 | 7 | NZ |
| Zeropage, X-indiziert (zpx) | `orq $nn,x` | `$42 $42 $15` | 4 | 4 | NZ |
| Absolut, X-indiziert (abx) | `orq $nnnn,x` | `$42 $42 $1D` | 5 | 5 | NZ |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind

**Zugriff:** liest den Operanden (liest Q, Operand; schreibt Q)

Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`.

**Beispiel:** 32 Bits verknüpfen

```asm
        ldq $fb
        orq $f7
        stq $fb
```

### ROLQ

Q links rotieren (45GS02)

Rotiert einen 32-Bit-Wert durch das Carry um ein Bit nach links. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rolq $nn` | `$42 $42 $26` | 4 | 17 | NZC |
| Akkumulator (acc) | `rolq q` | `$42 $42 $2A` | 3 | 4 | NZC |
| Absolut (abs) | `rolq $nnnn` | `$42 $42 $2E` | 5 | 18 | NZC |
| Zeropage, X-indiziert (zpx) | `rolq $nn,x` | `$42 $42 $36` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rolq $nnnn,x` | `$42 $42 $3E` | 5 | 7 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: das hinausgeschobene Bit 31

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q, C; schreibt Q, C)

**Beispiel:** um ein Bit rotieren

```asm
        ldq $fb
        rolq
        stq $fb
```

### RORQ

Q rechts rotieren (45GS02)

Rotiert einen 32-Bit-Wert durch das Carry um ein Bit nach rechts. Ohne Operand wirkt der Befehl auf Q selbst, mit Operand auf 4 Bytes im Speicher.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `rorq $nn` | `$42 $42 $66` | 4 | 17 | NZC |
| Akkumulator (acc) | `rorq q` | `$42 $42 $6A` | 3 | 4 | NZC |
| Absolut (abs) | `rorq $nnnn` | `$42 $42 $6E` | 5 | 18 | NZC |
| Zeropage, X-indiziert (zpx) | `rorq $nn,x` | `$42 $42 $76` | 4 | 6 | NZC |
| Absolut, X-indiziert (abx) | `rorq $nnnn,x` | `$42 $42 $7E` | 5 | 7 | NZC |

**Flags:** N: Bit 31 des Ergebnisses; Z: 1, wenn alle 32 Bits 0 sind; C: das hinausgeschobene Bit 0

**Zugriff:** liest, ändert und schreibt denselben Speicherplatz (liest Q, C; schreibt Q, C)

**Beispiel:** um ein Bit rotieren

```asm
        ldq $fb
        rorq
        stq $fb
```

### SBCQ

Q mit Borgen subtrahieren (45GS02)

Zieht einen 32-Bit-Wert von Q ab, dazu 1, wenn das Carry gelöscht ist.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `sbcq $nn` | `$42 $42 $E5` | 4 | 11 | NVZC |
| Absolut (abs) | `sbcq $nnnn` | `$42 $42 $ED` | 5 | 12 | NVZC |
| Indirekt (ind) | `sbcq ($nn)` | `$42 $42 $F2` | 4 | 7 | NVZC |
| Zeropage, X-indiziert (zpx) | `sbcq $nn,x` | `$42 $42 $F5` | 4 | 4 | NVZC |
| Absolut, X-indiziert (abx) | `sbcq $nnnn,x` | `$42 $42 $FD` | 5 | 5 | NVZC |

**Flags:** N: Bit 31 des Ergebnisses; V: Overflow der vorzeichenbehafteten Rechnung; Z: 1, wenn alle 32 Bits 0 sind; C: 1, wenn kein Borgen nötig war

**Zugriff:** liest den Operanden (liest Q, Operand, C, D; schreibt Q)

Bei der Form mit Zeiger wird Z nicht addiert (Z ist Teil von Q); `($nn),z` entspricht `($nn)`. Im Dezimalmodus ist das Ergebnis der Q-Befehle laut Quellen nicht festgelegt. Schalte ihn mit `cld` aus.

**Beispiel:** zwei 32-Bit-Zahlen subtrahieren

```asm
        sec
        ldq $fb
        sbcq $f7
        stq $fb
```

### STQ

32-Bit-Wert Q speichern (45GS02)

Speichert Q als 4 Bytes: A zuerst, Z zuletzt.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Zeropage (zp) | `stq $nn` | `$42 $42 $85` | 4 | 9 | – |
| Absolut (abs) | `stq $nnnn` | `$42 $42 $8D` | 5 | 10 | – |
| Indirekt (ind) | `stq ($nn)` | `$42 $42 $92` | 4 | 12 | – |
| Zeropage, X-indiziert (zpx) | `stq $nn,x` | `$42 $42 $95` | 4 | 3 | – |
| Absolut, X-indiziert (abx) | `stq $nnnn,x` | `$42 $42 $9D` | 5 | 4 | – |

**Flags:** keine

**Zugriff:** schreibt in den Speicher (liest Q; schreibt Operand)

Das Präfix `$42 $42` wird wie zweimal `neg` ausgeführt. N und Z können sich deshalb ändern, obwohl `stq` selbst keine Flags setzt.

**Beispiel:** 4 Bytes kopieren

```asm
        ldq $fb
        stq $c000
```
