# Instructions of the 45GS02 (MEGA65)

All instructions of the 45GS02. The cycle counts apply to the MEGA65 at 40 MHz and come from the tables of the Xemu project. Instructions that share a name with the 6502 family partly have other cycle counts and additional addressing modes here.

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

### AND

AND with accumulator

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

### ASL

Arithmetic shift left

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `asl $nn` | `$06` | 2 | 6 | NZC |
| Accumulator (acc) | `asl a` | `$0A` | 1 | 1 | NZC |
| Absolute (abs) | `asl $nnnn` | `$0E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

### ASR

Arithmetic shift right, sign is kept (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `asr` | `$43` | 1 | 1 | NZC |
| Zero page (zp) | `asr $nn` | `$44` | 2 | 6 | NZC |
| Zero page, X-indexed (zpx) | `asr $nn,x` | `$54` | 2 | 6 | NZC |

### ASW

Shift a 16-bit value in memory left (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `asw $nnnn` | `$CB` | 3 | 9 | NZC |

### BBR0

Branch if bit 0 of the zero-page byte is clear (45GS02; BBR1 to BBR7 likewise)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr0 $nn,target` | `$0F` | 3 | 5 | – |

### BBR1

Branch if bit 1 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr1 $nn,target` | `$1F` | 3 | 5 | – |

### BBR2

Branch if bit 2 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr2 $nn,target` | `$2F` | 3 | 5 | – |

### BBR3

Branch if bit 3 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr3 $nn,target` | `$3F` | 3 | 5 | – |

### BBR4

Branch if bit 4 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr4 $nn,target` | `$4F` | 3 | 5 | – |

### BBR5

Branch if bit 5 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr5 $nn,target` | `$5F` | 3 | 5 | – |

### BBR6

Branch if bit 6 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr6 $nn,target` | `$6F` | 3 | 5 | – |

### BBR7

Branch if bit 7 of the zero-page byte is clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbr7 $nn,target` | `$7F` | 3 | 5 | – |

### BBS0

Branch if bit 0 of the zero-page byte is set (45GS02; BBS1 to BBS7 likewise)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs0 $nn,target` | `$8F` | 3 | 5 | – |

### BBS1

Branch if bit 1 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs1 $nn,target` | `$9F` | 3 | 5 | – |

### BBS2

Branch if bit 2 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs2 $nn,target` | `$AF` | 3 | 5 | – |

### BBS3

Branch if bit 3 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs3 $nn,target` | `$BF` | 3 | 5 | – |

### BBS4

Branch if bit 4 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs4 $nn,target` | `$CF` | 3 | 5 | – |

### BBS5

Branch if bit 5 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs5 $nn,target` | `$DF` | 3 | 5 | – |

### BBS6

Branch if bit 6 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs6 $nn,target` | `$EF` | 3 | 5 | – |

### BBS7

Branch if bit 7 of the zero-page byte is set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page + relative branch (zpr) | `bbs7 $nn,target` | `$FF` | 3 | 5 | – |

### BCC

Branch if carry clear

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcc target` | `$90` | 2 | 2+1/+2 | – |

### BCS

Branch if carry set

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bcs target` | `$B0` | 2 | 2+1/+2 | – |

### BEQ

Branch if equal (Z=1)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `beq target` | `$F0` | 2 | 2+1/+2 | – |

### BIT

Test bits

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `bit $nn` | `$24` | 2 | 4 | NVZ |
| Absolute (abs) | `bit $nnnn` | `$2C` | 3 | 5 | NVZ |
| Zero page, X-indexed (zpx) | `bit $nn,x` | `$34` | 2 | 4 | NVZ |
| Absolute, X-indexed (abx) | `bit $nnnn,x` | `$3C` | 3 | 5 | NVZ |
| Immediate (imm) | `bit #$nn` | `$89` | 2 | 2 | NVZ |

### BMI

Branch if negative

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bmi target` | `$30` | 2 | 2+1/+2 | – |

### BNE

Branch if not equal (Z=0)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bne target` | `$D0` | 2 | 2+1/+2 | – |

### BPL

Branch if positive

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bpl target` | `$10` | 2 | 2+1/+2 | – |

### BRA

Always branch (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bra target` | `$80` | 2 | 4+1/+2 | – |

### BRK

Software interrupt

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `brk` | `$00` | 1 | 9 | BI |

### BSR

Call subroutine with a relative 16-bit jump (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `bsr target (16 bit)` | `$63` | 3 | 5 | – |

### BVC

Branch if no overflow

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvc target` | `$50` | 2 | 2+1/+2 | – |

### BVS

Branch if overflow

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative (rel) | `bvs target` | `$70` | 2 | 2+1/+2 | – |

### CLC

Clear carry

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clc` | `$18` | 1 | 1 | C |

### CLD

Decimal mode off

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cld` | `$D8` | 1 | 1 | D |

### CLE

Clear extended stack flag: 16-bit stack pointer (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cle` | `$02` | 1 | 3 | E |

### CLI

Enable interrupts

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cli` | `$58` | 1 | 3 | I |

### CLV

Clear overflow

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clv` | `$B8` | 1 | 1 | V |

### CMP

Compare accumulator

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

### CPX

Compare X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zero page (zp) | `cpx $nn` | `$E4` | 2 | 4 | NZC |
| Absolute (abs) | `cpx $nnnn` | `$EC` | 3 | 5 | NZC |

### CPY

Compare Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zero page (zp) | `cpy $nn` | `$C4` | 2 | 4 | NZC |
| Absolute (abs) | `cpy $nnnn` | `$CC` | 3 | 5 | NZC |

### CPZ

Compare Z register (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpz #$nn` | `$C2` | 2 | 2 | NZC |
| Zero page (zp) | `cpz $nn` | `$D4` | 2 | 4 | NZC |
| Absolute (abs) | `cpz $nnnn` | `$DC` | 3 | 5 | NZC |

### DEC

Decrement memory

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dec` | `$3A` | 1 | 1 | NZ |
| Zero page (zp) | `dec $nn` | `$C6` | 2 | 6 | NZ |
| Absolute (abs) | `dec $nnnn` | `$CE` | 3 | 7 | NZ |
| Zero page, X-indexed (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

### DEW

Decrement a 16-bit value in the zero page (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `dew $nn` | `$C3` | 2 | 8 | NZ |

### DEX

Decrement X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dex` | `$CA` | 1 | 1 | NZ |

### DEY

Decrement Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dey` | `$88` | 1 | 1 | NZ |

### DEZ

Decrement Z (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dez` | `$3B` | 1 | 1 | NZ |

### EOM

No operation ($EA); also prefix for 32-bit pointers (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `eom` | `$EA` | 1 | 1 | – |

### EOR

Exclusive OR with accumulator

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

### INC

Increment memory

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inc` | `$1A` | 1 | 1 | NZ |
| Zero page (zp) | `inc $nn` | `$E6` | 2 | 6 | NZ |
| Absolute (abs) | `inc $nnnn` | `$EE` | 3 | 7 | NZ |
| Zero page, X-indexed (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

### INW

Increment a 16-bit value in the zero page (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `inw $nn` | `$E3` | 2 | 8 | NZ |

### INX

Increment X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inx` | `$E8` | 1 | 1 | NZ |

### INY

Increment Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `iny` | `$C8` | 1 | 1 | NZ |

### INZ

Increment Z (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inz` | `$1B` | 1 | 1 | NZ |

### JMP

Jump

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jmp $nnnn` | `$4C` | 3 | 5 | – |
| Indirect (ind) | `jmp ($nnnn)` | `$6C` | 3 | 7 | – |
| Absolute indirect, X-indexed (iax) | `jmp ($nnnn,x)` | `$7C` | 3 | 7 | – |

### JSR

Call subroutine

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jsr $nnnn` | `$20` | 3 | 5 | – |
| Indirect (ind) | `jsr ($nnnn)` | `$22` | 3 | 8 | – |
| Absolute indirect, X-indexed (iax) | `jsr ($nnnn,x)` | `$23` | 3 | 8 | – |

### LBCC

Long branch (16-bit) if carry clear (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbcc target (16 bit)` | `$93` | 3 | 4 | – |

### LBCS

Long branch (16-bit) if carry set (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbcs target (16 bit)` | `$B3` | 3 | 4 | – |

### LBEQ

Long branch (16-bit) if equal (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbeq target (16 bit)` | `$F3` | 3 | 4 | – |

### LBMI

Long branch (16-bit) if negative (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbmi target (16 bit)` | `$33` | 3 | 4 | – |

### LBNE

Long branch (16-bit) if not equal (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbne target (16 bit)` | `$D3` | 3 | 4 | – |

### LBPL

Long branch (16-bit) if positive (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbpl target (16 bit)` | `$13` | 3 | 4 | – |

### LBRA

Long branch (16-bit), always (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbra target (16 bit)` | `$83` | 3 | 5 | – |

### LBVC

Long branch (16-bit) if no overflow (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbvc target (16 bit)` | `$53` | 3 | 4 | – |

### LBVS

Long branch (16-bit) if overflow (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Relative, 16-bit (rl) | `lbvs target (16 bit)` | `$73` | 3 | 4 | – |

### LDA

Load accumulator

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

### LDX

Load X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zero page (zp) | `ldx $nn` | `$A6` | 2 | 4 | NZ |
| Absolute (abs) | `ldx $nnnn` | `$AE` | 3 | 5 | NZ |
| Zero page, Y-indexed (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ldx $nnnn,y` | `$BE` | 3 | 5 | NZ |

### LDY

Load Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zero page (zp) | `ldy $nn` | `$A4` | 2 | 4 | NZ |
| Absolute (abs) | `ldy $nnnn` | `$AC` | 3 | 5 | NZ |
| Zero page, X-indexed (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldy $nnnn,x` | `$BC` | 3 | 5 | NZ |

### LDZ

Load Z register (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldz #$nn` | `$A3` | 2 | 2 | NZ |
| Absolute (abs) | `ldz $nnnn` | `$AB` | 3 | 5 | NZ |
| Absolute, X-indexed (abx) | `ldz $nnnn,x` | `$BB` | 3 | 5 | NZ |

### LSR

Logical shift right

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsr $nn` | `$46` | 2 | 6 | NZC |
| Accumulator (acc) | `lsr a` | `$4A` | 1 | 1 | NZC |
| Absolute (abs) | `lsr $nnnn` | `$4E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

### MAP

Set memory map from A, X, Y, Z (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `map` | `$5C` | 1 | 3 | – |

### NEG

Negate accumulator, two's complement (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `neg` | `$42` | 1 | 1 | NZ |

### ORA

OR with accumulator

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

### PHA

Push accumulator onto the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pha` | `$48` | 1 | 3 | – |

### PHP

Push status register onto the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `php` | `$08` | 1 | 3 | – |

### PHW

Push a 16-bit value (constant or memory) onto the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate, 16-bit (imw) | `phw #$nnnn` | `$F4` | 3 | 6 | – |
| Absolute (abs) | `phw $nnnn` | `$FC` | 3 | 9 | – |

### PHX

Push X onto the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phx` | `$DA` | 1 | 3 | – |

### PHY

Push Y onto the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phy` | `$5A` | 1 | 3 | – |

### PHZ

Push Z onto the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `phz` | `$DB` | 1 | 3 | – |

### PLA

Pull accumulator from the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pla` | `$68` | 1 | 4 | NZ |

### PLP

Pull status register from the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plp` | `$28` | 1 | 4 | NVBDIZC |

### PLX

Pull X from the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plx` | `$FA` | 1 | 4 | NZ |

### PLY

Pull Y from the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `ply` | `$7A` | 1 | 4 | NZ |

### PLZ

Pull Z from the stack (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plz` | `$FB` | 1 | 4 | NZ |

### RMB0

Clear bit 0 in the zero-page byte (45GS02; RMB1 to RMB7 likewise)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb0 $nn` | `$07` | 2 | 6 | – |

### RMB1

Clear bit 1 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb1 $nn` | `$17` | 2 | 6 | – |

### RMB2

Clear bit 2 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb2 $nn` | `$27` | 2 | 6 | – |

### RMB3

Clear bit 3 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb3 $nn` | `$37` | 2 | 6 | – |

### RMB4

Clear bit 4 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb4 $nn` | `$47` | 2 | 6 | – |

### RMB5

Clear bit 5 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb5 $nn` | `$57` | 2 | 6 | – |

### RMB6

Clear bit 6 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb6 $nn` | `$67` | 2 | 6 | – |

### RMB7

Clear bit 7 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rmb7 $nn` | `$77` | 2 | 6 | – |

### ROL

Rotate left

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rol $nn` | `$26` | 2 | 6 | NZC |
| Accumulator (acc) | `rol a` | `$2A` | 1 | 1 | NZC |
| Absolute (abs) | `rol $nnnn` | `$2E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

### ROR

Rotate right

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ror $nn` | `$66` | 2 | 6 | NZC |
| Accumulator (acc) | `ror a` | `$6A` | 1 | 1 | NZC |
| Absolute (abs) | `ror $nnnn` | `$6E` | 3 | 7 | NZC |
| Zero page, X-indexed (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

### ROW

Rotate a 16-bit value in memory left (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `row $nnnn` | `$EB` | 3 | 9 | NZC |

### RTI

Return from interrupt

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rti` | `$40` | 1 | 6 | NVBDIZC |

### RTS

Return from subroutine

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rts` | `$60` | 1 | 5 | – |
| Immediate (imm) | `rts #$nn` | `$62` | 2 | 5 | – |

### SBC

Subtract with borrow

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

### SEC

Set carry

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sec` | `$38` | 1 | 1 | C |

### SED

Decimal mode on

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sed` | `$F8` | 1 | 1 | D |

### SEE

Set extended stack flag: 8-bit stack pointer (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `see` | `$03` | 1 | 1 | E |

### SEI

Disable interrupts

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sei` | `$78` | 1 | 1 | I |

### SMB0

Set bit 0 in the zero-page byte (45GS02; SMB1 to SMB7 likewise)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb0 $nn` | `$87` | 2 | 6 | – |

### SMB1

Set bit 1 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb1 $nn` | `$97` | 2 | 6 | – |

### SMB2

Set bit 2 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb2 $nn` | `$A7` | 2 | 6 | – |

### SMB3

Set bit 3 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb3 $nn` | `$B7` | 2 | 6 | – |

### SMB4

Set bit 4 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb4 $nn` | `$C7` | 2 | 6 | – |

### SMB5

Set bit 5 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb5 $nn` | `$D7` | 2 | 6 | – |

### SMB6

Set bit 6 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb6 $nn` | `$E7` | 2 | 6 | – |

### SMB7

Set bit 7 in the zero-page byte (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `smb7 $nn` | `$F7` | 2 | 6 | – |

### STA

Store accumulator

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

### STX

Store X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolute (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `stx $nn,y` | `$96` | 2 | 3 | – |
| Absolute, Y-indexed (aby) | `stx $nnnn,y` | `$9B` | 3 | 4 | – |

### STY

Store Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolute, X-indexed (abx) | `sty $nnnn,x` | `$8B` | 3 | 4 | – |
| Absolute (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zero page, X-indexed (zpx) | `sty $nn,x` | `$94` | 2 | 3 | – |

### STZ

Store Z register (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stz $nn` | `$64` | 2 | 3 | – |
| Zero page, X-indexed (zpx) | `stz $nn,x` | `$74` | 2 | 3 | – |
| Absolute (abs) | `stz $nnnn` | `$9C` | 3 | 4 | – |
| Absolute, X-indexed (abx) | `stz $nnnn,x` | `$9E` | 3 | 4 | – |

### TAB

A to B, the base page register (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tab` | `$5B` | 1 | 1 | – |

### TAX

A to X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tax` | `$AA` | 1 | 1 | NZ |

### TAY

A to Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tay` | `$A8` | 1 | 1 | NZ |

### TAZ

A to Z (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `taz` | `$4B` | 1 | 1 | NZ |

### TBA

B (base page register) to A (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tba` | `$7B` | 1 | 1 | NZ |

### TRB

Clear and test accumulator bits in memory (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `trb $nn` | `$14` | 2 | 6 | Z |
| Absolute (abs) | `trb $nnnn` | `$1C` | 3 | 7 | Z |

### TSB

Set and test accumulator bits in memory (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `tsb $nn` | `$04` | 2 | 6 | Z |
| Absolute (abs) | `tsb $nnnn` | `$0C` | 3 | 7 | Z |

### TSX

Stack pointer to X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsx` | `$BA` | 1 | 1 | NZ |

### TSY

High byte of the stack pointer to Y (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsy` | `$0B` | 1 | 1 | NZ |

### TXA

X to A

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txa` | `$8A` | 1 | 1 | NZ |

### TXS

X to stack pointer

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txs` | `$9A` | 1 | 1 | – |

### TYA

Y to A

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tya` | `$98` | 1 | 1 | NZ |

### TYS

Y to the high byte of the stack pointer (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tys` | `$2B` | 1 | 1 | – |

### TZA

Z to A (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tza` | `$6B` | 1 | 1 | NZ |

## Q instructions (32 bit)

Q instructions work on the 32-bit register Q made of A, X, Y and Z. The machine code is that of the base instruction with the prefix `$42 $42` in front. With `[$nn],z` the prefix `$EA` is added as well. The cycles column gives the value of the base instruction.

### ADCQ

Add to Q with carry (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `adcq $nn` | `$42 $42 $65` | 4 | 4 | NVZC |
| Absolute (abs) | `adcq $nnnn` | `$42 $42 $6D` | 5 | 5 | NVZC |
| Indirect, Z post-indexed (izz) | `adcq ($nn),z` | `$42 $42 $72` | 4 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `adcq $nn,x` | `$42 $42 $75` | 4 | 4 | NVZC |
| Absolute, X-indexed (abx) | `adcq $nnnn,x` | `$42 $42 $7D` | 5 | 5 | NVZC |

### ANDQ

Q AND memory (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `andq $nn` | `$42 $42 $25` | 4 | 4 | NZ |
| Absolute (abs) | `andq $nnnn` | `$42 $42 $2D` | 5 | 5 | NZ |
| Indirect, Z post-indexed (izz) | `andq ($nn),z` | `$42 $42 $32` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `andq $nn,x` | `$42 $42 $35` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `andq $nnnn,x` | `$42 $42 $3D` | 5 | 5 | NZ |

### ASLQ

Shift Q left (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `aslq $nn` | `$42 $42 $06` | 4 | 6 | NZC |
| Accumulator (acc) | `aslq q` | `$42 $42 $0A` | 3 | 1 | NZC |
| Absolute (abs) | `aslq $nnnn` | `$42 $42 $0E` | 5 | 7 | NZC |
| Zero page, X-indexed (zpx) | `aslq $nn,x` | `$42 $42 $16` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `aslq $nnnn,x` | `$42 $42 $1E` | 5 | 7 | NZC |

### ASRQ

Shift Q right, arithmetic (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `asrq` | `$42 $42 $43` | 3 | 1 | NZC |
| Zero page (zp) | `asrq $nn` | `$42 $42 $44` | 4 | 6 | NZC |
| Zero page, X-indexed (zpx) | `asrq $nn,x` | `$42 $42 $54` | 4 | 6 | NZC |

### BITQ

Test bits of Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `bitq $nn` | `$42 $42 $24` | 4 | 4 | NVZ |
| Absolute (abs) | `bitq $nnnn` | `$42 $42 $2C` | 5 | 5 | NVZ |
| Zero page, X-indexed (zpx) | `bitq $nn,x` | `$42 $42 $34` | 4 | 4 | NVZ |
| Absolute, X-indexed (abx) | `bitq $nnnn,x` | `$42 $42 $3C` | 5 | 5 | NVZ |

### CPQ

Compare Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `cpq $nn` | `$42 $42 $C5` | 4 | 4 | NZC |
| Absolute (abs) | `cpq $nnnn` | `$42 $42 $CD` | 5 | 5 | NZC |
| Indirect, Z post-indexed (izz) | `cpq ($nn),z` | `$42 $42 $D2` | 4 | 7 | NZC |
| Zero page, X-indexed (zpx) | `cpq $nn,x` | `$42 $42 $D5` | 4 | 4 | NZC |
| Absolute, X-indexed (abx) | `cpq $nnnn,x` | `$42 $42 $DD` | 5 | 5 | NZC |

### DEQ

Decrement Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `deq` | `$42 $42 $3A` | 3 | 1 | NZ |
| Zero page (zp) | `deq $nn` | `$42 $42 $C6` | 4 | 6 | NZ |
| Absolute (abs) | `deq $nnnn` | `$42 $42 $CE` | 5 | 7 | NZ |
| Zero page, X-indexed (zpx) | `deq $nn,x` | `$42 $42 $D6` | 4 | 6 | NZ |
| Absolute, X-indexed (abx) | `deq $nnnn,x` | `$42 $42 $DE` | 5 | 7 | NZ |

### EORQ

Q exclusive OR memory (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `eorq $nn` | `$42 $42 $45` | 4 | 4 | NZ |
| Absolute (abs) | `eorq $nnnn` | `$42 $42 $4D` | 5 | 5 | NZ |
| Indirect, Z post-indexed (izz) | `eorq ($nn),z` | `$42 $42 $52` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `eorq $nn,x` | `$42 $42 $55` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `eorq $nnnn,x` | `$42 $42 $5D` | 5 | 5 | NZ |

### INQ

Increment Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inq` | `$42 $42 $1A` | 3 | 1 | NZ |
| Zero page (zp) | `inq $nn` | `$42 $42 $E6` | 4 | 6 | NZ |
| Absolute (abs) | `inq $nnnn` | `$42 $42 $EE` | 5 | 7 | NZ |
| Zero page, X-indexed (zpx) | `inq $nn,x` | `$42 $42 $F6` | 4 | 6 | NZ |
| Absolute, X-indexed (abx) | `inq $nnnn,x` | `$42 $42 $FE` | 5 | 7 | NZ |

### LDQ

Load the 32-bit value Q (Z:Y:X:A) (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ldq $nn` | `$42 $42 $A5` | 4 | 4 | NZ |
| Absolute (abs) | `ldq $nnnn` | `$42 $42 $AD` | 5 | 5 | NZ |
| Indirect, Z post-indexed (izz) | `ldq ($nn),z` | `$42 $42 $B2` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `ldq $nn,x` | `$42 $42 $B5` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldq $nnnn,x` | `$42 $42 $BD` | 5 | 5 | NZ |

### LSRQ

Shift Q right, logical (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsrq $nn` | `$42 $42 $46` | 4 | 6 | NZC |
| Accumulator (acc) | `lsrq q` | `$42 $42 $4A` | 3 | 1 | NZC |
| Absolute (abs) | `lsrq $nnnn` | `$42 $42 $4E` | 5 | 7 | NZC |
| Zero page, X-indexed (zpx) | `lsrq $nn,x` | `$42 $42 $56` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsrq $nnnn,x` | `$42 $42 $5E` | 5 | 7 | NZC |

### NEGQ

Negate Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `negq` | `$42 $42 $42` | 3 | 1 | NZ |

### ORQ

Q OR memory (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `orq $nn` | `$42 $42 $05` | 4 | 4 | NZ |
| Absolute (abs) | `orq $nnnn` | `$42 $42 $0D` | 5 | 5 | NZ |
| Indirect, Z post-indexed (izz) | `orq ($nn),z` | `$42 $42 $12` | 4 | 7 | NZ |
| Zero page, X-indexed (zpx) | `orq $nn,x` | `$42 $42 $15` | 4 | 4 | NZ |
| Absolute, X-indexed (abx) | `orq $nnnn,x` | `$42 $42 $1D` | 5 | 5 | NZ |

### ROLQ

Rotate Q left (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rolq $nn` | `$42 $42 $26` | 4 | 6 | NZC |
| Accumulator (acc) | `rolq q` | `$42 $42 $2A` | 3 | 1 | NZC |
| Absolute (abs) | `rolq $nnnn` | `$42 $42 $2E` | 5 | 7 | NZC |
| Zero page, X-indexed (zpx) | `rolq $nn,x` | `$42 $42 $36` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `rolq $nnnn,x` | `$42 $42 $3E` | 5 | 7 | NZC |

### RORQ

Rotate Q right (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rorq $nn` | `$42 $42 $66` | 4 | 6 | NZC |
| Accumulator (acc) | `rorq q` | `$42 $42 $6A` | 3 | 1 | NZC |
| Absolute (abs) | `rorq $nnnn` | `$42 $42 $6E` | 5 | 7 | NZC |
| Zero page, X-indexed (zpx) | `rorq $nn,x` | `$42 $42 $76` | 4 | 6 | NZC |
| Absolute, X-indexed (abx) | `rorq $nnnn,x` | `$42 $42 $7E` | 5 | 7 | NZC |

### SBCQ

Subtract from Q with borrow (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sbcq $nn` | `$42 $42 $E5` | 4 | 4 | NVZC |
| Absolute (abs) | `sbcq $nnnn` | `$42 $42 $ED` | 5 | 5 | NVZC |
| Indirect, Z post-indexed (izz) | `sbcq ($nn),z` | `$42 $42 $F2` | 4 | 7 | NVZC |
| Zero page, X-indexed (zpx) | `sbcq $nn,x` | `$42 $42 $F5` | 4 | 4 | NVZC |
| Absolute, X-indexed (abx) | `sbcq $nnnn,x` | `$42 $42 $FD` | 5 | 5 | NVZC |

### STQ

Store the 32-bit value Q (45GS02)

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stq $nn` | `$42 $42 $85` | 4 | 3 | – |
| Absolute (abs) | `stq $nnnn` | `$42 $42 $8D` | 5 | 4 | – |
| Indirect, Z post-indexed (izz) | `stq ($nn),z` | `$42 $42 $92` | 4 | 6 | – |
| Zero page, X-indexed (zpx) | `stq $nn,x` | `$42 $42 $95` | 4 | 3 | – |
| Absolute, X-indexed (abx) | `stq $nnnn,x` | `$42 $42 $9D` | 5 | 4 | – |
