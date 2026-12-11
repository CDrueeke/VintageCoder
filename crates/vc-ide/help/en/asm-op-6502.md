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

### AND

AND with accumulator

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

### ASL

Arithmetic shift left

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `asl $nn` | `$06` | 2 | 5 | NZC |
| Accumulator (acc) | `asl a` | `$0A` | 1 | 2 | NZC |
| Absolute (abs) | `asl $nnnn` | `$0E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `asl $nn,x` | `$16` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `asl $nnnn,x` | `$1E` | 3 | 7 | NZC |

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
| Zero page (zp) | `bit $nn` | `$24` | 2 | 3 | NVZ |
| Absolute (abs) | `bit $nnnn` | `$2C` | 3 | 4 | NVZ |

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

### BRK

Software interrupt

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `brk` | `$00` | 1 | 7 | BI |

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
| Implied (imp) | `clc` | `$18` | 1 | 2 | C |

### CLD

Decimal mode off

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cld` | `$D8` | 1 | 2 | D |

### CLI

Enable interrupts

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `cli` | `$58` | 1 | 2 | I |

### CLV

Clear overflow

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `clv` | `$B8` | 1 | 2 | V |

### CMP

Compare accumulator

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

### CPX

Compare X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpx #$nn` | `$E0` | 2 | 2 | NZC |
| Zero page (zp) | `cpx $nn` | `$E4` | 2 | 3 | NZC |
| Absolute (abs) | `cpx $nnnn` | `$EC` | 3 | 4 | NZC |

### CPY

Compare Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `cpy #$nn` | `$C0` | 2 | 2 | NZC |
| Zero page (zp) | `cpy $nn` | `$C4` | 2 | 3 | NZC |
| Absolute (abs) | `cpy $nnnn` | `$CC` | 3 | 4 | NZC |

### DEC

Decrement memory

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `dec $nn` | `$C6` | 2 | 5 | NZ |
| Absolute (abs) | `dec $nnnn` | `$CE` | 3 | 6 | NZ |
| Zero page, X-indexed (zpx) | `dec $nn,x` | `$D6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `dec $nnnn,x` | `$DE` | 3 | 7 | NZ |

### DEX

Decrement X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dex` | `$CA` | 1 | 2 | NZ |

### DEY

Decrement Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `dey` | `$88` | 1 | 2 | NZ |

### EOR

Exclusive OR with accumulator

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

### INC

Increment memory

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `inc $nn` | `$E6` | 2 | 5 | NZ |
| Absolute (abs) | `inc $nnnn` | `$EE` | 3 | 6 | NZ |
| Zero page, X-indexed (zpx) | `inc $nn,x` | `$F6` | 2 | 6 | NZ |
| Absolute, X-indexed (abx) | `inc $nnnn,x` | `$FE` | 3 | 7 | NZ |

### INX

Increment X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `inx` | `$E8` | 1 | 2 | NZ |

### INY

Increment Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `iny` | `$C8` | 1 | 2 | NZ |

### JMP

Jump

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jmp $nnnn` | `$4C` | 3 | 3 | – |
| Indirect (ind) | `jmp ($nnnn)` | `$6C` | 3 | 5 | – |

### JSR

Call subroutine

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Absolute (abs) | `jsr $nnnn` | `$20` | 3 | 6 | – |

### LDA

Load accumulator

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

### LDX

Load X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldx #$nn` | `$A2` | 2 | 2 | NZ |
| Zero page (zp) | `ldx $nn` | `$A6` | 2 | 3 | NZ |
| Absolute (abs) | `ldx $nnnn` | `$AE` | 3 | 4 | NZ |
| Zero page, Y-indexed (zpy) | `ldx $nn,y` | `$B6` | 2 | 4 | NZ |
| Absolute, Y-indexed (aby) | `ldx $nnnn,y` | `$BE` | 3 | 4+1 | NZ |

### LDY

Load Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Immediate (imm) | `ldy #$nn` | `$A0` | 2 | 2 | NZ |
| Zero page (zp) | `ldy $nn` | `$A4` | 2 | 3 | NZ |
| Absolute (abs) | `ldy $nnnn` | `$AC` | 3 | 4 | NZ |
| Zero page, X-indexed (zpx) | `ldy $nn,x` | `$B4` | 2 | 4 | NZ |
| Absolute, X-indexed (abx) | `ldy $nnnn,x` | `$BC` | 3 | 4+1 | NZ |

### LSR

Logical shift right

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `lsr $nn` | `$46` | 2 | 5 | NZC |
| Accumulator (acc) | `lsr a` | `$4A` | 1 | 2 | NZC |
| Absolute (abs) | `lsr $nnnn` | `$4E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `lsr $nn,x` | `$56` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `lsr $nnnn,x` | `$5E` | 3 | 7 | NZC |

### NOP

No operation

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `nop` | `$EA` | 1 | 2 | – |

### ORA

OR with accumulator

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

### PLA

Pull accumulator from the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `pla` | `$68` | 1 | 4 | NZ |

### PLP

Pull status register from the stack

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `plp` | `$28` | 1 | 4 | NVDIZC |

### ROL

Rotate left

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `rol $nn` | `$26` | 2 | 5 | NZC |
| Accumulator (acc) | `rol a` | `$2A` | 1 | 2 | NZC |
| Absolute (abs) | `rol $nnnn` | `$2E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `rol $nn,x` | `$36` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `rol $nnnn,x` | `$3E` | 3 | 7 | NZC |

### ROR

Rotate right

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `ror $nn` | `$66` | 2 | 5 | NZC |
| Accumulator (acc) | `ror a` | `$6A` | 1 | 2 | NZC |
| Absolute (abs) | `ror $nnnn` | `$6E` | 3 | 6 | NZC |
| Zero page, X-indexed (zpx) | `ror $nn,x` | `$76` | 2 | 6 | NZC |
| Absolute, X-indexed (abx) | `ror $nnnn,x` | `$7E` | 3 | 7 | NZC |

### RTI

Return from interrupt

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rti` | `$40` | 1 | 6 | NVDIZC |

### RTS

Return from subroutine

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `rts` | `$60` | 1 | 6 | – |

### SBC

Subtract with borrow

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

### SEC

Set carry

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sec` | `$38` | 1 | 2 | C |

### SED

Decimal mode on

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sed` | `$F8` | 1 | 2 | D |

### SEI

Disable interrupts

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `sei` | `$78` | 1 | 2 | I |

### STA

Store accumulator

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Indirect, X pre-indexed (izx) | `sta ($nn,x)` | `$81` | 2 | 6 | – |
| Zero page (zp) | `sta $nn` | `$85` | 2 | 3 | – |
| Absolute (abs) | `sta $nnnn` | `$8D` | 3 | 4 | – |
| Indirect, Y post-indexed (izy) | `sta ($nn),y` | `$91` | 2 | 6 | – |
| Zero page, X-indexed (zpx) | `sta $nn,x` | `$95` | 2 | 4 | – |
| Absolute, Y-indexed (aby) | `sta $nnnn,y` | `$99` | 3 | 5 | – |
| Absolute, X-indexed (abx) | `sta $nnnn,x` | `$9D` | 3 | 5 | – |

### STX

Store X register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `stx $nn` | `$86` | 2 | 3 | – |
| Absolute (abs) | `stx $nnnn` | `$8E` | 3 | 4 | – |
| Zero page, Y-indexed (zpy) | `stx $nn,y` | `$96` | 2 | 4 | – |

### STY

Store Y register

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Zero page (zp) | `sty $nn` | `$84` | 2 | 3 | – |
| Absolute (abs) | `sty $nnnn` | `$8C` | 3 | 4 | – |
| Zero page, X-indexed (zpx) | `sty $nn,x` | `$94` | 2 | 4 | – |

### TAX

A to X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tax` | `$AA` | 1 | 2 | NZ |

### TAY

A to Y

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tay` | `$A8` | 1 | 2 | NZ |

### TSX

Stack pointer to X

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tsx` | `$BA` | 1 | 2 | NZ |

### TXA

X to A

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txa` | `$8A` | 1 | 2 | NZ |

### TXS

X to stack pointer

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `txs` | `$9A` | 1 | 2 | – |

### TYA

Y to A

| Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
|---|---|---|---|---|---|
| Implied (imp) | `tya` | `$98` | 1 | 2 | NZ |
