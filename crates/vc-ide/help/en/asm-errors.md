# Assembler: errors and warnings

Every assembler message carries a code, a file and a line: `error[E…]` stops the build, `warning[W…]` does not. This page gives cause and remedy for every code, each with a faulty and a correct example. All examples have been checked with the assembler. They start at `$C000` on the C64 unless the example itself sets something else. Switch warnings off with `--no-warn W218,W219` (in a project `"assembler": { "no_warn": [...] }`); errors can never be switched off.

The short list of all codes is in the [cheat sheet](help:asm-index).

## Errors

### E101: Line cannot be read

**Cause:** This code is reserved for lines that cannot be taken apart. In the current version faulty operands are reported as E202 or E206 instead.

**Remedy:** See E202 and E206.

### E201: Opcode not allowed

**Cause:** The instruction is an undocumented opcode and `illegals` is set to `deny`, or the CPU of the target system does not have it.

**Remedy:** Allow undocumented instructions in the `.cpu` header or use official instructions.

This produces the message:

```asm fehler code=E201
.cpu 6510 { illegals = deny }
        lax $fb
```

This is correct:

```asm
.cpu 6510 { illegals = allow }
        lax $fb
```

### E202: Error in an expression

**Cause:** A name is unknown, a parenthesis is missing, something is divided by 0, a function gets wrong arguments, or a list stands where a number is required.

**Remedy:** Read the expression named in the message. Spelling and case of labels and constants must match.

This produces the message:

```asm fehler code=E202
        lda #breite
```

This is correct:

```asm
breite = 40
        lda #breite
```

### E203: Value out of range

**Cause:** A value does not fit into a byte or word, an address lies outside `$0000`–`$FFFF`, or a branch is too far.

**Remedy:** Use `<` and `>` for the low or high byte. For distant branches use `.branchlong auto` or a `jmp` behind an inverted branch.

This produces the message:

```asm fehler code=E203
        lda #$1234
```

This is correct:

```asm
        lda #<$1234
```

### E204: Name defined twice

**Cause:** Two labels or constants have the same name, or a label stands inside a loop without its own scope.

**Remedy:** Rename one of them or use local (`.name`) or anonymous labels.

This produces the message:

```asm fehler code=E204
start:  rts
start:  rts
```

This is correct:

```asm
start:  rts
ende:   rts
```

### E205: Unknown instruction

**Cause:** A typo in the instruction, a label without a colon, or a macro that is not defined.

**Remedy:** Put a colon after labels and define macros with `.macro`.

This produces the message:

```asm fehler code=E205
        lad #1
```

This is correct:

```asm
        lda #1
```

### E206: Operand does not fit the instruction

**Cause:** The instruction needs an operand or does not have the addressing mode used.

**Remedy:** Look up the addressing modes of the instruction in the [instruction reference](help:asm-op-6502).

This produces the message:

```asm fehler code=E206
        sta #1
```

This is correct:

```asm
        sta $d020
```

### E207: Check failed

**Cause:** An `.assert` is false, or the assembler reaches `.error`.

**Remedy:** This is a check from your source code. Fix the cause named in the message.

This produces the message:

```asm fehler code=E207
        nop
.assert * == $c000, "Code verschoben"
```

This is correct:

```asm
        nop
.assert * == $c001, "Code verschoben"
```

### E208: Wrong notation

**Cause:** A directive is unknown or incomplete, quotation marks are missing, a string contains a quotation mark (`"a""b"`), or a special character `{…}` is unknown.

**Remedy:** The notation of all directives is on the page [Directives](help:asm-directives).

This produces the message:

```asm fehler code=E208
        .byte
        .gibtsnicht 1
```

This is correct:

```asm
        .byte 1
```

### E209: Macro used wrongly

**Cause:** A macro gets the wrong number of arguments or has the name of an instruction.

**Remedy:** Make the call match the parameter list.

This produces the message:

```asm fehler code=E209
.macro rahmen(farbe)
        lda #farbe
        sta $d020
.endmacro
        rahmen 1, 2
```

This is correct:

```asm
.macro rahmen(farbe)
        lda #farbe
        sta $d020
.endmacro
        rahmen 1
```

### E210: Broken block structure

**Cause:** A block is not closed (`.if` without `.endif`), an end stands alone, or `.break` stands outside a loop.

**Remedy:** Close every block with its end directive.

This produces the message:

```asm fehler code=E210
.if 1
        nop
```

This is correct:

```asm
.if 1
        nop
.endif
```

### E211: Nested too deeply

**Cause:** A macro calls itself, or files include each other in a circle.

**Remedy:** End the recursion with a condition or break the circle of `.include`.

This produces the message:

```asm fehler code=E211
.macro wieder()
        wieder
.endmacro
        wieder
```

This is correct:

```asm
.macro einmal()
        nop
.endmacro
        einmal
```

### E212: File not found

**Cause:** The path at `.include`, `.incbin` or `.encoding` is wrong.

**Remedy:** Give the path relative to the source file or add a search folder with `-I`.

This produces the message:

```asm fehler code=E212
        .incbin "fehlt.bin"
```

This is correct:

```asm
        .byte 1
```

### E213: Scope error

**Cause:** A closing brace has no opening one, a scope is not closed, or its name contains a dot.

**Remedy:** Count the braces and leave the dot out of the name.

This produces the message:

```asm fehler code=E213
        nop
}
```

This is correct:

```asm
init: {
        nop
}
```

### E214: Anonymous label missing

**Cause:** A branch to `-` or `+` finds no matching anonymous label before or after it.

**Remedy:** Put the `-` label before and the `+` label after the branch.

This produces the message:

```asm fehler code=E214
        bne -
```

This is correct:

```asm
-       dex
        bne -
```

### E215: Suffix does not fit

**Cause:** An addressing suffix (`.z`, `.a`) requires a form the instruction does not have.

**Remedy:** Drop the suffix or choose an existing form.

This produces the message:

```asm fehler code=E215
        jmp.z $10
```

This is correct:

```asm
        jmp $10
```

### E216: `.set` without a variable

**Cause:** `.set` only changes variables created with `.var`, not constants.

**Remedy:** Create the name with `.var`.

This produces the message:

```asm fehler code=E216
zahl = 1
.set zahl = 2
        nop
```

This is correct:

```asm
.var zahl = 1
.set zahl = 2
        .byte zahl
```

### E217: Loop runs too long

**Cause:** A `.for` loop has more than 65536 passes, mostly because the condition never changes.

**Remedy:** Check start, condition and step.

This produces the message:

```asm fehler code=E217
.for i = 0, i >= 0, i += 1
.endfor
```

This is correct:

```asm
.for i = 0, i < 4, i += 1
        .byte i
.endfor
```

### E218: `.basicstub` too late

**Cause:** Bytes were already emitted before `.basicstub`.

**Remedy:** Put `.basicstub` at the beginning, before code and data.

This produces the message:

```asm fehler code=E218 roh
*= $0801
        nop
.basicstub start
start:  rts
```

This is correct:

```asm roh
.basicstub start
start:  rts
```

### E219: Medium cannot be included

**Cause:** The media file belongs to another target system or cannot be read.

**Remedy:** Open the file in its editor and save it, or include the medium of the right target system.

This produces the message:

```asm fehler code=E219 roh datei=kaputt.vcsprite
*= $c000
.include "kaputt.vcsprite"
```

This is correct:

```asm roh datei=kaputt.vcsprite
*= $c000
        nop
```

### E300: Code or label without address

**Cause:** There is no `.org`, `*=` or `.basicstub` before the first code, or the addresses do not settle even after many passes.

**Remedy:** Set the address first. If a condition depends on an address that it moves itself, remove that dependency.

This produces the message:

```asm fehler code=E300 roh
        nop
```

This is correct:

```asm roh
*= $c000
        nop
```

### E301: Segments do not fit

**Cause:** Two segments overlap, a segment leaves its range, or it reaches beyond `$FFFF`.

**Remedy:** Move an `.org` address or enlarge the range of `.segment`.

This produces the message:

```asm fehler code=E301 roh
*= $c000
        .fill 8, 0
*= $c004
        nop
```

This is correct:

```asm roh
*= $c000
        .fill 8, 0
*= $c008
        nop
```

## Warnings

### W104: Undocumented opcode

**Cause:** With `illegals = warn` the assembler reports every undocumented instruction.

**Remedy:** If the instruction is intended, set `allow`.

This produces the message:

```asm warnung code=W104
.cpu 6510 { illegals = warn }
        lax $fb
```

This is correct:

```asm
.cpu 6510 { illegals = allow }
        lax $fb
```

### W105: Unstable opcode

**Cause:** `xaa`, `lxa` and similar instructions behave differently from chip to chip. This warning appears even with `allow`.

**Remedy:** Replace the instruction with official ones, or switch the warning off deliberately with `--no-warn W105`.

This produces the message:

```asm warnung code=W105
.cpu 6510 { illegals = allow }
        lxa #$00
```

This is correct:

```asm
        lda #$00
        tax
```

### W200: Your own warning

**Cause:** The assembler reaches a `.warning` in the source code.

**Remedy:** The message comes from your program. Check the condition around it.

This produces the message:

```asm warnung code=W200
        .warning "Testfassung"
        nop
```

This is correct:

```asm
        nop
```

### W201: Cycle budget exceeded

**Cause:** In the worst case the block between `.cycles` and `.endcycles` needs more cycles than `max`.

**Remedy:** Shorten the code or raise the budget.

This produces the message:

```asm warnung code=W201
.cycles "irq", max=2
        inc $d020
.endcycles
```

This is correct:

```asm
.cycles "irq", max=6
        inc $d020
.endcycles
```

### W202: Fraction cut off

**Cause:** A result with a fraction was placed into a byte or word.

**Remedy:** Round with `int()`, `round()` or `floor()`.

This produces the message:

```asm warnung code=W202
        .byte 7 / 2.0
```

This is correct:

```asm
        .byte int(7 / 2.0)
```

### W203: Branch lengthened

**Cause:** With `.branchlong auto` the assembler replaced a too distant branch with the long form.

**Remedy:** Usually nothing needs to be done. If you count cycles, rearrange the code so that the target is closer.

This produces the message:

```asm warnung code=W203
.branchlong auto
start:  .fill 200, 0
        bne start
```

This is correct:

```asm
start:  dex
        bne start
```

### W204: `.basicstub` at an unusual address

**Cause:** The stub is not at the BASIC start address of the target system, so BASIC does not find the line there.

**Remedy:** Leave out the `.org` before `.basicstub`.

This produces the message:

```asm warnung code=W204 roh
.target c128
*= $0801
.basicstub start
start:  rts
```

This is correct:

```asm roh
.target c128
.basicstub start
start:  rts
```

### W205: `.basicstub` without effect

**Cause:** On the Atari there is no BASIC with `SYS`.

**Remedy:** Set the start with `.run`.

This produces the message:

```asm warnung code=W205 roh
.target atari8
*= $2000
.basicstub start
start:  rts
.run start
```

This is correct:

```asm roh
.target atari8
*= $2000
start:  rts
.run start
```

### W206: `.run` without effect

**Cause:** A PRG has no start vector.

**Remedy:** Use `.basicstub`.

This produces the message:

```asm warnung code=W206 roh
*= $c000
start:  rts
.run start
```

This is correct:

```asm roh
*= $c000
start:  rts
```

### W207: No start vector

**Cause:** An Atari program without `.run` is loaded but not started.

**Remedy:** Add `.run` with the entry point.

This produces the message:

```asm warnung code=W207 roh format=xex
.target atari8
*= $2000
start:  rts
```

This is correct:

```asm roh format=xex
.target atari8
*= $2000
start:  rts
.run start
```

### W208: Old include path

**Cause:** The source includes a formerly generated file under `build/export/`.

**Remedy:** Include the media file itself, for example `.include "graphics/hero.vcsprite"`. `vcc migrate includes` converts a project.

This produces the message:

```asm warnung code=W208 projekt=examples/c64/figur datei=build/export/bit.asm
.include "build/export/bit.asm"
```

This is correct:

```asm projekt=examples/c64/figur
.include "graphics/bit.vcsprite"
```

### W215: Target system contradicts

**Cause:** `.target` in the source names a different system than `--target` on the command line.

**Remedy:** Leave out `--target` or adjust `.target`.

This produces the message:

```asm warnung code=W215 roh args=--target,c64
.target mega65
*= $2001
        nop
```

This is correct:

```asm roh args=--target,c64
.target c64
*= $c000
        nop
```

### W216: CPU contradicts

**Cause:** `.cpu` in the source does not match the CPU of the target system or `--cpu`.

**Remedy:** The target system determines the CPU. Remove `.cpu` or choose the matching target.

This produces the message:

```asm warnung code=W216 roh
.target c64
.cpu 45gs02
*= $c000
        nop
```

This is correct:

```asm roh
.target c64
*= $c000
        nop
```

### W217: Unknown target system

**Cause:** `.target` names a system that does not exist.

**Remedy:** Spell the identifier correctly, for example `c64`, `mega65` or `atari8`.

This produces the message:

```asm warnung code=W217 roh
.target c65x
*= $c000
        nop
```

This is correct:

```asm roh
.target c64
*= $c000
        nop
```

### W218: Large gap

**Cause:** There are more than 4096 bytes between two segments, which PRG, BIN and disk images fill with zero bytes.

**Remedy:** Move the segments closer together or load the second part separately.

This produces the message:

```asm warnung code=W218 roh
*= $2001
        nop
*= $c000
        nop
```

This is correct:

```asm roh
*= $2001
        nop
*= $2100
        nop
```

### W219: Register stale after `ldq`

**Cause:** `ldq` overwrites A, X, Y and Z. Afterwards X, Y or Z is used as index or counter without being set again.

**Remedy:** Load the register again after `ldq`.

This produces the message:

```asm warnung code=W219 roh
.target mega65
*= $2001
        ldq $10
        inx
```

This is correct:

```asm roh
.target mega65
*= $2001
        ldq $10
        ldx #0
        inx
```

### W220: Unknown code in the filter

**Cause:** `--no-warn` or `no_warn` names a warning code that does not exist.

**Remedy:** Correct the spelling.

This produces the message:

```asm warnung code=W220 args=--no-warn,W21
        nop
```

This is correct:

```asm args=--no-warn,W218
        nop
```

### W221: Second `.else`

**Cause:** An `.if` has a second `.else`, or `.elseif` follows `.else`. That branch is never assembled.

**Remedy:** Merge the branches or put `.elseif` before `.else`.

This produces the message:

```asm warnung code=W221
.if 0
.else
        nop
.else
        brk
.endif
```

This is correct:

```asm
.if 0
.else
        nop
.endif
```

### W222: Deprecated name

**Cause:** Only with `--warn-deprecated`: a directive is written with its old name.

**Remedy:** Use the name given in the message.

This produces the message:

```asm warnung code=W222 roh args=--warn-deprecated
*= $c000
ziel:   rts
        .rta ziel
```

This is correct:

```asm roh args=--warn-deprecated
*= $c000
ziel:   rts
        .word ziel - 1
```

### W223: `.pc =` sets no address

**Cause:** `.pc = …` only creates a value named `.pc`; the code stays where it is.

**Remedy:** Use `.org` or `*=`.

This produces the message:

```asm warnung code=W223
.pc = $2000
        nop
```

This is correct:

```asm
*= $2000
        nop
```
