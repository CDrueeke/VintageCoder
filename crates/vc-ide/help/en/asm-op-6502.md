# Instructions of the 6502 family

The 56 documented instructions of the 6502 family. They apply to 6502, 6510 (C64), 8502 (C128), 7501/8501 (Plus/4, C16) and Sally (Atari) with the same opcodes, lengths and cycles.

This page is generated from the instruction tables of the assembler. It therefore shows exactly what VCASM assembles.

More pages: [6502 family](help:asm-op-6502), [undocumented instructions](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [opcode matrices](help:asm-op-matrix) and [Assembler](help:assembler).

Column "Cycles": `+1` on crossing a page, `+1/+2` on a taken branch (+2 if the target is in another page), `–` without a fixed value. Column "Flags" lists the affected flags: N negative, V overflow, B break, D decimal mode, I interrupt disable, Z zero, C carry, E stack extension (45GS02 only).

## Overview

| Instruction | Meaning |
|---|---|
| `ADC` | Add with carry |
| `AND` | AND with accumulator |
| `ASL` | Arithmetic shift left |
| `BCC` | Branch if carry clear |
| `BCS` | Branch if carry set |
| `BEQ` | Branch if equal (Z=1) |
| `BIT` | Test bits |
| `BMI` | Branch if negative |
| `BNE` | Branch if not equal (Z=0) |
| `BPL` | Branch if positive |
| `BRK` | Software interrupt |
| `BVC` | Branch if no overflow |
| `BVS` | Branch if overflow |
| `CLC` | Clear carry |
| `CLD` | Decimal mode off |
| `CLI` | Enable interrupts |
| `CLV` | Clear overflow |
| `CMP` | Compare accumulator |
| `CPX` | Compare X register |
| `CPY` | Compare Y register |
| `DEC` | Decrement memory |
| `DEX` | Decrement X |
| `DEY` | Decrement Y |
| `EOR` | Exclusive OR with accumulator |
| `INC` | Increment memory |
| `INX` | Increment X |
| `INY` | Increment Y |
| `JMP` | Jump |
| `JSR` | Call subroutine |
| `LDA` | Load accumulator |
| `LDX` | Load X register |
| `LDY` | Load Y register |
| `LSR` | Logical shift right |
| `NOP` | No operation |
| `ORA` | OR with accumulator |
| `PHA` | Push accumulator onto the stack |
| `PHP` | Push status register onto the stack |
| `PLA` | Pull accumulator from the stack |
| `PLP` | Pull status register from the stack |
| `ROL` | Rotate left |
| `ROR` | Rotate right |
| `RTI` | Return from interrupt |
| `RTS` | Return from subroutine |
| `SBC` | Subtract with borrow |
| `SEC` | Set carry |
| `SED` | Decimal mode on |
| `SEI` | Disable interrupts |
| `STA` | Store accumulator |
| `STX` | Store X register |
| `STY` | Store Y register |
| `TAX` | A to X |
| `TAY` | A to Y |
| `TSX` | Stack pointer to X |
| `TXA` | X to A |
| `TXS` | X to stack pointer |
| `TYA` | Y to A |

## The forms in detail

### ADC

Add with carry

Adds the operand and the carry to the accumulator. The result is left in A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `adc ($nn,x)` | `$61` | 2 | 6 | NVZC |
| Zero page (zp) | `adc $nn` | `$65` | 2 | 3 | NVZC |
| Immediate (imm) | `adc #$nn` | `$69` | 2 | 2 | NVZC |
| Absolute (abs) | `adc $nnnn` | `$6D` | 3 | 4 | NVZC |
| Indirect, Y post-indexed (izy) | `adc ($nn),y` | `$71` | 2 | 5+1 | NVZC |
| Zero page, X-indexed (zpx) | `adc $nn,x` | `$75` | 2 | 4 | NVZC |
| Absolute, Y-indexed (aby) | `adc $nnnn,y` | `$79` | 3 | 4+1 | NVZC |
| Absolute, X-indexed (abx) | `adc $nnnn,x` | `$7D` | 3 | 4+1 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 on a carry (unsigned above 255)

**Access:** reads the operand (reads A, operand, C, D; writes A)

There is no addition without carry: execute `clc` first. In decimal mode (`sed`) `adc` works on packed BCD numbers; N, V and Z are then not reliable on NMOS processors.

**Example:** add 16 to a value in zero page

```asm
        clc
        lda $fb
        adc #16
        sta $fb
```

### AND

AND with accumulator

Combines the accumulator with the operand by a bitwise AND. A bit stays 1 only if it is 1 in both.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `and ($nn,x)` | `$21` | 2 | 6 | NZ |
| Zero page (zp) | `and $nn` | `$25` | 2 | 3 | NZ |
| Immediate (imm) | `and #$nn` | `$29` | 2 | 2 | NZ |
| Absolute (abs) | `and $nnnn` | `$2D` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `and ($nn),y` | `$31` | 2 | 5+1 | NZ |
| Zero page, X-indexed (zpx) | `and $nn,x` | `$35` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `and $nnnn,y` | `$39` | 3 | 4+1 | NZ |
| Absolute, X-indexed (abx) | `and $nnnn,x` | `$3D` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads A, operand; writes A)

**Example:** clear a single bit (bit 7 here)

```asm
        lda $d011
        and #$7f
        sta $d011
```

### ASL

Arithmetic shift left

Shifts the value one bit to the left. Bit 0 becomes 0, the old bit 7 goes into the carry. Without the carry this is a multiplication by 2.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `asl $nn` | `$06` | 2 | 5 | NZC |
| Accumulator (acc) | `asl a` | `$0A` | 1 | 2 | NZC |
| Absolute (abs) | `asl $nnnn` | `$0E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

**Access:** reads, changes and writes the same memory location (reads operand; writes operand, C)

On memory `asl` is a read-modify-write instruction: NMOS processors write the old value first and then the new one. On hardware registers both writes take effect.

**Example:** multiply a value by 4

```asm
        lda $fb
        asl a
        asl a
        sta $fc
```

### BCC

Branch if carry clear

Branches if the carry is clear, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcc target` | `$90` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads C; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** increment a 16-bit counter: high byte only on a carry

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

Branch if carry set

Branches if the carry is set, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcs target` | `$B0` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads C; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** react to a raster line of 100 or more

```asm
        lda $d012
        cmp #100
        bcs unten
        lda #0
unten:
        rts
```

### BEQ

Branch if equal (Z=1)

Branches if Z is set (result 0 or values equal), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `beq target` | `$F0` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads Z; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** count only while the value is not 10

```asm
        lda $fb
        cmp #10
        beq zehn
        inc $fb
zehn:
        rts
```

### BIT

Test bits

Tests bits without changing A or memory. N and V come from bit 7 and bit 6 of the memory value; Z shows whether A and the memory value have bits in common.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `bit $nn` | `$24` | 2 | 3 | NVZ |
| Absolute (abs) | `bit $nnnn` | `$2C` | 3 | 4 | NVZ |

**Flags:** N: bit 7 of the memory value; V: bit 6 of the memory value; Z: 1 if the AND with A gives 0

**Access:** reads the operand (reads A, operand)

**Example:** query an interrupt bit with a mask

```asm
        lda #$01
        bit $dc0d
        beq keiner
        inc $fb
keiner:
        rts
```

### BMI

Branch if negative

Branches if N is set (bit 7 of the result is 1), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bmi target` | `$30` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads N; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** test bit 7 of a register

```asm
        bit $d019
        bmi interrupt
        rts
interrupt:
        rts
```

### BNE

Branch if not equal (Z=0)

Branches if Z is clear (result not 0 or values differ), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bne target` | `$D0` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads Z; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** a loop with ten passes

```asm
        ldx #10
schleife:
        dex
        bne schleife
        rts
```

### BPL

Branch if positive

Branches if N is clear (bit 7 of the result is 0), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bpl target` | `$10` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads N; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** write 40 characters backwards

```asm
        ldy #39
        lda #$20
schleife:
        sta $0400,y
        dey
        bpl schleife
```

### BRK

Software interrupt

Software interrupt: pushes the address two bytes after the instruction and the status with the B bit set, disables IRQ and jumps through the vector `$FFFE`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `brk` | `$00` | 1 | 7 | BI |

**Flags:** B: 1 in the copy pushed to the stack; I: is set

**Access:** pushes program counter and status onto the stack and jumps via the vector (reads PC, P; writes PC, SP, I)

The B bit exists only in the copy on the stack. That is how an interrupt routine tells `brk` apart from a real IRQ.

**Example:** call a debugger or monitor; the byte after `brk` is skipped on return

```asm
        lda #$01
        brk
        nop
        rts
```

### BVC

Branch if no overflow

Branches if V is clear, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvc target` | `$50` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads V; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** count additionally only on overflow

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

Branch if overflow

Branches if V is set, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvs target` | `$70` | 2 | 2+1/+2 | – |

**Flags:** none

**Access:** branches if the condition holds (reads V; writes PC)

The target lies at most 127 bytes after or 128 bytes before the next instruction. Reach targets further away with the opposite branch around a `jmp`; with `.branchlong auto` VCASM does that itself (warning W203).

**Example:** test bit 6 of a value

```asm
        bit $fb
        bvs gesetzt
        rts
gesetzt:
        rts
```

### CLC

Clear carry

Clears the carry, mainly before an addition.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clc` | `$18` | 1 | 2 | C |

**Flags:** C: is cleared

**Access:** registers and flags only, no data access to memory (writes C)

**Example:** add two values

```asm
        clc
        lda $fb
        adc $fc
        sta $fd
```

### CLD

Decimal mode off

Turns decimal mode off; `adc` and `sbc` then calculate in binary.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cld` | `$D8` | 1 | 2 | D |

**Flags:** D: is cleared

**Access:** registers and flags only, no data access to memory (writes D)

**Example:** start of a program: set the processor state

```asm
        sei
        cld
        ldx #$ff
        txs
```

### CLI

Enable interrupts

Enables IRQ. NMI is never affected by this.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cli` | `$58` | 1 | 2 | I |

**Flags:** I: is cleared

**Access:** registers and flags only, no data access to memory (writes I)

**Example:** change the IRQ vector of the C64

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

Clear overflow

Clears the overflow flag. There is no instruction to set V.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clv` | `$B8` | 1 | 2 | V |

**Flags:** V: is cleared

**Access:** registers and flags only, no data access to memory (writes V)

**Example:** an unconditional branch with a relative target

```asm
        clv
        bvc immer
        nop
immer:
        rts
```

### CMP

Compare accumulator

Compares the accumulator with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `cmp ($nn,x)` | `$C1` | 2 | 6 | NZC |
| Zero page (zp) | `cmp $nn` | `$C5` | 2 | 3 | NZC |
| Immediate (imm) | `cmp #$nn` | `$C9` | 2 | 2 | NZC |
| Absolute (abs) | `cmp $nnnn` | `$CD` | 3 | 4 | NZC |
| Indirect, Y post-indexed (izy) | `cmp ($nn),y` | `$D1` | 2 | 5+1 | NZC |
| Zero page, X-indexed (zpx) | `cmp $nn,x` | `$D5` | 2 | 4 | NZC |
| Absolute, Y-indexed (aby) | `cmp $nnnn,y` | `$D9` | 3 | 4+1 | NZC |
| Absolute, X-indexed (abx) | `cmp $nnnn,x` | `$DD` | 3 | 4+1 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

**Access:** reads the operand (reads A, operand)

V stays unchanged. Comparing signed numbers therefore needs `sec`/`sbc` and a test of N and V.

**Example:** detect a raster line below 50

```asm
        lda $d012
        cmp #50
        bcc oben
        inc $fb
oben:
        rts
```

### CPX

Compare X register

Compares the X register with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zero page (zp) | `cpx $nn` | `$E4` | 2 | 3 | NZC |
| Absolute (abs) | `cpx $nnnn` | `$EC` | 3 | 4 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

**Access:** reads the operand (reads X, operand)

**Example:** copy 40 bytes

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

Compare Y register

Compares the Y register with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zero page (zp) | `cpy $nn` | `$C4` | 2 | 3 | NZC |
| Absolute (abs) | `cpy $nnnn` | `$CC` | 3 | 4 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

**Access:** reads the operand (reads Y, operand)

**Example:** copy 16 bytes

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

Decrement memory

Subtracts 1 from the memory value. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `dec $nn` | `$C6` | 2 | 5 | NZ |
| Absolute (abs) | `dec $nnnn` | `$CE` | 3 | 6 | NZ |
| Zero page, X-indexed (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads, changes and writes the same memory location (reads operand; writes operand)

On memory `dec` is a read-modify-write instruction; NMOS processors write twice.

**Example:** count a 16-bit counter down

```asm
        dec $fb
        bne weiter
        dec $fc
weiter:
        rts
```

### DEX

Decrement X

Decrements X by 1. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dex` | `$CA` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads X; writes X)

**Example:** walk backwards through a table

```asm
        ldx #9
schleife:
        lda $0400,x
        sta $0500,x
        dex
        bpl schleife
```

### DEY

Decrement Y

Decrements Y by 1. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dey` | `$88` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Y; writes Y)

**Example:** clear characters backwards

```asm
        lda #$20
        ldy #39
schleife:
        sta $0400,y
        dey
        bpl schleife
```

### EOR

Exclusive OR with accumulator

Combines the accumulator with the operand by a bitwise exclusive OR. A bit becomes 1 if it is 1 in exactly one of them; `eor #$ff` inverts all bits.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `eor ($nn,x)` | `$41` | 2 | 6 | NZ |
| Zero page (zp) | `eor $nn` | `$45` | 2 | 3 | NZ |
| Immediate (imm) | `eor #$nn` | `$49` | 2 | 2 | NZ |
| Absolute (abs) | `eor $nnnn` | `$4D` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `eor ($nn),y` | `$51` | 2 | 5+1 | NZ |
| Zero page, X-indexed (zpx) | `eor $nn,x` | `$55` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `eor $nnnn,y` | `$59` | 3 | 4+1 | NZ |
| Absolute, X-indexed (abx) | `eor $nnnn,x` | `$5D` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads A, operand; writes A)

**Example:** toggle colour bits

```asm
        lda $d020
        eor #$07
        sta $d020
```

### INC

Increment memory

Increments the memory value by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `inc $nn` | `$E6` | 2 | 5 | NZ |
| Absolute (abs) | `inc $nnnn` | `$EE` | 3 | 6 | NZ |
| Zero page, X-indexed (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads, changes and writes the same memory location (reads operand; writes operand)

On memory `inc` is a read-modify-write instruction; NMOS processors write twice.

**Example:** advance a 16-bit pointer

```asm
        inc $fb
        bne weiter
        inc $fc
weiter:
        rts
```

### INX

Increment X

Increments X by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inx` | `$E8` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads X; writes X)

**Example:** fill memory from an address

```asm
        ldx #0
        lda #$20
schleife:
        sta $0400,x
        inx
        bne schleife
```

### INY

Increment Y

Increments Y by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `iny` | `$C8` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Y; writes Y)

**Example:** read bytes through a pointer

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

Jump

Continues execution at the target address. The indirect form `($nnnn)` takes the target address from memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jmp $nnnn` | `$4C` | 3 | 3 | – |
| Indirect (ind) | `jmp ($nnnn)` | `$6C` | 3 | 5 | – |

**Flags:** none

**Access:** sets the program counter (writes PC)

On NMOS processors `jmp ($xxFF)` reads the high byte from `$xx00` of the same page instead of the next one. Never place a vector at an address ending in `$FF`.

**Example:** change the border colour forever

```asm
start:
        inc $d020
        jmp start
```

### JSR

Call subroutine

Calls a subroutine. Before that the instruction pushes the return address minus 1 onto the stack (high byte first, then low byte).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jsr $nnnn` | `$20` | 3 | 6 | – |

**Flags:** none

**Access:** pushes the return address onto the stack and jumps (reads PC, SP; writes SP, PC)

**Example:** call a subroutine

```asm
        jsr unter
        rts
unter:
        lda #0
        rts
```

### LDA

Load accumulator

Loads the accumulator with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `lda ($nn,x)` | `$A1` | 2 | 6 | NZ |
| Zero page (zp) | `lda $nn` | `$A5` | 2 | 3 | NZ |
| Immediate (imm) | `lda #$nn` | `$A9` | 2 | 2 | NZ |
| Absolute (abs) | `lda $nnnn` | `$AD` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `lda ($nn),y` | `$B1` | 2 | 5+1 | NZ |
| Zero page, X-indexed (zpx) | `lda $nn,x` | `$B5` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `lda $nnnn,y` | `$B9` | 3 | 4+1 | NZ |
| Absolute, X-indexed (abx) | `lda $nnnn,x` | `$BD` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand; writes A)

**Example:** set the border colour

```asm
        lda #$01
        sta $d020
```

### LDX

Load X register

Loads the X register with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zero page (zp) | `ldx $nn` | `$A6` | 2 | 3 | NZ |
| Absolute (abs) | `ldx $nnnn` | `$AE` | 3 | 4 | NZ |
| Zero page, Y-indexed (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ldx $nnnn,y` | `$BE` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand; writes X)

**Example:** set up the stack

```asm
        ldx #$ff
        txs
```

### LDY

Load Y register

Loads the Y register with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zero page (zp) | `ldy $nn` | `$A4` | 2 | 3 | NZ |
| Absolute (abs) | `ldy $nnnn` | `$AC` | 3 | 4 | NZ |
| Zero page, X-indexed (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldy $nnnn,x` | `$BC` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand; writes Y)

**Example:** read through a pointer

```asm
        ldy #0
        lda ($fb),y
```

### LSR

Logical shift right

Shifts the value one bit to the right. Bit 7 becomes 0, the old bit 0 goes into the carry. Without the carry this is a division by 2.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsr $nn` | `$46` | 2 | 5 | NZC |
| Accumulator (acc) | `lsr a` | `$4A` | 1 | 2 | NZC |
| Absolute (abs) | `lsr $nnnn` | `$4E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

**Flags:** N: is cleared; Z: 1 if the result is 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads operand; writes operand, C)

On memory `lsr` is a read-modify-write instruction; NMOS processors write twice. N is always 0 afterwards.

**Example:** bring the upper four bits down

```asm
        lda $fb
        lsr a
        lsr a
        lsr a
        lsr a
        sta $fc
```

### NOP

No operation

Does nothing except spend time.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `nop` | `$EA` | 1 | 2 | – |

**Flags:** none

**Access:** registers and flags only, no data access to memory

**Example:** a short delay

```asm
        sei
        nop
        nop
        cli
```

### ORA

OR with accumulator

Combines the accumulator with the operand by a bitwise OR. A bit becomes 1 if it is 1 in at least one of them.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `ora ($nn,x)` | `$01` | 2 | 6 | NZ |
| Zero page (zp) | `ora $nn` | `$05` | 2 | 3 | NZ |
| Immediate (imm) | `ora #$nn` | `$09` | 2 | 2 | NZ |
| Absolute (abs) | `ora $nnnn` | `$0D` | 3 | 4 | NZ |
| Indirect, Y post-indexed (izy) | `ora ($nn),y` | `$11` | 2 | 5+1 | NZ |
| Zero page, X-indexed (zpx) | `ora $nn,x` | `$15` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ora $nnnn,y` | `$19` | 3 | 4+1 | NZ |
| Absolute, X-indexed (abx) | `ora $nnnn,x` | `$1D` | 3 | 4+1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads A, operand; writes A)

**Example:** set a single bit (bit 4 here)

```asm
        lda $d011
        ora #$10
        sta $d011
```

### PHA

Push accumulator onto the stack

Pushes the accumulator onto the stack.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pha` | `$48` | 1 | 3 | – |

**Flags:** none

**Access:** pushes onto the stack (reads A, SP; writes SP)

**Example:** save A across a subroutine call

```asm
        pha
        jsr unter
        pla
        rts
unter:
        rts
```

### PHP

Push status register onto the stack

Pushes the status register onto the stack. In the pushed copy the B bit and bit 5 are set.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `php` | `$08` | 1 | 3 | – |

**Flags:** none

**Access:** pushes onto the stack (reads P, SP; writes SP)

**Example:** save and restore the interrupt state

```asm
        php
        sei
        inc $d020
        plp
        rts
```

### PLA

Pull accumulator from the stack

Pulls a value from the stack into the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pla` | `$68` | 1 | 4 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** pulls from the stack (reads SP; writes A, SP)

**Example:** use A in between and get it back

```asm
        pha
        lda #0
        pla
        rts
```

### PLP

Pull status register from the stack

Pulls the status register from the stack. All flags come from that byte; B and bit 5 are not part of the register.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

**Flags:** N: from the status byte pulled off the stack; V: from the status byte pulled off the stack; D: from the status byte pulled off the stack; I: from the status byte pulled off the stack; Z: from the status byte pulled off the stack; C: from the status byte pulled off the stack

**Access:** pulls from the stack (reads SP; writes P, SP)

**Example:** restore the flags after a BCD calculation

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

Rotate left

Rotates the value one bit left through the carry: the carry becomes bit 0 and the old bit 7 becomes the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rol $nn` | `$26` | 2 | 5 | NZC |
| Accumulator (acc) | `rol a` | `$2A` | 1 | 2 | NZC |
| Absolute (abs) | `rol $nnnn` | `$2E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

**Access:** reads, changes and writes the same memory location (reads operand, C; writes operand, C)

On memory `rol` is a read-modify-write instruction; NMOS processors write twice.

**Example:** double a 16-bit value

```asm
        asl $fb
        rol $fc
```

### ROR

Rotate right

Rotates the value one bit right through the carry: the carry becomes bit 7 and the old bit 0 becomes the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ror $nn` | `$66` | 2 | 5 | NZC |
| Accumulator (acc) | `ror a` | `$6A` | 1 | 2 | NZC |
| Absolute (abs) | `ror $nnnn` | `$6E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads operand, C; writes operand, C)

On memory `ror` is a read-modify-write instruction; NMOS processors write twice.

**Example:** halve a 16-bit value

```asm
        lsr $fc
        ror $fb
```

### RTI

Return from interrupt

Returns from an interrupt: pulls the status register first, then the program counter. Unlike `rts` no 1 is added.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

**Flags:** N: from the status byte pulled off the stack; V: from the status byte pulled off the stack; D: from the status byte pulled off the stack; I: from the status byte pulled off the stack; Z: from the status byte pulled off the stack; C: from the status byte pulled off the stack

**Access:** pulls values off the stack and jumps back (reads SP; writes P, PC, SP)

**Example:** a handler via the vector $FFFE that saves A and acknowledges the VIC-II

```asm
irq:
        pha
        lda #$ff
        sta $d019
        pla
        rti
```

### RTS

Return from subroutine

Returns from a subroutine: pulls the address from the stack and sets the program counter to that value plus 1.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rts` | `$60` | 1 | 6 | – |

**Flags:** none

**Access:** pulls values off the stack and jumps back (reads SP; writes PC, SP)

**Example:** end a subroutine

```asm
        jsr unter
        rts
unter:
        rts
```

### SBC

Subtract with borrow

Subtracts the operand from the accumulator, plus 1 if the carry is clear. The result is left in A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sbc ($nn,x)` | `$E1` | 2 | 6 | NVZC |
| Zero page (zp) | `sbc $nn` | `$E5` | 2 | 3 | NVZC |
| Immediate (imm) | `sbc #$nn` | `$E9` | 2 | 2 | NVZC |
| Absolute (abs) | `sbc $nnnn` | `$ED` | 3 | 4 | NVZC |
| Indirect, Y post-indexed (izy) | `sbc ($nn),y` | `$F1` | 2 | 5+1 | NVZC |
| Zero page, X-indexed (zpx) | `sbc $nn,x` | `$F5` | 2 | 4 | NVZC |
| Absolute, Y-indexed (aby) | `sbc $nnnn,y` | `$F9` | 3 | 4+1 | NVZC |
| Absolute, X-indexed (abx) | `sbc $nnnn,x` | `$FD` | 3 | 4+1 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 if no borrow was needed

**Access:** reads the operand (reads A, operand, C, D; writes A)

Execute `sec` before the first subtraction. In decimal mode (`sed`) the flags come from the binary calculation on NMOS processors; only the result in A is decimal. The flags therefore do not match the BCD result.

**Example:** subtract 16 from a value

```asm
        sec
        lda $fb
        sbc #16
        sta $fb
```

### SEC

Set carry

Sets the carry, mainly before a subtraction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sec` | `$38` | 1 | 2 | C |

**Flags:** C: is set

**Access:** registers and flags only, no data access to memory (writes C)

**Example:** subtract 1 from a value

```asm
        sec
        lda $fb
        sbc #1
        sta $fb
```

### SED

Decimal mode on

Turns decimal mode on; `adc` and `sbc` then calculate in packed BCD.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sed` | `$F8` | 1 | 2 | D |

**Flags:** D: is set

**Access:** registers and flags only, no data access to memory (writes D)

**Example:** 19 + 1 = 20 in BCD

```asm
        sed
        clc
        lda #$19
        adc #$01
        sta $fb
        cld
```

### SEI

Disable interrupts

Disables IRQ, for example while you change a vector. NMI remains possible.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sei` | `$78` | 1 | 2 | I |

**Flags:** I: is set

**Access:** registers and flags only, no data access to memory (writes I)

**Example:** switch the C64 memory configuration undisturbed

```asm
        sei
        lda #$35
        sta $01
        cli
```

### STA

Store accumulator

Stores A to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Zero page (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolute (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirect, Y post-indexed (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Zero page, X-indexed (zpx) | `sta $nn,x` | `$95` | 2 | 4 | – |
| Absolute, Y-indexed (aby) | `sta $nnnn,y` | `$99` | 3 | 5 | – |
| Absolute, X-indexed (abx) | `sta $nnnn,x` | `$9D` | 3 | 5 | – |

**Flags:** none

**Access:** writes to memory (reads A; writes operand)

Indexed forms always need the extra cycle, which is already included in the cycle count.

**Example:** set the border to black

```asm
        lda #$00
        sta $d020
```

### STX

Store X register

Stores X to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolute (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `stx $nn,y` | `$96` | 2 | 4 | – |

**Flags:** none

**Access:** writes to memory (reads X; writes operand)

**Example:** remember the raster line

```asm
        ldx $d012
        stx $fb
```

### STY

Store Y register

Stores Y to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolute (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zero page, X-indexed (zpx) | `sty $nn,x` | `$94` | 2 | 4 | – |

**Flags:** none

**Access:** writes to memory (reads Y; writes operand)

**Example:** remember the raster line

```asm
        ldy $d012
        sty $fb
```

### TAX

A to X

Copies the accumulator to X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tax` | `$AA` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A; writes X)

**Example:** take a table index from memory

```asm
        lda $fb
        tax
        lda $0400,x
```

### TAY

A to Y

Copies the accumulator to Y.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tay` | `$A8` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A; writes Y)

**Example:** set the index for a pointer

```asm
        lda $fb
        tay
        lda ($fd),y
```

### TSX

Stack pointer to X

Copies the stack pointer to X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsx` | `$BA` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads SP; writes X)

**Example:** read the topmost stack entry

```asm
        tsx
        lda $0101,x
```

### TXA

X to A

Copies X to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txa` | `$8A` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads X; writes A)

**Example:** save X across a call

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

X to stack pointer

Sets the stack pointer to the value in X. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txs` | `$9A` | 1 | 2 | – |

**Flags:** none

**Access:** registers and flags only, no data access to memory (reads X; writes SP)

**Example:** reset the stack

```asm
        ldx #$ff
        txs
```

### TYA

Y to A

Copies Y to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tya` | `$98` | 1 | 2 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Y; writes A)

**Example:** save Y across a call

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
