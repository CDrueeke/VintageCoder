# Export

The editors for sprites, character sets, palettes, tiles, screens and songs have the button **Export ...** (menu File > Export ..., **Cmd/Ctrl+Shift+E**). It opens the export dialog for the file that is open in the editor. A strip with the output file and the chip "current" or "outdated" does not exist in the user interface yet.

![The 'Export' dialog over the sprite editor for graphics/bit.vcsprite. At the top are the formats Assembler, Constants, Binary, PRG and BASIC DATA (Assembler selected), below that the name field with 'bit' and the generated assembler text. At the bottom are the ready files, the choice 'Target in the source' with figur.asm and the buttons 'Cancel', 'Test in emulator', 'Save in project', 'Insert as include' and 'Copy into source'.](bild:grafik-exportieren "The export dialog with format, name, generated text and target choice.")

The exported files and the formats are free to use (see [License and acknowledgements](help:license)).

## The dialog
- **Format** (segment switch):

| Format | File in `build/export/` | Content |
|---|---|---|
| Assembler | `<name>.asm` | data as `.byte` lines with labels, plus constants (colors, sizes, for sprites the count and modes) |
| Constants | `<name>.inc` | `<name>_len` for each part and, if an address is given, `<name>_addr` |
| Binary | `<name>.bin` | the raw data, for several parts one file per part |
| PRG | `<name>.prg` | the raw data with a load address |
| BASIC DATA | `<name>.data.bas` | `DATA` lines with the label `@<name>`, to be included with `#include` (see [BASIC](help:basic-directives)) |

- **Name:** the label that is used as the prefix of the names in the export.
- **Address:** optional for *Constants*, the load address for *PRG* (`$2000`, `0x2000` or decimal). An invalid entry turns red, and for PRG it blocks the actions.
- **File list:** the files that this format creates, with their sizes.
- **Include loader:** only for BASIC DATA. Instead of the data alone you get a part of the program that loads them into memory, protects that memory and, if you like, shows them (see [DATA loader](help:basic-directives)). It works on the C64, C128, Plus/4, C16, VIC-20, MEGA65 and Atari; which media each system takes is listed under [DATA loader](help:basic-directives). Where there is no loader, **Include a read routine** takes its place.
- **Include a read routine:** only for BASIC DATA and where there is no loader (PET, VIC-20 character sets from 8 KB, sprites on Plus/4, C16 and VIC-20, palettes except on the MEGA65, maps, tracker songs except on the C64, tile banks on the PET and VIC-20): the routine reads the DATA lines into memory with POKE, starting at the **Address** (call it with GOSUB).
  - **Activate right away:** the call also shows the sprite, character set or screen; otherwise it only loads.
  - **Memory location:** *Automatic* or *Own address* (an error appears below the field).
  - **Memory use:** target areas, protected limit, free memory afterwards, room in the program, loading time and the call. Without a suitable program the numbers are marked as estimated.
- **Target in the source:** the open source file into which the text is inserted (assembler for the format Assembler, BASIC for BASIC DATA).
- **Preview:** calculates the current state of the editor file, including unsaved changes, in a temporary folder. Nothing is created in the project. Tabs: *Text* and, except for BASIC DATA, *Hex* (the first bytes of the first file). Below it, it says "Ready: n files, n bytes" or, in red, the error.
- There is no choice of an assembler dialect (there is only `vcasm`) and no compression.

## Actions
- **Test in emulator:** saves, exports as assembler, builds the project and runs it like F5. With a loader it writes the small program `build/export/loader_test.bas` (call and loader) instead, builds it and runs it.
- **Save in project:** saves the editor file and writes the files of the chosen format to `build/export/`. The dialog stays open.
- **Insert as include** (for Assembler and BASIC DATA): saves, exports and inserts an `.include` line into the source file chosen under **Target in the source**. With a loader it is the line `#include "…" loader`, which includes the media file itself; the message names the call. If no matching source file is open: first open the file into which you want to insert.
- **Copy into source** (for Assembler and BASIC DATA): writes the text itself at the cursor line of this source file, without an include. With a loader it goes to the **end** of the file, because it starts with `END`; call it with `GOSUB` at the start of the program.

Without opening the file: right-click a sprite, player/missile, character set, screen or palette file in the project tree > **Insert with loader …**.

## Automatic export
To include a file in a program you do not need the export: `.include "graphics/hero.vcsprite"` converts the file itself when you build (see [Including media files](help:asm-media)). The dialog is the manual way with a free choice of format, name and address. On the command line: `vcc media export file --format asm|inc|bin|prg|data`.
