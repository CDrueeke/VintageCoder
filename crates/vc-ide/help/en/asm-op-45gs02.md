# Instructions of the 45GS02 (MEGA65)

All instructions of the 45GS02. The cycle counts apply to the MEGA65 at 40 MHz. They come from the tables of the Xemu project and are corrected for branches, BBR/BBS and the Q instructions by measurements on a MEGA65 (ROM 920413). For branches and BBR/BBS `a/b` means "not taken/taken"; on the 45GS02 a taken branch always costs the same, a page boundary does not matter. Instructions that share a name with the 6502 family partly have other cycle counts and additional addressing modes here.

Instructions that also exist on the 6502 show effect and flags here; examples are on the 6502 family page. "Zero page" means the page selected by the B register (page 0 after start). With the E flag set the stack lies in a single page as on the 6502, otherwise the stack pointer is 16 bits wide.

This page is generated from the instruction tables of the assembler. It therefore shows exactly what VCASM assembles.

More pages: [6502 family](help:asm-op-6502), [undocumented instructions](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [opcode matrices](help:asm-op-matrix) and [Assembler](help:assembler).

Column "Cycles": `+1` on crossing a page, `+1/+2` on a taken branch (+2 if the target is in another page), `–` without a fixed value. Column "Flags" lists the affected flags: N negative, V overflow, B break, D decimal mode, I interrupt disable, Z zero, C carry, E stack extension (45GS02 only).

## Overview

| Instruction | Meaning |
|---|---|
| `ADC` | Add with carry |
| `AND` | AND with accumulator |
| `ASL` | Arithmetic shift left |
| `ASR` | Arithmetic shift right, sign is kept (45GS02) |
| `ASW` | Shift a 16-bit value in memory left (45GS02) |
| `BBR0` | Branch if bit 0 of the zero-page byte is clear (45GS02; BBR1 to BBR7 likewise) |
| `BBR1` | Branch if bit 1 of the zero-page byte is clear (45GS02) |
| `BBR2` | Branch if bit 2 of the zero-page byte is clear (45GS02) |
| `BBR3` | Branch if bit 3 of the zero-page byte is clear (45GS02) |
| `BBR4` | Branch if bit 4 of the zero-page byte is clear (45GS02) |
| `BBR5` | Branch if bit 5 of the zero-page byte is clear (45GS02) |
| `BBR6` | Branch if bit 6 of the zero-page byte is clear (45GS02) |
| `BBR7` | Branch if bit 7 of the zero-page byte is clear (45GS02) |
| `BBS0` | Branch if bit 0 of the zero-page byte is set (45GS02; BBS1 to BBS7 likewise) |
| `BBS1` | Branch if bit 1 of the zero-page byte is set (45GS02) |
| `BBS2` | Branch if bit 2 of the zero-page byte is set (45GS02) |
| `BBS3` | Branch if bit 3 of the zero-page byte is set (45GS02) |
| `BBS4` | Branch if bit 4 of the zero-page byte is set (45GS02) |
| `BBS5` | Branch if bit 5 of the zero-page byte is set (45GS02) |
| `BBS6` | Branch if bit 6 of the zero-page byte is set (45GS02) |
| `BBS7` | Branch if bit 7 of the zero-page byte is set (45GS02) |
| `BCC` | Branch if carry clear |
| `BCS` | Branch if carry set |
| `BEQ` | Branch if equal (Z=1) |
| `BIT` | Test bits |
| `BMI` | Branch if negative |
| `BNE` | Branch if not equal (Z=0) |
| `BPL` | Branch if positive |
| `BRA` | Always branch (45GS02) |
| `BRK` | Software interrupt |
| `BSR` | Call subroutine with a relative 16-bit jump (45GS02) |
| `BVC` | Branch if no overflow |
| `BVS` | Branch if overflow |
| `CLC` | Clear carry |
| `CLD` | Decimal mode off |
| `CLE` | Clear extended stack flag: 16-bit stack pointer (45GS02) |
| `CLI` | Enable interrupts |
| `CLV` | Clear overflow |
| `CMP` | Compare accumulator |
| `CPX` | Compare X register |
| `CPY` | Compare Y register |
| `CPZ` | Compare Z register (45GS02) |
| `DEC` | Decrement memory |
| `DEW` | Decrement a 16-bit value in the zero page (45GS02) |
| `DEX` | Decrement X |
| `DEY` | Decrement Y |
| `DEZ` | Decrement Z (45GS02) |
| `EOM` | No operation ($EA); also prefix for 32-bit pointers (45GS02) |
| `EOR` | Exclusive OR with accumulator |
| `INC` | Increment memory |
| `INW` | Increment a 16-bit value in the zero page (45GS02) |
| `INX` | Increment X |
| `INY` | Increment Y |
| `INZ` | Increment Z (45GS02) |
| `JMP` | Jump |
| `JSR` | Call subroutine |
| `LBCC` | Long branch (16-bit) if carry clear (45GS02) |
| `LBCS` | Long branch (16-bit) if carry set (45GS02) |
| `LBEQ` | Long branch (16-bit) if equal (45GS02) |
| `LBMI` | Long branch (16-bit) if negative (45GS02) |
| `LBNE` | Long branch (16-bit) if not equal (45GS02) |
| `LBPL` | Long branch (16-bit) if positive (45GS02) |
| `LBRA` | Long branch (16-bit), always (45GS02) |
| `LBVC` | Long branch (16-bit) if no overflow (45GS02) |
| `LBVS` | Long branch (16-bit) if overflow (45GS02) |
| `LDA` | Load accumulator |
| `LDX` | Load X register |
| `LDY` | Load Y register |
| `LDZ` | Load Z register (45GS02) |
| `LSR` | Logical shift right |
| `MAP` | Set memory map from A, X, Y, Z (45GS02) |
| `NEG` | Negate accumulator, two's complement (45GS02) |
| `ORA` | OR with accumulator |
| `PHA` | Push accumulator onto the stack |
| `PHP` | Push status register onto the stack |
| `PHW` | Push a 16-bit value (constant or memory) onto the stack (45GS02) |
| `PHX` | Push X onto the stack (45GS02) |
| `PHY` | Push Y onto the stack (45GS02) |
| `PHZ` | Push Z onto the stack (45GS02) |
| `PLA` | Pull accumulator from the stack |
| `PLP` | Pull status register from the stack |
| `PLX` | Pull X from the stack (45GS02) |
| `PLY` | Pull Y from the stack (45GS02) |
| `PLZ` | Pull Z from the stack (45GS02) |
| `RMB0` | Clear bit 0 in the zero-page byte (45GS02; RMB1 to RMB7 likewise) |
| `RMB1` | Clear bit 1 in the zero-page byte (45GS02) |
| `RMB2` | Clear bit 2 in the zero-page byte (45GS02) |
| `RMB3` | Clear bit 3 in the zero-page byte (45GS02) |
| `RMB4` | Clear bit 4 in the zero-page byte (45GS02) |
| `RMB5` | Clear bit 5 in the zero-page byte (45GS02) |
| `RMB6` | Clear bit 6 in the zero-page byte (45GS02) |
| `RMB7` | Clear bit 7 in the zero-page byte (45GS02) |
| `ROL` | Rotate left |
| `ROR` | Rotate right |
| `ROW` | Rotate a 16-bit value in memory left (45GS02) |
| `RTI` | Return from interrupt |
| `RTS` | Return from subroutine |
| `SBC` | Subtract with borrow |
| `SEC` | Set carry |
| `SED` | Decimal mode on |
| `SEE` | Set extended stack flag: 8-bit stack pointer (45GS02) |
| `SEI` | Disable interrupts |
| `SMB0` | Set bit 0 in the zero-page byte (45GS02; SMB1 to SMB7 likewise) |
| `SMB1` | Set bit 1 in the zero-page byte (45GS02) |
| `SMB2` | Set bit 2 in the zero-page byte (45GS02) |
| `SMB3` | Set bit 3 in the zero-page byte (45GS02) |
| `SMB4` | Set bit 4 in the zero-page byte (45GS02) |
| `SMB5` | Set bit 5 in the zero-page byte (45GS02) |
| `SMB6` | Set bit 6 in the zero-page byte (45GS02) |
| `SMB7` | Set bit 7 in the zero-page byte (45GS02) |
| `STA` | Store accumulator |
| `STX` | Store X register |
| `STY` | Store Y register |
| `STZ` | Store Z register (45GS02) |
| `TAB` | A to B, the base page register (45GS02) |
| `TAX` | A to X |
| `TAY` | A to Y |
| `TAZ` | A to Z (45GS02) |
| `TBA` | B (base page register) to A (45GS02) |
| `TRB` | Clear and test accumulator bits in memory (45GS02) |
| `TSB` | Set and test accumulator bits in memory (45GS02) |
| `TSX` | Stack pointer to X |
| `TSY` | High byte of the stack pointer to Y (45GS02) |
| `TXA` | X to A |
| `TXS` | X to stack pointer |
| `TYA` | Y to A |
| `TYS` | Y to the high byte of the stack pointer (45GS02) |
| `TZA` | Z to A (45GS02) |

## The forms in detail

### ADC

Add with carry

Adds the operand and the carry to the accumulator. The result is left in A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `adc ($nn,x)` | `$61` | 2 | 7 | NVZC |
| Zero page (zp) | `adc $nn` | `$65` | 2 | 4 | NVZC |
| Immediate (imm) | `adc #$nn` | `$69` | 2 | 2 | NVZC |
| Absolute (abs) | `adc $nnnn` | `$6D` | 3 | 5 | NVZC |
| Indirect, Y post-indexed (izy) | `adc ($nn),y` | `$71` | 2 | 7 | NVZC |
| Indirect, Z post-indexed (izz) | `adc ($nn),z` | `$72` | 2 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `adc $nn,x` | `$75` | 2 | 4 | NVZC |
| Absolute, Y-indexed (aby) | `adc $nnnn,y` | `$79` | 3 | 5 | NVZC |
| Absolute, X-indexed (abx) | `adc $nnnn,x` | `$7D` | 3 | 5 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 on a carry (unsigned above 255)

There are two extra forms: `adc ($nn),z` and, with a 32-bit pointer, `adc [$nn],z`.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### AND

AND with accumulator

Combines the accumulator with the operand by a bitwise AND. A bit stays 1 only if it is 1 in both.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `and ($nn,x)` | `$21` | 2 | 7 | NZ |
| Zero page (zp) | `and $nn` | `$25` | 2 | 4 | NZ |
| Immediate (imm) | `and #$nn` | `$29` | 2 | 2 | NZ |
| Absolute (abs) | `and $nnnn` | `$2D` | 3 | 5 | NZ |
| Indirect, Y post-indexed (izy) | `and ($nn),y` | `$31` | 2 | 7 | NZ |
| Indirect, Z post-indexed (izz) | `and ($nn),z` | `$32` | 2 | 7 | NZ |
| Zero page, X-indexed (zpx) | `and $nn,x` | `$35` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `and $nnnn,y` | `$39` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `and $nnnn,x` | `$3D` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### ASL

Arithmetic shift left

Shifts the value one bit to the left. Bit 0 becomes 0, the old bit 7 goes into the carry. Without the carry this is a multiplication by 2.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `asl $nn` | `$06` | 2 | 6 | NZC |
| Accumulator (acc) | `asl a` | `$0A` | 1 | 1 | NZC |
| Absolute (abs) | `asl $nnnn` | `$0E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### ASR

Arithmetic shift right, sign is kept (45GS02)

Shifts right and keeps the sign: bit 7 stays as it was, bit 0 goes into the carry. Without an operand the instruction works on A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `asr` | `$43` | 1 | 1 | NZC |
| Zero page (zp) | `asr $nn` | `$44` | 2 | 6 | NZC |
| Zero page, X-indexed (zpx) | `asr $nn,x` | `$54` | 2 | 6 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads operand; writes operand, C)

**Example:** halving -128 gives -64

```asm
        lda #$80
        asr
```

### ASW

Shift a 16-bit value in memory left (45GS02)

Shifts a 16-bit word in memory one bit to the left. The old bit 15 goes into the carry, bit 0 becomes 0.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `asw $nnnn` | `$CB` | 3 | 9 | NZC |

**Flags:** N: bit 15 of the 16-bit result; Z: 1 if all 16 bits are 0; C: the bit 15 shifted out

**Access:** reads, changes and writes the same memory location (reads operand; writes operand, C)

**Example:** double a word

```asm
        asw $c100
```

### BBR0

Branch if bit 0 of the zero-page byte is clear (45GS02; BBR1 to BBR7 likewise)

Branches if bit 0 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr0 $nn,target` | `$0F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr0 $fb, frei
        rts
frei:
        rts
```

### BBR1

Branch if bit 1 of the zero-page byte is clear (45GS02)

Branches if bit 1 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr1 $nn,target` | `$1F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr1 $fb, frei
        rts
frei:
        rts
```

### BBR2

Branch if bit 2 of the zero-page byte is clear (45GS02)

Branches if bit 2 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr2 $nn,target` | `$2F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr2 $fb, frei
        rts
frei:
        rts
```

### BBR3

Branch if bit 3 of the zero-page byte is clear (45GS02)

Branches if bit 3 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr3 $nn,target` | `$3F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr3 $fb, frei
        rts
frei:
        rts
```

### BBR4

Branch if bit 4 of the zero-page byte is clear (45GS02)

Branches if bit 4 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr4 $nn,target` | `$4F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr4 $fb, frei
        rts
frei:
        rts
```

### BBR5

Branch if bit 5 of the zero-page byte is clear (45GS02)

Branches if bit 5 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr5 $nn,target` | `$5F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr5 $fb, frei
        rts
frei:
        rts
```

### BBR6

Branch if bit 6 of the zero-page byte is clear (45GS02)

Branches if bit 6 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr6 $nn,target` | `$6F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr6 $fb, frei
        rts
frei:
        rts
```

### BBR7

Branch if bit 7 of the zero-page byte is clear (45GS02)

Branches if bit 7 of the zero-page byte is 0. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr7 $nn,target` | `$7F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbr7 $fb, frei
        rts
frei:
        rts
```

### BBS0

Branch if bit 0 of the zero-page byte is set (45GS02; BBS1 to BBS7 likewise)

Branches if bit 0 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs0 $nn,target` | `$8F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs0 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS1

Branch if bit 1 of the zero-page byte is set (45GS02)

Branches if bit 1 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs1 $nn,target` | `$9F` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs1 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS2

Branch if bit 2 of the zero-page byte is set (45GS02)

Branches if bit 2 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs2 $nn,target` | `$AF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs2 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS3

Branch if bit 3 of the zero-page byte is set (45GS02)

Branches if bit 3 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs3 $nn,target` | `$BF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs3 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS4

Branch if bit 4 of the zero-page byte is set (45GS02)

Branches if bit 4 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs4 $nn,target` | `$CF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs4 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS5

Branch if bit 5 of the zero-page byte is set (45GS02)

Branches if bit 5 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs5 $nn,target` | `$DF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs5 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS6

Branch if bit 6 of the zero-page byte is set (45GS02)

Branches if bit 6 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs6 $nn,target` | `$EF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs6 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BBS7

Branch if bit 7 of the zero-page byte is set (45GS02)

Branches if bit 7 of the zero-page byte is 1. The first operand is the address, the second the target within -128 to +127 bytes of the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs7 $nn,target` | `$FF` | 3 | 5/6 | – |

**Flags:** none

**Access:** reads a byte in zero page and branches depending on one bit (reads operand; writes PC)

**Example:** test a bit and branch

```asm
        bbs7 $fb, gesetzt
        rts
gesetzt:
        rts
```

### BCC

Branch if carry clear

Branches if the carry is clear, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcc target` | `$90` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BCS

Branch if carry set

Branches if the carry is set, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcs target` | `$B0` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BEQ

Branch if equal (Z=1)

Branches if Z is set (result 0 or values equal), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `beq target` | `$F0` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BIT

Test bits

Tests bits without changing A or memory. N and V come from bit 7 and bit 6 of the memory value; Z shows whether A and the memory value have bits in common.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `bit $nn` | `$24` | 2 | 4 | NVZ |
| Absolute (abs) | `bit $nnnn` | `$2C` | 3 | 5 | NVZ |
| Zero page, X-indexed (zpx) | `bit $nn,x` | `$34` | 2 | 4 | NVZ |
| Absolute, X-indexed (abx) | `bit $nnnn,x` | `$3C` | 3 | 5 | NVZ |
| Immediate (imm) | `bit #$nn` | `$89` | 2 | 2 | NVZ |

**Flags:** N: bit 7 of the memory value; V: bit 6 of the memory value; Z: 1 if the AND with A gives 0

There are three extra forms: `bit $nn,x`, `bit $nnnn,x` and `bit #$nn`. Like `bit $nn`, the immediate form takes N and V from the operand (measured on a MEGA65, ROM 920413); unlike the 65C02 it therefore does not change only Z.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BMI

Branch if negative

Branches if N is set (bit 7 of the result is 1), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bmi target` | `$30` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BNE

Branch if not equal (Z=0)

Branches if Z is clear (result not 0 or values differ), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bne target` | `$D0` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BPL

Branch if positive

Branches if N is clear (bit 7 of the result is 0), otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bpl target` | `$10` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BRA

Always branch (45GS02)

Always branches. The target lies at most 127 bytes after or 128 bytes before the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bra target` | `$80` | 2 | 4 | – |

**Flags:** none

**Access:** sets the program counter (writes PC)

**Example:** skip data in the code

```asm
        bra weiter
        .byte $ff
weiter:
        rts
```

### BRK

Software interrupt

Software interrupt: pushes the address two bytes after the instruction and the status with the B bit set, disables IRQ and jumps through the vector `$FFFE`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `brk` | `$00` | 1 | 9 | BI |

**Flags:** B: 1 in the copy pushed to the stack; I: is set

Measured on a MEGA65 (ROM 920413): `brk` pushes the address of the instruction plus 2 and the status with bits 4 and 5 set, and sets I. Unlike the 65C02 it does not clear the D flag (Xemu does). In the interrupt routine you should therefore execute `cld` yourself.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BSR

Call subroutine with a relative 16-bit jump (45GS02)

Calls a subroutine like `jsr`, but gives the target as a 16-bit offset, so the call stays relocatable.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `bsr target (16 bit)` | `$63` | 3 | 5 | – |

**Flags:** none

**Access:** pushes the return address onto the stack and jumps (reads PC, SP; writes SP, PC)

**Example:** call a subroutine relatively

```asm
        bsr unter
        rts
unter:
        rts
```

### BVC

Branch if no overflow

Branches if V is clear, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvc target` | `$50` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### BVS

Branch if overflow

Branches if V is set, otherwise execution continues with the next instruction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvs target` | `$70` | 2 | 2/4 | – |

**Flags:** none

For targets further away there are long branches with a 16-bit offset (`lbne`, `lbeq` ...). With `.branchlong auto` VCASM inserts them itself (warning W203).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CLC

Clear carry

Clears the carry, mainly before an addition.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clc` | `$18` | 1 | 1 | C |

**Flags:** C: is cleared

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CLD

Decimal mode off

Turns decimal mode off; `adc` and `sbc` then calculate in binary.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cld` | `$D8` | 1 | 1 | D |

**Flags:** D: is cleared

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CLE

Clear extended stack flag: 16-bit stack pointer (45GS02)

Clears the E flag. The stack pointer is then 16 bits wide and the stack may cross page boundaries.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cle` | `$02` | 1 | 3 | E |

**Flags:** E: is cleared

**Access:** registers and flags only, no data access to memory (writes E)

**Example:** set up a 16-bit stack at $7FFF

```asm
        sei
        cle
        ldx #$ff
        ldy #$7f
        txs
        tys
```

### CLI

Enable interrupts

Enables IRQ. NMI is never affected by this.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cli` | `$58` | 1 | 3 | I |

**Flags:** I: is cleared

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CLV

Clear overflow

Clears the overflow flag. There is no instruction to set V.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clv` | `$B8` | 1 | 1 | V |

**Flags:** V: is cleared

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CMP

Compare accumulator

Compares the accumulator with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `cmp ($nn,x)` | `$C1` | 2 | 7 | NZC |
| Zero page (zp) | `cmp $nn` | `$C5` | 2 | 4 | NZC |
| Immediate (imm) | `cmp #$nn` | `$C9` | 2 | 2 | NZC |
| Absolute (abs) | `cmp $nnnn` | `$CD` | 3 | 5 | NZC |
| Indirect, Y post-indexed (izy) | `cmp ($nn),y` | `$D1` | 2 | 7 | NZC |
| Indirect, Z post-indexed (izz) | `cmp ($nn),z` | `$D2` | 2 | 7 | NZC |
| Zero page, X-indexed (zpx) | `cmp $nn,x` | `$D5` | 2 | 4 | NZC |
| Absolute, Y-indexed (aby) | `cmp $nnnn,y` | `$D9` | 3 | 5 | NZC |
| Absolute, X-indexed (abx) | `cmp $nnnn,x` | `$DD` | 3 | 5 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CPX

Compare X register

Compares the X register with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zero page (zp) | `cpx $nn` | `$E4` | 2 | 4 | NZC |
| Absolute (abs) | `cpx $nnnn` | `$EC` | 3 | 5 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CPY

Compare Y register

Compares the Y register with the operand by subtracting internally; the result is discarded. After it: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zero page (zp) | `cpy $nn` | `$C4` | 2 | 4 | NZC |
| Absolute (abs) | `cpy $nnnn` | `$CC` | 3 | 5 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### CPZ

Compare Z register (45GS02)

Compares the Z register with the operand like `cmp`, without changing it.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpz #$nn` | `$C2` | 2 | 2 | NZC |
| Zero page (zp) | `cpz $nn` | `$D4` | 2 | 4 | NZC |
| Absolute (abs) | `cpz $nnnn` | `$DC` | 3 | 5 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: 1 if the register is greater than or equal to the operand (unsigned)

**Access:** reads the operand (reads Z, operand)

**Example:** read at most 40 characters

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

Decrement memory

Subtracts 1 from the memory value. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dec` | `$3A` | 1 | 1 | NZ |
| Zero page (zp) | `dec $nn` | `$C6` | 2 | 6 | NZ |
| Absolute (abs) | `dec $nnnn` | `$CE` | 3 | 7 | NZ |
| Zero page, X-indexed (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Without an operand (`dec`) the instruction works on A.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### DEW

Decrement a 16-bit value in the zero page (45GS02)

Decrements a 16-bit word in zero page by 1.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `dew $nn` | `$C3` | 2 | 8 | NZ |

**Flags:** N: bit 15 of the 16-bit result; Z: 1 if all 16 bits are 0

**Access:** reads, changes and writes the same memory location (reads operand; writes operand)

**Example:** count a counter down

```asm
        dew $fb
```

### DEX

Decrement X

Decrements X by 1. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dex` | `$CA` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### DEY

Decrement Y

Decrements Y by 1. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dey` | `$88` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### DEZ

Decrement Z (45GS02)

Decrements the Z register by 1. 0 becomes `$FF`; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dez` | `$3B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Z; writes Z)

**Example:** copy 10 bytes backwards

```asm
        ldz #9
schleife:
        lda ($fb),z
        sta ($fd),z
        dez
        bpl schleife
```

### EOM

No operation ($EA); also prefix for 32-bit pointers (45GS02)

Equals `nop` (`$EA`) and ends the interrupt block after `map`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `eom` | `$EA` | 1 | 1 | – |

**Flags:** none

**Access:** registers and flags only, no data access to memory

`$EA` in front of an instruction with `($nn),z` turns the pointer into a 32-bit pointer. So do not put a `nop` as filler before such an instruction.

**Example:** end of a `map` sequence

```asm
        eom
```

### EOR

Exclusive OR with accumulator

Combines the accumulator with the operand by a bitwise exclusive OR. A bit becomes 1 if it is 1 in exactly one of them; `eor #$ff` inverts all bits.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `eor ($nn,x)` | `$41` | 2 | 7 | NZ |
| Zero page (zp) | `eor $nn` | `$45` | 2 | 4 | NZ |
| Immediate (imm) | `eor #$nn` | `$49` | 2 | 2 | NZ |
| Absolute (abs) | `eor $nnnn` | `$4D` | 3 | 5 | NZ |
| Indirect, Y post-indexed (izy) | `eor ($nn),y` | `$51` | 2 | 7 | NZ |
| Indirect, Z post-indexed (izz) | `eor ($nn),z` | `$52` | 2 | 7 | NZ |
| Zero page, X-indexed (zpx) | `eor $nn,x` | `$55` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `eor $nnnn,y` | `$59` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `eor $nnnn,x` | `$5D` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### INC

Increment memory

Increments the memory value by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inc` | `$1A` | 1 | 1 | NZ |
| Zero page (zp) | `inc $nn` | `$E6` | 2 | 6 | NZ |
| Absolute (abs) | `inc $nnnn` | `$EE` | 3 | 7 | NZ |
| Zero page, X-indexed (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Without an operand (`inc`) the instruction works on A.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### INW

Increment a 16-bit value in the zero page (45GS02)

Increments a 16-bit word in zero page by 1.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `inw $nn` | `$E3` | 2 | 8 | NZ |

**Flags:** N: bit 15 of the 16-bit result; Z: 1 if all 16 bits are 0

**Access:** reads, changes and writes the same memory location (reads operand; writes operand)

**Example:** advance a pointer

```asm
        inw $fb
```

### INX

Increment X

Increments X by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inx` | `$E8` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### INY

Increment Y

Increments Y by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `iny` | `$C8` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### INZ

Increment Z (45GS02)

Increments the Z register by 1. `$FF` becomes 0; the carry stays unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inz` | `$1B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Z; writes Z)

**Example:** read 16 bytes through a pointer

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

Jump

Continues execution at the target address. The indirect form `($nnnn)` takes the target address from memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jmp $nnnn` | `$4C` | 3 | 5 | – |
| Indirect (ind) | `jmp ($nnnn)` | `$6C` | 3 | 7 | – |
| Absolute indirect, X-indexed (iax) | `jmp ($nnnn,x)` | `$7C` | 3 | 7 | – |

**Flags:** none

There is an extra form `jmp ($nnnn,x)` for jump tables.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### JSR

Call subroutine

Calls a subroutine. Before that the instruction pushes the return address minus 1 onto the stack (high byte first, then low byte).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jsr $nnnn` | `$20` | 3 | 5 | – |
| Indirect (ind) | `jsr ($nnnn)` | `$22` | 3 | 8 | – |
| Absolute indirect, X-indexed (iax) | `jsr ($nnnn,x)` | `$23` | 3 | 8 | – |

**Flags:** none

There are two extra indirect forms: `jsr ($nnnn)` and `jsr ($nnnn,x)`.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### LBCC

Long branch (16-bit) if carry clear (45GS02)

Branches like `bcc`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbcc target (16 bit)` | `$93` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads C; writes PC)

**Example:** a long conditional branch

```asm
        lbcc weit
        rts
weit:
        rts
```

### LBCS

Long branch (16-bit) if carry set (45GS02)

Branches like `bcs`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbcs target (16 bit)` | `$B3` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads C; writes PC)

**Example:** a long conditional branch

```asm
        lbcs weit
        rts
weit:
        rts
```

### LBEQ

Long branch (16-bit) if equal (45GS02)

Branches like `beq`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbeq target (16 bit)` | `$F3` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads Z; writes PC)

**Example:** a long conditional branch

```asm
        lbeq weit
        rts
weit:
        rts
```

### LBMI

Long branch (16-bit) if negative (45GS02)

Branches like `bmi`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbmi target (16 bit)` | `$33` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads N; writes PC)

**Example:** a long conditional branch

```asm
        lbmi weit
        rts
weit:
        rts
```

### LBNE

Long branch (16-bit) if not equal (45GS02)

Branches like `bne`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbne target (16 bit)` | `$D3` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads Z; writes PC)

**Example:** a long conditional branch

```asm
        lbne weit
        rts
weit:
        rts
```

### LBPL

Long branch (16-bit) if positive (45GS02)

Branches like `bpl`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbpl target (16 bit)` | `$13` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads N; writes PC)

**Example:** a long conditional branch

```asm
        lbpl weit
        rts
weit:
        rts
```

### LBRA

Long branch (16-bit), always (45GS02)

Always branches, with a 16-bit offset. The code therefore stays relocatable.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbra target (16 bit)` | `$83` | 3 | 5 | – |

**Flags:** none

**Access:** sets the program counter (writes PC)

**Example:** branch relatively to a distant target

```asm
        lbra weit
        .fill 200
weit:
        rts
```

### LBVC

Long branch (16-bit) if no overflow (45GS02)

Branches like `bvc`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbvc target (16 bit)` | `$53` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads V; writes PC)

**Example:** a long conditional branch

```asm
        lbvc weit
        rts
weit:
        rts
```

### LBVS

Long branch (16-bit) if overflow (45GS02)

Branches like `bvs`, but with a 16-bit offset, so every target in the 64 KB address space can be reached.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbvs target (16 bit)` | `$73` | 3 | 4/5 | – |

**Flags:** none

**Access:** branches if the condition holds (reads V; writes PC)

**Example:** a long conditional branch

```asm
        lbvs weit
        rts
weit:
        rts
```

### LDA

Load accumulator

Loads the accumulator with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `lda ($nn,x)` | `$A1` | 2 | 7 | NZ |
| Zero page (zp) | `lda $nn` | `$A5` | 2 | 4 | NZ |
| Immediate (imm) | `lda #$nn` | `$A9` | 2 | 2 | NZ |
| Absolute (abs) | `lda $nnnn` | `$AD` | 3 | 5 | NZ |
| Indirect, Y post-indexed (izy) | `lda ($nn),y` | `$B1` | 2 | 7 | NZ |
| Indirect, Z post-indexed (izz) | `lda ($nn),z` | `$B2` | 2 | 7 | NZ |
| Zero page, X-indexed (zpx) | `lda $nn,x` | `$B5` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `lda $nnnn,y` | `$B9` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `lda $nnnn,x` | `$BD` | 3 | 5 | NZ |
| Stack-relative indirect, Y post-indexed (isy) | `lda ($nn,sp),y` | `$E2` | 2 | 8 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Extra forms: `lda ($nn),z`, `lda [$nn],z` (32-bit pointer) and `lda ($nn,sp),y` (stack relative).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### LDX

Load X register

Loads the X register with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zero page (zp) | `ldx $nn` | `$A6` | 2 | 4 | NZ |
| Absolute (abs) | `ldx $nnnn` | `$AE` | 3 | 5 | NZ |
| Zero page, Y-indexed (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ldx $nnnn,y` | `$BE` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### LDY

Load Y register

Loads the Y register with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zero page (zp) | `ldy $nn` | `$A4` | 2 | 4 | NZ |
| Absolute (abs) | `ldy $nnnn` | `$AC` | 3 | 5 | NZ |
| Zero page, X-indexed (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldy $nnnn,x` | `$BC` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### LDZ

Load Z register (45GS02)

Loads the Z register with the operand. N and Z follow the loaded value.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldz #$nn` | `$A3` | 2 | 2 | NZ |
| Absolute (abs) | `ldz $nnnn` | `$AB` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `ldz $nnnn,x` | `$BB` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** reads the operand (reads operand; writes Z)

**Example:** set Z to 0 and then use `($fb),z` like `($fb)`

```asm
        ldz #0
        lda ($fb),z
```

### LSR

Logical shift right

Shifts the value one bit to the right. Bit 7 becomes 0, the old bit 0 goes into the carry. Without the carry this is a division by 2.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsr $nn` | `$46` | 2 | 6 | NZC |
| Accumulator (acc) | `lsr a` | `$4A` | 1 | 1 | NZC |
| Absolute (abs) | `lsr $nnnn` | `$4E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

**Flags:** N: is cleared; Z: 1 if the result is 0; C: the bit 0 shifted out

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### MAP

Set memory map from A, X, Y, Z (45GS02)

Sets up the memory mapping from A, X, Y and Z. All interrupts, including NMI, are blocked until the next `eom`.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `map` | `$5C` | 1 | 3 | – |

**Flags:** none

**Access:** changes the memory mapping (reads A, X, Y, Z)

`map` changes what the processor reads and executes. Run it only from code that stays mapped afterwards.

**Example:** remove the mapping

```asm
        lda #0
        tax
        tay
        taz
        map
        eom
```

### NEG

Negate accumulator, two's complement (45GS02)

Forms the two's complement of A, that is 0 minus A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `neg` | `$42` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A; writes A)

Two `neg` in a row (`$42 $42`) are the prefix of the Q instructions.

**Example:** 1 becomes $FF

```asm
        lda #$01
        neg
```

### ORA

OR with accumulator

Combines the accumulator with the operand by a bitwise OR. A bit becomes 1 if it is 1 in at least one of them.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `ora ($nn,x)` | `$01` | 2 | 7 | NZ |
| Zero page (zp) | `ora $nn` | `$05` | 2 | 4 | NZ |
| Immediate (imm) | `ora #$nn` | `$09` | 2 | 2 | NZ |
| Absolute (abs) | `ora $nnnn` | `$0D` | 3 | 5 | NZ |
| Indirect, Y post-indexed (izy) | `ora ($nn),y` | `$11` | 2 | 7 | NZ |
| Indirect, Z post-indexed (izz) | `ora ($nn),z` | `$12` | 2 | 7 | NZ |
| Zero page, X-indexed (zpx) | `ora $nn,x` | `$15` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ora $nnnn,y` | `$19` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `ora $nnnn,x` | `$1D` | 3 | 5 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### PHA

Push accumulator onto the stack

Pushes the accumulator onto the stack.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pha` | `$48` | 1 | 3 | – |

**Flags:** none

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### PHP

Push status register onto the stack

Pushes the status register onto the stack. In the pushed copy the B bit and bit 5 are set.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `php` | `$08` | 1 | 3 | – |

**Flags:** none

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### PHW

Push a 16-bit value (constant or memory) onto the stack (45GS02)

Pushes a 16-bit word onto the stack, as a constant (`phw #$1234`) or from memory (`phw $1234`). The low byte is pushed first, so on the stack the word lies with its high byte at the lower address.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate, 16-bit (imw) | `phw #$nnnn` | `$F4` | 3 | 6 | – |
| Absolute (abs) | `phw $nnnn` | `$FC` | 3 | 9 | – |

**Flags:** none

**Access:** pushes onto the stack (reads operand, SP; writes SP)

**Example:** push a word and pull it back into two registers

```asm
        phw #$1234
        plz
        plx
```

### PHX

Push X onto the stack (45GS02)

Pushes X onto the stack.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phx` | `$DA` | 1 | 3 | – |

**Flags:** none

**Access:** pushes onto the stack (reads X, SP; writes SP)

**Example:** save X across a call

```asm
        phx
        jsr unter
        plx
        rts
unter:
        rts
```

### PHY

Push Y onto the stack (45GS02)

Pushes Y onto the stack.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phy` | `$5A` | 1 | 3 | – |

**Flags:** none

**Access:** pushes onto the stack (reads Y, SP; writes SP)

**Example:** save Y across a call

```asm
        phy
        jsr unter
        ply
        rts
unter:
        rts
```

### PHZ

Push Z onto the stack (45GS02)

Pushes the Z register onto the stack.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phz` | `$DB` | 1 | 3 | – |

**Flags:** none

**Access:** pushes onto the stack (reads Z, SP; writes SP)

**Example:** save Z across a call

```asm
        phz
        jsr unter
        plz
        rts
unter:
        rts
```

### PLA

Pull accumulator from the stack

Pulls a value from the stack into the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pla` | `$68` | 1 | 4 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### PLP

Pull status register from the stack

Pulls the status register from the stack. All flags come from that byte; B and bit 5 are not part of the register.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

**Flags:** N: from the status byte pulled off the stack; V: from the status byte pulled off the stack; D: from the status byte pulled off the stack; I: from the status byte pulled off the stack; Z: from the status byte pulled off the stack; C: from the status byte pulled off the stack

According to the MEGA65 Book `plp` does not restore the E and B flags.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### PLX

Pull X from the stack (45GS02)

Pulls a value from the stack into X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plx` | `$FA` | 1 | 4 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** pulls from the stack (reads SP; writes X, SP)

**Example:** restore X

```asm
        phx
        ldx #0
        plx
```

### PLY

Pull Y from the stack (45GS02)

Pulls a value from the stack into Y.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `ply` | `$7A` | 1 | 4 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** pulls from the stack (reads SP; writes Y, SP)

**Example:** restore Y

```asm
        phy
        ldy #0
        ply
```

### PLZ

Pull Z from the stack (45GS02)

Pulls a value from the stack into the Z register.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plz` | `$FB` | 1 | 4 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** pulls from the stack (reads SP; writes Z, SP)

**Example:** restore Z

```asm
        phz
        ldz #0
        plz
```

### RMB0

Clear bit 0 in the zero-page byte (45GS02; RMB1 to RMB7 likewise)

Clears bit 0 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb0 $nn` | `$07` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb0 $fb
```

### RMB1

Clear bit 1 in the zero-page byte (45GS02)

Clears bit 1 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb1 $nn` | `$17` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb1 $fb
```

### RMB2

Clear bit 2 in the zero-page byte (45GS02)

Clears bit 2 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb2 $nn` | `$27` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb2 $fb
```

### RMB3

Clear bit 3 in the zero-page byte (45GS02)

Clears bit 3 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb3 $nn` | `$37` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb3 $fb
```

### RMB4

Clear bit 4 in the zero-page byte (45GS02)

Clears bit 4 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb4 $nn` | `$47` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb4 $fb
```

### RMB5

Clear bit 5 in the zero-page byte (45GS02)

Clears bit 5 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb5 $nn` | `$57` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb5 $fb
```

### RMB6

Clear bit 6 in the zero-page byte (45GS02)

Clears bit 6 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb6 $nn` | `$67` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb6 $fb
```

### RMB7

Clear bit 7 in the zero-page byte (45GS02)

Clears bit 7 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb7 $nn` | `$77` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** clear a single bit

```asm
        rmb7 $fb
```

### ROL

Rotate left

Rotates the value one bit left through the carry: the carry becomes bit 0 and the old bit 7 becomes the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rol $nn` | `$26` | 2 | 6 | NZC |
| Accumulator (acc) | `rol a` | `$2A` | 1 | 1 | NZC |
| Absolute (abs) | `rol $nnnn` | `$2E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 7 shifted out

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### ROR

Rotate right

Rotates the value one bit right through the carry: the carry becomes bit 7 and the old bit 0 becomes the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ror $nn` | `$66` | 2 | 6 | NZC |
| Accumulator (acc) | `ror a` | `$6A` | 1 | 1 | NZC |
| Absolute (abs) | `ror $nnnn` | `$6E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0; C: the bit 0 shifted out

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### ROW

Rotate a 16-bit value in memory left (45GS02)

Rotates a 16-bit word in memory one bit left through the carry: the carry becomes bit 0 and the old bit 15 becomes the carry.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `row $nnnn` | `$EB` | 3 | 9 | NZC |

**Flags:** N: bit 15 of the 16-bit result; Z: 1 if all 16 bits are 0; C: the bit 15 shifted out

**Access:** reads, changes and writes the same memory location (reads operand, C; writes operand, C)

**Example:** rotate a word

```asm
        clc
        row $c100
```

### RTI

Return from interrupt

Returns from an interrupt: pulls the status register first, then the program counter. Unlike `rts` no 1 is added.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

**Flags:** N: from the status byte pulled off the stack; V: from the status byte pulled off the stack; D: from the status byte pulled off the stack; I: from the status byte pulled off the stack; Z: from the status byte pulled off the stack; C: from the status byte pulled off the stack

According to the MEGA65 Book `rti` sets neither B nor E.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### RTS

Return from subroutine

Returns from a subroutine: pulls the address from the stack and sets the program counter to that value plus 1.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rts` | `$60` | 1 | 5 | – |
| Immediate (imm) | `rts #$nn` | `$62` | 2 | 5 | – |

**Flags:** none

With `rts #$nn` the instruction additionally removes `nn` bytes from the stack after returning, for example passed parameters.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### SBC

Subtract with borrow

Subtracts the operand from the accumulator, plus 1 if the carry is clear. The result is left in A.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sbc ($nn,x)` | `$E1` | 2 | 7 | NVZC |
| Zero page (zp) | `sbc $nn` | `$E5` | 2 | 4 | NVZC |
| Immediate (imm) | `sbc #$nn` | `$E9` | 2 | 2 | NVZC |
| Absolute (abs) | `sbc $nnnn` | `$ED` | 3 | 5 | NVZC |
| Indirect, Y post-indexed (izy) | `sbc ($nn),y` | `$F1` | 2 | 7 | NVZC |
| Indirect, Z post-indexed (izz) | `sbc ($nn),z` | `$F2` | 2 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `sbc $nn,x` | `$F5` | 2 | 4 | NVZC |
| Absolute, Y-indexed (aby) | `sbc $nnnn,y` | `$F9` | 3 | 5 | NVZC |
| Absolute, X-indexed (abx) | `sbc $nnnn,x` | `$FD` | 3 | 5 | NVZC |

**Flags:** N: bit 7 of the result; V: overflow of the signed calculation; Z: 1 if the result is 0; C: 1 if no borrow was needed

There are two extra forms: `sbc ($nn),z` and, with a 32-bit pointer, `sbc [$nn],z`.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### SEC

Set carry

Sets the carry, mainly before a subtraction.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sec` | `$38` | 1 | 1 | C |

**Flags:** C: is set

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### SED

Decimal mode on

Turns decimal mode on; `adc` and `sbc` then calculate in packed BCD.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sed` | `$F8` | 1 | 1 | D |

**Flags:** D: is set

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### SEE

Set extended stack flag: 8-bit stack pointer (45GS02)

Sets the E flag. The stack is then limited to one page as on the 6502; the high byte of the stack pointer (`tys`) selects the page.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `see` | `$03` | 1 | 1 | E |

**Flags:** E: is set

**Access:** registers and flags only, no data access to memory (writes E)

**Example:** a 6502-like stack in page 1

```asm
        see
        ldy #$01
        tys
        ldx #$ff
        txs
```

### SEI

Disable interrupts

Disables IRQ, for example while you change a vector. NMI remains possible.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sei` | `$78` | 1 | 1 | I |

**Flags:** I: is set

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### SMB0

Set bit 0 in the zero-page byte (45GS02; SMB1 to SMB7 likewise)

Sets bit 0 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb0 $nn` | `$87` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb0 $fb
```

### SMB1

Set bit 1 in the zero-page byte (45GS02)

Sets bit 1 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb1 $nn` | `$97` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb1 $fb
```

### SMB2

Set bit 2 in the zero-page byte (45GS02)

Sets bit 2 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb2 $nn` | `$A7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb2 $fb
```

### SMB3

Set bit 3 in the zero-page byte (45GS02)

Sets bit 3 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb3 $nn` | `$B7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb3 $fb
```

### SMB4

Set bit 4 in the zero-page byte (45GS02)

Sets bit 4 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb4 $nn` | `$C7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb4 $fb
```

### SMB5

Set bit 5 in the zero-page byte (45GS02)

Sets bit 5 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb5 $nn` | `$D7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb5 $fb
```

### SMB6

Set bit 6 in the zero-page byte (45GS02)

Sets bit 6 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb6 $nn` | `$E7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb6 $fb
```

### SMB7

Set bit 7 in the zero-page byte (45GS02)

Sets bit 7 of the zero-page byte. The other bits and the registers stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb7 $nn` | `$F7` | 2 | 6 | – |

**Flags:** none

**Access:** reads, changes and writes a byte in zero page (reads operand; writes operand)

**Example:** set a single bit

```asm
        smb7 $fb
```

### STA

Store accumulator

Stores A to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Stack-relative indirect, Y post-indexed (isy) | `sta ($nn,sp),y` | `$82` | 2 | 7 | – |
| Zero page (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolute (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirect, Y post-indexed (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Indirect, Z post-indexed (izz) | `sta ($nn),z` | `$92` | 2 | 6 | – |
| Zero page, X-indexed (zpx) | `sta $nn,x` | `$95` | 2 | 3 | – |
| Absolute, Y-indexed (aby) | `sta $nnnn,y` | `$99` | 3 | 4 | – |
| Absolute, X-indexed (abx) | `sta $nnnn,x` | `$9D` | 3 | 4 | – |

**Flags:** none

Extra forms: `sta ($nn),z`, `sta [$nn],z` (32-bit pointer) and `sta ($nn,sp),y` (stack relative).

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### STX

Store X register

Stores X to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolute (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `stx $nn,y` | `$96` | 2 | 3 | – |
| Absolute, Y-indexed (aby) | `stx $nnnn,y` | `$9B` | 3 | 4 | – |

**Flags:** none

There is an extra form `stx $nnnn,y`.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### STY

Store Y register

Stores Y to memory. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolute, X-indexed (abx) | `sty $nnnn,x` | `$8B` | 3 | 4 | – |
| Absolute (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zero page, X-indexed (zpx) | `sty $nn,x` | `$94` | 2 | 3 | – |

**Flags:** none

There is an extra form `sty $nnnn,x`.

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### STZ

Store Z register (45GS02)

Stores the Z register. The instruction does not always write 0 but the content of Z.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stz $nn` | `$64` | 2 | 3 | – |
| Zero page, X-indexed (zpx) | `stz $nn,x` | `$74` | 2 | 3 | – |
| Absolute (abs) | `stz $nnnn` | `$9C` | 3 | 4 | – |
| Absolute, X-indexed (abx) | `stz $nnnn,x` | `$9E` | 3 | 4 | – |

**Flags:** none

**Access:** writes to memory (reads Z; writes operand)

On the 65C02 `stz` writes a fixed 0. On the 45GS02 execute `ldz #0` first if you need zeros.

**Example:** clear two addresses with Z = 0

```asm
        ldz #0
        stz $d020
        stz $d021
```

### TAB

A to B, the base page register (45GS02)

Copies the accumulator to the B register. B selects the page used by the short (zero page) addresses.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tab` | `$5B` | 1 | 1 | – |

**Flags:** none

**Access:** registers and flags only, no data access to memory (reads A; writes B)

KERNAL calls expect B = 0. Set B back before calling.

**Example:** switch the base page and back

```asm
        lda #$16
        tab
        lda $00
        lda #$00
        tab
```

### TAX

A to X

Copies the accumulator to X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tax` | `$AA` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TAY

A to Y

Copies the accumulator to Y.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tay` | `$A8` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TAZ

A to Z (45GS02)

Copies the accumulator to Z.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `taz` | `$4B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads A; writes Z)

**Example:** set Z to 0

```asm
        lda #0
        taz
```

### TBA

B (base page register) to A (45GS02)

Copies the B register to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tba` | `$7B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads B; writes A)

**Example:** save B

```asm
        tba
        pha
```

### TRB

Clear and test accumulator bits in memory (45GS02)

Clears in memory every bit that is set in A (M AND NOT A). Z shows whether A and the old memory value had bits in common.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `trb $nn` | `$14` | 2 | 6 | Z |
| Absolute (abs) | `trb $nnnn` | `$1C` | 3 | 7 | Z |

**Flags:** Z: 1 if the AND with A gives 0

**Access:** reads, changes and writes the same memory location (reads A, operand; writes operand)

`trb` and `tsb` do not work on `$00` and `$01` because these addresses are write only.

**Example:** switch off the raster interrupt

```asm
        lda #$01
        trb $d01a
```

### TSB

Set and test accumulator bits in memory (45GS02)

Sets in memory every bit that is set in A (M OR A). Z shows whether A and the old memory value had bits in common.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `tsb $nn` | `$04` | 2 | 6 | Z |
| Absolute (abs) | `tsb $nnnn` | `$0C` | 3 | 7 | Z |

**Flags:** Z: 1 if the AND with A gives 0

**Access:** reads, changes and writes the same memory location (reads A, operand; writes operand)

**Example:** switch on the raster interrupt

```asm
        lda #$01
        tsb $d01a
```

### TSX

Stack pointer to X

Copies the stack pointer to X.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsx` | `$BA` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TSY

High byte of the stack pointer to Y (45GS02)

Copies the high byte of the stack pointer to Y.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsy` | `$0B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads SP; writes Y)

**Example:** store the stack page

```asm
        tsy
        sty $fb
```

### TXA

X to A

Copies X to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txa` | `$8A` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TXS

X to stack pointer

Sets the stack pointer to the value in X. Flags stay unchanged.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txs` | `$9A` | 1 | 1 | – |

**Flags:** none

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TYA

Y to A

Copies Y to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tya` | `$98` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

Example, access and registers are listed under [Instructions of the 6502 family](help:asm-op-6502).

### TYS

Y to the high byte of the stack pointer (45GS02)

Sets the high byte of the stack pointer to the value in Y.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tys` | `$2B` | 1 | 1 | – |

**Flags:** none

**Access:** registers and flags only, no data access to memory (reads Y; writes SP)

**Example:** select the stack page

```asm
        ldy #$01
        tys
```

### TZA

Z to A (45GS02)

Copies Z to the accumulator.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tza` | `$6B` | 1 | 1 | NZ |

**Flags:** N: bit 7 of the result; Z: 1 if the result is 0

**Access:** registers and flags only, no data access to memory (reads Z; writes A)

**Example:** save Z on the stack

```asm
        tza
        pha
```

## Q instructions (32 bit)

Q instructions work on the 32-bit register Q made of A, X, Y and Z. The machine code is that of the base instruction with the prefix `$42 $42` in front. With `[$nn],z` the prefix `$EA` is added as well. The cycles column gives the cycles measured on the MEGA65 including the prefix; for forms that were not measured it gives the value of the base instruction. For all Q instructions except `ldq` Z is not added to the pointer address; `($nn)` and `($nn),z` give the same bytes, so the tables list the form as `($nn)`. The MEGA65 Book lists the `,x` forms (for example `adcq $nn,x`) as reserved; on the MEGA65 they work as 32-bit instructions, while Xemu executes them like 8-bit instructions. The 32-bit pointer form `[$nn],z` (prefix `$EA`) applies to `ldq` and the other Q instructions alike, with the same rules for Z.

### ADCQ

Add to Q with carry (45GS02)

Adds a 32-bit value and the carry to Q.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `adcq $nn` | `$42 $42 $65` | 4 | 11 | NVZC |
| Absolute (abs) | `adcq $nnnn` | `$42 $42 $6D` | 5 | 12 | NVZC |
| Indirect (ind) | `adcq ($nn)` | `$42 $42 $72` | 4 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `adcq $nn,x` | `$42 $42 $75` | 4 | 4 | NVZC |
| Absolute, X-indexed (abx) | `adcq $nnnn,x` | `$42 $42 $7D` | 5 | 5 | NVZC |

**Flags:** N: bit 31 of the result; V: overflow of the signed calculation; Z: 1 if all 32 bits are 0; C: 1 on a carry out of bit 31

**Access:** reads the operand (reads Q, operand, C, D; writes Q)

With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`. According to the sources the result of the Q instructions in decimal mode is not defined. Turn it off with `cld`.

**Example:** add two 32-bit numbers

```asm
        clc
        ldq $fb
        adcq $f7
        stq $fb
```

### ANDQ

Q AND memory (45GS02)

Combines Q with a 32-bit value using bitwise AND.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `andq $nn` | `$42 $42 $25` | 4 | 11 | NZ |
| Absolute (abs) | `andq $nnnn` | `$42 $42 $2D` | 5 | 12 | NZ |
| Indirect (ind) | `andq ($nn)` | `$42 $42 $32` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `andq $nn,x` | `$42 $42 $35` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `andq $nnnn,x` | `$42 $42 $3D` | 5 | 5 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads the operand (reads Q, operand; writes Q)

With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`.

**Example:** combine 32 bits

```asm
        ldq $fb
        andq $f7
        stq $fb
```

### ASLQ

Shift Q left (45GS02)

Shifts a 32-bit value one bit to the left; bit 31 goes into the carry. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `aslq $nn` | `$42 $42 $06` | 4 | 17 | NZC |
| Accumulator (acc) | `aslq q` | `$42 $42 $0A` | 3 | 4 | NZC |
| Absolute (abs) | `aslq $nnnn` | `$42 $42 $0E` | 5 | 18 | NZC |
| Zero page, X-indexed (zpx) | `aslq $nn,x` | `$42 $42 $16` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `aslq $nnnn,x` | `$42 $42 $1E` | 5 | 7 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: the bit 31 shifted out

**Access:** reads, changes and writes the same memory location (reads Q; writes Q, C)

**Example:** double a 32-bit number

```asm
        ldq $fb
        aslq
        stq $fb
```

### ASRQ

Shift Q right, arithmetic (45GS02)

Shifts right and keeps bit 31 (the sign); bit 0 goes into the carry. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `asrq` | `$42 $42 $43` | 3 | 4 | NZC |
| Zero page (zp) | `asrq $nn` | `$42 $42 $44` | 4 | 17 | NZC |
| Zero page, X-indexed (zpx) | `asrq $nn,x` | `$42 $42 $54` | 4 | 6 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads Q; writes Q, C)

**Example:** halve a negative 32-bit number

```asm
        ldq $fb
        asrq
        stq $fb
```

### BITQ

Test bits of Q (45GS02)

Tests 32 bits like `bit`, without changing Q or memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `bitq $nn` | `$42 $42 $24` | 4 | 11 | NVZ |
| Absolute (abs) | `bitq $nnnn` | `$42 $42 $2C` | 5 | 12 | NVZ |
| Zero page, X-indexed (zpx) | `bitq $nn,x` | `$42 $42 $34` | 4 | 4 | NVZ |
| Absolute, X-indexed (abx) | `bitq $nnnn,x` | `$42 $42 $3C` | 5 | 5 | NVZ |

**Flags:** N: bit 31 of the memory value; V: bit 30 of the memory value; Z: 1 if the AND with Q gives 0

**Access:** reads the operand (reads Q, operand)

**Example:** test whether bit 0 of a 32-bit value is set

```asm
        lda #1
        ldx #0
        ldy #0
        ldz #0
        bitq $fb
```

### CPQ

Compare Q (45GS02)

Compares Q with a 32-bit value like `cmp`, without changing Q.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `cpq $nn` | `$42 $42 $C5` | 4 | 11 | NZC |
| Absolute (abs) | `cpq $nnnn` | `$42 $42 $CD` | 5 | 12 | NZC |
| Indirect (ind) | `cpq ($nn)` | `$42 $42 $D2` | 4 | 7 | NZC |
| Zero page, X-indexed (zpx) | `cpq $nn,x` | `$42 $42 $D5` | 4 | 4 | NZC |
| Absolute, X-indexed (abx) | `cpq $nnnn,x` | `$42 $42 $DD` | 5 | 5 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: 1 if Q is greater than or equal to the memory value (unsigned)

**Access:** reads the operand (reads Q, operand)

The MEGA65 Book calls the instruction `cmpq`; VCASM accepts both spellings. With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`.

**Example:** compare two 32-bit numbers

```asm
        ldq $fb
        cpq $f7
        beq gleich
        rts
gleich:
        rts
```

### DEQ

Decrement Q (45GS02)

Decrements a 32-bit value by 1. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `deq` | `$42 $42 $3A` | 3 | 4 | NZ |
| Zero page (zp) | `deq $nn` | `$42 $42 $C6` | 4 | 17 | NZ |
| Absolute (abs) | `deq $nnnn` | `$42 $42 $CE` | 5 | 18 | NZ |
| Zero page, X-indexed (zpx) | `deq $nn,x` | `$42 $42 $D6` | 4 | 6 | NZ |
| Absolute, X-indexed (abx) | `deq $nnnn,x` | `$42 $42 $DE` | 5 | 7 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads, changes and writes the same memory location (reads Q; writes Q)

**Example:** count a 32-bit number down

```asm
        ldq $fb
        deq
        stq $fb
```

### EORQ

Q exclusive OR memory (45GS02)

Combines Q with a 32-bit value using bitwise exclusive OR.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `eorq $nn` | `$42 $42 $45` | 4 | 11 | NZ |
| Absolute (abs) | `eorq $nnnn` | `$42 $42 $4D` | 5 | 12 | NZ |
| Indirect (ind) | `eorq ($nn)` | `$42 $42 $52` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `eorq $nn,x` | `$42 $42 $55` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `eorq $nnnn,x` | `$42 $42 $5D` | 5 | 5 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads the operand (reads Q, operand; writes Q)

With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`.

**Example:** combine 32 bits

```asm
        ldq $fb
        eorq $f7
        stq $fb
```

### INQ

Increment Q (45GS02)

Increments a 32-bit value by 1. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inq` | `$42 $42 $1A` | 3 | 4 | NZ |
| Zero page (zp) | `inq $nn` | `$42 $42 $E6` | 4 | 17 | NZ |
| Absolute (abs) | `inq $nnnn` | `$42 $42 $EE` | 5 | 18 | NZ |
| Zero page, X-indexed (zpx) | `inq $nn,x` | `$42 $42 $F6` | 4 | 6 | NZ |
| Absolute, X-indexed (abx) | `inq $nnnn,x` | `$42 $42 $FE` | 5 | 7 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads, changes and writes the same memory location (reads Q; writes Q)

**Example:** count a 32-bit number up

```asm
        ldq $fb
        inq
        stq $fb
```

### LDQ

Load the 32-bit value Q (Z:Y:X:A) (45GS02)

Loads 4 bytes into Q: A gets the least significant byte, then X, Y, and Z the most significant.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ldq $nn` | `$42 $42 $A5` | 4 | 10 | NZ |
| Absolute (abs) | `ldq $nnnn` | `$42 $42 $AD` | 5 | 11 | NZ |
| Indirect, Z post-indexed (izz) | `ldq ($nn),z` | `$42 $42 $B2` | 4 | 13 | NZ |
| Zero page, X-indexed (zpx) | `ldq $nn,x` | `$42 $42 $B5` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldq $nnnn,x` | `$42 $42 $BD` | 5 | 5 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads the operand (reads operand; writes Q)

Unlike the other Q instructions, `ldq ($nn),z` and `ldq [$nn],z` add the Z register to the pointer.

**Example:** load 4 bytes from $FB

```asm
        ldq $fb
```

### LSRQ

Shift Q right, logical (45GS02)

Shifts a 32-bit value one bit to the right; bit 0 goes into the carry and bit 31 becomes 0. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsrq $nn` | `$42 $42 $46` | 4 | 17 | NZC |
| Accumulator (acc) | `lsrq q` | `$42 $42 $4A` | 3 | 4 | NZC |
| Absolute (abs) | `lsrq $nnnn` | `$42 $42 $4E` | 5 | 18 | NZC |
| Zero page, X-indexed (zpx) | `lsrq $nn,x` | `$42 $42 $56` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsrq $nnnn,x` | `$42 $42 $5E` | 5 | 7 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads Q; writes Q, C)

**Example:** halve a 32-bit number

```asm
        ldq $fb
        lsrq
        stq $fb
```

### NEGQ

Negate Q (45GS02)

A spelling accepted by VCASM for `neg` with the Q prefix (`$42 $42 $42`).

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `negq` | `$42 $42 $42` | 3 | 3 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** registers and flags only, no data access to memory (reads Q; writes Q)

Neither the MEGA65 Book nor the 45GS02 Quick Reference describes `negq`. On the MEGA65 (ROM 920413) `negq` negates only A, like three `neg` in a row; X, Y and Z stay unchanged. Xemu performs a 32-bit negation instead. Do not rely on it.

**Example:** for reference only

```asm
        ldq $fb
        negq
        stq $fb
```

### ORQ

Q OR memory (45GS02)

Combines Q with a 32-bit value using bitwise OR.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `orq $nn` | `$42 $42 $05` | 4 | 11 | NZ |
| Absolute (abs) | `orq $nnnn` | `$42 $42 $0D` | 5 | 12 | NZ |
| Indirect (ind) | `orq ($nn)` | `$42 $42 $12` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `orq $nn,x` | `$42 $42 $15` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `orq $nnnn,x` | `$42 $42 $1D` | 5 | 5 | NZ |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0

**Access:** reads the operand (reads Q, operand; writes Q)

With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`.

**Example:** combine 32 bits

```asm
        ldq $fb
        orq $f7
        stq $fb
```

### ROLQ

Rotate Q left (45GS02)

Rotates a 32-bit value one bit left through the carry. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rolq $nn` | `$42 $42 $26` | 4 | 17 | NZC |
| Accumulator (acc) | `rolq q` | `$42 $42 $2A` | 3 | 4 | NZC |
| Absolute (abs) | `rolq $nnnn` | `$42 $42 $2E` | 5 | 18 | NZC |
| Zero page, X-indexed (zpx) | `rolq $nn,x` | `$42 $42 $36` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `rolq $nnnn,x` | `$42 $42 $3E` | 5 | 7 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: the bit 31 shifted out

**Access:** reads, changes and writes the same memory location (reads Q, C; writes Q, C)

**Example:** rotate by one bit

```asm
        ldq $fb
        rolq
        stq $fb
```

### RORQ

Rotate Q right (45GS02)

Rotates a 32-bit value one bit right through the carry. Without an operand it works on Q itself, with an operand on 4 bytes in memory.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rorq $nn` | `$42 $42 $66` | 4 | 17 | NZC |
| Accumulator (acc) | `rorq q` | `$42 $42 $6A` | 3 | 4 | NZC |
| Absolute (abs) | `rorq $nnnn` | `$42 $42 $6E` | 5 | 18 | NZC |
| Zero page, X-indexed (zpx) | `rorq $nn,x` | `$42 $42 $76` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `rorq $nnnn,x` | `$42 $42 $7E` | 5 | 7 | NZC |

**Flags:** N: bit 31 of the result; Z: 1 if all 32 bits are 0; C: the bit 0 shifted out

**Access:** reads, changes and writes the same memory location (reads Q, C; writes Q, C)

**Example:** rotate by one bit

```asm
        ldq $fb
        rorq
        stq $fb
```

### SBCQ

Subtract from Q with borrow (45GS02)

Subtracts a 32-bit value from Q, plus 1 if the carry is clear.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sbcq $nn` | `$42 $42 $E5` | 4 | 11 | NVZC |
| Absolute (abs) | `sbcq $nnnn` | `$42 $42 $ED` | 5 | 12 | NVZC |
| Indirect (ind) | `sbcq ($nn)` | `$42 $42 $F2` | 4 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `sbcq $nn,x` | `$42 $42 $F5` | 4 | 4 | NVZC |
| Absolute, X-indexed (abx) | `sbcq $nnnn,x` | `$42 $42 $FD` | 5 | 5 | NVZC |

**Flags:** N: bit 31 of the result; V: overflow of the signed calculation; Z: 1 if all 32 bits are 0; C: 1 if no borrow was needed

**Access:** reads the operand (reads Q, operand, C, D; writes Q)

With the pointer form Z is not added (Z is part of Q); `($nn),z` equals `($nn)`. According to the sources the result of the Q instructions in decimal mode is not defined. Turn it off with `cld`.

**Example:** subtract two 32-bit numbers

```asm
        sec
        ldq $fb
        sbcq $f7
        stq $fb
```

### STQ

Store the 32-bit value Q (45GS02)

Stores Q as 4 bytes: A first, Z last.

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stq $nn` | `$42 $42 $85` | 4 | 9 | – |
| Absolute (abs) | `stq $nnnn` | `$42 $42 $8D` | 5 | 10 | – |
| Indirect (ind) | `stq ($nn)` | `$42 $42 $92` | 4 | 12 | – |
| Zero page, X-indexed (zpx) | `stq $nn,x` | `$42 $42 $95` | 4 | 3 | – |
| Absolute, X-indexed (abx) | `stq $nnnn,x` | `$42 $42 $9D` | 5 | 4 | – |

**Flags:** none

**Access:** writes to memory (reads Q; writes operand)

The prefix `$42 $42` is executed like `neg` twice. N and Z can therefore change although `stq` itself sets no flags.

**Example:** copy 4 bytes

```asm
        ldq $fb
        stq $c000
```
