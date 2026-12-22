# SPDX-License-Identifier: GPL-3.0-or-later
# Help: generated pages (emulators, manual header, instructions, registers, lookup)
help-emu-arch-64bit = 64-bit
help-emu-portable-download = portable download: { $pakete }
help-emu-col-emulator = Emulator
help-emu-col-systems = Systems
help-emu-col-role = Role
help-emu-col-portable = Portable installation
help-emu-homepage = Homepage
help-emu-download-page = Download page
help-emu-license = License
help-emu-role-in-vc = Role in VintageCoder
help-chapter-meta = Level: { $stufe } · Time: { $zeit }
help-chapter-see-also = See also in the manual:
help-chapter-reference = For reference:
help-mn-quad = 45GS02 Q instruction: prefix `NEG NEG` (`$42 $42`) before the opcode of `{ $base }`; it works on the 32-bit register Q (A, X, Y, Z). With `[$nn],z` the prefix `$EA` is added as well (32-bit pointer).
help-mn-izz = With `[$nn],z` (prefix `$EA`) the pointer becomes 32 bits wide.
help-mn-table-head = | Addressing | Syntax | Opcode | Bytes | Cycles | Flags |
help-mn-illegal = Some forms are **undocumented**: VintageCoder then warns (W104). `illegals = allow` in the `.cpu` header silences the warning, `illegals = deny` forbids them.
help-mn-cycles-flags = Cycle counts: `+1` on a page crossing, `+1/+2` when a branch is taken. Flags: N=Negative, V=Overflow, Z=Zero, C=Carry.
help-see-basic = See [BASIC](help:basic).
help-see-topic = See [{ $title }](help:{ $rel }).
help-reg-title = Register { $name }
help-reg-line = **{ $chip }.{ $name }** - address `{ $addr }`, access { $access }
help-reg-use = Use it in source code as `chip.register` (for example `lda vic2.border`).
help-none = I have no entry for "{ $word }". The search finds topics, instructions, directives and registers.
help-sym-address = Address `{ $addr }`
help-sym-same-address = Same address: { $names }
help-sym-include = Include: `#include <{ $file }>`
help-mn-target = target
help-mn-target16 = target (16 bit)
help-opref-generated = This page is generated from the instruction tables of the assembler. It therefore shows exactly what VCASM assembles.
help-opref-legend = Column "Cycles": `+1` on crossing a page, `+1/+2` on a taken branch (+2 if the target is in another page), `–` without a fixed value. Column "Flags" lists the affected flags: N negative, V overflow, B break, D decimal mode, I interrupt disable, Z zero, C carry, E stack extension (45GS02 only).
help-opref-overview = Overview
help-opref-col-command = Instruction
help-opref-col-meaning = Meaning
help-opref-forms = The forms in detail
help-opref-see = More pages: [6502 family](help:asm-op-6502), [undocumented instructions](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [opcode matrices](help:asm-op-matrix) and [Assembler](help:assembler).
help-opref-6502-title = Instructions of the 6502 family
help-opref-6502-intro = The { $n } documented instructions of the 6502 family. They apply to 6502, 6510 (C64), 8502 (C128), 7501/8501 (Plus/4, C16) and Sally (Atari) with the same opcodes, lengths and cycles.
help-opref-illegal-title = Undocumented instructions (6502 family)
help-opref-illegal-intro = The manufacturer did not describe these instructions, but the NMOS processors execute them anyway. With `illegals = allow` in the `.cpu` header VCASM assembles them without a message, with `illegals = warn`, and also without a `.cpu` header, with the warning **W104**, with `illegals = deny` not at all. The variants `6510`, `7501`, `8502` and `sally` have them; `nmos6502` and the 45GS02 reject them.
help-opref-stable = Behaves the same on the usual chips.
help-opref-unstable = **Unstable:** result or effect depend on the chip and the circumstances, or the instruction halts the processor.
help-opref-45-title = Instructions of the 45GS02 (MEGA65)
help-opref-45-intro = All instructions of the 45GS02. The cycle counts apply to the MEGA65 at 40 MHz. They come from the tables of the Xemu project and are corrected for branches, BBR/BBS and the Q instructions by measurements on a MEGA65 (ROM 920413). For branches and BBR/BBS `a/b` means "not taken/taken"; on the 45GS02 a taken branch always costs the same, a page boundary does not matter. Instructions that share a name with the 6502 family partly have other cycle counts and additional addressing modes here.
help-opref-45-shared = Instructions that also exist on the 6502 show effect and flags here; examples are on the 6502 family page. "Zero page" means the page selected by the B register (page 0 after start). With the E flag set the stack lies in a single page as on the 6502, otherwise the stack pointer is 16 bits wide.
help-opref-q = Q instructions (32 bit)
help-opref-q-intro = Q instructions work on the 32-bit register Q made of A, X, Y and Z. The machine code is that of the base instruction with the prefix `$42 $42` in front. With `[$nn],z` the prefix `$EA` is added as well. The cycles column gives the cycles measured on the MEGA65 including the prefix; for forms that were not measured it gives the value of the base instruction. For all Q instructions except `ldq` Z is not added to the pointer address; `($nn)` and `($nn),z` give the same bytes, so the tables list the form as `($nn)`. The MEGA65 Book lists the `,x` forms (for example `adcq $nn,x`) as reserved; on the MEGA65 they work as 32-bit instructions, while Xemu executes them like 8-bit instructions. The 32-bit pointer form `[$nn],z` (prefix `$EA`) applies to `ldq` and the other Q instructions alike, with the same rules for Z.
help-opref-matrix-title = Opcode matrices and comparison
help-opref-matrix-intro = Row = high nibble of the opcode, column = low nibble. The abbreviation after the instruction is the addressing mode.
help-opref-matrix-6502 = Matrix of the 6502 family
help-opref-matrix-6502-note = Fields marked with `*` are undocumented.
help-opref-matrix-45 = Matrix of the 45GS02
help-opref-compare = Extensions of the 65C02 compared
help-opref-compare-intro = VCASM has no 65C02 mode of its own. Many extensions of the 65C02 exist on the 45GS02 of the MEGA65, but not on the other systems.
help-opref-compare-head = | 65C02 | 6502 family | 45GS02 | Note |
help-opref-yes = yes
help-opref-no = no
help-opref-note-stz = On the 45GS02 it stores register Z, not a fixed zero. The same only while Z = 0.
help-opref-note-izz = On the 45GS02 the form is `($nn),z`; with Z = 0 it works like `($nn)`.
help-opref-note-stp = Exists on neither of the two CPUs.
