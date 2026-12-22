---
id: erstes-projekt
titel: Your first project
reihenfolge: 2
stufe: Beginner
zeit: 15 minutes
siehe_auch: [oberflaeche, assembler, bauen-starten]
referenz: [wizard, start, build]
teil: Part I: Getting started
i18n_status: maschinell
i18n_quelle: e9afd6943135
---

# Your first project

**Goal:** You use the dialog **Create new project** to create a project for the C64, look at the finished program, build it and run it in the emulator. Then you change one number and see the effect.

## What you need

- VintageCoder, started (see [Installation and first-time setup](kapitel:installation)),
- the emulator **VICE** for the C64 (`x64sc`), which VintageCoder shows as "ready" on the start page in the box **Toolchain and hardware** (otherwise you set it up with the setup assistant or under **Settings > Targets and hardware**),
- a folder where the new project will be created, for example a folder "Retro" in your documents.

You do **not** need any previous knowledge of the C64 or of assembler.

## Overview

You create a C64 project in assembly language, read the program, build and run it and change a number. At the end you write the same in BASIC.

## Step by step: Create a project

1. On the start page, click **New project**. You can also open the dialog with the menu **File > New project ...**, with the command palette (**Cmd/Ctrl+K**) or with **Cmd/Ctrl+Alt+N**. The dialog is called **Create new project**.
2. The dialog asks for four entries. First choose the **target system**: click **Commodore 64**.

![The dialog Create new project with the four sections target system, language and template, name and location, the collapsed line More settings and the file tree. At the bottom the target and the buttons Cancel and Create and open project.](bild:neues-projekt-dialog "The dialog Create new project.")

3. Under **Language and template** you choose the language **Assembler** or **BASIC** and the template. For this chapter, choose **Assembler** and then **Assembler program** ("Small assembler program (color change), can be run with F5"). The other templates are called **Cartridge** and **Empty project**.

4. Enter the **Name**, for example `hallo` (letters, digits, `_` and `-`; with other characters the note turns red), and choose the **Location** where VintageCoder creates a subfolder with this name (**Choose ...**). Below you see which files will be created. You can leave **More settings** (video standard, disk, emulator, README, Git) closed for your first project.

5. At the bottom, click **Create and open project**. The button is active only when the name and the template are valid. If a red message appears instead, it names the reason; read it and correct the entry.

The project is created and opens in the section **Code**. You see the result in the editor: the file `main.asm` is open, and in the **sidebar** (heading **Project**) you see it directly in the project folder.

![The newly created project hallo in the Code area: the folder graphics and the file main.asm in the sidebar, the open source text in the middle, below it the tray with the Output tab and the note 'No output yet. Build with F7.'](bild:projekt-neu-ergebnis "The new project right after it was created.")

> **Tip:** On the command line you do the same with `vcc new hallo --target c64 --template asm-hello`. You can find more about the dialog in the help page [Start page, setup assistant and new project](hilfe:wizard).

## Read the program

The template creates this small program (the project name is in the first line):

```asm
; hallo - C64: border color follows the raster line
.target c64
.cpu 6510 { illegals = deny }
.org $0801
.basicstub start

start:  sei
.frame: lda #$80                ; wait for raster line $80
.wait:  cmp $d012
        bne .wait
        inc $d020               ; advance border color
        jmp .frame
```

You do not have to understand this yet; the assembler chapter explains everything. Here is only the meaning of the lines:

- Lines with `;` are **comments** for people. The assembler skips them.
- `.target c64` says: This program is for the C64.
- `.basicstub start` makes sure that you can start the program on the C64 with `RUN`, like any other program.
- `start:` and `.frame:` are **labels**: names for a place in the program.
- `inc $d020` counts the border color up. The program always waits for a certain screen line and then advances the color, so the border flickers in stripes.

## Step by step: Build and run

1. In the header bar, click the button **Build** or press **F7**. VintageCoder saves the file and translates it. Afterwards the status bar at the bottom says "built: 28 bytes". A click on it opens the **tray** below the editor with the tab **Output**. There a line "Done: 28 bytes in ..." shows that the program was built.
2. Click **Run** (the colored button in the header) or press **F5**. If needed, VintageCoder builds once more and starts VICE with your program. After a short moment you see the emulator window: the border of the C64 screen runs through the colors in colorful stripes.

![Part of the header: the run group with the buttons Build (F7), Run (F5) and Debug (F6) and to their right the target field C64.](bild:bauen-knopf "Build, Run and Debug in the header.")

3. Close the emulator window when you are done, or click **Stop** in the header bar (the icon appears as long as the emulator runs). End the emulator before you run again.

> **Info:** **F7** only builds, **F5** builds and runs. The run target (for example "C64 · VICE x64sc") is to the right of the icons in the header bar and shows where F5 runs: here the emulator VICE x64sc for the C64. The **Machine** panel on the right also shows the state and the result of the last build (Cmd/Ctrl+Alt+B shows and hides it).

## Step by step: Change a number

Now you turn it into your own first program: the border should get **one** fixed color.

1. In the editor, select the whole text (Cmd/Ctrl+A) and replace it with:

```asm
; Color the border red and return to BASIC
.target c64
.basicstub start

start:  lda #2              ; 2 = color red
        sta $d020           ; set the border color
        rts                 ; return to BASIC
```

2. Press **F5**. In the emulator, the C64 start screen appears with a **red** border. Type `RUN` and Enter in the emulator if the program has not already run: the border turns red, and the C64 reports "READY.".
3. Change the `2` to another number between 0 and 15 (for example `5` for green or `6` for blue), press **F5** again and look at the effect.

> **Info:** The C64 has 16 colors, numbered from 0 (black) to 15 (light gray): 0 black, 1 white, 2 red, 3 cyan, 4 purple, 5 green, 6 blue, 7 yellow, 8 orange, 9 brown, 10 light red, 11 dark gray, 12 medium gray, 13 light green, 14 light blue, 15 light gray.

You can find out how the individual lines work in [Assembler (VCASM) for beginners](kapitel:assembler).

## Step by step: The same in BASIC

You can also start the same project in BASIC. In the dialog, under **Language and template**, choose the language **BASIC** instead of "Assembler", and the template **BASIC**. The project then contains `main.bas`:

```basic
REM hallo - native BASIC V2 (C64), without line numbers
PRINT CHR$(147);"hello from hallo"
T=0
FOR I=1 TO 10
T=T+I
NEXT I
PRINT "sum=";T
@ende:
GOTO @ende
```

F5 builds and runs this program too. You can find more about it in the chapter [BASIC in the IDE](kapitel:basic).

## Common problems

- **"Create and open project" is gray.** The project name contains a character that is not allowed (allowed: letters, digits, `_`, `-`), or there is no template for the combination of target system and language.
- **F5 starts nothing.** The header bar shows the run target. If the emulator is "not found" on the start page in the box **Toolchain and hardware**, install it (see [Installation and first-time setup](kapitel:installation)) or enter its path under **Settings > Targets and hardware**. The reason for a failed run is given by the tab **Output** in the tray.
- **The border does not turn red.** The program must run on the C64: it starts by itself after loading; if the screen stays at "READY.", type `RUN`.
- **Two emulator windows.** Close the old window before you run again.
- **The border flickers too wildly.** That is the template program: it advances the color in every frame. Replace it with the red border program as shown above.

## What next?

Now you know the way from the empty project to the running program. Next you learn about the windows: [The user interface at a glance](kapitel:oberflaeche). After that come [Projects and files](kapitel:projekte) and the [code editor](kapitel:editor).
