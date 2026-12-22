# Undocumented instructions (6502 family)

The manufacturer did not describe these instructions, but the NMOS processors execute them anyway. With `illegals = allow` in the `.cpu` header VCASM assembles them without a message, with `illegals = warn`, and also without a `.cpu` header, with the warning **W104**, with `illegals = deny` not at all. The variants `6510`, `7501`, `8502` and `sally` have them; `nmos6502` and the 45GS02 reject them.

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
| `TAS` | unstable: A AND X to SP, also stores A AND X AND (high byte + 1) (undocumented) |
| `XAA` | unstable: (A OR chip-dependent value) AND X AND operand to A (undocumented) |

## The forms in detail

### ALR

AND, then LSR (undocumented)

Behaves the same on the usual chips.

ANDs A with the operand and then shifts A to the right, like `and #` followed by `lsr a`. N is always 0 afterwards.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `alr #$nn` | `$4B` | 2 | 2 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 0 shifted out

**Access:** registers and flags only, no data access to memory (reads A; writes A, C)

**Example:** mask out bit 0 and halve

```asm
        lda $fb
        alr #$fe
```

### ANC

AND, bit 7 to carry (undocumented)

Behaves the same on the usual chips.

ANDs A with the operand and also sets the carry to the value of bit 7 of the result.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `anc #$nn` | `$0B` | 2 | 2 | NZC |
| Immediate (imm) | `anc #$nn` | `$2B` | 2 | 2 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if bit 7 of the result is set

**Access:** registers and flags only, no data access to memory (reads A; writes A, C)

The two opcodes `$0B` and `$2B` behave the same; VCASM emits `$0B`.

**Example:** move bit 7 into the carry

```asm
        lda $fb
        anc #$80
```

### ARR

AND, then ROR (undocumented)

Behaves the same on the usual chips.

ANDs A with the operand and then rotates the result right through the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `arr #$nn` | `$6B` | 2 | 2 | NVZC |

**Flags:** N: bit 7 of the result; V: bit 6 XOR bit 5 of the result; Z: 1 if the result is 0; C: bit 6 of the result

**Access:** registers and flags only, no data access to memory (reads A, C; writes A, C)

C and V do not work as with `ror`: C is bit 6 of the result, V is bit 6 XOR bit 5. In decimal mode the instruction behaves differently, so use it only with `cld`.

**Example:** AND and rotate in one step

```asm
        sec
        lda $fb
        arr #$ff
```

### AXS

(A AND X) minus operand to X (undocumented)

Behaves the same on the usual chips.

ANDs A with X, subtracts the operand and stores the result in X. The carry is not an input; like `cmp` it shows whether no borrow was needed.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `axs #$nn` | `$CB` | 2 | 2 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if no borrow was needed

**Access:** registers and flags only, no data access to memory (reads A, X; writes X, C)

A stays unchanged, V is not affected and decimal mode does not matter.

**Example:** count with a mask

```asm
        lda #$0f
        ldx $fb
        axs #$01
```

### DCP

DEC, then CMP (undocumented)

Behaves the same on the usual chips.

Decrements the memory value by 1 and then compares it with A, like `dec` followed by `cmp`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `dcp ($nn,x)` | `$C3` | 2 | 8 | NZC |
| Zero page (zp) | `dcp $nn` | `$C7` | 2 | 5 | NZC |
| Absolute (abs) | `dcp $nnnn` | `$CF` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `dcp ($nn),y` | `$D3` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `dcp $nn,x` | `$D7` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `dcp $nnnn,y` | `$DB` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `dcp $nnnn,x` | `$DF` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

**Access:** reads, changes and writes the same memory location (reads A, operand; writes operand, C)

**Example:** count down and compare at once

```asm
        lda #$00
        dcp $fb
        beq fertig
fertig:
        rts
```

### ISC

INC, then SBC (undocumented)

Behaves the same on the usual chips.

Increments the memory value by 1 and then subtracts it from A, like `inc` followed by `sbc`. Carry and decimal mode work as with `sbc`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `isc ($nn,x)` | `$E3` | 2 | 8 | NVZC |
| Zero page (zp) | `isc $nn` | `$E7` | 2 | 5 | NVZC |
| Absolute (abs) | `isc $nnnn` | `$EF` | 3 | 6 | NVZC |
| Indirect, Y post-indexed (izy) | `isc ($nn),y` | `$F3` | 2 | 8 | NVZC |
| Zero page, X-indexed (zpx) | `isc $nn,x` | `$F7` | 2 | 6 | NVZC |
| Absolute, Y-indexed (aby) | `isc $nnnn,y` | `$FB` | 3 | 7 | NVZC |
| Absolute, X-indexed (abx) | `isc $nnnn,x` | `$FF` | 3 | 7 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 if no borrow was needed

**Access:** reads, changes and writes the same memory location (reads A, operand, C, D; writes A, operand)

**Example:** increment and subtract

```asm
        sec
        lda #100
        isc $fb
```

### JAM

The processor halts (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

The processor stops and reacts neither to IRQ nor NMI. Only a reset brings it back.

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

**Flags:** none

**Access:** halts the processor

For `jam` VCASM emits opcode `$02`; the other eleven opcodes behave the same. `jam` is classed as unstable here only because it halts the processor; the halt itself is the same on all NMOS chips.

**Example:** stop on purpose (only for tests)

```asm
        jam
```

### LAS

Memory AND stack pointer to A, X, SP (undocumented)

Behaves the same on the usual chips.

ANDs the memory value with the stack pointer and writes the result into A, X and the stack pointer.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `las $nnnn,y` | `$BB` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand, SP; writes A, X, SP)

The stack pointer is usually no longer what it was. Use the instruction only if you intend that.

**Example:** the instruction changes the stack pointer

```asm
        ldy #0
        las $0400,y
```

### LAX

Load A and X (undocumented)

Behaves the same on the usual chips.

Loads the same value into A and X at once, like `lda` and `ldx` in one instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `lax ($nn,x)` | `$A3` | 2 | 6 | NZ |
| Zero page (zp) | `lax $nn` | `$A7` | 2 | 3 | NZ |
| Absolute (abs) | `lax $nnnn` | `$AF` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `lax ($nn),y` | `$B3` | 2 | 5+1 | NZ |
| Zero page, Y-indexed (zpy) | `lax $nn,y` | `$B7` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `lax $nnnn,y` | `$BF` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand; writes A, X)

There is no immediate form with the same behaviour; `lxa #` is unstable.

**Example:** load two registers with one access

```asm
        lax $fb
        sta $d020
        stx $d021
```

### LXA

unstable: load A and X (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

ORs A with a chip dependent value, ANDs it with the operand and writes the result into A and X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `lxa #$nn` | `$AB` | 2 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A; writes A, X)

The chip dependent value varies with the chip and its temperature. The result is predictable only with the operand 0 (A and X become 0) or if A was `$FF` before (A and X become the operand).

**Example:** operand 0 surely gives A = X = 0

```asm
        lxa #$00
```

### NOP

No operation

Behaves the same on the usual chips.

Further opcodes that change nothing. The forms with an operand still read it.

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

**Flags:** none

**Access:** reads the operand (reads operand)

A read access can have an effect on hardware registers. `nop $nnnn` really reads the address. For `nop` without an operand VCASM always emits the documented opcode `$EA`.

**Example:** read without a destination, for example to spend time

```asm
        nop $d019
        nop $fb
        nop #$00
```

### RLA

ROL, then AND (undocumented)

Behaves the same on the usual chips.

Rotates the memory value left through the carry and then ANDs it with A, like `rol` followed by `and`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `rla ($nn,x)` | `$23` | 2 | 8 | NZC |
| Zero page (zp) | `rla $nn` | `$27` | 2 | 5 | NZC |
| Absolute (abs) | `rla $nnnn` | `$2F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `rla ($nn),y` | `$33` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `rla $nn,x` | `$37` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `rla $nnnn,y` | `$3B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `rla $nnnn,x` | `$3F` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

**Access:** reads, changes and writes the same memory location (reads A, operand, C; writes A, operand, C)

**Example:** rotate and mask

```asm
        clc
        lda #$ff
        rla $fb
```

### RRA

ROR, then ADC (undocumented)

Behaves the same on the usual chips.

Rotates the memory value right through the carry and then adds it to A, like `ror` followed by `adc`. The carry of the rotation is the carry input of the addition.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `rra ($nn,x)` | `$63` | 2 | 8 | NVZC |
| Zero page (zp) | `rra $nn` | `$67` | 2 | 5 | NVZC |
| Absolute (abs) | `rra $nnnn` | `$6F` | 3 | 6 | NVZC |
| Indirect, Y post-indexed (izy) | `rra ($nn),y` | `$73` | 2 | 8 | NVZC |
| Zero page, X-indexed (zpx) | `rra $nn,x` | `$77` | 2 | 6 | NVZC |
| Absolute, Y-indexed (aby) | `rra $nnnn,y` | `$7B` | 3 | 7 | NVZC |
| Absolute, X-indexed (abx) | `rra $nnnn,x` | `$7F` | 3 | 7 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 on a carry (unsigned above 255)

**Access:** reads, changes and writes the same memory location (reads A, operand, C, D; writes A, operand, C)

In decimal mode the addition part works in BCD like `adc`.

**Example:** rotate and add

```asm
        clc
        lda #$00
        rra $fb
```

### SAX

Store A AND X (undocumented)

Behaves the same on the usual chips.

Stores A AND X to memory. A, X and the flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sax ($nn,x)` | `$83` | 2 | 6 | – |
| Zero page (zp) | `sax $nn` | `$87` | 2 | 3 | – |
| Absolute (abs) | `sax $nnnn` | `$8F` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `sax $nn,y` | `$97` | 2 | 4 | – |

**Flags:** none

**Access:** writes to memory (reads A, X; writes operand)

**Example:** store only the common bits

```asm
        lda #$f0
        ldx #$3c
        sax $fb
```

### SBC

Subtract with borrow

Behaves the same on the usual chips.

A second opcode (`$EB`) with the same effect as `sbc #`. For `sbc #` VCASM always emits the documented opcode `$E9`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `sbc #$nn` | `$EB` | 2 | 2 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 if no borrow was needed

**Access:** registers and flags only, no data access to memory (reads A, C, D; writes A)

**Example:** this spelling yields the documented opcode

```asm
        sec
        lda $fb
        sbc #1
```

### SHA

unstable: store A AND X AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

Stores A AND X AND (high byte of the target address + 1).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, Y post-indexed (izy) | `sha ($nn),y` | `$93` | 2 | 6 | – |
| Absolute, Y-indexed (aby) | `sha $nnnn,y` | `$9F` | 3 | 5 | – |

**Flags:** none

**Access:** writes to memory (reads A, X; writes operand)

If the index crosses a page or the hardware stalls the processor within the instruction (DMA), a different value or address results. Do not use it in reliable code.

**Example:** choose a target without page crossing

```asm
        ldy #0
        sha $0400,y
```

### SHX

unstable: store X AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

Stores X AND (high byte of the target address + 1).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `shx $nnnn,y` | `$9E` | 3 | 5 | – |

**Flags:** none

**Access:** writes to memory (reads X; writes operand)

The same as for `sha` applies to page crossing and DMA.

**Example:** choose a target without page crossing

```asm
        ldy #0
        shx $0400,y
```

### SHY

unstable: store Y AND (H+1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

Stores Y AND (high byte of the target address + 1).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, X-indexed (abx) | `shy $nnnn,x` | `$9C` | 3 | 5 | – |

**Flags:** none

**Access:** writes to memory (reads Y; writes operand)

The same as for `sha` applies to page crossing and DMA.

**Example:** choose a target without page crossing

```asm
        ldx #0
        shy $0400,x
```

### SLO

ASL, then ORA (undocumented)

Behaves the same on the usual chips.

Shifts the memory value to the left and then ORs it with A, like `asl` followed by `ora`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `slo ($nn,x)` | `$03` | 2 | 8 | NZC |
| Zero page (zp) | `slo $nn` | `$07` | 2 | 5 | NZC |
| Absolute (abs) | `slo $nnnn` | `$0F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `slo ($nn),y` | `$13` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `slo $nn,x` | `$17` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `slo $nnnn,y` | `$1B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `slo $nnnn,x` | `$1F` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

**Access:** reads, changes and writes the same memory location (reads A, operand; writes A, operand, C)

**Example:** double and take over

```asm
        lda #$00
        slo $fb
```

### SRE

LSR, then EOR (undocumented)

Behaves the same on the usual chips.

Shifts the memory value to the right and then XORs it with A, like `lsr` followed by `eor`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sre ($nn,x)` | `$43` | 2 | 8 | NZC |
| Zero page (zp) | `sre $nn` | `$47` | 2 | 5 | NZC |
| Absolute (abs) | `sre $nnnn` | `$4F` | 3 | 6 | NZC |
| Indirect, Y post-indexed (izy) | `sre ($nn),y` | `$53` | 2 | 8 | NZC |
| Zero page, X-indexed (zpx) | `sre $nn,x` | `$57` | 2 | 6 | NZC |
| Absolute, Y-indexed (aby) | `sre $nnnn,y` | `$5B` | 3 | 7 | NZC |
| Absolute, X-indexed (abx) | `sre $nnnn,x` | `$5F` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads A, operand; writes A, operand, C)

**Example:** halve and combine

```asm
        lda #$00
        sre $fb
```

### TAS

unstable: A AND X to SP, also stores A AND X AND (high byte + 1) (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

Sets the stack pointer to A AND X and stores that value AND (high byte of the target address + 1).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute, Y-indexed (aby) | `tas $nnnn,y` | `$9B` | 3 | 5 | – |

**Flags:** none

**Access:** writes to memory (reads A, X; writes SP, operand)

It overwrites the stack pointer. The same as for `sha` applies to page crossing and DMA.

**Example:** the instruction changes the stack pointer

```asm
        ldy #0
        tas $0400,y
```

### XAA

unstable: (A OR chip-dependent value) AND X AND operand to A (undocumented)

**Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.

ORs A with a chip dependent value, then ANDs it with X and the operand, and writes the result into A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `xaa #$nn` | `$8B` | 2 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A, X; writes A)

The chip dependent value varies with the chip and its temperature. The result is predictable only if A was `$FF` before (then X AND operand) or if X or the operand is 0. Unsuited for reliable code.

**Example:** with A = $FF the result is X AND operand

```asm
        lda #$ff
        ldx #$0f
        xaa #$3c
```
