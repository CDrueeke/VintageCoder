---
id: disketten
titel: Disks
reihenfolge: 18
stufe: Advanced
zeit: 45 minutes
siehe_auch: [projekte, bauen-starten, hardware, weitergeben, systeme]
referenz: [disks, build, cli]
teil: Part V: Disks, systems, hardware
i18n_status: maschinell
i18n_quelle: c62ed2972e79
---

# Disks

**Goal:** You let your project write one or more disks when it is built, you start your program from there, and you know how to look at, check and change disk images in the disk editor.

This chapter is **advanced**: You should be able to create, build and run a project (see [Projects and files](kapitel:projekte) and [Build and run](kapitel:bauen-starten)).

## What you need

- VintageCoder with VICE set up for the C64 (all exercises run in the emulator, no real drive needed),
- the included examples; the first exercise uses the game **Prallball** for the C64 (`examples/c64/prallball`),
- for the Atari sections: atari800, only if you want to run something there yourself.

## Overview

A **disk image** is a file that contains the content of a disk sector by sector. Emulators insert it into a drive like a real disk.

In VintageCoder you meet disks in two places. They do different things:

| Place | Where | What for |
|---|---|---|
| **Disks of the project** | main section **Project**, page **Output**, card **Disks** | define which images are created when building and what is on them |
| **Disk editor** | main section **Data**, menu **Disk** | open any image, look at it, check it, change it and take files out of it |

> **Caution:** The images of a project are **build results**. Every build (**F7** and also **F5**) writes them anew from the list in the project file. Whatever you put into such an image with the disk editor, or whatever your program saves on it while running, is gone after the next build. If you want to keep it, copy the image file somewhere else first or save it in the disk editor with **Save as …**.

### Basic terms

- **Track and sector:** rings and slices of a disk. A sector is the smallest unit; on Commodore machines it is also called a **block**.
- **Directory:** the list of files on the disk.
- **BAM / VTOC:** the allocation table (BAM on Commodore, VTOC on Atari). It says which sectors are free.
- **File chain:** a file is a sequence of sectors, each pointing to the next.
- **PRG, SEQ, USR:** file types on Commodore. PRG is a program (the first two bytes are the load address), SEQ a sequence of data, USR a free type.
- **Start disk:** the first disk of a project. Your program starts from it.

### Which format for which system?

| Format | Typical for | Layout |
|---|---|---|
| D64 | C64, C128, Plus/4, C16, VIC-20 (1541 drive) | 35 tracks, 683 sectors |
| D71 | C64, C128 (1571 drive) | 70 tracks on 2 sides, 1366 sectors |
| D81 | C64, C128, MEGA65 (1581 drive) | 80 tracks of 40 sectors, 3200 sectors |
| ATR | Atari 8-bit, DOS 2.0S | 720 sectors of 128 bytes |
| ATR | Atari 8-bit, DOS 2.5 (enhanced density) | 1040 sectors of 128 bytes |
| ATR | Atari 8-bit, MyDOS | 720 to 65535 sectors, also with 256 bytes, with subfolders |

The included examples that come with a disk (Prallball for C64, C128, Plus/4 and VIC-20, on the C128 also the VDC version) all use D64.

The naming rules differ:

| | Commodore | Atari |
|---|---|---|
| File name | up to 16 characters, without `" * ? , :` | 8 characters plus a 3 character extension; A to Z, digits and `_` are allowed, the first one a letter |
| File types | PRG, SEQ, USR | none |

## Step by step: Look at the disk of an example

Prallball saves its high-score list to disk, which makes it a good example to get to know disks.

> **Example:** `prallball` (C64) rebuilds its disk image with every build.

### Copy and build the example

1. On the start page, pick the Prallball example for the C64 among the examples (**All examples …** shows the complete list) and choose **Copy …** there. Enter `prallball-disk` as **Name of the copy**, tick **Open the copy afterwards** and click **Copy**.
2. Press **F7**. *Expected:* The **Output** tab reports the program and then a line “Disk build/prallball-disk.d64 (174848 bytes): …”. The many `W203` warnings (a branch is too far and gets the long form) are normal for this example.
3. In the main section **Project**, open the page **Output** (**Cmd/Ctrl+Alt+0**, then **Output**). *Expected:* The card **Generated files** lists program, listing, symbols and disk image; **Show in folder** opens the folder. Below it, the card **Disks** shows one tab marked **Start disk**.

### Open the image in the disk editor

1. In the project tree, click `build/prallball-disk.d64`. *Expected:* The disk editor opens.
2. Look at the middle. *Expected:* The **Directory** holds one file `PRALLBALL` of type PRG with 103 blocks. On the left, under **Usage**, 561 blocks are still free.
3. Click the row of the file and switch on **Show chain**. *Expected:* The **Allocation map** colors all sectors of the file.
4. In the card on the right, click **Follow ▶** several times. *Expected:* You walk through the file sector by sector; at the end it says “End of chain”. **Back** goes the way back.
5. Click **Check** on the left. *Expected:* The **Check report** says “No problems found.”

### Play from the disk

1. Press **F5**. *Expected:* VICE starts Prallball from the disk. You play with the joystick in port 2 or with the keys Z, X, space and RUN/STOP.
2. When the game saves its high-score list, it writes the file `PRALL.HS` to the start disk. Then quit the emulator and open the image in the disk editor again. *Expected:* `PRALL.HS` is in the directory.
3. Press **F7** and open the image once more. *Expected:* `PRALL.HS` is gone, because the build wrote the image anew.

> **Tip:** If you always want to have a high-score list or a saved game on the disk for testing, take the file from a saved image into the project (see “Import files into the project”) and put it on the disk as a **Project file**.

## The disk editor

The disk editor also works without a project. A project has to be open only to import files into it. Only one image is open at a time.

### Open or create an image

With no image open, the editor shows “No disk image open” with the buttons **Open disk image …** and **New disk …**; with a project open there is also the list “Disks of this project” (an image that does not exist yet is marked “not built yet (F7)”).

Other ways to open one:

- click the image in the project tree,
- drag the image from Finder or Explorer onto the window,
- the command palette (**Cmd/Ctrl+K**) with the command **Open disk image ...**.

This is how you create an empty image:

1. Click **New disk …**.
2. Choose the **Format**. For D64, D71 and D81 enter the **Disk name** (up to 16 characters) and the **ID (2 characters)**. For ATR choose under **DOS** between **DOS 2.0S** (default), **DOS 2.5 (enhanced density)** and **MyDOS**; for MyDOS also the **Sectors (720 to 65535)**.
3. Click **Create** and save the image with **Save**. *Expected:* The directory is empty, the allocation map shows only the administrative sectors as used.

![The dialog 'New disk' above the disk editor: format D64, D71, D81 or ATR, name of the disk and ID, with the buttons 'Cancel' and 'Create' at the bottom.](bild:disk-neu "New disk: choose 'New disk ...' in the disk editor, then enter format, name and ID.")

### The layout

![The area 'Data' with the page 'Disk' and the disk image beispiel.d64. On the left the list DISKS IN THE PROJECT, in the middle the directory with the three files HUGO, GUMBO and MUSIK and the allocation map, on the right the cards IMPORT, DISK, USAGE and SECTOR 18/0 as a hex dump.](bild:disk-studio "The disk editor with directory, allocation map and sector view.")

| Area | Content |
|---|---|
| left: **Disk** | format, **Usage** (“… blocks used · … free”) and the **Actions**; below, when needed, **Check report** and **Import** |
| top middle: **Directory** | columns Name, Type, Blocks, Size, Start; a lock means “File locked”, **Autostart** marks the start file |
| bottom middle: **Allocation map** | one row per track, one box per sector; colors for Selected file, Used, Directory and Header/BAM; sectors with errors are red |
| right: sector | the bytes of the selected sector in hex and as characters; link bytes are highlighted |

The buttons of the **Disk** card:

| Button | Effect |
|---|---|
| **Insert in emulator** | starts the emulator with this image (Commodore: drive 8; Atari: D1:, and boots from it). Only possible after saving |
| **Add files …** | puts files from your computer on the disk (on Atari into the main directory) |
| **Check** | checks allocation table, directory and file chains |
| **Import into project** | copies the marked files into the project |
| **Save** (**Cmd/Ctrl+S**) | writes the image |
| **Save as …** | writes a copy under a new name |
| **Open disk image …**, **New disk …** | another image |
| **Close disk image** | closes the image; with unsaved changes you are asked |

**Checking a disk:** After **Check**, the field **Check report** says "No problems found." or has one line per finding.

![The disk editor after the check: in the right column below USAGE the CHECK REPORT says 'No problems found.'](bild:disk-validieren "The check examines the BAM, the directory and the file chains and reports what it finds.")

### Add, sort and delete files

1. **Add:** Click **Add files …** or drag a file from the project tree or the file manager onto the disk editor. If the disk editor is in its own window, drag a file from the project tree in the main window onto the note “Disk editor is in its own window”; it goes onto the disk that is open there. *Expected:* The file is in the directory and “Image not saved” appears.
2. **Sort:** Drag a row to the place you want, use **Move up** and **Move down** or **Alt+Arrow up/down**.
3. **Delete:** Select the row and press **Delete file** (key **Del**). Locked files, partitions and MyDOS folders with content stay.
4. **Take back:** **Undo** and **Redo**.
5. **Save:** Only now does the image file change.

When you switch to another image with open changes, the dialog “Unsaved disk” asks: **Save**, **Discard** or **Cancel**.

Sorting moves only the directory entries, the files themselves stay unchanged. On the Atari this works within one directory (DOS 2.0S, DOS 2.5, MyDOS; a MyDOS folder moves with its content). Sorting is blocked for a write-protected image.

### Import files into the project

1. In the column **Mark**, tick the files you want. **All**, **None**, **Programs** and **BASIC** select several at once. *Expected:* The field **Import** appears on the left.
2. Enter the **Target folder in the project**. It must be inside the project.
3. Choose the options:

| Option | Effect |
|---|---|
| **BASIC as source text** | a tokenized BASIC program is written as readable, numbered text |
| **Keep original file** | the unchanged file in addition |
| **Also as assembler** | machine programs as source text. This is purely mechanical: data appears as instructions and has to be checked by hand |

4. Click **Import into project**.

![The disk editor after clicking 'Import into project': the Import list shows which files were written to the project.](bild:disk-editor-uebernahme "The Import list after importing into the project.")

## The disks of a project

You set them up in the main section **Project**, page **Output**, in the card **Disks**. Changes are saved to the project file right away. When creating a project you can already choose the first disk under **More settings ▸ Disk**.

If the project has no disk yet, the card says “No disk image is created.” with one button each for creating a D64, D71, D81 or ATR image.

### The fields of a disk

| Field or button | Meaning |
|---|---|
| **Format** | D64, D71, D81 or ATR. When you change it, the file name stays and the extension changes |
| **Disk name** | the name in the header of the disk |
| **Image file** | default: `build/<folder>.<format>`, for further disks `build/<folder>-2.<format>`, `-3` and so on. The extension must match the format |
| **Usage (last build)** | how full the image is (“… of … blocks”, sectors on Atari); “–” before the first build |
| **Insert on start** | further disks only: **no**, drive 9, 10, 11 (Atari: D2:, D3:, D4:) |
| **Make start disk** | further disks only: swaps it with the first one |
| **Remove disk** | takes it out of the project; the built file stays |

### The content list

Below the fields you see what is written to the disk when building, in exactly this order.

| Column | Meaning |
|---|---|
| **No.** | position; the entry can be dragged by the handle **⠿** |
| **Entry** | **Built program**, **Project file** or **Editor data** |
| **Source** | the file in the project; ▲ shows that it is missing |
| **Name on disk** | this is what the entry is called for your program |
| **Load address** | editor data only; empty means “unchanged” |
| **Type** | PRG, SEQ or USR (not on Atari) |
| **Blocks** / **Sectors** | space needed; “–” as long as a program has not been built |
| **Order** | **↑**, **↓** and **✕** to remove |

Use **+ Built program** and **+ Project file …** to add entries.

- A **built program** is the result of a source file of the project.
- A **project file** is copied byte for byte, text files too. The suggestion is PRG for sources, `.prg` files and files with a load address, otherwise SEQ.
- **Editor data** are files from the editors (character set, sprites, screen, tiles, palette, song). They are turned into a binary file when building; with a **Load address** such as `$3000` the address is put in front.

As long as a disk has no list of its own, all programs of the project are on it. The same file may go on several disks, also under another name; the list points this out with “already on …”. An empty list is not allowed: if you want no disk, use **Remove disk**.

### Several disks

Each disk has a tab with name, format and, for the first one, the mark **Start disk**. A ▲ on a tab shows a problem; the arrow keys switch tabs. **+ Disk** creates another one, at first in the format of the first.

What **Make start disk** does: the two disks swap places. Each keeps its image file. The setting **Insert on start** belongs to the place, so the former start disk takes over the drive number of the new one. If you remove the first disk, the next one moves up.

### What is inserted at the start

| Start with | Start disk | Further disks |
|---|---|---|
| **VICE** (C64, C128, Plus/4, C16, VIC-20) | is in drive 8, the program is started from it | in drive 9, 10 or 11, as set |
| **atari800** | is in D1:; the program is started as without a disk | D2: to D4:, without gaps (D3: only if D2: is used too) |
| **Altirra** | is not inserted, only the program starts (with a note) | are not inserted |
| **Xemu** (MEGA65) | is not inserted, only the program starts (with a note) | drive 9 only (D81 or D64) |
| real MEGA65 | see [Real hardware](kapitel:hardware) | drive 9 only (Ethernet, built-in transfer) |
| other real hardware | see [Real hardware](kapitel:hardware) | are not inserted |
| Debugging (**F6**) | only the program, without a disk | are not inserted |

If the started program is not on the start disk, VICE loads it straight into memory and still puts the disk in drive 8. Projects with Turbo BASIC XL boot their own disk, and modules (cartridges) start without the project disk.

> **Info:** The built ATR image contains a file system but no DOS. It cannot be booted, and without a DOS a program can read it only sector by sector (SIO). If you need a bootable Atari disk, see the command line below (`--boot`, `--base`).

## Exercise: One program, two disks

You build a small BASIC program that lives on the start disk and reads a text from a second disk in drive 9.

### 1. Create the project

1. Create a new project: target system C64, language BASIC, name `zweidisk`. Under **More settings**, choose the format D64 for **Disk** and click **Create and open project**.
2. Replace the content of `main.bas` with:

```
print chr$(147)
print "reading from drive 9 ..."
open 2,9,2,"gruss,s,r"
@lesen:
get#2,a$:s=st
print a$;
if s=0 then @lesen
close 2
print
print "done."
```

`open 2,9,2,"gruss,s,r"` opens the sequential file `GRUSS` on device 9 for reading. `st` becomes different from 0 as soon as the last character has been read.

### 2. Create the text file

1. In the project tree, use **New file** to create a file `gruss.txt` (kind **Text (.txt)**).
2. Write a single line in capital letters into it and save:

```
HELLO FROM THE SECOND DISK!
```

The file is copied to the disk byte for byte. Capital letters appear as expected in the basic character set of the C64.

### 3. Set up the second disk

1. In the main section **Project**, open the page **Output** and click **+ Disk** in the card **Disks**. *Expected:* A second tab. Its list names the program of the project at first.
2. Enter `DATA` as **Disk name**.
3. Click **+ Project file …** and choose `gruss.txt`. *Expected:* An entry with the name `GRUSS` and the type SEQ.
4. Then remove the entry `main.bas` from this disk with **✕**. (First add, then remove: the list must not become empty.)
5. Set **Insert on start** to **Drive 9**.

![The card Disks with the two tabs of the exercise zweidisk: the second disk DATA is selected, with the file GRUSS as SEQ and Drive 9.](bild:disketten-zwei-reiter "Two disks in the project.")

### 4. Build and run

1. Press **F7**. *Expected:* The **Output** tab shows two disk lines, `build/zweidisk.d64` with `MAIN` and `build/zweidisk-2.d64` with `GRUSS`.
2. Press **F5**. *Expected:* VICE shows

```
READING FROM DRIVE 9 ...
HELLO FROM THE SECOND DISK!
DONE.
```

3. Cross-check: Set **Insert on start** to **no** and start again. *Expected:* Without a drive 9 set up, BASIC stops with `?DEVICE NOT PRESENT  ERROR`. (If a drive 9 is switched on in your VICE anyway, you get another message or no text.) Afterwards set the value back to **Drive 9**.

### 5. Check the result

1. Open `build/zweidisk-2.d64` in the disk editor. *Expected:* Disk `DATA` with one file `GRUSS` (SEQ, 1 block), 663 blocks free.
2. Click **Check**. *Expected:* “No problems found.”

## Disks on the command line

`vcc disk` creates and reads images without the user interface. This is useful for build scripts and for what the **Disks** card does not offer (MyDOS, boot program, subfolders).

| Call | Effect |
|---|---|
| `vcc disk d64 -o game.d64 --add prog.prg:GAME` | D64 with one file (also `d71`, `d81`, `atr`) |
| `--add file:NAME:SEQ` | set name and type (PRG is the default, there are also SEQ and USR) |
| `vcc disk atr -o x.atr --boot prog.xex` | Atari boot disk |
| `--format sd`, `ed`, `mydos`, `mydos:SECTORS` | DOS and size of an ATR |
| `--mkdir NAME` | create a subfolder (MyDOS) |
| `--base old.atr`, `--delete NAME` | use an existing ATR as a base, remove files |
| `vcc disk list game.d64` | show the directory |
| `vcc disk extract game.d64 NAME -o file` | take out a file |

## The project file

In the project file the first disk is stored under `disk`, all further ones under `disks`. VintageCoder up to 0.3.x writes only the first one and keeps `disks` when saving. Older versions lose your own content list (`entries`) when saving.

## Common problems

As long as a disk has a problem, the card **Disks** shows a note with ▲ and the sentence “As it is, building writes no image; the existing ones stay.” The program then starts without a disk.

### When setting up and building

| Message | Remedy |
|---|---|
| “Disk is full: … of … blocks.” | spread the entries over a further disk or choose a larger format |
| “Disk: missing file: …” | restore the file or remove the entry with **✕** |
| “Disk: the name “…” is used more than once.” | change one of the two names under **Name on disk** |
| “Disk: “…” is not a valid file name (…).” | follow the naming rules above (8+3 on Atari) |
| “Disk: there is no built program for ….” | the source file does not belong to the project (any more); set the entry again |
| “Disk: the output file … would be written more than once. Each disk needs its own file.” | change the **Image file**; upper and lower case do not count as a difference |
| “… is an input of the project and would be overwritten.” | choose a file below `build/` as **Image file** |
| “The image file must end in .….” | match the extension to the format |
| “… already exists. Outside build/ no existing file is overwritten.” | use another name or `build/` |
| “drive … is already taken by another disk.” | assign each drive only once |
| “The disk needs at least one entry.” | add the new entry first, then remove the old one, or **Remove disk** |
| “Disk not created: not all programs of the project were built” | first fix the errors in the **Problems** tab |

### When starting

| Message (beginning) | Meaning |
|---|---|
| “The disk … was not written by this build; only the program is started.” | build or disk error, see above |
| “The disk … holds no loadable program for …” | the program is missing in the list; it is loaded directly, the disk is in drive 8 |
| “The disk … is not inserted (starting with … cannot do that)” | this emulator gets the program only |
| “The disk … does not fit the target system” | change the format of the disk |
| “Drive …: … has not been built yet” | build with **F7** |
| “… is not inserted into …: atari800 fills the drives without gaps” | use the lower drive first |

### In the disk editor

| Message or observation | Meaning |
|---|---|
| “… in use but free in the BAM” or “used in the BAM but belongs to no file” | the allocation table does not match the files; save the files you need and create the disk anew |
| “sector … is used twice” | two file chains overlap; check the content of the files |
| “Disk full: …” | no room left when adding a file |
| “Directory full (64 files)” | limit of Atari DOS 2 |
| “The image is write-protected (flag in the ATR header)” | VintageCoder does not change such an image |
| **Add files …** is disabled | boot disk without a file system |
| “Only D64 with 35 tracks and no error info … is supported” | special formats with 40 tracks or appended error info are not opened |

## What next?

- Disks on real hardware: [Real hardware](kapitel:hardware)
- Reference: [Disk editor](hilfe:disks), [Building and running](hilfe:build), [Command line](hilfe:cli)
- Organizing memory: [Assembler](kapitel:assembler); ROM files: [ROM files and emulators on Linux](kapitel:emulatoren-roms)
