# Undocumented instructions (6502 family)

The manufacturer did not describe these instructions, but the NMOS processors execute them anyway. With `illegals = allow` in the `.cpu` header VCASM assembles them without a message, with `illegals = warn`, and also without a `.cpu` header, with the warning **W104**, with `illegals = deny` not at all. The 45GS02 does not have them.

This page is generated from the instruction tables of the assembler. It therefore shows exactly what VCASM assembles.

More pages: [6502 family](help:asm-op-6502), [undocumented instructions](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [opcode matrices](help:asm-op-matrix) and [Assembler](help:assembler).

Column "Cycles": `+1` on crossing a page, `+1/+2` on a taken branch (+2 if the target is in another page), `–` without a fixed value. Column "Flags" lists the affected flags: N negative, V overflow, B break, D decimal mode, I interrupt disable, Z zero, C carry, E stack extension (45GS02 only).

## Overview

| Instruction | Meaning |
|---|---|
| `ALR` | AND, then LSR (undocumented) |
| `ANC` | AND, bit 7 to carry (undocumented) |
| `ARR` | AND, then ROR (undocumented) |
| `AXS` | (A AND X) minus operand to X (undocumented) |
| `DCP` | DEC, then CMP (undocumented) |
| `ISC` | INC, then SBC (undocumented) |
| `JAM` | The processor halts (undocumented) |
| `LAS` | Memory AND stack pointer to A, X, SP (undocumented) |
| `LAX` | Load A and X (undocumented) |
| `LXA` | unstable: load A and X (undocumented) |
| `NOP` | No operation |
| `RLA` | ROL, then AND (undocumented) |
| `RRA` | ROR, then ADC (undocumented) |
| `SAX` | Store A AND X (undocumented) |
| `SBC` | Subtract with borrow |
| `SHA` | unstable: store A AND X AND (H+1) (undocumented) |
| `SHX` | unstable: store X AND (H+1) (undocumented) |
| `SHY` | unstable: store Y AND (H+1) (undocumented) |
| `SLO` | ASL, then ORA (undocumented) |
| `SRE` | LSR, then EOR (undocumented) |
| `TAS` | unstable: A AND X to SP (undocumented) |
| `XAA` | unstable: X to A, AND operand (undocumented) |

## The forms in detail

### ALR

AND, then LSR (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `alr #$nn` | `$4B` | 2 | 2 | NZC |

### ANC

AND, bit 7 to carry (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `anc #$nn` | `$0B` | 2 | 2 | NZC |
| Immediate (imm) | `anc #$nn` | `$2B` | 2 | 2 | NZC |

### ARR

AND, then ROR (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `arr #$nn` | `$6B` | 2 | 2 | NVZC |

### AXS

(A AND X) minus operand to X (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `axs #$nn` | `$CB` | 2 | 2 | NZC |

### DCP

DEC, then CMP (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `dcp ($nn,x)` | `$C3` | 2 | 8 | NZC |
| Zero page (zp) | `dcp $nn` | `$C7` | 2 | 5 | NZC |
| Absolute (abs) | `dcp $nnnn` | `$CF` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `dcp ($nn),y` | `$D3` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `dcp $nn,x` | `$D7` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `dcp $nnnn,y` | `$DB` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `dcp $nnnn,x` | `$DF` | 3 | 7 | NZC |

### ISC

INC, then SBC (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `isc ($nn,x)` | `$E3` | 2 | 8 | NVZC |
| Zero page (zp) | `isc $nn` | `$E7` | 2 | 5 | NVZC |
| Absolute (abs) | `isc $nnnn` | `$EF` | 3 | 6 | NVZC |
| Indirect, Y post-indexed (izy) | `isc ($nn),y` | `$F3` | 2 | 8 | NVZC |
| Zero page, X-indexed (zpx) | `isc $nn,x` | `$F7` | 2 | 6 | NVZC |
| Absolute, Y-indexed (aby) | `isc $nnnn,y` | `$FB` | 3 | 7 | NVZC |
| Absolute, X-indexed (abx) | `isc $nnnn,x` | `$FF` | 3 | 7 | NVZC |

### JAM

The processor halts (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `jam` | `$02` | 1 | – | – |
| Implied (imp) | `jam` | `$12` | 1 | – | – |
| Implied (imp) | `jam` | `$22` | 1 | – | – |
| Implied (imp) | `jam` | `$32` | 1 | – | – |
| Implied (imp) | `jam` | `$42` | 1 | – | – |
| Implied (imp) | `jam` | `$52` | 1 | – | – |
| Implied (imp) | `jam` | `$62` | 1 | – | – |
| Implied (imp) | `jam` | `$72` | 1 | – | – |
| Implied (imp) | `jam` | `$92` | 1 | – | – |
| Implied (imp) | `jam` | `$B2` | 1 | – | – |
| Implied (imp) | `jam` | `$D2` | 1 | – | – |
| Implied (imp) | `jam` | `$F2` | 1 | – | – |

### LAS

Memory AND stack pointer to A, X, SP (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `las $nnnn,y` | `$BB` | 3 | 4+1 | NZ |

### LAX

Load A and X (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `lax ($nn,x)` | `$A3` | 2 | 6 | NZ |
| Zero page (zp) | `lax $nn` | `$A7` | 2 | 3 | NZ |
| Absolute (abs) | `lax $nnnn` | `$AF` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `lax ($nn),y` | `$B3` | 2 | 5+1 | NZ |
| Zero page, Y-indexed (zpy) | `lax $nn,y` | `$B7` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `lax $nnnn,y` | `$BF` | 3 | 4+1 | NZ |

### LXA

unstable: load A and X (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `lxa #$nn` | `$AB` | 2 | 2 | NZ |

### NOP

No operation

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `nop $nn` | `$04` | 2 | 3 | – |
| Absolute (abs) | `nop $nnnn` | `$0C` | 3 | 4 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$14` | 2 | 4 | – |
| Implied (imp) | `nop` | `$1A` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$1C` | 3 | 4+1 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$34` | 2 | 4 | – |
| Implied (imp) | `nop` | `$3A` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$3C` | 3 | 4+1 | – |
| Zero page (zp) | `nop $nn` | `$44` | 2 | 3 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$54` | 2 | 4 | – |
| Implied (imp) | `nop` | `$5A` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$5C` | 3 | 4+1 | – |
| Zero page (zp) | `nop $nn` | `$64` | 2 | 3 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$74` | 2 | 4 | – |
| Implied (imp) | `nop` | `$7A` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$7C` | 3 | 4+1 | – |
| Immediate (imm) | `nop #$nn` | `$80` | 2 | 2 | – |
| Immediate (imm) | `nop #$nn` | `$82` | 2 | 2 | – |
| Immediate (imm) | `nop #$nn` | `$89` | 2 | 2 | – |
| Immediate (imm) | `nop #$nn` | `$C2` | 2 | 2 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$D4` | 2 | 4 | – |
| Implied (imp) | `nop` | `$DA` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$DC` | 3 | 4+1 | – |
| Immediate (imm) | `nop #$nn` | `$E2` | 2 | 2 | – |
| Zero page, X-indexed (zpx) | `nop $nn,x` | `$F4` | 2 | 4 | – |
| Implied (imp) | `nop` | `$FA` | 1 | 2 | – |
| Absolute, X-indexed (abx) | `nop $nnnn,x` | `$FC` | 3 | 4+1 | – |

### RLA

ROL, then AND (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `rla ($nn,x)` | `$23` | 2 | 8 | NZC |
| Zero page (zp) | `rla $nn` | `$27` | 2 | 5 | NZC |
| Absolute (abs) | `rla $nnnn` | `$2F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `rla ($nn),y` | `$33` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `rla $nn,x` | `$37` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `rla $nnnn,y` | `$3B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `rla $nnnn,x` | `$3F` | 3 | 7 | NZC |

### RRA

ROR, then ADC (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `rra ($nn,x)` | `$63` | 2 | 8 | NVZC |
| Zero page (zp) | `rra $nn` | `$67` | 2 | 5 | NVZC |
| Absolute (abs) | `rra $nnnn` | `$6F` | 3 | 6 | NVZC |
| Indirect, Y post-indexed (izy) | `rra ($nn),y` | `$73` | 2 | 8 | NVZC |
| Zero page, X-indexed (zpx) | `rra $nn,x` | `$77` | 2 | 6 | NVZC |
| Absolute, Y-indexed (aby) | `rra $nnnn,y` | `$7B` | 3 | 7 | NVZC |
| Absolute, X-indexed (abx) | `rra $nnnn,x` | `$7F` | 3 | 7 | NVZC |

### SAX

Store A AND X (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sax ($nn,x)` | `$83` | 2 | 6 | – |
| Zero page (zp) | `sax $nn` | `$87` | 2 | 3 | – |
| Absolute (abs) | `sax $nnnn` | `$8F` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `sax $nn,y` | `$97` | 2 | 4 | – |

### SBC

Subtract with borrow

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `sbc #$nn` | `$EB` | 2 | 2 | NVZC |

### SHA

unstable: store A AND X AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, Y post-indexed (izy) | `sha ($nn),y` | `$93` | 2 | 6 | – |
| Absolute, Y-indexed (aby) | `sha $nnnn,y` | `$9F` | 3 | 5 | – |

### SHX

unstable: store X AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `shx $nnnn,y` | `$9E` | 3 | 5 | – |

### SHY

unstable: store Y AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, X-indexed (abx) | `shy $nnnn,x` | `$9C` | 3 | 5 | – |

### SLO

ASL, then ORA (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `slo ($nn,x)` | `$03` | 2 | 8 | NZC |
| Zero page (zp) | `slo $nn` | `$07` | 2 | 5 | NZC |
| Absolute (abs) | `slo $nnnn` | `$0F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `slo ($nn),y` | `$13` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `slo $nn,x` | `$17` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `slo $nnnn,y` | `$1B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `slo $nnnn,x` | `$1F` | 3 | 7 | NZC |

### SRE

LSR, then EOR (undocumented)

Behaves the same on the usual chips.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sre ($nn,x)` | `$43` | 2 | 8 | NZC |
| Zero page (zp) | `sre $nn` | `$47` | 2 | 5 | NZC |
| Absolute (abs) | `sre $nnnn` | `$4F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `sre ($nn),y` | `$53` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `sre $nn,x` | `$57` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `sre $nnnn,y` | `$5B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `sre $nnnn,x` | `$5F` | 3 | 7 | NZC |

### TAS

unstable: A AND X to SP (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `tas $nnnn,y` | `$9B` | 3 | 5 | – |

### XAA

unstable: X to A, AND operand (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `xaa #$nn` | `$8B` | 2 | 2 | NZ |
