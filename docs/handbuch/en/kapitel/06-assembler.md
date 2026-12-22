---
id: assembler
titel: Assembler (VCASM) for beginners
reihenfolge: 6
stufe: Beginner
zeit: 40 minutes
siehe_auch: [editor, basic, bauen-starten, debugger]
referenz: [assembler, asm-cpu-basics, asm-directives, asm-macros, asm-library, asm-op-6502, asm-index]
teil: Part II: Programming
i18n_status: maschinell
i18n_quelle: a58655ef37db
---

# Assembler (VCASM) for beginners

**Goal:** You write your first own machine program. You understand what parts an assembler line is made of, use labels, constants, data tables, a macro and the system library, and can read an error message from the assembler.

## What you need

- A C64 project with the assembler template (see [Your first project](kapitel:erstes-projekt)). You replace the content of `main.asm` step by step with the examples in this chapter.
- No prior knowledge of assembly language. You only need the will to learn a few things about the processor. They are in the next section.

## Overview

### What is an assembler?

A processor understands only numbers. A **machine program** is a long series of such numbers. Because nobody wants to type rows of numbers, people write **assembly language**: readable short codes like `lda #2`, which the **assembler** (the translator program) turns into the numbers. VintageCoder has its own assembler for this, called **VCASM**. It handles the 6502 family: the 6510 of the C64, the 8502 of the C128, the 7501 of the Plus/4, the "Sally" of the Atari and the 45GS02 of the MEGA65.

You need to know three things about the processor:

- **Registers:** The processor has only a few memory cells of its own, each holding one byte (a number from 0 to 255). The three most important are called **A** (accumulator, the working register), **X** and **Y** (index registers, often used as counters).
- **Memory:** The computer has 65536 memory cells (bytes), each with an **address**. You write addresses in **hexadecimal** (numbers to base 16, digits 0-9 and a-f) with a `$` in front: `$d020` is the address of the border color of the C64. So a `$` in front of a number means "hexadecimal", `%` means binary, nothing in front means decimal.
- **Chips:** You control picture, sound and input by writing numbers to certain addresses. The basic pattern is: `lda #number` (load a number into A), then `sta address` (store A at the address).

## My first program

In the chapter [Your first project](kapitel:erstes-projekt) you built a program that colors the border red. Now we extend it with a greeting on the screen.

This is `main.asm` from the template before you replace its content:

![The source file main.asm of a new project in the editor, with the project tree in the sidebar on the left.](bild:asm-erstes-programm "main.asm from the template, before you replace it.")

1. Open `main.asm` and replace the content with:

```asm
; My first program: red border and a greeting on the screen
.target c64
.basicstub start            ; BASIC line "10 SYS 2061", so that RUN starts the program

start:  lda #2              ; 2 = color red
        sta $d020           ; set the border color
        ldx #0
loop:   lda text,x          ; get one character ...
        sta $0400,x         ; ... and write it to screen memory
        inx
        cpx #5              ; five characters copied?
        bne loop            ; no: continue
        rts                 ; back to BASIC

text:   .screencode "hello"     ; text as screen codes
```

2. Press **F5** (Run start program; with the template, `main.asm` is the start program). The emulator starts, the border turns red, and "HELLO" appears at the top left.

Line by line:

| Line | Meaning |
|---|---|
| `; ...` | **Comment** up to the end of the line. The assembler ignores it. `//` also works. |
| `.target c64` | This program is for the C64. The IDE uses it to detect the target system. |
| `.basicstub start` | creates the BASIC line `10 SYS 2061`. The C64 runs it on `RUN` and so jumps to `start`. The stub starts automatically at the BASIC start address `$0801`. |
| `start:` | a **label**: a name for the address at this place. |
| `lda #2` | load the number 2 into A. The `#` means: "the number itself", not "the content of address 2". |
| `sta $d020` | store A at address `$d020`, the register of the border color. |
| `ldx #0` | load 0 into X. |
| `lda text,x` | load the byte at the address `text + X`. |
| `sta $0400,x` | write it to `$0400 + X`. Screen memory starts there. |
| `inx` | increase X by 1. |
| `cpx #5` | compare X with 5. |
| `bne loop` | if X is not equal to 5, jump back to `loop`. |
| `rts` | end the program and return to BASIC. |
| `.screencode "hello"` | stores the five letters as **screen codes**. These are the numbers that screen memory expects. |

> **Info:** `.screencode` and `.petscii` turn text into the matching character codes. The screen of the C64 uses different codes than the keyboard (PETSCII). You find more in the help page [Assembler: text and character sets](hilfe:asm-text).

### Reading the listing

When you build, several files are created in the folder `build/`. The interesting one is the **listing** (`.lst`): on the left the address, then the generated bytes, on the right your text.

```
080d  a9 02             5  start:  lda #2
080f  8d 20 d0          6          sta $d020
0812  a2 00             7          ldx #0
0814  bd 20 08          8  loop:   lda text,x
```

You see that `lda #2` became the two bytes `a9 02`. `sta $d020` became `8d 20 d0`: the command `8d`, then the address with the low byte first. And `text` was replaced by the address `$0820`, which the assembler worked out by itself. How to open the listing in the editor is described in the chapter [Build and run](kapitel:bauen-starten).

## How a line is built

A line has at most four parts: **label**, **instruction** (or **directive**), **operand** and **comment**.

```asm
.target c64
.basicstub start

start:  lda #$00        ; label with a colon
        sta vic2.border ; chip register as a name
.loop:  dex             ; local label is valid until the next global one
        bne .loop
        rts
```

- **Label:** a name with a **colon** at the start of the line. Without a colon, the assembler takes the word for an instruction and reports an error.
- **Instruction:** a short code of the processor (`lda`, `sta`, `jmp` ...). Upper or lower case does not matter.
- **Directive:** starts with a period and is an instruction **to the assembler**, not a command for the processor (for example `.target`, `.org`, `.byte`).
- **Comment:** `;` or `//` up to the end of the line.
- A line holds only **one** instruction.
- Chip registers are available as `chip.register`, for example `vic2.border` instead of `$d020`. If you hold Alt (Mac: Option) and rest the mouse over the word for a moment, the description appears (see [The code editor](kapitel:editor)).

### Labels

A label is a name for an address. Instead of `jmp $c012` you write `jmp start`.

- A **global** label (`start:`) exists only once in the program.
- A **local** label starts with a period (`.loop:`) and belongs to the last global label before it. So each routine can have its own `.loop` without getting in the way of the others.
- **Anonymous** labels are a single `-` or `+` at the start of the line. In the operand, `-` jumps to the previous `-`, `+` to the next `+`:

```asm
.target c64
.basicstub start

start:  ldx #3
-       dex
        bne -               ; back to the "-" above
        rts
```

Which kind do you use? Anonymous labels for jumps over two or three lines. Local labels for loops inside a routine. Global labels for entry points that are jumped to from elsewhere.

## Addressing in short

For the operand, the way you write it matters:

| Notation | Name | Meaning |
|---|---|---|
| `#$12` | immediate | the number itself |
| `$12` | zero page | address in the first 256 bytes (shorter and faster) |
| `$1234` | absolute | any 16-bit address |
| `$1234,x` and `$1234,y` | indexed | address plus register X or Y |

More kinds are in the cheat sheet of the help [Assembler](hilfe:assembler). You only need them later.

## Constants and data tables

With `.const` you give a number a name. So the meaning stands in the source code and not only the number:

```asm
; Color the border and the background
.target c64
.basicstub start

.const COLOR = 6            ; constant: 6 = blue

start:  lda #COLOR
        sta vic2.border     ; chip register as a name
        sta $d021           ; same effect, but with an address
        rts
```

With `.byte` you store a **table** of fixed numbers in the program. This program gets four colors one after the other from a table and colors the border with them:

```asm
; Get the border color from a table, one after the other (only the last result stays visible)
.target c64
.basicstub start

start:  ldx #0
.next:  lda colors,x        ; color no. X from the table
        sta $d020
        inx
        cpx #4              ; four colors done?
        bne .next
        rts

colors: .byte 2, 5, 6, 7    ; red, green, blue, yellow
```

> **Info:** The processor is so fast that you do not see the first three colors. Only the last one (yellow) stays visible. The point of the example is the pattern: a counter in X and a table that you read with `lda table,x`.

The most important directives at a glance:

| Directive | Effect |
|---|---|
| `.target c64` | target system of the program |
| `.org $0801` | the following bytes start at this address |
| `.basicstub label` | BASIC line `SYS ...`, so that `RUN` starts the program |
| `.const NAME = value` | names a number |
| `.byte a, b, c` | stores single bytes |
| `.word a, b` | stores 16-bit numbers (low byte first) |
| `.screencode "text"` | text as screen codes |
| `.petscii "text"` | text as PETSCII (with control characters like `{clr}`) |
| `.include "file.asm"` | includes a source file |
| `.include "graphics/hero.vcsprite"` | includes a medium (sprite, character set, song ...), see below |
| `.incbin "file.bin"` | includes a binary file |

> **Tip:** Paths in `.include` and `.incbin` are relative to the file that contains the line, and you write them with `/`. [The code editor](kapitel:editor) sums up which lines you can write.

> **Included files:** A file that another source file includes is checked by the editor in the context of that file (preferably the start program) and with the text that is not saved yet. So labels, constants and macros of the including file count as known there, and the address column is also correct in the included file. Errors of the including file appear in its own file. A library file that nobody includes shows missing symbols only as a hint.

All directives are in the help pages [Assembler: directives](hilfe:asm-directives) and [Assembler: cheat sheet and error codes](hilfe:asm-index).

## Including media: sprites, character sets and songs

You draw graphics and compose songs in the editors (see [Graphics and sound overview](kapitel:grafik-ueberblick)); they are in the project as a **media file**, for example `graphics/hero.vcsprite`. In your source text, you include them with the name of the media file, just like a source file:

```asm
.target c64
.basicstub start

.include "graphics/hero.vcsprite"   ; the sprite from the project

start:  rts
```

The assembler treats the medium as a **virtual file**: When including it, it turns it into assembler text by itself (data, labels and constants; for sprites with animations, the tables follow in the same text). You do not have to export anything first, and the source text has no path into the folder `build/`. The file extensions of the editors apply: `.vcsprite`, `.vcpmg`, `.vcchar`, `.vcscreen`, `.vctiles`, `.vcpal`, `.vcsong` and `.vcplay`.

- **Also with `#include`.** `#include "graphics/hero.vcsprite"` includes the medium as well, but only once. With `as name` (`.include "graphics/hero.vcsprite" as hero`), the names of the medium are in a namespace of their own that you reach with `hero.name`.
- **Always up to date.** If the media file changes, the text is created again at the next build. The check in the editor also knows the names of the medium; it does not store anything in your project folder.
- **Readable copy.** After building, you find the generated text to read under `build/.media-cache/` (`<name>.asm`). You can delete the folder at any time; it only speeds up the build.
- **Matching target system.** A medium belongs to a target system. If it does not match the target of the build, the assembler reports the error **E219** with the reason, for example "Medium graphics/hero.vcsprite is for c64, the target of the build is atari8".
- **Old paths.** Earlier projects include `build/export/hero.asm`. This keeps working, but the assembler warns (**W208**) and names the line that you write instead. On the command line, `vcc migrate includes` converts a whole project (without `--apply`, the command only shows what would change).

If you insert a media file in the user interface (context menu **Insert as include** in the project tree, see [The code editor](kapitel:editor)), it looks like this:

![After inserting, an include line is in the source; at the bottom right a notice names the inserted line and says that Cmd/Ctrl+Z undoes it.](bild:include-eingefuegt "The inserted line and the notice on undoing it.")

> **Info:** From BASIC, you include media with `#include` as `DATA` lines (see [BASIC in the IDE](kapitel:basic)). If you need a different format or a fixed address, you export the medium by hand in the editor (see [Graphics and sound overview](kapitel:grafik-ueberblick)).

## Assembler in a BASIC program: `#asm`

The reverse way works too: A BASIC program includes machine code with the line `#asm "file.asm"`, which the assembler translates on the way (optionally with `with "song.asm"` for a song as well). In BASIC, you call the code through its labels, written as `asm.name`, for example `SYS asm.start`. The detailed description is in the chapter [BASIC in the IDE](kapitel:basic). The earlier spelling `#blob` does not exist any more; the translator then reports the error B177 with a note about `#asm`.

## Macros: short forms for several lines

A **macro** is a named short form for several lines. At each call, the assembler inserts the text of the macro, as if you had typed it yourself:

```asm
; A macro sets the border and background color
.target c64
.basicstub start

.macro color(c)
        lda #c
        sta $d020
        sta $d021
.endmacro

start:  color(0)
        color(6)
        rts
```

The macro is called `color` and has one **parameter** `c`. For the call `color(6)`, every `c` is replaced by `6`. The listing shows what comes out: at each call, the three instructions appear again in the program.

> **Caution:** A macro is **not a subroutine**. There is no `jsr` or `rts` for it: The code appears again in the program at each call. This is fast, but costs memory. You find more about macros, scopes and structures in the help page [Assembler: labels, macros, scopes, structures](hilfe:asm-macros).

## Step by step: macros with parameters and loops

You work in a C64 assembler project (template **Assembler program**) and replace the content of `main.asm` each time.

> **Remember:** A label inside a macro starts with `@`.

### Two parameters

1. Enter this program:

```asm
; Macros with two parameters
.target c64
.basicstub start

.macro store(address, value)
        lda #value
        sta address
.endmacro

start:  store($d020, 2)
        store($d021, 6)
        store($0400, 1)
        store($d800, 7)
        rts
```

2. Press **F5**. *Expected:* The border turns red, the background blue, and a yellow "A" appears at the top left.
3. After the build, open the file `build/main.lst`. *Expected:* The lines `lda` and `sta` are in the program four times, each time with different bytes. The text of the listing still shows the parameter names (`lda #value`); the bytes on the left show what was really inserted.

### A loop inside a macro

A macro may contain loops. A label inside a macro then needs an `@` in front.

1. Enter:

```asm
; A macro with a loop
.target c64
.basicstub start

.macro wait(n)
        ldx #n
.loop:  dex
        bne .loop
.endmacro

start:  wait(10)
        wait(200)
        rts
```

2. Press **F7**. *Expected:* The error **E204**: the symbol '.loop' is defined twice. The macro is in the program twice, so the label would exist twice as well.
3. Replace both places `.loop` with `@loop` and build again. *Expected:* The build succeeds. A label with `@` gets a name of its own at every call.
4. Add a line before `rts` that contains only `wait` and build. *Expected:* The error **E209**: the macro expects one argument and got none.
5. If the argument may be left out, give the parameter a **default value**: write `.macro wait(n=1)`. *Expected:* The build succeeds, the third call counts from 1.

> **Caution:** Parameters are plain **text replacement**. If you calculate with a parameter, put it in parentheses, for example `.byte (a) * 2`.

## The system library: names instead of addresses

Instead of remembering addresses like `$d020`, you include ready-made lists of names. With `#include <path>` you get them from the **system library** of the IDE (folder `data/sys/`):

```asm
; System library: names instead of addresses
.target c64
#include <c64/hardware.asm>
#include <c64/kernal.asm>
.basicstub start

start:  lda #COL_GREEN
        sta VIC_BORDERCOLOR     ; border green
        ldx #0
.next:  lda text,x              ; next character
        beq .done               ; 0 = end of the text
        jsr CHROUT              ; KERNAL: print a character
        inx
        bne .next
.done:  rts

text:   .textnull "{clr}hello world{ret}"
```

Here `COL_GREEN` and `VIC_BORDERCOLOR` come from `c64/hardware.asm`. `CHROUT` is a routine of the C64 operating system (**KERNAL**) that prints a character on the screen; its name comes from `c64/kernal.asm`. `jsr` calls a subroutine. `.textnull` stores a text and adds a zero byte as an end mark. The loop reads the text until it meets this zero.

> **See also:** All files and names: help page [System libraries](hilfe:asm-library).

For other systems there are matching files, for example `atari8bit/antic.asm` or `mega65/hardware.asm`. The list of all files is in the help page [Assembler: system library](hilfe:asm-library).

## Step by step: working with the system library

1. Replace `main.asm` with:

```asm
; Yellow greeting on black, using only names from the library
.target c64
#include <c64/hardware.asm>
#include <c64/kernal.asm>
.basicstub start

start:  lda #COL_BLACK
        sta VIC_BORDERCOLOR
        sta VIC_BGCOLOR0
        ldx #0
.next:  lda text,x
        beq .done
        jsr CHROUT
        inx
        bne .next
.done:  rts

text:   .textnull "{clr}{yel}hello library{ret}"
```

2. Press **F5**. *Expected:* Border and background turn black, the screen is cleared, and the greeting appears in yellow. `{clr}`, `{yel}` and `{ret}` are control characters: clear the screen, text color yellow, new line.
3. Change `COL_BLACK` to `COL_GREEN` and run again. *Expected:* Border and background are green.
4. Delete the line `#include <c64/hardware.asm>` and press **F7**. *Expected:* The error **E202** reports every name that is now missing, for example `COL_GREEN` and `VIC_BORDERCOLOR`. `CHROUT` is still known, it comes from the other file.
5. Undo the deletion with **Cmd/Ctrl+Z**.

The names for the C64 are in `c64/hardware.asm` (chips and colors), `c64/kernal.asm` (routines of the operating system) and `c64/basic.asm`.

## Input, timing and random numbers: ready-made building blocks

Almost every program polls the joystick and keyboard, waits for the next frame and draws random numbers. For this the system library has three files per system, which you include with `#include <system/file.asm>` (`c64`, `c128`, `mega65`, `plus4`, `vic20`, `atari8bit`):

| File | Contents |
|---|---|
| `input.asm` | `input_init`, `input_poll` (A = mask of `IN_UP`, `IN_DOWN`, `IN_LEFT`, `IN_RIGHT`, `IN_FIRE`, `IN_PAUSE`, `IN_ABORT`), `input_joy`, `input_key`, `input_paddle`, `input_char`, `input_wait_release`; short macros `joy_read`, `fire_pressed`, `wait_fire` |
| `timing.asm` | `wait_frame` (wait one frame), macro `wait_raster line`, macro `delay_frames n` |
| `random.asm` | `rnd8` (A = 0..255), `rnd16` (A low, X high), `rnd_seed_frame` (seed from raster line and a timer) |

```asm
; Input, timing and random numbers with the system library (C64)
.target c64
.cpu 6510
.org $0801
.basicstub start

#include <c64/hardware.asm>
#include <c64/input.asm>
#include <c64/timing.asm>
#include <c64/random.asm>

start:  jsr input_init
        wait_fire               ; title screen: wait for fire or space
        jsr rnd_seed_frame      ; seed from the waiting time
loop:   jsr wait_frame          ; wait one frame
        joy_read                ; A = mask of directions and fire
        and #IN_LEFT
        beq next
        dec VIC_BORDERCOLOR     ; left pressed: change the border color
next:    jsr rnd8                ; A = random number 0..255
        and #15
        sta VIC_BGCOLOR0
        jmp loop
```

On the VIC-20 there is neither `input_select` nor `input_paddle`. Each file starts with a header block: how to include it, which registers the calls change and which zero page addresses it uses (only `input.asm`: four bytes, movable with `-D IN_ZP=…`). `input_poll` reports fire only on the press (once per key press); all other bits are reported while held. Without `rnd_seed_frame` the random sequence is always the same, which helps with testing. All files are licensed MIT-0 and can be used freely in your own programs. They are tested in the emulator (`vcc test`) but **not on a real machine**. Not included: mouse, interrupt and music blocks, sprites and scrolling.

## Segments, banks and cartridges

Your program consists of blocks of bytes at fixed addresses. Each block is called a **segment**: every `.org` starts a new one. With `.segment` you give a block a **name** and an **allowed range**. If a byte leaves this range, the build stops with the message **E301**. This way you catch errors early such as "code runs into my data".

```asm
.target c64
.cpu 6510 { illegals = deny }

.segment "CODE", $0801, $0fff       ; program: must stay between $0801 and $0FFF
.org $0801
.basicstub start
start:  lda #5
        sta $d020
        jmp *

.segment "DATA", $c000, $c0ff      ; table in its own range
.org $c000
table: .byte 1,2,3,4
```

After a build, the machine panel on the right lists the segments as a table under **Last build**: number, start address (**from**), end address (**to**) and **length**. Next to it are source, program, size and the start address (SYS). You show and hide the panel with **Cmd/Ctrl+Alt+B**. You see the address space as a grid in the **Memory map** (main section **Data**, menu **Memory**): 256 pages of 256 bytes each, with the program from the last build drawn in, with a **Filter** (All, Program, RAM, ROM, I/O) and, where the system knows it, **Bank switching**. The map exists only after a build (**F7**). The details are in the reference [Memory Map](hilfe:memmap).

> **Remember:** If a byte leaves its range, the build stops with **E301**.

![The panel 'Machine' next to the editor: system, start target and state, the buttons 'Build', 'Run' and 'Stop', and under 'Last build' the source, program, size and the table of the four segments with number, from, to and length.](bild:segmente-baenke "After a build, the Machine panel lists the segments with start and end address and length.")

> **Caution:** In the C64 PRG format, everything becomes **one** block from the lowest address; the assembler fills gaps with zero bytes. The example above therefore results in a file of about 47 KB, although there is only a few bytes of content. In the Atari XEX, each segment stays a block of its own.

### Step by step: guard a range

1. Replace `main.asm` with the example above and press **F7**. *Expected:* The build succeeds.
2. Change the second address `.org $c000` to `.org $c0fe` and build again. *Expected:* The error **E301**: the segment 'DATEN' leaves its range $C000-$C0FF, because the four bytes of the table reach beyond `$C0FF`.
3. Restore `$c000`.

### Cartridges and banks

A **cartridge** is a plug-in module with read-only memory (ROM): the computer sees its content at once, and the program starts at power-on. Cartridges are often larger than the address space that the computer provides for them (on the C64 8 KB at `$8000`). The rest is in further **banks**; at run time the program switches a bank on, and its content appears at the same address.

- `.cartridge "typ", "NAME"` turns the program into a cartridge image (`.crt` on the C64, `.car` on the Atari).
- `.bank n` chooses the bank (0 to 1023). Each bank has its own program counter. Banks exist only in cartridge formats.

All directives, cartridge types and examples are in the reference [Segments, banks, cartridges](hilfe:cartridges).

## Symbols for separately built blocks

Sometimes a program consists of several parts that you assemble one by one (for example a main program and a block that is loaded into another bank later). The block then has to know the addresses of the main program: entry points, tables, variables. For this, `vcc asm` can write a file with all symbols on request:

```
vcc asm main.asm -o main.prg --export-symbols main.inc
```

`main.inc` contains only lines of the form `.const name = $2001`, sorted by name, and every run writes the same bytes. Local labels (those starting with a dot) are not in it, because they only apply within their section. In the block you include the file:

```
#include "main.inc"
        jsr table_init        ; entry point of the main program
```

If a symbol in the block has the same name as one in the file, the assembler reports a duplicate name: give the block its own names, or create the file only with the parts it needs (a small source of its own). There is no syntax of its own for this; the option only changes what `vcc asm` writes in addition.

## Which version of the language is this?

The assembler language has a version number of its own, independent of the VintageCoder program version: **VCASM 1.0**. You see it with `vcc --version` (a line of its own, "VCASM 1.0") and in the info area of the settings. The number is not written in the source text; there is no directive for it. It changes only when the language changes (new notations, tightenings or things marked as deprecated); tools, messages and the system library do not change it. Every change is listed with version, date and reason in the list `docs/vcasm-aenderungen.md` in the VintageCoder source tree.

## Reading error messages

The assembler reports errors in the **Problems** tab of the tray below the editor and in the editor as an underlined place (see [The code editor](kapitel:editor)). A message always has the same form: error code, description, file and line, plus the affected line. Three common ones:

**Unknown symbol** (E202): You use a label that does not exist.

```asm
.target c64
.basicstub start
start:  lda #2
        sta $d020
        jmp done
```

```text
error[E202]: unknown symbol 'done' in 'done'
  --> errors.asm:5
```

Solution: The label `done:` is missing or misspelled. Also watch the upper and lower case; for labels it counts.

**Unknown instruction** (E205): The word is not an instruction. Did you make a typo (`rtz` instead of `rts`) or **forget the colon** on a label (`loop jmp loop`)? Then the assembler takes `loop` for an instruction:

```text
error[E205]: unknown instruction 'LOOP'
```

**Value outside the range** (E203): A byte only fits from 0 to 255.

```asm
start:  lda #300
```

```text
error[E203]: value 300 outside -128..255
```

![The Code area with the source file jumprun.asm. The tray below the editor shows the Problems page with two red errors (E202 invalid hex number, E205 unknown instruction) with line numbers, and two notes below them.](bild:asm-fehler "The Problems page lists errors with code, description, and line.")

A click on the message in the **Problems** tab jumps to the line. All error codes are explained in the [cheat sheet](hilfe:asm-index).

## Turning warnings off

Warnings point to places that are often a slip but sometimes deliberate. If a warning is always deliberate in your project, you turn it off for the whole project. In the project you enter the codes in the target of the project file:

```
"targets": [ { "id": "mega65", "assembler": { "no_warn": ["W218", "W219"] } } ]
```

On the command line the same is `vcc asm … --no-warn W218,W219` and `vcc build --no-warn W218`. The codes are listed in the [cheat sheet](hilfe:asm-index); two examples: **W218** (a large gap between segments that is filled with zero bytes) and **W219** (after `ldq`, X, Y or Z is still used as an index or counter although `ldq` overwrote it). **W221** reports a second `.else` in the same `.if` and an `.elseif` after `.else`: both are ignored as before and their branch stays off; a later language package will turn this into an error. Errors can never be turned off. A code that does not exist (usually a typo) gives the warning **W220**. There is no new syntax in the source for this.

### Step by step: understand a warning and switch it off

1. Replace `main.asm` with:

```asm
; A table far away
.target c64
.basicstub start

start:  lda table
        sta $d020
        rts

.org $c000
table: .byte 2
```

2. Press **F7**. *Expected:* The build succeeds but reports **W218**: a large gap between the program and `$C000`, which is filled with zero bytes in the PRG file. The file is therefore about 47 KB.
3. Think about whether the gap is intended. If not, remove `.org $c000`; the table then follows the code directly.
4. If it is intended, close the project, open the project file (`.vcprj`) in a text editor and add the section `assembler` to the target:

```json
"targets": [
  { "id": "c64", "system": "c64", "variant": "pal", "cpu": "6510", "illegals": "warn", "emulator": "vice",
    "assembler": { "no_warn": ["W218"] } }
]
```

5. Open the project again and build. *Expected:* The warning W218 no longer appears, the file is as large as before.
6. Cross-check: write the code `W128` instead of `W218`. *Expected:* **W220** (unknown code in the warning filter) and W218 again.

On the command line the same works without changing the project: `vcc build --no-warn W218`.

## Common problems

- **A label without a colon.** `loop jmp loop` does not work; it must be `loop: jmp loop` (E205).
- **Forgotten `#`.** `lda 2` loads the **content of address 2**, not the number 2. For the number itself, write `lda #2`.
- **Upper/lower case in labels.** `Start` and `start` are different names. Instructions and directives are free of this.
- **Several instructions in one line.** This does not work; each line has exactly one instruction.
- **The program does not return.** Without `rts` at the end, the processor runs into the next memory and crashes. An endless loop like `done: jmp done` stops the program in a controlled way.
- **Text appears as gibberish.** Screen memory expects screen codes (`.screencode`), output through `CHROUT` expects PETSCII (`.petscii` or `.textnull`).
- **Old and deprecated names in source code from elsewhere.** Earlier spellings still work and give the same bytes. **Deprecated** are `.pseudopc`, `.endpseudopc`, `.realpc` (use `.relocate` ... `.endrelocate`), `.rta` (`.retaddr`), `.lohifill` (`.lohitable`), `.screen` (`.screencode`), `.null`, `.ptext`, `.shift` (`.textnull`, `.textlen`, `.textshift`), `.page` (`.align n, skip`), `.dbyt` (`.be16`) and `.long` (`.dword`): they should no longer be used and can be removed with a new major version of VCASM at the earliest. `.db`, `.dw`, `.addr`, `.equ` and `.next` are not deprecated but equivalent. The editor strikes deprecated names through, shows "Deprecated, use ..." on hover and replaces them with the quick fix "Use the canonical name"; `vcc help directives` lists them on the command line. When building, the assembler reports them only on request with **W222**: `vcc asm … --warn-deprecated`, `vcc build --warn-deprecated`, or in a project `"assembler": { "warn_deprecated": true }` in the target. This also covers the sources included with `#asm` in BASIC (single file: `vcc basic … --warn-deprecated`).
- Two traps: `.long` stores **four** bytes here (often three in other assemblers), and `.align n` fills up, while `.align n, skip` jumps (earlier `.page`). `.petscii` and `.atascii` work on every target, even where the operating system does not know the encoding; the assembler does not report this.
- **The border does not change.** Check whether the program really runs: In the emulator, type `RUN` if the C64 stands at "READY.".
- **E301 when building.** A segment leaves its range or overlaps another one. The message names segment and addresses.
- **E204 with a macro.** A label inside a macro is created again at every call: write it with `@` in front.

## What next?

You now know the building blocks of an assembler program. Next comes the other way to a program, [BASIC in the IDE](kapitel:basic). How to build the result, read the messages and run it is described in the chapter [Build and run](kapitel:bauen-starten). If your program does not do what you want, the [debugger](kapitel:debugger) helps. To look things up, use the help pages [Assembler](hilfe:assembler) and [Assembler: directives](hilfe:asm-directives).
