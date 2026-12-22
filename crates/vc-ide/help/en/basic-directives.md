# BASIC: directives, files and assets

A **directive** is an instruction to the translator, not to the machine. It stands on a line of its own and begins with `#`. In native BASIC there are seven: `#include`, `#define`, `#if` with `#else` and `#endif`, `#numbering`, `#dialect`, `#longnames` and `#asm`. This page explains them, plus including sprites, character sets and songs from the editors, machine code in a BASIC program, and what does **not** exist. It belongs to the [BASIC manual](help:basic).

## Overview

| Line | Effect |
|---|---|
| `#include "datei.bas"` | Inserts the content of the file at this place |
| `#include "graphics/hero.vcsprite"` | Includes a media file (sprite, character set, screen, song) as DATA lines |
| `#define NAME wert` | Constant: replaces `NAME` in the program with `wert` |
| `#if SYSTEM_C64` ... `#else` ... `#endif` | Translates lines only for certain systems or conditions |
| `#numbering start=N step=N` | Start and step of the line numbers of this file |
| `#dialect id` | BASIC dialect of this file (see [Dialects](help:basic-dialects)) |
| `#longnames` | Forces the conversion of long variable names (see [Long variable names](help:basic-names)) |
| `#asm "datei.asm"` or `#asm name` ... `#endasm` | Translates assembler and adds the code to the program |
| `; text` | Comment for you, does not go into the program |

You write directives in lowercase or uppercase (`#INCLUDE` works too), they stand alone on the line and have **no line number**. They cost neither memory nor run time. A line that begins with `#` but is not one of these directives is not recognized by the translator; it treats it as an ordinary BASIC line.

### Constants: `#define`

```
#define NAME wert
```

From this line on, the translator replaces every **whole word** `NAME` with `wert` before it numbers the lines. This costs neither a variable nor run time.

- Upper and lower case count: `RAHMEN` and `rahmen` are two names.
- Nothing is replaced in strings, after `REM`, in `DATA`, after `@` (labels) and in numbers such as `$FF`.
- The value may contain other names, at most eight levels deep. If a name refers to itself, the translator reports **B176**.
- There are **no macros with parameters**.
- A keyword of the dialect as a name reports **B172**; a name made of characters other than letters, digits and `_`, and a second `#define` with the same name, report **B174**.
- On the command line, `-D NAME=wert` sets a constant, as if `#define NAME wert` stood at the start.

### Conditional translation: `#if`

```
#if SYSTEM_C64
poke 53280, 0
#else
print "only for the C64"
#endif
```

- The condition is `SYSTEM_` plus the identifier of the target system in uppercase (`SYSTEM_C64`, `SYSTEM_PLUS4`, `SYSTEM_ATARI8` ...), a name set with `#define` (true if its value is not `0`), or one of the two with a leading `!` (not).
- On the target Plus/4 / C16, `SYSTEM_C16` is true with 16 KB of memory, `SYSTEM_PLUS4` with 32 or 64 KB.
- `#else` is optional, `#endif` closes the block. Nesting is allowed.
- Excluded lines do not go into the program. Messages still point to the correct line of the source.
- Errors in the structure (`#else` or `#endif` without `#if`, a second `#else`, `#if` without `#endif`, an unreadable condition) report **B175**.

The commands of the dialects differ. So an `#if` helps mainly where only single lines differ per system. For larger differences, create one main file per system (`main_c64.bas`, `main_plus4.bas`), each as a program of its own in the project, and include shared parts with `#include`.

### Numbering and dialect per file

- `#numbering start=N step=N` sets the number with which lines without a number of their own begin and the distance between them (default 10 and 10). The line in the file takes precedence over the values of the project and the command line (`--start`, `--step`). If you write only `start=` or only `step=`, you change only that value. A faulty line reports **B190**, a step below 1 or a start above the highest number of the dialect reports **B191**, and if the numbers are not enough for all lines, **B192** names a smaller step.
- `#dialect id` sets the dialect of this one file, for example `#dialect turbo_basic_xl` for a file with Turbo BASIC XL in an Atari project. The line in the file takes precedence over the setting of the project. An unknown identifier reports **B178**, an identifier that does not fit the target system reports **B170**.

## Including: `#include`

```
#include "path/datei.bas"
```

- When building, the line is **replaced by the content of the file**, as if you had typed it there. Labels, line numbers and long names of the file apply to the whole program.
- The **path** is in quotation marks and is **relative to the file that contains the line**. Included files may include further files in turn, up to 8 levels deep.
- The line must not carry a line number and must stand alone.
- Lines of the included file without a number are **numbered along**, as if they stood at the place of the `#include` line. With a number they stay as they are.
- Errors point to the **original file and line**, not to the assembled one.

Example with two files (the block with `datei=` is the helper file, the second is the main file):

```basic datei=teile/ausgabe.bas
@zeig:
print "value ="; w
return
```

```basic liste
w = 5
gosub @zeig
end
#include "teile/ausgabe.bas"
```

```text
10 w = 5
20 gosub 40
30 end
40 print "value ="; w
50 return
```

Labels are **a single list of names for the whole program**: `@zeig` from the included file is also known in the main file. So two files must not define the same label (B111).

### Errors when including

| Code | Message | Cause |
|---|---|---|
| B120 | `#include "x": file not found ...` | wrong path, or the file is created only when building (old export path, see below) |
| B121 | `#include "x": nested too deeply or circular` | a file includes itself (through others), or more than 8 levels |

```basic fehler
print "a"
#include "gibtsnicht.bas"
```

```text
main.bas:2: error B120: #include "gibtsnicht.bas": file not found (for exported files: build or export first)
```

## Including media from the editors

Sprites, character sets, screens and songs are created in the editors (see [Sprite editor](help:sprite), [Character set editor](help:charset), [Screen editor](help:screen)). For BASIC they exist as **DATA lines**. You include the **media file itself** with `#include` and read it with `READ`:

```
#include "graphics/hero.vcsprite"
```

You do not have to export anything: when building, VintageCoder converts the medium to DATA lines itself and puts them in place of the `#include` line. For speed, the result is kept in the cache `build/.media-cache/` (a readable copy is called `<name>.data.bas` there); you can delete the folder at any time. The media file stays unchanged, even if you convert the program to labels or numbers (see [Tools](help:basic-tools)).

- A medium is included only **once** per program. A second `#include` of the same medium is skipped by the translator without a message.
- The medium must fit the target system of the build. Otherwise, or if the file is missing or is not a medium, the build reports **B193** with the reason.
- Several media side by side: each gets its label `@<name>:`. How you read them depends on the dialect (see below).
- **Line number as a constant:** For every label `<name>` there is a constant `<name>_line` that is replaced by the line number of the label when numbering. It applies only if at least one medium is included, and not in strings, `REM` and `DATA`. For media made of several parts it is called `<medium>_<part>_line` (for example `font_chars_line`).
- In pure number mode, the line that follows the medium must carry a larger number than the last line of the medium; otherwise the build reports **B100**.
- If the program together with the media is larger than the free memory, **B195** warns (checked for C64: 38911 bytes, VIC-20 without expansion: 3583 bytes, Plus/4 / C16: 12277, 28661 or 60671 bytes depending on the memory; other systems are not checked). Then machine code with `#asm` or fewer DATA lines helps.

You do not have to type the `#include` entry. In the export dialog (Cmd/Ctrl+Shift+E), **Insert as include** inserts the line into the open source. If the format there is **BASIC DATA**, **Copy into source** copies the data into the source, with **Include loader** switched on together with the DATA loader.

![The export dialog over the sprite editor with the file graphics/bit.vcsprite in the format BASIC DATA, the target hello_basic.bas, the switch 'Include loader' (off) and the buttons 'Insert as include' and 'Copy into source'.](bild:basic-medium-include "The export dialog inserts the include line into the source.")

## DATA loader

> **Experimental:** the DATA loader is new and not yet tried on real machines. Check the result in an emulator before you rely on it.

With the addition `loader` you do not have to write a read loop. The build appends an `END`, the loader and the `DATA` lines to the end of the program:

```
GOSUB @load_hero
PRINT "LET'S GO"
END
#include "graphics/hero.vcsprite" loader
```

- **Call:** `GOSUB @load_<name>` loads the data and shows them, in a program with line numbers `GOSUB load_<name>_line`. With `noactivate` the call only loads, and `GOSUB @show_<name>` shows them later.
- **Address:** the memory location is chosen automatically; with `at=$3000` you set it yourself. Each system wants its own alignment; if the address does not fit, **B199** gives the reason. Point at the `#include` line: you see target, protection, free memory, room in the program, loading time and call.
- **Memory protection:** if a target lies in BASIC memory, the loader keeps it free, depending on the system with a lower upper limit, the graphics reservation, `MEM` or `RAMTOP`. So call the loaders **at the start of the program**, before strings are created.
- **Variables:** the loader uses `ZA` and `ZB`, on the Atari also `ZS`. Your own variables of these names (in Commodore BASIC the first two characters count, for example `ZAHL`) are reported with **B200**.
- **DATA pointer:** the build sets it itself; after loading it is back at the start (`RESTORE`), so you read your own `DATA` as usual.
- **Messages:** **B197** (addition not understood), **B198** (not available for this system or kind), **B199** (no room, wrong address, program reaches into the target), **B201** (little free memory).

### What the loader loads on each system

| System | Media | Protection |
| --- | --- | --- |
| C64 (BASIC V2) | sprites (up to eight files), character sets, text screens (40 × 25), tile banks, tracker songs | upper limit (`POKE 56`) |
| C128 (BASIC 7.0) | sprites, character sets, text screens (40 × 25), tile banks | `GRAPHIC 1` |
| Plus/4 and C16 (BASIC 3.5) | character sets, text screens, tile banks | `GRAPHIC 1`, with 16 KB the upper limit |
| VIC-20 (BASIC V2) | character sets (64 characters, only unexpanded or with 3 KB), text screens (22 × 23) | upper limit (`POKE 56`) |
| MEGA65 (BASIC 65) | sprites, character sets, text screens (40 columns), palettes, tile banks, PLAY songs | `MEM` |
| Atari BASIC and Turbo BASIC XL | character sets (128 characters), text screens (40 × 24), one player/missile medium, tile banks | `RAMTOP` (`POKE 106`) |

- **C128:** for multicolor character sets the loader also sets `POKE 216,255`; the editor then leaves the video chip alone.
- **Atari:** the first call may reopen the screen (`GRAPHICS 0`). A later `GRAPHICS` resets character set and players; call `GOSUB @show_<name>` again afterwards.
- **Tile banks:** the loader loads the character set the build composes from the tiles (up to the highest code used) and shows the **first screen** of the bank, finished. The screen must be exactly as wide as the system's text screen and no taller, otherwise the build reports an error; cells without a tile get code 0. If the character set is larger than the system loads (VIC-20: 64 characters) the build stops instead of cutting it. `at=` applies to the character set. Scrolling and further screens are up to your program.
- **Songs:** the build assembles a **tracker song** (C64) together with its player for the chosen place (default `$C000`); `GOSUB @load_<name>` loads it and starts it with `SYS` as a raster interrupt, BASIC keeps running (zero page `$F7`–`$FA`, PAL table; the clock `TI` then runs at frame rate). There is no stop call. A **PLAY song** (MEGA65) is inserted as BASIC lines (`ENVELOPE`, `TEMPO`, `PLAY`) without `DATA`. PLAY songs are BASIC lines without `DATA`; the export dialog creates no loader for them. The loader does not load songs of other systems (**B198**); if a tracker song cannot be assembled for the place, **B199** gives the reason.
- **Not available:** PET. The build reports **B198** there.
- **Tested:** in VICE, Xemu and atari800, not on real machines. The tracker song is tested in VICE up to the running raster interrupt, not the sound itself; the PLAY song only as generated text.
- **Example:** `bit_basic.bas` in the example projects **figur** (C64, C128, MEGA65, Atari).

The export dialog offers the same with the switch **Include loader**; where there is no loader, **Include a read routine** appears there instead (see [Export](help:export)).

### The old way through `build/export`

Formerly the build exported every medium to `build/export/<name>.data.bas`, and you included that file. This still works but is outdated: the build warns with **B194** and names the media file that you should include instead. The command line converts old projects: `vcc migrate includes` shows what would change, and `vcc migrate includes --apply` writes it.

### Structure of the generated DATA lines

- The text begins with a comment line `REM erzeugt von VintageCoder: n Bytes` and the label `@<name>:`. The name is the name of the medium (`hero`, `font`, `title`).
- After that come `DATA` lines with 12 values each, from 0 to 255.
- If a medium consists of several parts, each part has its own label: screens `@<name>_chars:` and `@<name>_attrs:` (characters and colors), songs `@<name>_order:`, `@<name>_patterns:`, `@<name>_ins:`.
- Including turns this into normal program lines: they are numbered like all others, the labels are valid in the whole program.

### Read a sprite

On the C64, a sprite belongs to a 64-byte memory block. Block 13 is at 832 (`$0340`), the pointer for it at 2040:

```basic ausgabe
#include "graphics/hero.vcsprite"
for i = 0 to 63 : read a : poke 832 + i, a : next i
poke 2040, 13
poke 53269, 1
poke 53248, 100 : poke 53249, 100
poke 53287, 1
@ende:
goto @ende
```

```text
hero                     Zeile 20
ende                     Zeile 180
```

`hero.vcsprite` is a sprite file of your project (create it in the sprite editor).

### The order of the DATA lines: C64 and VIC-20

BASIC V2 reads `DATA` **strictly in order** through the whole program. It has no `RESTORE` with a line number. So on the C64 and VIC-20 you include the files **in the order in which you read them**:

```basic
#include "graphics/hero.vcsprite"
#include "graphics/font.vcchar"
for i = 0 to 63 : read a : poke 832 + i, a : next i
for i = 0 to 2047 : read a : poke 12288 + i, a : next i
```

`restore` without a line sets the read pointer back to the **first** `DATA`. With a single asset you need nothing more.

### On C128, Plus/4, MEGA65 and Atari: `restore @name`

These dialects know `RESTORE line`, so the label works too. The order of the files then does not matter:

```basic ausgabe system=c128
#include "graphics/hero.vcsprite"
#include "graphics/font.vcchar"
restore @font
for i = 0 to 7 : read a : print a; : next i
restore @hero
read a
```

```text
font
hero
```

Atari BASIC also knows `restore` with a line, so `restore @name` works there as well:

```basic system=atari8
restore @werte
read a
print a
end
@werte:
data 1, 2, 3
```

Where you write the values (sprite block, character set) depends on the system and is described in the documentation of the target system.

## Machine code in the BASIC program: `#asm`

With `#asm` you add machine code to the BASIC program. The line names an assembler file of the project or opens a block of assembler (formerly the directive was called `#blob`; the old name no longer works and reports **B177** with a pointer to `#asm`). This page is the reference; the introduction with a step-by-step example, an overview per system and a table of errors is in the manual chapter [BASIC in the IDE](kapitel:basic).

```
#asm "player.asm"
#asm "player.asm" with "music/tune.vcsong"
```

When building, VintageCoder translates the file with the assembler and puts the code like this:

The assembler file needs a start address, usually `.org asm_base`: the build sets this address to suit the system. Without `.org` the assembler reports **E300**.

- **Commodore (C64, VIC-20, C128, Plus/4, C16):** behind the BASIC text in the program. Its address depends on the length of the program; the build calculates it and repeats this until it is stable (at most eight passes, otherwise **B177**).
- **MEGA65 and Atari:** as **DATA lines** from the label `@asm_data`. The program loads them itself to the fixed address (`RESTORE @asm_data`, then read). On the Atari, the code sits below `$A000` at a page boundary. On the MEGA65 it sits from `$1800` (1792 bytes); a larger program sets a fixed `.org` in `$8000`–`$BFFF`.

In the program text you name the labels of the assembler code with the prefix `asm.`, for example `SYS asm.start`. The build inserts the decimal address (not in strings, after `REM` and in `DATA`). There are also `asm.base_addr` (start of the code) and `asm.base_page` (the page, for example for `POKE 106` on the Atari). If your code sets a fixed `.org`, both name that address.

**Atari:** a routine that BASIC calls with `USR` must first `pla` the argument count from the stack (even without arguments), otherwise the machine crashes at the `rts`.

```
#asm "player.asm"
sys asm.start
```

With `with` you pass further files, for example a song; the names go unchanged to the assembler, which resolves a medium itself (see [Assembler directives](help:asm-directives)).

Several `#asm` lines are allowed. The build places the files one after the other in the order of the lines. All their labels are available as `asm.label`; if a label has the same name in two files, the first one wins. An `#asm` line in a file brought in with `#include` applies to the whole program.

### Programs with names: `as name`

With `as` you give a program a name. It then has its own namespace and its own loader:

```
#asm "movesprite.asm" as movesprite
#asm "player.asm" with "music/tune.vcsong" as player
GOSUB @asm_movesprite
GOSUB @asm_player
SYS asm.movesprite.links
SYS asm.player.play
```

- **Labels:** `asm.name.label`. The same label in different programs does not clash. There are also `asm.name.base_addr` and `asm.name.base_page`. Programs without a name keep `asm.label`; you can mix both.
- **Loader:** `GOSUB @asm_name` calls the loader, once is enough. On **Commodore** the code is already in memory after loading, so the call does nothing (so the same program runs everywhere). On **MEGA65** and **Atari** the loader reads the program's DATA lines (`@asm_name_data`) into memory. On the MEGA65 it starts with `BANK 0`, which stays set afterwards.
- **What the build adds for this:** an `END` after the program text (so the program does not run into a loader), then one loader per program. It uses the variables `ZA`, `ZN`, `ZI` and `ZB` (on the C64 with `data` also `ZS$`) and resets the DATA pointers with `RESTORE`; read your own DATA lines afterwards with a `RESTORE @label` of your own.
- **Names:** letters, digits and `_`, not starting with a digit, case does not matter. Each name only once; otherwise the build reports **B177**.

### Code as DATA lines on the C64: `data`

On the C64 the code otherwise sits invisibly behind the BASIC text. With `data` after the line it goes into the program as **DATA lines**, and a loader writes it into memory at startup. This way you see it in the listing and can change it later on the real computer:

```
#asm "rahmen.asm" as rahmen data
GOSUB @asm_rahmen
SYS asm.rahmen.setzen
```

- **Place:** at the very top of BASIC memory, below `$A000` on a page boundary. The build calculates the address from the size of the code.
- **Loader:** `GOSUB @asm_name` first lowers the top of BASIC memory (`$37/$38`) and the string pointer (`$33/$34`) so that variables and strings do not overwrite the code. Then it reads the DATA lines. Call it **at the start of the program**, before the program creates strings. It does not use `CLR`, so `GOSUB` and `RETURN` stay intact. Because BASIC V2 has no `RESTORE line`, it finds its data by a string used as a marker in the first DATA element; at the end it runs `RESTORE`, so your program reads its own DATA lines from the start again.
- **Several programs:** as soon as one `#asm` line carries `data`, all programs of the file go into the program as DATA lines; they lie next to each other below `$A000`.
- **Programs without a name** (`#asm "file.asm" data`) get no loader, only the DATA lines from `@asm_data`; you load them yourself and lower the top of memory with `asm.base_page`.
- **Systems:** in this version C64, MEGA65 and Atari know `data`. On MEGA65 and Atari it changes nothing (DATA lines are the normal case there). C128, Plus/4, C16 and VIC-20 report **B177** (not supported yet).

### Assembler directly in the text: `#asm name` … `#endasm`

Instead of pointing to a file you write the assembler code in a block. The name is mandatory and works as with `as name`:

```
#asm rahmen
setzen: lda farbe
        sta $d020
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
POKE asm.rahmen.farbe, 5
SYS asm.rahmen.setzen
```

- The VintageCoder assembler applies inside the block. The build puts a `.org asm_base` in front itself; you do not need it.
- The block understands `data` as well: `#asm rahmen data`.
- The build is the same as with the file form. Errors in the block report the line in the BASIC text.
- **In the editor** the block is assembler: colours, formatter (columns for label, instruction and comment), cards (instructions with the addressing modes of the processor, directives, numbers, labels of the block) and folding apply there; renumbering and the conversion between line numbers and labels leave the block untouched.
- Errors: **B177** reports a missing or invalid name and a missing `#endasm`.

### Checking for conflicts

On C64 (with `data`), MEGA65 and Atari the build checks where the code lies. The standard method places it correctly itself. A fixed `.org` in the code is allowed if it lies in the free memory of the system:

| System | allowed for code as DATA lines |
|---|---|
| C64 | `$0334`–`$03FF` (cassette buffer), `$0801`–`$9FFF`, `$C000`–`$CFFF` |
| MEGA65 | `$1800`–`$1EFF` (default place, 1792 bytes), `$8000`–`$BFFF` (bank 0) |
| Atari | `$0600`–`$06FF`, `$4000`–`$9FFF` |

If the code lies elsewhere (screen, I/O, ROM, zero page, stack) or overlaps another program, the build reports **B114** with the address and the allowed areas. If the BASIC text reaches the code, it reports **B177** on C64 (with `data`) and MEGA65; this check does not take place on the Atari. With a fixed `.org` below the calculated address (C64 with `data`) the loader lowers the top of memory down to it.

Errors: **B177** reports a wrong spelling (expected is `#asm "datei.asm" [with "song.asm"] [as name] [data]`), a label `asm.name` that the code does not define, a program together with code that is too large (it ends above the memory) and code that does not fit below `$A000` on the Atari. **B173** reports that the line numbers in number mode are not enough for the DATA lines of the code. **B195** warns if the program does not fit into the free memory.

![The code editor with the BASIC file test.bas, which contains lines with #define, #if, #else, #endif and #asm with the file code.asm. The cursor in the last line is behind the directive #asm code.asm that was just typed.](bild:basic-asm-direktive "The #asm directive includes an assembler file in the BASIC program.")

There are also two older ways:

1. **`DATA` + `POKE` + `SYS`.** The bytes of the code are `DATA`, the program writes them to a free address and calls it. An example for the C64: the code `lda #0 : sta $d020 : rts` consists of the bytes `A9 00 8D 20 D0 60` (169, 0, 141, 32, 208, 96) and sits at 49152 (`$C000`):

```basic liste
for i = 0 to 5 : read b : poke 49152 + i, b : next i
sys 49152
data 169, 0, 141, 32, 208, 96
```

```text
10 for i = 0 to 5 : read b : poke 49152 + i, b : next i
20 sys 49152
30 data 169, 0, 141, 32, 208, 96
```

   You can get the bytes with the assembler (`vcc asm code.asm --format bin`) and transfer them into `DATA` lines. On the Atari you call with `USR(address)`.

2. **Two programs.** The machine code comes as a program of its own (assembler source in the project) on the same disk; the BASIC program loads it with `LOAD "name",8,1` and starts it with `SYS`. See [Disks](help:disks).

And the other way round: the assembler program itself carries a BASIC line `SYS` (`.basicstub`, see [Assembler directives](help:asm-directives)), and BASIC parts are converted to assembler with [basic2asm](help:basic-tools).

With the older ways, make sure the code does **not** sit in the BASIC program area or in the variables (C64: `$0801` to the end of the program plus variables). Free areas on the C64 are, for example, `$C000`-`$CFFF` or the cassette buffer from `$033C` (828).

## Comments and empty lines

- `; text` at the **start of a line** is a comment that does not go into the program. A `;` in the middle of a line is not a comment (in `PRINT` it is the attach character).
- `rem text` stays in the program and uses memory. The translator leaves the text unchanged, so `rem` may also contain special characters.
- Empty lines are skipped.
- The apostrophe `'` is a comment character only in Turbo BASIC XL (see [Dialects](help:basic-dialects)).
