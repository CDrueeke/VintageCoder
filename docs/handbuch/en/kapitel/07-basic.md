---
id: basic
titel: BASIC in the IDE
reihenfolge: 7
stufe: Beginner
zeit: 30 minutes
siehe_auch: [assembler, editor, bauen-starten]
referenz: [basic, basic-labels, basic-names, basic-dialects, basic-directives, basic-tools, turbo-disk]
teil: Part II: Programming
i18n_status: maschinell
i18n_quelle: 72af9d87c9c9
---

# BASIC in the IDE

**Goal:** You write a BASIC program for your retro computer without assigning line numbers. You jump with names instead of numbers, use long variable names, choose the right BASIC dialect and, if needed, turn a BASIC program into assembler.

## What you need

- A project with the **BASIC** template, see [Your first project](kapitel:erstes-projekt), or a new file with the extension `.bas` in an existing project (right-click in the project tree or the button **New file** above the tree, in the dialog "New file" the type **BASIC (.bas)**).
- A BASIC project has no dialect of its own to set: The BASIC automatically follows the **target system** of your project.

## Overview

### BASIC stays BASIC

In VintageCoder, you write BASIC **in the original dialect of the target system**: BASIC V2 on the C64 and VIC-20, BASIC 7.0 on the C128, BASIC 3.5 on the Plus/4, BASIC 65 on the MEGA65, Atari BASIC (or Turbo BASIC XL) on the Atari. There is no language of its own and there are no new commands. What the computer understands, you may write, and the built program is what the computer itself would have made of your text.

The conveniences concern only the **surroundings**:

- You do **not** have to assign **line numbers**.
- You jump with **names** instead of numbers.
- You may use **long variable names**.
- You can include **sprites, character sets and songs** from the editors as `DATA` lines.
- You convert a program between line numbers and labels with a dialog and renumber it.

## Step by step: my first BASIC program

1. In your project, open the BASIC file (with the template, `main.bas`). Replace the content with:

```basic
; My first program
print "{clr}hello world"
sum = 0
for i = 1 to 10
  sum = sum + i
next i
print "sum ="; sum
@done:
goto @done
```

2. Press **F5** (Run start program; this applies if the BASIC file is the start program of the project, as with the template). VintageCoder builds the program and runs it in the emulator. On the C64, "HELLO WORLD" and "SUM = 55" appear.

Line by line:

- `; My first program` is a **comment** for you. A semicolon at the start of a line makes the line a comment. It does not go into the program and costs neither memory nor time.
- `print "{clr}hello world"` prints text. In curly brackets are **control characters**: `{clr}` clears the screen. Text written in lowercase appears as uppercase on the C64; this is the normal display.
- `sum = 0` assigns the value 0 to a **variable** (a named place in memory for a number).
- `for i = 1 to 10` ... `next i` is a counting loop: `i` runs from 1 to 10. You may indent the lines in between; the translator removes the indentation.
- `print "sum ="; sum` prints text and number together.
- `@done:` is a **jump label**. `goto @done` jumps there; here the program jumps to itself and stops, so that the output stays on the screen.

> **Info:** In the source texts of this chapter, the lines have **no number**. When building, each line automatically gets the next number (10, 20, 30 ...); comment lines and empty lines get none. The built program looks like this:

```text
10 print "{clr}hello world"
20 su = 0
30 for i = 1 to 10
40 su = su + i
50 next i
60 print "sum ="; su
70 goto 70
```

The variable `sum` has become `su`: the C64 tells names apart only by their first two characters, so VintageCoder converts long names to short names (see the section "Long variable names"). The text in quotation marks stays as it is.

> **Caution:** The translator does **not check syntax**. It turns your text into the commands of the dialect, but it does not understand the sentences. A typing error like `x = 5 +` builds without a message, and the computer reports the error only when running (`?SYNTAX ERROR IN 10`). So always try your program in the emulator.

## Jump labels instead of line numbers

In classic BASIC, you jump with `GOTO 100`. Then you have to remember line numbers and cannot insert anything without changing numbers. In VintageCoder, you give the target line a **name**:

```basic
; Counts from 1 to 5, with a jump label instead of a line number
print "{clr}"
n = 1
@loop:
print "number"; n
n = n + 1
if n <= 5 then goto @loop
@done:
goto @done
```

- A label begins with `@` and, in its definition, ends with a **colon** (`@loop:`). The line contains nothing else; the label applies to the next statement.
- `goto @loop` (and likewise `gosub @name`, `then @name`) jumps to the label.
- When building, VintageCoder replaces `@loop` with the line number. The built program looks like this:

```text
10 print "{clr}"
20 n = 1
30 print "number"; n
40 n = n + 1
50 if n <= 5 then goto 30
60 goto 60
```

Which line a label got (`@loop = line 30`), you can see in the built program; it is stored as text in `build/<name>.classic.txt`. If you do want to number a line yourself, write the number in front as usual; you can mix both.

![The BASIC source hello_basic.bas without line numbers: explanatory comments at the top, the lines #numbering, #longnames and #define, and further down the label @neu.](bild:basic-marken "Labels (@name) in the source; the build assigns the line numbers.")

If you already have a program with line numbers, or want line numbers again to pass the program on, you convert it. How this works is described further down in the section "Converting: labels, numbers, renumbering".

## Long variable names

On the C64, VIC-20, C128, Plus/4 and MEGA65, the BASIC tells variable names apart only by the **first two characters**. There, `punkte` and `punkt` would be the **same** variable, namely `PU`. This error is sneaky, because the program runs and only calculates wrongly. In addition: The BASIC recognizes commands in the middle of a word. In `total` there is `TO`, in `score` there is `OR`, in `form` there is `FOR`; the device then reports `?SYNTAX ERROR`.

VintageCoder takes care of both: long, meaningful names work **by themselves**. When building, the translator converts them to short names and makes sure that no names collide and no keywords appear:

```basic
; Two different variables, although they begin the same
punkte = 10
punkt = 5
print "{clr}punkte ="; punkte
print "punkt ="; punkt
@done:
goto @done
```

When building, VintageCoder reports a warning (in the **Problems** tab of the tray below the editor) and stores the assignment:

```text
Long names -> short names:
  punkte                     ->  PU         (number)
  punkt                      ->  PN         (number)
```

The warning (W313) only says: The two names differ only after the first two characters, and VintageCoder has separated them for you. The built program uses `PU` and `PN`. The assignment table is also stored as a file in the folder `build/` (`....vars.txt`).

![The BASIC source punkte.bas with long variable names such as zaehler% and punkte; the comment at the top explains which short names the build makes of them.](bild:basic-langenamen "Long names in the source; the build creates unique short names.")

### When the conversion applies

The conversion applies automatically if both are true:

- At least one name is longer than two characters or contains `_`.
- No command sticks to a name or a number.

If a command sticks anywhere, as in `FORI=1TO3` or `GOTO100`, VintageCoder takes the program for classic BASIC and leaves **all** names as they are. If such a program contains long names, the build warns with **B169** and names the place. Then put spaces around the commands. Programs with `TIME` or `STATUS` also count as classic.

With the line `#longnames` you force the conversion. Only names that receive a value somewhere are renamed (`name =`, `FOR`, `DIM`, `INPUT`, `READ`, `GET`, `DEF FN`). A name without such a place stays, and the build warns with **B179**; often a typing error is behind it. On the **Atari**, all characters of a name count; there, only the underscore is replaced. All details are in the help page [BASIC: long variable names](hilfe:basic-names).

## Hex and binary numbers

You may write numbers in the source text in hexadecimal (`$D020`) and binary (`%00001110`): `poke $d020,%00001110`. When building, this becomes what the dialect understands (`poke 53280,14`); the notation does not change the program. In strings and after `rem`, everything stays as it is; in `data` lines, complete numbers are converted. `a$` and `a%` are still variable names. As a jump target (`goto $0100`), they are not allowed: use a label.

In the editor, hex, binary and decimal have their own colors. If you hold Alt (Mac: Option) and rest the mouse over a number for a moment, a card shows all notations and, for addresses, the chip register with name, access and meaning of the bits. If the number stands after `poke`, the card also splits the value into its bit fields. The menu **Edit** also has the **number tools** (conversion with a bit editor) and the **hex suggestions**: they list decimal addresses of known registers in the open BASIC file and write the ticked ones as `$D020`. The help page [BASIC](hilfe:basic) describes the BASIC as a whole.

## Help for a command

Hold Alt (Mac: Option) and rest the mouse briefly on a BASIC word and a card shows syntax, explanation, example and the dialects that know the word. It follows the dialect of the file; a command of another dialect is named as such. **F1** looks up the word under the cursor in the help.

## Directives in BASIC

A **directive** is an instruction to the translator, not to the device. It stands alone on a line, begins with `#` and has no line number. It costs neither memory nor run time.

| Line | Effect |
|---|---|
| `#include "path"` | inserts a file or a medium at this place (see below) |
| `#longnames` | forces the conversion of long variable names (otherwise it applies by itself, see above) |
| `#define NAME value` | from there on, replaces every whole word `NAME` with `value` (a constant without a variable, without parameters) |
| `#if SYSTEM_C64` ... `#else` ... `#endif` | conditional translation by target system (`SYSTEM_` and the identifier in capital letters), by a defined name or negated with `!` |
| `#dialect identifier` | chooses the dialect of this file |
| `#numbering start=10 step=10` | start and step of the line numbers for this file |
| `#asm "file.asm"` or `#asm name` ... `#endasm` | includes machine code (see below) |

```basic
#define RAHMEN 53280
#if SYSTEM_C64
poke RAHMEN, 2
#endif
```

After building, `poke 53280, 2` stands there. The translator does not know other `#` lines; it treats them as an ordinary BASIC line, and the device reports a syntax error when running.

## Converting: labels, numbers, renumbering

A BASIC program has either line numbers or labels, and you can switch from one to the other at any time. Three commands do this, each with a dialog and a preview:

- **BASIC: Convert to labels ...** replaces line numbers and the jump targets behind them with labels (`@name`). Names that you assigned yourself are kept. VintageCoder derives new names from comments and marks them with a marker line.
- **BASIC: Convert to line numbers ...** assigns line numbers by start and step and replaces the labels in the jump targets with numbers. The names stay in marker lines (`;@name`), so you can convert back to labels later.
- **BASIC: Renumber ...** assigns the line numbers anew by start and step and adjusts all jump targets. If you select a block first, only that block is renumbered.

You find the commands in the menu **Edit > Numbers and BASIC**, in the right-click menu of a BASIC file and in the command palette. They work in a BASIC file of the project; in an unnamed tab, VintageCoder reports "This only works in a BASIC file of the project."

### Step by step: convert a program to numbers

1. Open the `.bas` file and choose **Edit > Numbers and BASIC > BASIC: Convert to line numbers ...**. The dialog opens and calculates a preview right away.
2. At the top is the **mode** of the program: line numbers, labels, mixed or not yet determined. When converting, there is a short explanation above it and start and step next to it, for example "Start 10, step 10".
3. If the program includes other BASIC files, there is the check box **Convert included files too** with the number of files. Included media are only shown in the dialog ("they are not changed").
4. For **Renumber**, the section **Numbering and range** has the fields **Start**, **Step**, **From** and **To**. Start and step are filled in with the values of the project or of the `#numbering` line; what you enter here applies to this run only and is not saved. If you have selected lines in the editor, **From** and **To** hold the first and last line number of the block and **Start** its current first number. If **From** and **To** are empty, the whole program is renumbered; one of them alone is not enough. The new numbers of a block have to fit between the line before and the line after it. If they do not, the dialog names the line in the way (B161) and changes nothing; VintageCoder never reorders lines.
5. Under **Messages** are warnings and errors of the converter with code and line. The **Preview** lists each changed line with its old and new version and sums up: "n lines change, k new labels", or "Nothing to change."
6. Click **Apply**. The change is a single step for Undo (Cmd/Ctrl+Z) in this file. With **Cancel**, you close the dialog without changing anything.

![The 'Code' tab with test.bas and above it the dialog 'Convert to line numbers'. It explains the step, shows mode 'labels', start 10 and step 10, and a preview of seven lines, old on the left and new on the right. At the bottom the buttons 'Cancel' and 'Apply'.](bild:basic-umwandeln-dialog "The 'Convert to line numbers' dialog with a preview of the changed lines.")

> **Caution:** If an included file that is converted too has unsaved changes, VintageCoder stops and names the file: Save it first, or switch off **Convert included files too**. VintageCoder writes included files directly; their Undo then does not apply across tabs. If the text changes while the dialog is open, it calculates the preview again.

You set start and step for building on the page **Settings** in the area **Project**, in the card **BASIC** (section **Line numbers**, button **Save**). There you also find **Build compact**, **Omit REM when building**, the **Syntax check when building** and the **Disabled messages**. A line `#numbering start=... step=...` in the file takes precedence over these values.

**Omit REM when building** (off by default) does not put REM comments into the built program; the source stays unchanged. `REM` after statements is removed together with the colon, lines with `REM` only are dropped. If such a line is a jump target (`GOTO`, `GOSUB`, `THEN`, `RESTORE`, `TRAP` and so on), it stays as an empty `REM`, so no jump goes nowhere. If an Atari or Turbo-BASIC XL program calculates a jump target (`GOTO X*10`), all lines with `REM` only stay as empty `REM`. Strings and `DATA` stay unchanged. Do not turn the option on if your program reads the text of a `REM` line, such as machine code in `REM` lines. On the command line it is `--strip-rem`.

## Dialects: which BASIC is it?

The target system of the project decides the dialect:

| System | Dialect | Program start | Result |
|---|---|---|---|
| C64 | BASIC V2 | `$0801` | `.prg` |
| VIC-20 | BASIC V2 | depends on the memory expansion | `.prg` |
| C128 | BASIC 7.0 | `$1C01` | `.prg` |
| Plus/4 | BASIC 3.5 | `$1001` | `.prg` |
| MEGA65 | BASIC 65 | `$2001` | `.prg` |
| Atari 8-bit | Atari BASIC or Turbo BASIC XL | in SAVE format | `.bas` |

You choose the dialect of your start program on the page **Settings** in the area **Project**, in the card **System and start**, field **Dialect** (**Automatic** or a dialect that fits the target system). It is stored in the project file (`.vcprj`) in the entry `dialect`; without an entry, the default of the target system applies. This is what choosing Turbo BASIC XL on the Atari looks like:

```text
{ "targets": ["atari8"], "kind": "basic", "dialect": "turbo_basic_xl", "files": ["balken.tur"] }
```

For a single file, including another program with a different dialect, a line `#dialect <identifier>` at the start of the file applies.

> **Caution:** If you choose the wrong dialect, the build stays **without a message**. A command that the dialect does not know is simply translated as a string of letters, that is, like a variable name. An example: `GRAPHIC 1,1` builds in a C64 project, because `GRAPHIC` is not a command for BASIC V2 (other dialects like BASIC 7.0 know it). You notice it only in the emulator. So check that the right dialect is set (area **Project**, page **Settings**, card **System and start**, field **Dialect**).

Some rules that you should remember:

- **Uppercase and lowercase:** You may write commands and names in lowercase, uppercase or mixed. Inside quotation marks, it matters: On the C64, **lowercase letters appear as uppercase**, **uppercase letters as graphics characters**. If you want uppercase on the screen, write the text in **lowercase**.
- **Warning B202:** For uppercase letters in a string, the editor and the build warn (C64, C128, VIC-20, Plus/4, C16); **Quick fix** (Cmd/Ctrl+.) converts them to lowercase. If your program switches to lowercase/uppercase itself (`{lower}`, `CHR$(14)`, `POKE 53272,23`), the warning is dropped. You can disable it like the other messages with `B202`.
- **German umlauts** (a, o, u with two dots) and the sharp s do not exist in the character set of the C64. A `print` with such a letter in the text leads to the error B100: *character '...' has no PETSCII equivalent* (the message names the letter).
- **Control characters** you write in curly brackets: `{clr}`, `{home}`, `{wht}` (white), `{down*3}` (cursor down three times). `{$93}` for any byte also works. The names differ for each system; they are in the help page [BASIC: dialects and target systems](hilfe:basic-dialects).
- **Several statements** in one line are separated by `:`.
- **The question mark** `?` is the abbreviation for `print`.

## Run Turbo BASIC XL

Turbo BASIC XL runs on the Atari from a **disk** that you must own yourself. Turbo BASIC XL is not part of VintageCoder and must be provided by the user. Select a disk from a source you may use. There is no telemetry: the disk is not transmitted anywhere and stays only on your computer.

### Step by step: provide the disk and run

1. Open a project with the BASIC dialect **Turbo BASIC XL**.
2. Press **F5**. Without a disk, the banner "This project needs a Turbo BASIC XL disk. It is not part of VintageCoder." appears above the editor. Click **Provide ...**. You get the same through **Project > Provide Turbo BASIC XL disk ...**, through the card **Turbo BASIC XL** on the page **Output** in the area **Project** or through the command palette.
3. In the assistant, at step **1 · Choose file**, click **Choose file ...** and look for your disk (a disk image, `.atr`). It is best to work with a **copy**; the original stays unchanged in any case.
4. Step **2 · Check** shows, for example, "Turbo BASIC XL 1.5 recognized" and the free sectors. If the file does not look like Turbo BASIC XL, the assistant asks "This does not look like Turbo BASIC XL. Use it anyway?" You choose **Yes, use it anyway** or **No, choose another file**.
5. At step **3 · Copy**, you decide about **reducing**: **Yes, reduce in the project copy** or **Do not reduce**. On the original disk only about 12.9 KB are free; reduced (only the copy in the project, to `DOS.SYS`, `DUP.SYS`, `AUTORUN.SYS`) it is about 60 KB. If you do not reduce, programs that are too large report the error only when building.
6. Click **Copy**. The copy is then in `turbo/`, the project tree marks it as "Disk (user)", and `turbo/*.atr` is listed in the `.gitignore`. The window reports "Done" with the number of free sectors.
7. Press **F5**. VintageCoder builds `build/<name>.atr` (your program as `AUTORUN.BAS`) and boots it in the atari800 emulator. At the end of the program, Turbo BASIC XL shows `READY` and waits for input.

![The dialog 'Provide Turbo BASIC disk' with a note on where the disk comes from, the step '1 - Choose file' with the button 'Choose file ...' and the buttons 'Cancel' and 'Copy'.](bild:turbo-diskette-assistent "The dialog provides the Turbo BASIC XL disk for the project.")

The card **Turbo BASIC XL** (area **Project**, page **Output**) shows the state ("Disk ready" or "Disk missing"), the copy in the project, the free sectors and the files on the disk. With the buttons **Replace ...**, **Check**, **Reduce ...** and **Open in the Disk Editor**, you maintain the copy. The field **Program name on the disk** is a name like `AUTORUN.BAS`; Turbo BASIC XL starts only this name by itself. Under **Additional files on the disk**, you enter one source from the project per line, optionally with a name on the disk (`daten/hallo.dat:HALLO.DAT`). **Save** applies the changes. The status bar shows "Turbo disk: ..." with the free sectors.

> **Info:** **Debugging** is not yet possible for Turbo BASIC programs; the command reports this. More, including space, additional files and error messages, is on the help page [Turbo BASIC XL: disk](hilfe:turbo-disk).

## Including media from the editors

You draw sprites, character sets, screens and songs in the editors (see [Graphics and sound overview](kapitel:grafik-ueberblick)). For BASIC, you include the **media file** itself: When building, VintageCoder turns it into `DATA` lines that you read with `READ`.

```
#include "graphics/hero.vcsprite"
```

- The generated lines begin with a label `@name:` (the name of the medium). If a medium has several parts, each part has its label.
- The lines have no numbers of their own; they are numbered along at the place of the `#include` line.
- A medium is included only once per program; VintageCoder skips a second `#include` of the same medium without a message.
- If the translator does not find the medium or cannot output it as `DATA`, it reports **B193**. An old path `build/export/...` keeps working but is objected to with **B194**. If the program with its data becomes larger than the free memory, it reports **B195** (C64: 38911 bytes, VIC-20 without expansion: 3583 bytes, Plus/4: 60671 bytes).
- When converting (see above), VintageCoder reads included media along but never writes them back.
- There is no `.incbin` in BASIC; VintageCoder refuses binary files there.

A complete example with a sprite is in the help page [BASIC: directives, files and assets](hilfe:basic-directives). Important on the C64: BASIC V2 reads `DATA` **strictly in order**. So include the media in the order in which you read them. VintageCoder reports several media together with `RESTORE @name` on the C64 and VIC-20 with **B196**; on C128, Plus/4, MEGA65 and Atari, `RESTORE @name` works.

### DATA loader: no read loop of your own

> **Experimental:** the DATA loader is new and not yet tried on real machines. Check the result in an emulator before you rely on it.

With the addition `loader` you do not have to write `READ` and `POKE` yourself. The build appends an `END`, the loader and the `DATA` lines to the end of the program:

```
GOSUB @load_hero
PRINT "LET'S GO"
END
#include "graphics/hero.vcsprite" loader
```

`GOSUB @load_<name>` loads the data and shows them. With `noactivate` the call only loads, and `GOSUB @show_<name>` shows them later; with `at=$3000` you choose the address yourself. Call the loaders **at the start of the program**: they keep the memory for the data free before strings are created.

| System | The loader loads |
| --- | --- |
| C64, C128 | sprites, character sets, text screens, tile banks (C64 also tracker songs) |
| Plus/4, C16 | character sets, text screens, tile banks |
| VIC-20 | text screens; character sets (64 characters) only unexpanded or with 3 KB |
| MEGA65 | sprites, character sets, text screens (40 columns), palettes, tile banks, PLAY songs |
| Atari BASIC, Turbo BASIC XL | character sets, text screens, one player/missile medium, tile banks |

For a tile bank the loader loads the composed character set and shows the first screen of the bank. It starts a tracker song on the C64 as a raster interrupt while BASIC keeps running; VintageCoder has not yet checked the sound. PLAY songs (MEGA65) are BASIC lines without `DATA`; the export dialog creates no loader for them.

A finished example is `bit_basic.bas` in the example projects **figur** (C64, C128, MEGA65, Atari). There is no loader for the PET. All rules, messages (**B197** to **B201**) and the differences between the systems are on the help page [BASIC: directives, files and assets](hilfe:basic-directives).

In the export dialog, with the format **BASIC DATA** the switch **Include loader** adds the loader; the **Memory use** card then shows the target, the protection, the memory that stays free, the size of the program, the loading time and the call.

![The export dialog for graphics/bit.vcsprite in the format BASIC DATA: name and target in the source, the switches 'Include loader' and 'Activate right away' with the note 'experimental', the memory location choice (Automatic) and the 'Memory use' card with target $3F00-$3FFF, protection $3F00, free afterwards 12,650 bytes, program +1,146 bytes, loading time about 2 s and call GOSUB @load_bit. The generated BASIC text is on the right.](bild:export-data-loader "With 'Include loader' the export dialog shows the memory use and the call of the loader.")

## Machine code in BASIC: `#asm`

BASIC is convenient, but in some places it is too slow: when moving large blocks of memory, when playing music or when something has to happen in step with the screen. With `#asm` you write exactly that part in assembler (VCASM), and the rest stays BASIC. VintageCoder translates the assembler when building, puts the machine code in a suitable place and inserts the addresses into your BASIC. You calculate no address and type no `DATA` numbers.

This way is meant for a program that stays BASIC at its core. If you want the whole program as machine code, you convert it (next section).

### The two forms: file or block

You give the assembler in one of two ways. Both lead to the same result, and you may mix them in one program.

| Form | Spelling | Meant for |
|---|---|---|
| **File** | `#asm "file.asm" [with "song.asm"] [as name] [data]` | longer routines that you maintain separately or use in several programs |
| **Block** | `#asm name [data]` ... `#endasm` | short routines that you want to see next to the BASIC (inline assembler) |

The square brackets mean "may be left out"; you do not type them.

- **Name:** letters, digits and underscore, no digit at the start. Upper and lower case do not matter, and each name may occur only once. A block always has a name; for a file you assign it with `as`.
- **Start of the code:** An assembler file must begin with `.org asm_base`. `asm_base` is the address that VintageCoder assigns to this program. In a block, the build puts this line in front by itself.
- **`with "song.asm"`** (file form only) gives the program a second source, for example a song for a player; a medium like `music/tune.vcsong` is also possible. The assembler file includes it with `.include "{song_file}"`.
- **`data`** states that the code goes into the program as `DATA` lines (see below).
- Inside a block, the coloring, the formatter, the folding and the cards of the assembler apply. Errors in the block appear while you type, with the line number of the BASIC file. The converting and renumbering commands leave the block unchanged.

### Calling labels

Every label of the machine code is available in BASIC as a number. When building, VintageCoder replaces the expression with the address, so the finished program contains only the number.

| In BASIC | Meaning |
|---|---|
| `asm.name.label` | address of a label in the program `name` |
| `asm.label` | address of a label in a program without a name (if a label occurs more than once, the first one counts) |
| `asm.name.base_addr` | the address where the code starts (the assigned one, or that of your fixed `.org`) |
| `asm.name.base_page` | its page (address divided by 256), for `POKE 106` on the Atari |

Without a name, the middle part is dropped (`asm.base_addr`). Nothing is replaced in strings, in `rem` and in `data` lines.

You call the routine like any machine code: on Commodore systems with `SYS asm.name.label`, on the Atari with `X=USR(asm.name.label)`. For every named program the build also creates a **loader**. You call it once at the start of your program with `GOSUB @asm_name`. It brings the code to its place; where the code is already there after loading, it returns immediately.

### Step by step: changing colors with two routines

This program for the C64 runs the border and the background through all 16 colors. Two small routines set the colors; BASIC passes the color value with `POKE` into a data byte of the routine. It is the supplied example `examples/en/c64/asm_block`, here without the explanatory header comment.

1. Create a BASIC project for the C64 and replace the content of `main.bas` with:

```basic
#asm rahmen data
; routine "rahmen": color value from the data byte to $D020
setzen: lda farbe
        sta $D020
        rts
farbe:  .byte 0
#endasm
#asm grund data
; routine "grund": color value from the data byte to $D021
setzen: lda farbe
        sta $D021
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
```

2. Press **F7** (build). *Expected:* The output names address and size of each program: `rahmen` lies at `$9F00` (8 bytes), `grund` right behind it at `$9F08`.
3. Press **F5**. *Expected:* Border and background keep changing color.

The built program is stored as text in `build/<name>.classic.txt`. It looks like this:

```text
10 gosub 120
20 gosub 210
30 for f = 0 to 15
40 poke 40711, f
50 sys 40704
60 poke 40719, 15 - f
70 sys 40712
80 for w = 1 to 150 : next w
90 next f
100 goto 30
110 end
120 if peek(56)>159 then poke 56,159: poke 52,159: poke 55,0: poke 51,0
130 restore
140 read zs$: if zs$<>"@asm_rahmen" then goto 140
150 read za: if za=0 then restore: return
160 read zn: for zi=0 to zn-1: read zb: poke za+zi,zb: next zi: goto 150
170 data "@asm_rahmen"
180 data 40704,8
190 data 173,7,159,141,32,208,96,0
200 data 0
210 if peek(56)>159 then poke 56,159: poke 52,159: poke 55,0: poke 51,0
220 restore
230 read zs$: if zs$<>"@asm_grund" then goto 230
240 read za: if za=0 then restore: return
250 read zn: for zi=0 to zn-1: read zb: poke za+zi,zb: next zi: goto 240
260 data "@asm_grund"
270 data 40712,8
280 data 173,15,159,141,33,208,96,0
290 data 0
```

| Lines | What is there |
|---|---|
| 10 to 100 | your BASIC; `asm.rahmen.farbe` has become `40711`, `asm.rahmen.setzen` has become `40704` |
| 110 | an `END` that the build inserts so that the program does not run into the loaders |
| 120 to 160 | the loader of `rahmen`: it lowers the top of BASIC memory below the code, looks for its data and writes them into memory |
| 170 to 200 | the code of `rahmen`: first address and count, then the bytes (at most 16 per line), a `0` at the end |
| 210 to 290 | the same for `grund` |

### The same task with files

The second example, `examples/en/c64/asm_im_basic`, solves the same task with two assembler files. The file `rahmen.asm` (here without the header comment) begins with `.org asm_base`:

```asm
.org asm_base

setzen:                  ; called from BASIC with SYS
        lda farbe
        sta $D020            ; VIC-II: border color
        rts

farbe:  .byte 0          ; data byte: BASIC writes it with POKE asm.rahmen.farbe,value
```

`grund.asm` looks the same and writes to `$D021`. In BASIC, two lines replace the two blocks; everything from `GOSUB @asm_rahmen` on stays the same:

```basic
#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
```

This example does without `data`. On the C64, the machine code then lies invisibly **behind the BASIC text** in the `.prg` file and is in its place as soon as the program is loaded. Both loaders consist only of `RETURN`.

### Atari: `pla` first

On the Atari, BASIC calls machine code with `USR` and puts the **number of arguments on the stack**, even if you give none. Every routine called this way must first fetch this value with `pla`. Without the `pla`, `rts` returns to a wrong address and the computer crashes.

In addition, you protect the code from screen memory with `POKE 106`, and you do it **before** `GRAPHICS 0`. This is how it looks in `examples/en/atari/asm_block` (the second routine `grund` has the same structure):

```basic
#asm rahmen
; routine "rahmen": color value from the data byte to $02C8
; pla: BASIC pushes the argument count onto the stack, pull it before the rts
setzen: pla
        lda farbe
        sta $02C8
        rts
farbe:  .byte 0
#endasm
```

```basic
; set the top of memory below the code (before GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
```

The call in the loop reads `X = USR(asm.rahmen.setzen)`. For `POKE 106` you take the page of the **first** `#asm` program, because the others lie behind it.

### Where the code goes: `data` per system

VintageCoder places several programs one after the other in the order of the `#asm` lines. Where they go depends on the target system:

| System | Without `data` | With `data` | Your own fixed `.org` |
|---|---|---|---|
| C64 | behind the BASIC text in the `.prg` file | as `DATA` lines; the loader writes the code below `$A000` on a page boundary | only with `data`: `$0334`-`$03FF`, `$0801`-`$9FFF`, `$C000`-`$CFFF` |
| VIC-20, C128, Plus/4, C16 | behind the BASIC text in the `.prg` file | not supported yet (**B177**) | not possible: the code begins at `asm_base` |
| MEGA65 | always as `DATA` lines, target `$1800` | same as without | `$1800`-`$1EFF`, `$8000`-`$BFFF` |
| Atari | always as `DATA` lines, below `$A000` on a page boundary | same as without | `$0600`-`$06FF`, `$4000`-`$9FFF` |

And the special points:

- **C64 with `data`:** You can change the code later on the real computer in the `DATA` lines. If even one `#asm` has the word `data`, all programs go into the program as `DATA` lines. Call the loaders right at the start, before the program creates strings, because they lower the top of BASIC memory.
- **MEGA65:** From `$1800`, 1792 bytes are free. If your code does not fit there, set a fixed `.org` in the range `$8000`-`$BFFF`; this range is free only as long as the BASIC text does not reach that far. The loader switches to `BANK 0`, and this setting stays afterwards.
- **MEGA65 and Atari:** The loaders set the `DATA` pointer to their own data. If your program reads its own `DATA` lines, put `RESTORE @label` on them afterwards.
- **Program without a name:** No loader is created. The `DATA` lines begin at the label `@asm_data`, and your program has to read them itself. So better give the program a name.
- **Variables:** The loaders use `ZA`, `ZN`, `ZI` and `ZB`, on the C64 also `ZS$`. Do not use these names yourself.

### The supplied examples

There is a pair each for the C64, the MEGA65 and the Atari. The English versions with the same code are under `examples/en/`, the German ones directly under `examples/`.

| Folder | Form | Content |
|---|---|---|
| `examples/en/c64/asm_block`, `examples/en/mega65/asm_block`, `examples/en/atari/asm_block` | block | two routines in the BASIC text; on the C64 with `data` |
| `examples/en/c64/asm_im_basic`, `examples/en/mega65/asm_im_basic`, `examples/en/atari/asm_im_basic` | file | the same task with `rahmen.asm`, `grund.asm` and `as name` |

### Error messages

The build checks whether the code lies in allowed memory and whether programs overlap.

| Code | Message (shortened) | Cause and remedy |
|---|---|---|
| B114 | `file '...' not found` | Check path and spelling; the path is relative to the BASIC file. |
| B114 | `... produces no code` | The file or block contains no instructions and no data. |
| B114 | `code '...' must start with .org asm_base` | The code starts somewhere other than assigned. Behind the BASIC text (Commodore without `data`) it has to start at `asm_base`. |
| E300 | `label before .org` or `code before .org` | The assembler file lacks `.org asm_base` at its start. |
| B114 | `the code (...) is not within the allowed RAM of the system` | The fixed `.org` points into a used area; the message lists the allowed ones. |
| B114 | `the code (...) overlaps the program '...'` | Two programs claim the same addresses. |
| B114 | `overlapping segments` | Within one program, two `.org` sections write to the same place. |
| B177 | `The name "..." is already taken` | Each program needs its own name. |
| B177 | `the name is missing or invalid` or `without #endasm` | Check the first line of the block and close the block with `#endasm`. |
| B177 | `the machine code does not define a symbol '...'` | Typing error in `asm.name.label`, or the program name is missing in the expression. |
| B177 | `data after #asm is not supported for this target yet` | Leave out `data` on VIC-20, C128, Plus/4 or C16. |
| B177 | `the BASIC text reaches $... and overlaps the machine code` | On C64 (with `data`) and MEGA65: make the BASIC program smaller or place the code differently. This check does not take place on the Atari. |
| B177 | `does not fit below $A000` | The machine code is too large for the space below `$A000`. |
| B177 | `#blob is now called #asm` | Replace the earlier spelling. |
| B173 | `line numbers are not enough for the DATA lines` | Choose a smaller step (see `#numbering`). |
| B195 | `it does not fit in memory` (warning) | The program with its data is larger than the free BASIC memory. |

Errors of the assembler itself (codes with `E`, for example E203 for a value out of range) appear with the line of the BASIC file or of the assembler file in which they are. For looking things up, see the help page [BASIC: directives, files and assets](hilfe:basic-directives).

## Turning BASIC into assembler

BASIC is convenient but slow. VintageCoder can translate a BASIC program into readable **assembler source text** (the translator is called `basic2asm`). The program then no longer runs in the BASIC interpreter but as a machine program: faster, and you can look at every line and change it.

The command **File > Convert BASIC to assembler** is not yet available in the user interface in this version. You have two other ways:

- **When building.** In the project file (`.vcprj`), you enter an entry `convert` in the section `sources` at the entry of the BASIC file. VintageCoder then translates the source to assembler first at every build and builds the result; the `.bas` file stays the source:

  ```text
  { "targets": ["c64"], "kind": "basic", "convert": { "target": "c64" }, "files": ["main.bas"] }
  ```

  Without further settings, the translator stores the file `<name>_asm.asm` next to the source.
- **On the command line.** `vcc basic2asm program.bas --target c64 -o program.asm` creates the assembler file, which you then build like any source text. All options are in the help page [BASIC: tools and debugging](hilfe:basic-tools).

The converter chooses the needed precision itself. If your program needs only whole numbers, it calculates with 16-bit numbers (stage 1); the converter points this out (note I110: *variable A is a floating-point number in the original; stage 1 uses 16-bit integers*). This is a note and not an error. Fractions, decimal numbers and functions like `SIN` lead to the floating-point stage automatically.

> **Info:** The converter does not translate everything, above all no commands that a dialect has in addition (for example sprite commands of the C128). It then reports an error.

## Common problems

- **The build reports nothing, but the program does nonsense or reports `?SYNTAX ERROR`.** The translator does not check syntax. Check for typing errors and the dialect that is set.
- **A `print` with an umlaut in the text stops with an error.** Umlauts do not exist in the character set of the C64; write `ae`, `oe` or `ue` instead of the umlaut.
- **The variable has the wrong value.** On the C64, only the first two characters of the name count. If the build warns with **B169**, a command sticks to a name or number somewhere: add spaces, and long names apply by themselves again.
- **The text appears in graphics characters.** In quotation marks, **uppercase letters** become graphics characters. Write text in lowercase.
- **An unknown `#` line.** The translator knows only the directives from the table further up. It treats everything else (for example `#blob`, `#ifdef`) as an ordinary BASIC line, and the device reports a syntax error when running.
- **The dialog "Convert" refuses.** Check whether the tab shows a BASIC file of the project and whether included files have unsaved changes.
- **A label is not found.** Labels begin with `@` and, in their definition, end with `:`; at the jump, `@name` stands without a colon. The translator reports labels defined twice (error B111).
- **The line is too long.** After translation, a line may have at most 250 bytes (Commodore) or 255 bytes (Atari); otherwise the build reports B102.

## What next?

Next you learn how to [build and run](kapitel:bauen-starten) your program and read the messages. If the way through assembler appeals to you, read [Assembler (VCASM) for beginners](kapitel:assembler). For looking things up: the help pages [BASIC](hilfe:basic), [BASIC: labels and line numbers](hilfe:basic-labels) and [BASIC: long variable names](hilfe:basic-names).
