---
id: systeme
titel: Target systems compared
reihenfolge: 19
stufe: Beginner
zeit: 20 minutes
siehe_auch: [willkommen, erstes-projekt, debugger, tests, grafik-ueberblick]
referenz: [overview, c128-plus4, vic20, mega65, mega65-hardware, roms, settings]
teil: Part V: Disks, systems, hardware
i18n_status: maschinell
i18n_quelle: 645051d03577
---

# Target systems compared

**Goal:** You learn what sets the individual computers apart and can choose the system you want to program for. For each system you find an example project to try out.

A **target system** is the computer your program is built for. You choose it in the dialog **Create new project** (see [Your first project](kapitel:erstes-projekt)), and it is stored in the project file. The header shows it in the **Run target** button together with the run target. With `.target` in the source you set it for one file (for example `.target c64`).

## What you need

- VintageCoder with emulators set up (see [Welcome to VintageCoder](kapitel:willkommen)). For some systems you also need ROM files (see below and the help page "ROM files").
- A bit of curiosity: all systems here have a 6502 processor or a close relative, so many things are similar.

## Overview

| System | Identifier | Processor | Graphics | Sound | Emulator in the IDE | Debugger |
|---|---|---|---|---|---|---|
| Commodore 64 | `c64` | 6510 | VIC-II | SID | VICE (x64sc, x64); Denise (run only) | yes, several breakpoints (VICE) |
| Commodore 128 | `c128` | 8502 (C128 mode) | VIC-IIe, VDC | SID | VICE (x128) | yes |
| Plus/4 / C16 (also C116) | `plus4` | 7501/8501 | TED | TED | VICE (xplus4) | yes |
| VIC-20 | `vic20` | 6502 | VIC-I | VIC-I | VICE (xvic) | yes |
| Atari 800 XL / XE | `atari8` | 6502C (Sally) | ANTIC, GTIA | POKEY | atari800, Altirra | atari800: one breakpoint |
| MEGA65 | `mega65` | 45GS02 | VIC-IV | four SIDs | Xemu | one breakpoint |

For all of them: build with **F7**, run the start program with **F5**, debug it with **F6**. Which emulator starts is set in the settings under **Targets and hardware** (section **Emulators**). A click on the **Run target** button in the header chooses another device instead of the default emulator, for example an Ultimate 64.

### Clock, lines, cycles

If you write raster programs, you need these values (per standard, from the target data):

| System | Standard | Clock | Lines per frame | Cycles per line |
|---|---|---|---|---|
| C64 / C128 | PAL | 985 248 Hz | 312 | 63 |
| C64 / C128 | NTSC | 1 022 727 Hz | 263 | 65 |
| Plus/4 | PAL | 886 724 Hz | 312 | 57 |
| VIC-20 | PAL | 1 108 405 Hz | 312 | 71 |
| Atari 8 bit | PAL | 1 773 447 Hz | 312 | 114 |
| Atari 8 bit | NTSC | 1 789 773 Hz | 262 | 114 |
| MEGA65 | PAL | 40 500 000 Hz | 625 | 810 |

## Commodore 64 (`c64`)

The classic. Programs start with a small BASIC stub (`.basicstub`) at `$0801`.

- **Memory:** 64 KB RAM. RAM from `$0000` to `$9FFF`, BASIC ROM at `$A000`, free area `$C000` to `$CFFF`, I/O at `$D000` to `$DFFF`, KERNAL ROM at `$E000`. The screen is at `$0400` by default. Memory switching is done in the processor port `$0001`; the Memory map shows presets for this (for example "All RAM").
- **Graphics:** VIC-II with 8 sprites, text mode and bitmap. In the IDE there are the sprite, character set, screen and tile editors for this.
- **Sound:** SID, in the tracker with three voices.
- **Emulator:** VICE, either **x64sc** (cycle exact) or **x64** (fast).
- **Debugger:** full range (several breakpoints, data breakpoints, emulator picture, snapshot).
- **Tests:** cycle measurement and the default trap address exist only here so far; mailbox `$033C`.
- **Real hardware:** The **Ultimate 64 / II+** can be connected over the network (run, view memory in the debugger; mailbox tests and cycle measurement on the Ultimate 64 from the command line). Setup and exercises: [Real hardware](kapitel:hardware).
- **Example:** `examples/c64/hello`, `examples/c64/figur` (sprites), `examples/c64/musik`, `examples/c64/jumprun`, `examples/c64/prallball`, `examples/c64/programmtest`. Machine code in BASIC (see [BASIC](kapitel:basic)): `examples/c64/asm_block`, `examples/c64/asm_im_basic`.

![The example project hello in the editor: the project tree in the sidebar on the left, the source in the middle, and the C64 target system in the header.](bild:system-vergleich-c64 "The C64 example hello: project tree, source and the target system in the header.")

## Commodore 128 (`c128`)

In this IDE, the C128 starts in **C128 mode** with CPU 8502 (the same instruction set as the 6510). If you want C64 mode, use the target system `c64`. The Z80 is not available.

- **BASIC:** BASIC 7.0 (dialect `basic7`); programs start at `$1C01`. `.basicstub` creates `SYS 7181` at `.org $1c01`.
- **Chips:** VIC-IIe (with `$D02F` keyboard and `$D030` 2 MHz mode), SID, two CIAs, the memory controller MMU (`$D500`, `$FF00`) and the **VDC** for the 80-column screen (`$D600`, `$D601`).
- **Graphics and sound:** The C64 profiles (sprites, character sets, screens, tiles, tracker) are also available in the C128 project. VDC graphics and an MMU helper in the assembler do not exist yet.
- **Emulator:** VICE **x128**; the debugger talks to its binary monitor. In the area **Debug** (only in a debug session), you choose at the picture of the emulator, under **Picture source**, between **VIC-II** (40 columns) and **VDC** (80 columns).
- **Tests:** mailbox at `$0B00`.
- **Disks:** D64, D71 and D81.
- **Example:** `examples/c128/hello`, `examples/c128/figur`, `examples/c128/prallball`, `examples/c128/prallball_vdc`.

## Plus/4 / C16 (`plus4`)

- **BASIC:** BASIC 3.5 (dialect `basic35`); programs start at `$1001`. `.basicstub` creates `SYS 4109` at `.org $1001`.
- **Chip:** The **TED** does picture and sound in one. It has **no sprites**, and there is no SID.
- **Graphics and sound:** there are editors for character sets, screens, tiles and songs; they apply to all memory sizes.
- **Memory:** color RAM at `$0800`, screen at `$0C00`. You choose 16, 32 or 64 KB under **Project → Settings** in the field **Memory** (default 64 KB; free for BASIC: 12277, 28661 or 60671 bytes). The **C16 and C116** are the target with 16 KB; they have no user port. F5 starts VICE to match your choice. `c16` still works as an alias for `plus4` with 16 KB (`.target c16`, `--target c16`, older projects). A program that fits into 16 KB also runs on the Plus/4.
- **Emulator:** VICE **xplus4**.
- **Example:** `examples/plus4/hello`, `examples/plus4/figur`, `examples/plus4/musik` (with 16 KB, they run on C16 and Plus/4), `examples/plus4/jumprun`, `examples/plus4/prallball`.

## VIC-20 (`vic20`)

In Germany, the VIC-20 was called "VC-20".

- **Chips:** VIC-I (picture and sound, border and background in `$900F`), two VIAs.
- **BASIC:** BASIC V2.
- **Memory expansion:** This is the special feature of this system. The expansion is stored in the project file; you choose it in the dialog **Create new project** (under **More settings**, field **Memory expansion**) or by hand in the project file. BASIC start, screen and color RAM depend on it:

| Expansion | BASIC from | Screen | Color RAM |
|---|---|---|---|
| Basic machine (5 KB) | `$1001` | `$1E00` | `$9600` |
| with 3 KB | `$0401` | `$1E00` | `$9600` |
| 8, 16, 24 or 35 KB | `$1201` | `$1000` | `$9400` |

  So write your program with `.org BASIC_START` instead of a fixed address, so that it adapts to the expansion. The system file `#include <vic20/hardware.asm>` provides `SCREEN_RAM`, `COLOR_RAM` and `BASIC_START`.
- **Graphics and sound:** editors for character sets (hires, multicolor), the screen (22x23 characters) and tiles (11x11). The tracker has four voices. The chip has only **one shared volume**; envelopes therefore only switch the voices on or off.
- **Cartridges:** `.cartridge "a0", "NAME"` creates a raw 8 KB image (only without banks).
- **Emulator:** VICE **xvic**, with the matching `-memory` argument.
- **Example:** `examples/vic20/hello`, `examples/vic20/figur`, `examples/vic20/musik`, `examples/vic20/prallball`.

## Atari 800 XL / XE (`atari8`)

The Atari is **not a Commodore**: chips, memory and program format are different, only the processor is related.

- **Chips:** **ANTIC** (display lists) and **GTIA** (colors, players/missiles) for the picture, **POKEY** for sound, **PIA** for memory switching.
- **Graphics:** The ANTIC works with a **display list**; the snapshot in the debugger reads it and the color shadow registers (only ANTIC mode 2 and no bitmap). In the IDE there is an editor for players/missiles (PMG), for character sets, screens and tiles. In the Atari editors you choose the video standard PAL or NTSC on the right.
- **Sound:** POKEY, in the tracker.
- **Program format:** output as **XEX** (default), ATR (disk image) or BIN. Unlike on the C64, there is no BASIC stub: you set the start point with `.run start`, for example `.org $2000` ... `.run start`.
- **BASIC:** Atari BASIC or Turbo BASIC XL. The files are created in the SAVE format, which you load with `LOAD` or `RUN`. Turbo BASIC XL starts from a disk that you provide yourself (not included); VintageCoder writes your program as `AUTORUN.BAS` into a copy of it. See [Start Turbo BASIC XL](kapitel:basic).
- **Models:** 800 XL (64 KB), 130 XE (128 KB with bank switching through PORTB `$D301`) and 800 (48 KB, different operating system, no BASIC ROM).
- **Memory:** page 6 (`$0600` to `$06FF`) is free for users; in the operating system `$00` to `$7F` take the zero page (BASIC and OS), `$80` to `$FF` are free without BASIC. On the Atari 800 XL/XE there are bank presets in the Memory map.
- **Operating system:** For character sets from the ROM you need the operating system ROM (see help page "ROM files").
- **Emulator and debugger:** **atari800** or **Altirra**. For debugging, VintageCoder takes **Fujisan** if it is found and the program is an `.xex` (several breakpoints, pause button, picture), otherwise atari800; atari800 knows **only one** breakpoint at a time, cannot be paused with a button (**F8 in the emulator window**) and shows no picture. There are no data breakpoints on the Atari.
- **Tests:** mailbox at `$0600`.
- **Example:** `examples/atari/hello`, `examples/atari/figur`, `examples/atari/musik`, `examples/atari/jumprun`, `examples/atari/prallball`. Machine code in BASIC (see [BASIC](kapitel:basic)): `examples/atari/asm_block`, `examples/atari/asm_im_basic`.

## MEGA65 (`mega65`)

A modern rebuild in the C65/C64 style with 40 MHz.

- **CPU:** 45GS02, an extension of the 65CE02 with 32-bit pointers and the Q register. New instructions are `ldz`, `phw`, `lbra`, `ldq` and more.
- **BASIC:** BASIC 65; programs start at `$2001` (`.basicstub` at `.org $2001`).
- **Graphics:** **VIC-IV** with text up to 640 pixels wide, full color characters with 256 colors and wide sprites. **Important:** The extended registers are **locked** after power-on. You unlock them at the start of the program with the macro `mega65_enable_vic4` (writes `$47` and `$53` to `$D02F`).
- **Sound:** **Four SIDs** (`$D400`, `$D420`, `$D440`, `$D460`), in the tracker 12 voices. In addition there is the **PLAY tracker** for BASIC programs with `PLAY` strings (see [PLAY tracker](kapitel:play-tracker)).
- **Palettes:** 256 colors with 8 bits per channel (see [Palettes](kapitel:paletten)).
- **Format:** PRG, or as a disk image **D81**.
- **Emulator:** **Xemu** (`xmega65`). For it you need a MEGA65 ROM file in the ROM folder (Settings > **ROMs**); the name does not matter. Starting takes about 15 seconds.
- **Debugger:** registers, memory, pause/continue and single step are possible, but only **one** breakpoint per session. Xemu stops at the breakpoint only *after* the instruction; the program counter is then on the following instruction. Data breakpoints exist only as slow watching by single step. The section **Screen** in the area **Debug** shows no picture for the MEGA65. On **macOS**, debugging with Xemu does not work at present: Xemu crashes as soon as it is resumed after being paused. F5 works.
- **Real hardware:** You connect a MEGA65 to the computer over USB or Ethernet (Settings > **Targets and hardware**). The **Connection** is set to **Automatic (recommended)**: enter the serial port (USB) and/or switch on **Use Ethernet**. Both are tested on a device. The disk transfer has so far only been tried with a second card (see help "MEGA65 on hardware").

> **USB needs a JTAG adapter.** To connect over USB, a JTAG adapter must be installed inside the MEGA65 (for example Trenz TE0790-03). The same requirements apply as for the official mega65-tools.

What works over which connection, how you set up the machine and what you need for it is described in the chapter [Real hardware](kapitel:hardware).

- **Example:** `examples/mega65/hello`, `examples/mega65/figur`, `examples/mega65/musik`, `examples/mega65/jumprun`, `examples/mega65/prallball`. Machine code in BASIC (see [BASIC](kapitel:basic)): `examples/mega65/asm_block`, `examples/mega65/asm_im_basic`.

> **Caution:** In this chapter, the MEGA65 has the most stumbling blocks: ROM file needed, VIC-IV must be unlocked, only one breakpoint. It is best to start with `examples/mega65/hello`.

## Step by step: Try an example for each system

1. Open an example project from the folder `examples/` through the start page or **File > Open project ...** (**Cmd/Ctrl+Shift+O**), for example `c64/hello`.
2. Press **F7** (Build). In the tab **Output** of the tray below the editor you see the result, for example `hello.asm -> build/hello.prg` with the size in bytes.
3. Press **F5** to run the program in the emulator, or **F6** to debug it.
4. Repeat this with `c128/hello`, `plus4/hello`, `atari/hello`, `mega65/hello` and `vic20/hello`. These examples build without errors.

## Common problems

| Problem | Cause and solution |
|---|---|
| The emulator does not start | Check the path: Settings > **Targets and hardware**, section **Emulators**. If the field stays empty, the IDE searches by itself. On Linux see [Emulators on Linux](kapitel:emulatoren-roms). |
| For the MEGA65, the IDE reports a missing ROM | Put the ROM file into the ROM folder (Settings > **ROMs**, help page "ROM files"). |
| The VIC-IV register does nothing | The VIC-IV is locked: call `mega65_enable_vic4` at the start of the program. |
| The VIC-20 program only runs on the basic machine | A fixed address (`.org $1001`) applies only there. Use `.org BASIC_START`. |
| Atari program does not start | `.run start` is missing. |
| On the Plus/4 there is no sprite editor | The TED has no sprites, and there are no profiles for them yet. |
| Debugger on the Atari does not stop | atari800 cannot be paused with a button: set a breakpoint or press **F8** in the emulator window. |
| I have a program for the C64 and want to start it on the C128 | Change `.target` to `c128` (C128 mode; BASIC and start address differ) or stay with `c64`. |

## What next?

- Your first project on another system: [Your first project](kapitel:erstes-projekt).
- The graphics and sound tools: [Graphics and sound overview](kapitel:grafik-ueberblick).
- For looking things up: [C128 and Plus/4](hilfe:c128-plus4), [VIC-20](hilfe:vic20), [MEGA65](hilfe:mega65), [MEGA65 on the device](hilfe:mega65-hardware), [ROM files](hilfe:roms).
