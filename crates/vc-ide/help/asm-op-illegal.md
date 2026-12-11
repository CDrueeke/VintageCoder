# Undokumentierte Befehle (6502-Familie)

Diese Befehle hat der Hersteller nicht beschrieben, die NMOS-Prozessoren führen sie trotzdem aus. Mit `illegals = allow` im `.cpu`-Kopf übersetzt VCASM sie ohne Meldung, mit `illegals = warn` und ebenso ohne `.cpu`-Kopf mit der Warnung **W104**, mit `illegals = deny` gar nicht. Der 45GS02 kennt sie nicht.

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
| `TAS` | instabil: A AND X nach SP (undokumentiert) |
| `XAA` | instabil: X nach A, AND Operand (undokumentiert) |

## Formen im Einzelnen

### ALR

AND, dann LSR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `alr #$nn` | `$4B` | 2 | 2 | NZC |

### ANC

AND, Bit 7 nach Carry (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `anc #$nn` | `$0B` | 2 | 2 | NZC |
| Sofortwert (imm) | `anc #$nn` | `$2B` | 2 | 2 | NZC |

### ARR

AND, dann ROR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `arr #$nn` | `$6B` | 2 | 2 | NVZC |

### AXS

(A AND X) minus Operand nach X (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `axs #$nn` | `$CB` | 2 | 2 | NZC |

### DCP

DEC, dann CMP (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `dcp ($nn,x)` | `$C3` | 2 | 8 | NZC |
| Zeropage (zp) | `dcp $nn` | `$C7` | 2 | 5 | NZC |
| Absolut (abs) | `dcp $nnnn` | `$CF` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `dcp ($nn),y` | `$D3` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `dcp $nn,x` | `$D7` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `dcp $nnnn,y` | `$DB` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `dcp $nnnn,x` | `$DF` | 3 | 7 | NZC |

### ISC

INC, dann SBC (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `isc ($nn,x)` | `$E3` | 2 | 8 | NVZC |
| Zeropage (zp) | `isc $nn` | `$E7` | 2 | 5 | NVZC |
| Absolut (abs) | `isc $nnnn` | `$EF` | 3 | 6 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `isc ($nn),y` | `$F3` | 2 | 8 | NVZC |
| Zeropage, X-indiziert (zpx) | `isc $nn,x` | `$F7` | 2 | 6 | NVZC |
| Absolut, Y-indiziert (aby) | `isc $nnnn,y` | `$FB` | 3 | 7 | NVZC |
| Absolut, X-indiziert (abx) | `isc $nnnn,x` | `$FF` | 3 | 7 | NVZC |

### JAM

Prozessor bleibt stehen (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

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

### LAS

Speicher AND Stackpointer nach A, X, SP (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `las $nnnn,y` | `$BB` | 3 | 4+1 | NZ |

### LAX

A und X laden (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `lax ($nn,x)` | `$A3` | 2 | 6 | NZ |
| Zeropage (zp) | `lax $nn` | `$A7` | 2 | 3 | NZ |
| Absolut (abs) | `lax $nnnn` | `$AF` | 3 | 4 | NZ |
| Indirekt, Y-nachindiziert (izy) | `lax ($nn),y` | `$B3` | 2 | 5+1 | NZ |
| Zeropage, Y-indiziert (zpy) | `lax $nn,y` | `$B7` | 2 | 4 | NZ |
| Absolut, Y-indiziert (aby) | `lax $nnnn,y` | `$BF` | 3 | 4+1 | NZ |

### LXA

instabil: A und X laden (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `lxa #$nn` | `$AB` | 2 | 2 | NZ |

### NOP

Keine Operation

Verhält sich auf den üblichen Chips gleich.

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

### RLA

ROL, dann AND (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `rla ($nn,x)` | `$23` | 2 | 8 | NZC |
| Zeropage (zp) | `rla $nn` | `$27` | 2 | 5 | NZC |
| Absolut (abs) | `rla $nnnn` | `$2F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `rla ($nn),y` | `$33` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `rla $nn,x` | `$37` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `rla $nnnn,y` | `$3B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `rla $nnnn,x` | `$3F` | 3 | 7 | NZC |

### RRA

ROR, dann ADC (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `rra ($nn,x)` | `$63` | 2 | 8 | NVZC |
| Zeropage (zp) | `rra $nn` | `$67` | 2 | 5 | NVZC |
| Absolut (abs) | `rra $nnnn` | `$6F` | 3 | 6 | NVZC |
| Indirekt, Y-nachindiziert (izy) | `rra ($nn),y` | `$73` | 2 | 8 | NVZC |
| Zeropage, X-indiziert (zpx) | `rra $nn,x` | `$77` | 2 | 6 | NVZC |
| Absolut, Y-indiziert (aby) | `rra $nnnn,y` | `$7B` | 3 | 7 | NVZC |
| Absolut, X-indiziert (abx) | `rra $nnnn,x` | `$7F` | 3 | 7 | NVZC |

### SAX

A AND X speichern (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sax ($nn,x)` | `$83` | 2 | 6 | – |
| Zeropage (zp) | `sax $nn` | `$87` | 2 | 3 | – |
| Absolut (abs) | `sax $nnnn` | `$8F` | 3 | 4 | – |
| Zeropage, Y-indiziert (zpy) | `sax $nn,y` | `$97` | 2 | 4 | – |

### SBC

Subtraktion mit Borgen

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `sbc #$nn` | `$EB` | 2 | 2 | NVZC |

### SHA

instabil: A AND X AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, Y-nachindiziert (izy) | `sha ($nn),y` | `$93` | 2 | 6 | – |
| Absolut, Y-indiziert (aby) | `sha $nnnn,y` | `$9F` | 3 | 5 | – |

### SHX

instabil: X AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `shx $nnnn,y` | `$9E` | 3 | 5 | – |

### SHY

instabil: Y AND (H+1) speichern (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, X-indiziert (abx) | `shy $nnnn,x` | `$9C` | 3 | 5 | – |

### SLO

ASL, dann ORA (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `slo ($nn,x)` | `$03` | 2 | 8 | NZC |
| Zeropage (zp) | `slo $nn` | `$07` | 2 | 5 | NZC |
| Absolut (abs) | `slo $nnnn` | `$0F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `slo ($nn),y` | `$13` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `slo $nn,x` | `$17` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `slo $nnnn,y` | `$1B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `slo $nnnn,x` | `$1F` | 3 | 7 | NZC |

### SRE

LSR, dann EOR (undokumentiert)

Verhält sich auf den üblichen Chips gleich.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Indirekt, X-vorindiziert (izx) | `sre ($nn,x)` | `$43` | 2 | 8 | NZC |
| Zeropage (zp) | `sre $nn` | `$47` | 2 | 5 | NZC |
| Absolut (abs) | `sre $nnnn` | `$4F` | 3 | 6 | NZC |
| Indirekt, Y-nachindiziert (izy) | `sre ($nn),y` | `$53` | 2 | 8 | NZC |
| Zeropage, X-indiziert (zpx) | `sre $nn,x` | `$57` | 2 | 6 | NZC |
| Absolut, Y-indiziert (aby) | `sre $nnnn,y` | `$5B` | 3 | 7 | NZC |
| Absolut, X-indiziert (abx) | `sre $nnnn,x` | `$5F` | 3 | 7 | NZC |

### TAS

instabil: A AND X nach SP (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Absolut, Y-indiziert (aby) | `tas $nnnn,y` | `$9B` | 3 | 5 | – |

### XAA

instabil: X nach A, AND Operand (undokumentiert)

**Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.

| Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
|---|---|---|---|---|---|
| Sofortwert (imm) | `xaa #$nn` | `$8B` | 2 | 2 | NZ |
