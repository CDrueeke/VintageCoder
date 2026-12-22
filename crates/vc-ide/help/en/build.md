# Build and run

**The run group:** At the top right of the header there are three buttons, **Build** (F7), **Run** (F5, the colored main button) and **Debug** (F6), each with icon, name and shortcut. When space is short, the shortcuts go first (the tooltip still names them), then the names; in the end only **Run** is left, with a ▾ menu for Build and Debug. The tooltip shows when a button is locked and why; a click or the key reports the reason as a message.
- **Building:** During a build the first button reads "Building …" and all three are locked. A build cannot be cancelled.
- **Program running:** **Run** turns into **Stop**; **Debug** is locked ("The program is running. Stop it first.").
- **Debug session:** **Debug** turns into **Stop**, the group gets an accent-colored frame, **Build** and **Run** are locked ("A debug session is running. End it first.").
- **Run target cannot debug** (for example Denise) or Turbo BASIC XL: **Debug** is locked and names the reason. In the run target menu such targets carry the line "no debugging".

- **Build project (F7):** with a disk, all programs of the project file in build order plus the disks; without a disk, the start program; if the project has no sources, the active file. **Alt+Shift+F7** ("Build active file") builds only the active file; if its program is on a disk, the other programs of that disk are built too and the disk is written again. Output goes to `build/`: the program (`.prg`, `.xex`, `.crt`, `.car`), `.vs` (labels for VICE), `.lst` (listing), `.vcdbg` (debug information).
- **Run start program (F5):** builds and runs the start program (**Project** section, **Settings** page, field **Start program**), whatever file is open. The header button **Run** (run group) does the same. With **Alt+Shift+F5** you run the **file in the active tab** instead ("Run active file"). Both run on the run target of the target system, see below. Projects with a disk run from the start disk, see “Projects with a disk” below.
- **Stop (Shift+F5):** depending on the state, stops the running program or ends the debug session ("Stop program or debug session", menu **Project > Debug**). In the header it is the button **Stop**: it replaces **Run** while the program is running and **Debug** while a debug session exists.
- **Debug (F6):** builds the start program, runs it in the emulator with a debug session and opens the main section **Debug** (see [Debugger](help:debugger)). **Alt+Shift+F6** debugs the active file. The header has the button **Debug** for it; in the **Debug** section, the button **Start debugging** starts the session too. **Shift+F5** ends it. Debugging is not available yet for Turbo BASIC XL.
- Build and run are in the **Project** menu. Before building, VintageCoder saves all open files.
- **Run target:** the button **Run target** in the header ("C64 · VICE x64sc ▾") shows where the program runs. A click opens the choice. The run target only selects *where* the program runs. The target system is set by `.target` in the source, otherwise in the **Project** section on the **Settings** page, card **System and start**. You enter emulator paths and real hardware under **Settings > Targets and hardware**, see [Settings](help:settings).
- **Denise (C64):** For the C64 the run target menu also offers **Denise** (run only). You cannot debug with Denise: **F6**, the **Debug** button and **Start debugging** are then off and name the reason; the run target menu shows "no debugging" for Denise. Choose another run target to debug. See [Emulators](help:emulators).
- **Sprites, character sets, screens and songs** (`font.vcchar`, `hero.vcsprite` ...) are included with the file itself, for example `.include "graphics/hero.vcsprite"`; they are converted when you build (message in the output: "Media file converted").
- **Format:** the default format of the target (PRG, XEX); if `.cartridge` is in the source, the result is a cartridge (`.crt` / `.car`).

On the command line: `vcc asm file.asm -o output --target c64 --format prg`.

## Projects with a disk
If the project has a disk, the first one (the **start disk**) is part of running, so that your program can load more files:
- **VICE** (C64, C128, Plus/4, C16, VIC-20) runs the program from the disk, even if it is not the first entry. If it is not on the disk, it is loaded straight into memory with the disk in drive 8.
- **Denise** (C64 only, target menu or default emulator) puts the start disk into drive 8 and starts the program (PRG) from there; without a PRG it reports that instead of starting something else. Further disks go into drives 9 to 11.
- **atari800** starts the program as without a disk and puts the start disk into D1:. The built ATR has no DOS and cannot boot; a program can therefore read it only sector by sector (SIO).
- **MEGA65 on the device** with the connection **Ethernet** (D81): the disk goes to the SD card and is mounted, then the program starts. See [MEGA65 on the device](help:mega65-hardware).
- **Altirra, Xemu, Ultimate and MEGA65 over USB** get the program only; a note says so.
- If the disk was not written by the build (error, full, a program does not build), only the program is started.
- **Debugging (F6)** starts the program without the disk as before. Turbo BASIC XL keeps booting its own disk.

## The output
The tray below the editor (**Cmd/Ctrl+J**) has the tabs **Problems**, **Output**, **Tests**, **Search** and **Outline**. When you build and run, the **Output** tab shows line by line what happened ("Done: 34 bytes" with the path of the program, for a disk its name). The status bar shows "building …", then "built: N bytes" or "Build: N errors"; a click on it opens the tray. The output divides the build into stages (lines with "▸"); a table with the duration and the file list does not exist in the user interface, on the command line `vcc build` shows the process. The generated files (listing, symbol table, memory usage ...) are in `build/` and can be opened from the sidebar.

## Problems
If errors occur, the tray switches to the **Problems** tab; a click on a message jumps to the line, a right-click offers "Problem: Go to line", "Problem: Copy message" and "Copy all problems"; **Cmd/Ctrl+C** on a selected message copies it as one line (for example `Warning B169: text (main.bas, Line 3)`). In the **Output** tab, the buttons **Copy** and **Clear** (and the right-click menu) offer "Copy log" and "Clear log (clear output)". **F8** and **Shift+F8** jump to the next and the previous problem. If the build fails without a message for a line, the **Output** tab shows the reason. If the tray is collapsed, you show it with **Cmd/Ctrl+J**.

## The machine panel
The **Machine** panel (Code section, **Cmd/Ctrl+Alt+B**) shows the system, the run target and the state ("ready", "building …", "running") and below it the last build: source, program, size, start (SYS) and a table of the segments. For the exact memory usage, see [Memory map](help:memmap). While a debug session is running, the panel also shows the section **Debug session** with PC, A X Y, SP, flags and, if the emulator provides one, its picture (button **Refresh picture**).

## On the command line
The same works without the user interface with `vcc build` and `vcc asm`; all commands and options are listed under [Command line](help:cli).
