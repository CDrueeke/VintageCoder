---
id: bauen-starten
titel: Build and run
reihenfolge: 8
stufe: Beginner
zeit: 25 minutes
siehe_auch: [erstes-projekt, assembler, basic, debugger]
referenz: [build, settings, mega65-hardware, memmap, turbo-disk]
teil: Part II: Programming
i18n_status: maschinell
i18n_quelle: 0033e37e9e8b
---

# Build and run

**Goal:** You know exactly what happens when you build, where to find the result and the messages, and how to run a program in the emulator. You read the output and fix errors with the "Problems" tab.

## What you need

- A project with a source file, for example the one from [Your first project](kapitel:erstes-projekt).
- An emulator that VintageCoder has found. The start page shows it in the box **Toolchain and hardware** as "ready" (see [Installation and first-time setup](kapitel:installation)).

## Overview

Two steps lead from source code to a running program: **Build** translates, **Run** executes the result in the emulator or on the device. This chapter shows the commands, the messages of the build, how to fix errors and how to start in the emulator.

## Build and run

There are three ways from source code to a running program. The header has the **run group** with the three buttons **Build**, **Run** and **Debug**; the same commands are in the **Project** menu, and **Debug** also in the **Debug** area:

| Action | Key | What happens |
|---|---|---|
| **Build** | **F7** | With a disk: builds all programs of the project file in build order and writes the disks. Without a disk: builds the start program. |
| **Run** | **F5** | builds the **start program** and runs it on the run target in the emulator. It does not matter which file is active. The button **Run** in the header does the same. |
| **Debug** | **F6** | builds the start program, runs it in the emulator with a **debug session** and opens the **Debug** area. There you can pause, go step by step and look at registers and memory (see [The debugger](kapitel:debugger)). |
| **Stop** | **Shift+F5** | stops the running emulator or the debug session (in the **Project** > **Debug** menu: "Stop debugging"). In the header, the button **Stop** replaces **Run** while the program runs, and **Debug** while the debug session exists. |

With **Alt+Shift** (**Alt+Shift+F7**, **Alt+Shift+F5**, **Alt+Shift+F6**) the **active file** (the one open in the editor) is used instead of the start program. In the **Project** menu the entries are called "Build project", "Run start program", "Debug start program" and, in the submenu **Active file**, "Build active file", "Run active file" and "Debug active file". On the Mac, Alt is the Option key. Before building, VintageCoder saves all open files.

**Build active file** builds only this file. If its program is on a disk, the other programs of that disk are built too and the disk is written again; an error in an unrelated program then does not get in the way.

> **Info:** You start debugging with the button **Debug** in the header, with **F6**, through the **Project** menu or in the **Debug** area with the button **Start debugging**. If the last build failed, it does not start: Fix the errors first.

> **Info:** A button of the run group that is not available right now is grayed out, and its tooltip names the reason; a click or the key shows it as a message too. During a build, **Build** reads "Building …" (a build cannot be cancelled). While the program runs, **Debug** is locked; while a debug session exists, **Build** and **Run** are locked until you end it with **Stop** (Shift+F5). Targets you cannot debug with carry the line "no debugging" in the run target menu.

![Part of the header: the run group with the buttons Build (F7), Run (F5) and Debug (F6) and to their right the target field C64.](bild:bauen-knopf "Build, Run and Debug in the header.")

While a build is running, the icon **Build** is locked, and the status bar shows "building …". Afterwards it shows "built: N bytes" (with errors, "Build: N errors"). The results are in the `build/` folder of your project:

| File | Content |
|---|---|
| `....prg` (Atari: `.xex`, modules: `.crt`, `.car`) | the finished program |
| `.lst` | the **listing**: address, bytes and source code side by side |
| `.vs` | the labels for the emulator (VICE) |
| `.vcdbg` | debug information |

For assembler sources there are more files (for example `.sym.txt` with the symbol table and `.map.txt` with the memory usage); see the notes about the intermediate files in the output.

### The area "Project", page "Output"

The area **Project** (**Cmd/Ctrl+Alt+0**) has a page **Output**. It shows the **last build** of this session ("Built at ..., no errors." or the number of errors), has the buttons **Build** and **Run** and lists the **generated files** with **Show in folder**. Emulator and run target are on the page **Settings**.

You set the **start program** on the page **Settings** in the field **Start program**. Without an entry, the first program applies.

### The machine panel

On the right in the area **Code**, the panel **Machine** (show and hide it with **Cmd/Ctrl+Alt+B**) shows the **System**, the **Run target** and the **State** ("ready", "building …", "running"). Below it is the **Last build**: source, program, size, start (SYS) and a table of the segments with address from, to and length. The buttons **Build**, **Run** and **Stop** in the panel do the same as the header. If a debug session is running, the panel also shows the section **Debug session** with PC, A X Y, SP and the flags. If the emulator provides a picture, it is shown there with the button **Refresh picture**. All details are in the **Debug** area.

![The 'Machine' panel with system Commodore 64, run target VICE x64sc (cycle exact) and state 'ready', and the buttons 'Build', 'Run' and 'Stop'. Under 'Last build' are the source jumprun.asm, the program build/jumprun.prg, the size 16,605 bytes and a table with four segments.](bild:panel-maschine "The 'Machine' panel with the last build and its segments.")

## Reading the output

The **tray** below the editor has the tabs **Problems**, **Output**, **Tests**, **Search** and **Outline**. In the **Output** tab, you see line by line what happened when building and running.

1. Build your project with **F7**.
2. Open the tray with **Cmd/Ctrl+J** and choose the **Output** tab. Or click "built: N bytes" in the status bar: This opens the tray directly on the output.
3. On success you see, for example, "Done: 34 bytes in ..." with the path of the program. If your project has a disk, a line with its name and size is added.
4. You open the generated files from the sidebar. Folders like `build/` are visible there. For example, the **listing** (`.lst`) shows you what your lines turned into.

The buttons **Copy** and **Clear** in the tab and the context menu (right-click) copy the output or clear it. The same commands are in the **Project** menu as "Copy log" and "Clear log (clear output)". A click on a line with a file name jumps to the place in the editor.

> **Info:** The output divides the build into stages (lines with "▸"). A table with duration and file list does not exist in the user interface. On the command line, `vcc build` shows the process.

If there are errors, the output has one line per message, and a note names "Build failed" with the number of errors.

![The tray below the editor, Output tab, with the buttons Copy and Clear and the log of a build: warnings, Writing output, Intermediate files and finally 'Done: 16,605 bytes in build/jumprun.prg'.](bild:ausgabe-panel "The Output tab reports building, starting and debugging.")

## Step by step: fix errors with the "Problems" tab

1. Build your program. If errors occur, the tray switches to the **Problems** tab by itself.
2. Each line names the severity (**Error**, **Warning**, **Note**), a code like `E202`, the message and the place. The messages of the build are under "Build result", the messages of the language services are below it, sorted by file.
3. A **click** on the message jumps to the line in the editor. A **right-click** on a message offers "Problem: Go to line", "Problem: Copy message" and "Copy all problems".
4. Fix the error and build again. The status bar counts the messages of the file in the tab ("No problems" or the number of errors and warnings). A click on it opens the **Problems** tab. In the editor, you jump with **F8** and **Shift+F8** to the next and to the previous problem.

![The Code area with the file jumprun.asm and the tray below the editor open, tab 'Problems' active (next to Output, Tests, Search, Outline). It shows 2 messages in 2 files, 0 of them errors, and two notes for lib/core.asm and lib/music.inc about automatically extended branches.](bild:probleme-panel "The tray below the editor with the Problems tab (only notes here, no errors).")

If the build fails and no message belongs to a line (for example because the project file is faulty), the **Output** tab shows the reason.

## Run in the emulator

With **F5** you build and run the start program. The header shows where:

1. Look at the field **Run target** in the header, for example "C64 · VICE x64sc". On the left is the target system, on the right the run target.
2. A click on the field opens a list of the possible run targets. The check mark is in front of the current choice.
3. Press **F5**. The emulator window opens. Your program is loaded and started automatically.

If your project has a **disk** (see [Disks](kapitel:disketten)), VICE runs the program from the first one (the start disk). This way your program can load more files. atari800 puts it into D1: and starts the program directly. What other emulators and real devices get is on the help page [Build and run](hilfe:build) and in the chapter [Real hardware](kapitel:hardware).

For the C64 the list of run targets also offers **Denise**, another emulator for **running**. Denise needs a few seconds up to about half a minute until the program runs, longer from a disk; until then its window shows only the BASIC start screen. Denise takes the video standard (PAL or NTSC) from the project. You cannot debug with Denise: **F6** and **Start debugging** are then off and name the reason. To debug, choose another run target, for example VICE.

> **See also:** On the device instead of the emulator: [Real hardware](kapitel:hardware).

![Part of the header with the open target menu of the Commodore 64: 'VICE x64sc (cycle exact)' is selected, below it the entry 'Denise - no debugging'.](bild:ziel-menue-denise "In the target menu you choose the emulator; Denise runs the program but cannot debug it.")

**Turbo BASIC XL (Atari):** here F5 builds a disk (`build/<name>.atr`) from the Turbo disk you provided and boots it in the emulator. If the disk is missing, a banner with the button **Provide ...** appears above the editor. See [Run Turbo BASIC XL](kapitel:basic) and the help page [Turbo BASIC XL: disk](hilfe:turbo-disk). Turbo BASIC programs cannot be debugged step by step yet; F6 reports this.

> **Tip:** The run target only chooses *where* the program runs. Which target system is built is set in the source code (`.target`) or in the project settings (area **Project**, page **Settings**).

> **Info:** Emulator paths, start parameters for the emulator and real hardware (Ultimate 64 / II+, MEGA65) are entered under **Settings > Targets and hardware** (cards **Emulators** and **Real hardware**; menu **View > Settings** or **Cmd/Ctrl+Comma**). For hardware, see the chapter [Real hardware](kapitel:hardware) and the help pages [MEGA65 on the device](hilfe:mega65-hardware) and [Settings](hilfe:settings). For the MEGA65: programs run over **USB** and over **Ethernet**, debugging over USB only, disks over Ethernet only. USB needs a JTAG adapter installed inside the MEGA65 (for example Trenz TE0790-03).

## Common problems

- **F5 does not start anything.** Check the field **Run target** in the header and the emulator on the start page (box **Toolchain and hardware**: "not found" means it is missing). The message is in the **Output** tab.
- **I see nothing after the build.** The tray is collapsed. Show it with **Cmd/Ctrl+J**. If there are errors, it switches to the **Problems** tab by itself.
- **Error, but no line is marked in the editor.** Look at the **Output** tab; it gives the reason.
- **The wrong program starts.** **F5** and the button **Run** start the **start program** (page **Settings** in the area **Project**). **Alt+Shift+F5** starts the active file. You change the start program there in the field **Start program**.
- **The program runs, but the emulator shows "READY."** For assembler programs with `.basicstub`, type `RUN` in the emulator if the autostart did not start the program.
- **On the MEGA65 with the Open ROMs the emulator only shows "READY."** The Open ROMs do not run BASIC programs (from `$2001`, without a SYS line); this affects all BASIC examples, including those with `#asm`. For BASIC programs on the MEGA65, use the original ROM (Settings ▸ ROMs). VintageCoder points this out when you start. Assembler programs with `.basicstub` are not affected.
- **F6 does not start a debug session.** The last build failed, or a session is already running (end it first with **Shift+F5**). With Turbo BASIC XL, debugging does not exist yet.
- **Two emulator windows.** Close the old window or click **Stop** before you start again.

## What next?

The chapter [The debugger](kapitel:debugger) shows how you pause and examine a running program. The chapter [Automatic testing](kapitel:tests) shows how VintageCoder checks your program. For reference: the help pages [Build and run](hilfe:build) and [Settings](hilfe:settings).
