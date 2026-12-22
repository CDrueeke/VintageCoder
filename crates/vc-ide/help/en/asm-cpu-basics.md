# Basics of the 6502 family

This page explains what you need to know about the processor before the instruction tables become useful. The instructions themselves are listed under [6502 family](help:asm-op-6502), [undocumented instructions](help:asm-op-illegal) and [45GS02](help:asm-op-45gs02).

## Registers

| Register | Width | Purpose |
|---|---|---|
| `A` (accumulator) | 8 bit | arithmetic and logic |
| `X`, `Y` | 8 bit | counters and index |
| `SP` (stack pointer) | 8 bit | points into page `$01xx` |
| `PC` (program counter) | 16 bit | address of the next instruction |
| `P` (status) | 8 bit | the flags |

## Flags

| Bit | Flag | Meaning |
|---|---|---|
| 7 | N (negative) | bit 7 of the result |
| 6 | V (overflow) | signed overflow of `adc` and `sbc`; `bit` copies bit 6 of the operand |
| 5 | – | not used in the register, always 1 on the stack |
| 4 | B (break) | only in the copy on the stack: 1 for `brk` and `php`, 0 for IRQ and NMI |
| 3 | D (decimal) | `adc` and `sbc` calculate in BCD |
| 2 | I (interrupt) | blocks the IRQ (not the NMI) |
| 1 | Z (zero) | the result is 0 |
| 0 | C (carry) | carry of additions and shifts; for subtraction and compare, 1 means "no borrow" |

Put `clc` before an addition and `sec` before a subtraction. After `cmp`: `beq` equal, `bcc` less, `bcs` greater or equal (unsigned).

## Memory and zero page

The processor addresses 64 KB. 16-bit numbers are stored low byte first. Three areas are special:

| Area | Meaning |
|---|---|
| `$0000`–`$00FF` | **zero page**: shorter and faster instructions, room for pointers |
| `$0100`–`$01FF` | stack |
| `$FFFA`–`$FFFF` | vectors: NMI (`$FFFA`), reset (`$FFFC`), IRQ and `brk` (`$FFFE`) |

## Stack, subroutines, interrupts

- The stack grows downwards: `pha` writes to `$0100 + SP` and then decreases `SP`; `pla` does the opposite.
- `jsr` stores the return address **minus 1** (high byte first, then low byte); `rts` fetches it and adds 1.
- An interrupt pushes program counter and status, sets I and jumps through the vector. `rti` restores both.
- `brk` behaves like an interrupt by instruction. The stored return address is **two** bytes behind the `brk`; the byte right behind it is skipped on return.
- On the NMOS processor D stays unchanged in an interrupt. A routine that calculates therefore executes `cld` itself.

## Addressing modes

| Short | Example | Where is the value? |
|---|---|---|
| imp | `inx` | no operand |
| acc | `asl a` | in the accumulator |
| imm | `lda #$10` | in the instruction itself |
| zp | `lda $fb` | zero page address |
| zpx, zpy | `lda $fb,x` | zero page address plus register; wraps within the zero page |
| abs | `lda $d020` | 16-bit address |
| abx, aby | `lda $0400,x` | 16-bit address plus register |
| ind | `jmp ($0314)` | the jump target is stored at the address |
| izx | `lda ($fb,x)` | pointer at `$fb + X` in the zero page |
| izy | `lda ($fb),y` | pointer at `$fb`, then plus Y |
| rel | `bne next` | distance of -128 to +127 bytes from the next instruction |

A pointer at `$FF` takes its high byte from `$00`, not from `$0100`.

## Cycles

Every instruction needs a fixed minimum number of clock cycles; the tables list them. In addition:

- **Page boundary:** if an instruction with `abx`, `aby` or `izy` reads across a page boundary, that costs one cycle more.
- **Writing:** `sta` with these modes always needs the extra cycle; it is already part of the base count.
- **Branches:** not taken 2 cycles, taken 3, taken into another page 4.
- **Read, modify, write:** `inc`, `dec`, `asl`, `lsr`, `rol` and `ror` on memory write the old value first and then the new one on NMOS processors. On hardware registers both writes therefore take effect.

VCASM counts the cycles of a block with `.cycles` (see [Directives](help:asm-directives)).

## Known quirks (NMOS)

- `jmp ($xxFF)` reads the high byte from `$xx00` of the same page instead of from the next one.
- In decimal mode the flags N, V and Z are not reliable after `adc`; after `sbc` the flags come from the binary calculation.
- The undocumented instructions are not part of the guaranteed instruction set, see [undocumented instructions](help:asm-op-illegal).

```asm
        .org $c000
pointer = $fb
        lda #<$0400
        sta pointer
        lda #>$0400
        sta pointer+1
        ldy #39
        lda #$20
clear:  sta (pointer),y    ; clear the first screen line of the C64
        dey
        bpl clear
        rts
```

## The variants

| Processor | Computer | Difference to the 6502 |
|---|---|---|
| 6510 | C64 | input/output port at `$00` and `$01` (switches the memory layout, among other things) |
| 7501 / 8501 | C16, C116, Plus/4 | input/output port with a different assignment |
| 8502 | C128 | input/output port, can run at 2 MHz |
| Sally (6502C) | Atari 8-bit | halted while ANTIC accesses the memory |
| 45GS02 | MEGA65 | heavily extended, see below |

Instructions, opcodes and cycles of the first four variants match the 6502.

## The 45GS02 of the MEGA65

- An additional index register `Z` and the register `B`, which selects the page for the short addresses (so the zero page can be moved).
- The four registers A, X, Y and Z together form the 32-bit register `Q`.
- With `[$nn],z` pointers become 32 bits wide and reach the whole memory.
- `($nn),z` replaces the indirect form without index; with Z = 0 it works like `($nn)`.
- Long branches (`lbne` …), word instructions and `map`/`eom` to bring memory into view.
- The cycle counts differ from the 6502.

More under [MEGA65](help:mega65) and in the [instructions of the 45GS02](help:asm-op-45gs02).
