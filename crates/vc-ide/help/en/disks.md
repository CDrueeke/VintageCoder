# Disk Editor

The disk editor opens disk images of the formats **D64**, **D71**, **D81** and **ATR** (Atari: DOS 2.0S, DOS 2.5, MyDOS). You find it in the main area **Data**, menu **Disk**. It also runs without a project; a project must be open only to take files into it.

To open:
- Click the image in the project tree,
- the button **Open disk image ...** in the disk editor,
- drag the image from Finder or Explorer onto the window,
- the command palette (Cmd/Ctrl+K) with the command **Open disk image ...**.

You create an empty image with **New disk ...** (format D64, D71, D81 or ATR, plus name and ID; for ATR you choose the DOS instead: **DOS 2.0S** as the default, **DOS 2.5 (enhanced density)** or **MyDOS** with 720 to 65535 sectors). Only one image is open at a time.

## Using it
On the left the card **Disk** (format, usage, actions), in the middle **Directory** and **Allocation map**, on the right the **Sector**.
- **Save** writes the image, **Save as ...** saves a copy under a new name. **Add files ...** puts files on the disk (not on a disk without a file system). You can also drag a file from the project tree onto the disk editor. If the disk editor is in its own window, drag the file in the main window onto the note “Disk editor is in its own window”; it goes onto the disk that is open there. You can drag files from Finder or Explorer onto the disk window itself. Cmd/Ctrl+S saves too. Unsaved changes ("Image not saved") are lost when you close; **Close disk image** asks first.
- **Delete file:** select the row and press **Delete file** (or the Del key). The blocks become free; **Undo** brings the file back, and the image file only changes when you save. Protected files (lock) and MyDOS folders with content stay.
- **Directory:** the files with names (PETSCII on Commodore, ATASCII on Atari), type, blocks, size and start. A lock shows a protected file, **Autostart** the start file.
- **Check** checks the BAM or VTOC, the directory and the file chains; the result appears in the **Check report**.
- **Allocation map:** one row per track, one box per sector. The colors mean Selected file, Used, Directory and Header/BAM; sectors with errors are red. **Show chain** colors all sectors of the chosen file. A click or the arrow keys choose the sector.
- **Sector** (card on the right): shows the bytes of the chosen sector in hex and as characters; pointer bytes are highlighted. **Follow ▶** jumps to the next sector ("End of chain" at the end), **Back** goes back along the path.
- **Insert in emulator** starts the default emulator of the system with this disk (drive 8 on Commodore, D1: on Atari). The image must be saved beforehand; otherwise the button is disabled.

## Adding files to the project
With the check mark for each file (column **Mark**), you mark it; **All**, **None**, **Programs** and **BASIC** choose several at once. Then the box **Import** appears on the left. **Import into project** writes the files to the **Target folder in the project**; it must be inside the project. Options:
- **BASIC as source text:** the tokenized program is translated back into readable, numbered text.
- **Keep original file:** also the unchanged file.
- **Also as assembler:** machine programs as source text. This is purely mechanical, data appears as instructions and must be checked by hand.

## GEOS files (CVT)
GEOS files are more than one sector chain (an info block, and for VLIR a record block with several chains). VintageCoder keeps that structure: adding one to the project from a D64, D71 or D81 image creates a **CVT** file (`name.cvt`, as "Convert" does on the C64). If such a file is in a project's disk list and its type stays **GEOS**, the build creates a GEOS file again (name from the file; a name you enter is kept as written, including lower case). With type PRG, SEQ or USR the CVT file goes onto the disk unchanged. **Add files ...** in the disk editor and `vcc disk … --add file.cvt` convert it the same way. The disk is not formatted as a GEOS disk (no border block); this has not been checked under GEOS yet.

## Formats
| Format | System | Layout |
|---|---|---|
| D64 | C64, 1541 | 35 tracks, 683 sectors |
| D71 | C64/C128, 1571 | 70 tracks (2 sides), 1366 sectors |
| D81 | C64/C128/MEGA65, 1581 | 80 tracks of 40 sectors, 3200 sectors |
| ATR | Atari, DOS 2.0S | 720 sectors of 128 bytes |
| ATR | Atari, DOS 2.5 (enhanced density) | 1040 sectors of 128 bytes |
| ATR | Atari, MyDOS | 720 to 65535 sectors, 256 bytes from 720 on, with folders |

Atari disks with DOS 2.0S, DOS 2.5 and MyDOS can be read, written and reordered; **Add files ...** adds to the main directory. An image with the write-protect flag in the ATR header stays unchanged. For ATR,

A project can have its image written when building: section `disk` of the project file (format, name, output file, programs), selectable as "Disk" in the dialog "New project". You set contents and order in the **Project** area, page **Output**, in the **Disks** card: built programs and project files, each with its name on the disk. Files from the editors (character set, sprites, screen, tiles, palette, song) are written as a **binary file with a load address** when building (column **Load address**, one entry per part); without an address the file is copied unchanged.

## Several disks per project
Each disk has a tab in the **Disks** card (name, format, the mark **Start disk** on the first one). **+ Disk** adds a further one with its own format, disk name, image file and list. Building writes all of them.
- **Make start disk** swaps the shown disk with the first one; each keeps its image file.
- **Usage** shows how full the image of the last build is; the column **Blocks** (Atari: **Sectors**) shows what each entry takes ("–" while a program is not built yet). If something does not fit or a file is missing, the note appears at the disk concerned.
- The same file may go on several disks, also under another name.
- You change the **order** of the entries with **↑**/**↓** or by dragging the handle **⠿** in front of the number; a line shows where the entry lands, **Esc** cancels.
- The first disk is the **start disk**: it is what the placeholder `{disk}` means.
- **Insert on start** (on each further disk): **no** (default) or drive 9, 10, 11 (Atari: D2:, D3:, D4:). The start disk is part of running even without this choice (see [Build and run](help:build)). Each drive may be used only once.
  - **VICE** (C64, C128, Plus/4, C16, VIC-20): all drives with a matching drive type (D64: 1541, D71: 1571, D81: 1581). Drive 8 holds the start disk.
  - **atari800:** the drives are filled without gaps; D3: only exists if D2: is used too.
  - **Xemu** (MEGA65): **drive 9** only, as D81 or D64. What the program writes there ends up in the image file. Xemu does not insert the start disk.
  - **Real MEGA65** (Ethernet): **drive 9** as D81 or D64, together with the start disk; not checked on the device yet (see [MEGA65 on the device](help:mega65-hardware)).
  - **Altirra and other real hardware** do not insert further disks; the output says so when you run. The same applies to starting in the debugger.
- Without your own value the images are named `build/<folder>.<format>`, `build/<folder>-2.<format>`, `build/<folder>-3.<format>`. The field **Image file** changes that; the extension must match the format. Outside `build/` the field does not accept a file that already exists.
- Two disks with the same image file are an error, even if only upper and lower case differ. The same applies to an image file that is an input of the project.
- If something is missing for one disk or does not fit on it, no image is written; the existing ones stay as they are.
- **Remove disk** takes a disk out of the project (the built file stays). If you remove the first one, the next one moves up. Disks without their own image file then get the default of their new position.
- In the project file the first disk stays under `disk`, all further ones are under `disks`. VintageCoder up to 0.3.x writes only the first one and keeps `disks` when saving.

## Command line
`vcc disk <format> -o output --add file[:NAME[:TYPE]]` creates an image (`d64`, `d71`, `d81`, `atr [--boot prog.xex]`). With `d64`, `d71` and `d81`, `:TYPE` sets the file type: `PRG` (default), `SEQ` or `USR` (for example `--add data.txt:CONFIG:SEQ`); `REL` is not created. The directory listing shows the type; the project file and the disk editor still create PRG. For ATR, `--format sd|ed|mydos|mydos:SECTORS` selects the file system, `--mkdir NAME` creates a folder with MyDOS, and names may then be `FOLDER/NAME.EXT`. `vcc disk atr -o new.atr --base old.atr` changes a copy; the base image stays unchanged. `vcc disk list x.d64` shows the directory and checks the BAM, `vcc disk extract x.d64 NAME -o file` gets a file back. The images are cross-checked with `c1541`.
