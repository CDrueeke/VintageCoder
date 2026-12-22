# Project overview

You can see the state of your project in several places: in the area **Project**, in the project tree, in the machine panel **Machine**, in the memory map (**Data > Memory**) and in the tray below the editor.

## Page "Overview" in the area Project
The main area **Project** (Cmd/Ctrl+Alt+0) has the pages **Overview**, **Settings**, **Output** and **Export**, in the menu of the button in the header bar. The page **Overview** shows name, location, target system, start program, emulator and the last build; under **Notes** you see missing files and problems of the project file.

- **Settings:** name, description, start program, video standard, **memory** (VIC-20 and Plus/4 / C16), emulator and run target, for BASIC projects the card **BASIC**, the list **Other programs** (each file is a program of its own; include parts of a program with `#include`; add a new file in the project tree with right-click ▸ **Add as program**), the card **ROMs in the project** (see [ROM files](help:roms)) the **Editors** card (checkboxes: editors you untick are hidden in this project; Code, Project, Debug, Settings and Help always stay) and, collapsed, **Advanced** (illegal opcodes, restore session, project picture, several targets for old projects). The target system is only displayed.
- **Rename:** a change in the field **Name** renames the folder and the project file after asking; nothing existing is ever overwritten.
- **Output:** last build, generated files with **Show in folder** and the **Disk** with its content list.
- **Export:** **Save as package**, **Open package** and **Copy project**.

## Project package (.vcpack)
A VintageCoder package is one file (ZIP) with source code, media, project file, details and checksums. Nothing is sent anywhere.

**Saving** (**File > Save as package ...** or the page **Export**):

- Presets **Sharing** (without build results and disk images), **Bug report** (with build results and the field "What goes wrong?", added as `BERICHT.md`) and **Archive** (with build results and disk images; the same content gives the same file).
- **Include ROMs** is on if there are files under `roms/` in the project; the switch leaves them out.
- Never in the package: hidden files such as `.git`, copies of the standard character sets, settings. The run target is removed from the project file.
- The **checklist** names among other things absolute paths, addresses in the local network, access data and includes from outside. You confirm warnings; errors prevent saving. The search is a safety net, not a proof.
- Included files from outside the project folder are stored under `extern/` and appear in the file list and the checklist. ROMs, copies of standard character sets, hidden and executable files are never taken from outside.
- An existing file is not replaced.

**Opening** (**File > Open package ...**, start page, page **Export**, drag the file onto the window, or double-click it after installation): VintageCoder checks the package and shows details and content before anything is unpacked. It always unpacks into a new folder; if the name is taken, a free one is suggested. Folder, project name and project file get this name; if the package contains files under `extern/`, the folder structure is kept and the project keeps its name in a subfolder. No files are executed on opening. A package with invalid entries (for example paths leading outside, links, wrong checksums) is rejected as a whole.

## Project tree
The sidebar **Project** (areas Code, Graphics, Music, Data) shows all files with a type tag (see [File tree](help:filetree)). A button with a magnifier filters the files by name.

## Memory
The right panel **Machine** (Cmd/Ctrl+Alt+B) shows under **Last build**, after building, where your program sits in memory: source, program, size, start (SYS) and a table of the segments (for the exact layout see [Memory map](help:memmap)). Before that, it says "Not built yet. Build with F7." During a debug session, the panel also shows registers, flags and, where the emulator supplies it, the picture of the machine. You find the **graphical memory map** in the main area **Data** under **Memory**; it shows the address space as a grid of 256 pages and the program from the last build in it (see [Memory map](help:memmap)).

## Last build
The tray below the editor (Cmd/Ctrl+J) shows in the tab **Output** what happened during building and running, and in the tab **Problems** the errors and warnings with file and line. The status bar names the result ("built: ... bytes" or "Build: ... errors"). See [Build and run](help:build).

## Target and connection
- The button **Run target** in the header bar (for example "C64 · VICE x64sc") shows where F5 runs. A click opens the choice.
- On the start page, the box **Toolchain and hardware** shows which emulators were found ("ready" or "not found").
- The general choice of emulator and run target is in the settings, see [Settings](help:settings). The page **Settings** in the area Project shows the target system of the project with its variant (for example PAL or NTSC).

## Editors
You create new files with the button **New file** above the project tree (type Assembler, BASIC, Text or Note). You edit sprites, character sets, tiles, screens and palettes in the area **Graphics**, songs in the area **Music** (tracker) and disks in the area **Data** (New disk in the disk editor). Debugging has the area **Debug**. See [Sprites, character sets, songs](help:graphics) and [Disk editor](help:disks).

**Run** (F5) and **Build** (F7) are at the top in the header bar, see [Build and run](help:build).
