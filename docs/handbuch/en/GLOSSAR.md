# Glossary for beginners

Short explanations of the terms used in the manual. In alphabetical order, in simple words.

## A

**Accumulator (A)** - the most important working register of the 6502 processor. Almost all calculations and copy operations go through A.

**Address** - Each of the 65536 memory cells of an 8-bit computer has a number, the address. You usually write it in hexadecimal, for example `$d020`.

**Assembler** - a program that translates readable short codes like `lda #2` into machine code. The language itself is also called this. The assembler of VintageCoder is called **VCASM** (`vcasm`).

**Asset** - Everything that is not program text: sprite, character set, screen, tile set, palette, song. It lies in the project as a small text file. -> [Graphics and sound overview](kapitel:grafik-ueberblick)

**ATASCII** - the character code of the Atari 8-bit computers, the counterpart to PETSCII on the Commodore.

**ATR** - file format for disk images of the Atari 8-bit computers. -> [Disks](kapitel:disketten)

**AUTORUN** (autostart file) - name of a file that the Atari (`AUTORUN.SYS`) or Turbo BASIC XL (`AUTORUN.BAS`) loads and runs by itself after starting a disk. VintageCoder writes your Turbo BASIC program to the disk as `AUTORUN.BAS`. -> [Run Turbo BASIC XL](kapitel:basic)

## B

**BAM / VTOC** - the management table of a disk that notes which sectors are used (Commodore: BAM, Atari: VTOC).

**BASIC stub** - a tiny BASIC line like `10 SYS 2061` at the start of a machine program. It calls the machine program so that you can start it with `RUN`. In the assembler, the directive `.basicstub` creates it.

**Build** - create the finished program for the target system from the source code (key F7). The technical terms "compile" or "assemble" mean the same.

**Byte** - a memory place for a number from 0 to 255 (eight bits).

## C

**Carry** - flag C of the processor. It takes the carry of additions and shifts; clear it with `clc` before `adc`, set it with `sec` before `sbc`.

**Cartridge / bank** - a cartridge with ROM that starts when you switch on; banks are switchable parts of the cartridge that appear at the same address.

**Cell** - a place on the text screen (the size of one character); in the tracker an entry made of a note and an instrument. -> [Screen and tiles](kapitel:bildschirm-kacheln)

**Chain** (disk) - a file consists of sectors; each sector tells where the next one lies. -> [Disks](kapitel:disketten)

**Character set** - the table that assigns a dot pattern (usually 8x8 dots) to each screen code. -> [Character set editor](kapitel:zeichensatz)

**Color RAM** - the memory area that holds the color of each cell of the text screen on the C64 (from `$D800`). -> [Screen and tiles](kapitel:bildschirm-kacheln)

**Command palette** - a search window (Cmd/Ctrl+K) that finds commands, files, recently opened projects and the places of the navigation. -> [The user interface at a glance](kapitel:oberflaeche)

**Comment** - text in the source code that the translator skips. In the assembler it starts with `;` (or `//`), in BASIC at the start of a line with `;`.

**Control character** - a character that causes something instead of showing something, for example "clear screen". In source code you write them in curly braces: `{clr}`.

## D

**Debugger** - a tool with which you stop a running program, follow it step by step and look at its registers and memory.

**Dialect** (BASIC) - the form of BASIC that a computer has: BASIC V2 (C64, VIC-20), BASIC 7.0 (C128), BASIC 3.5 (Plus/4), BASIC 65 (MEGA65), Atari BASIC or Turbo BASIC XL.

**Directive** - an instruction to the assembler (or the BASIC translator), not to the processor. In the assembler it starts with a period (`.org`), in BASIC with `#` (`#include`).

**Disk image** (D64, D71, D81, ATR) - a file that holds the content of a disk sector by sector. -> [Disks](kapitel:disketten)

**Display List** - the list of instructions from which the Atari graphics chip ANTIC builds the picture line by line.

**DOS 2** - the file system of the Atari disks (Atari DOS 2, also the Turbo BASIC XL disk). VintageCoder reads and writes it in the ATR image.

## E

**Editor** - a tool in VintageCoder for one kind of file: Code editor, Sprite editor, Character set editor, Tile editor, Screen editor, Palette editor, Disk editor and Tracker. Each editor belongs to a main area. -> [Graphics and sound overview](kapitel:grafik-ueberblick)

**Emulator** - a program that imitates an old computer on today's computer. VintageCoder starts your program in an emulator like VICE (Commodore), atari800 or Altirra (Atari) and Xemu (MEGA65).

## F

**Frame** - A single image of a sprite; several frames one after the other make an animation.

## H

**Hexadecimal** - a way of writing numbers to base 16 with the digits 0 to 9 and a to f. In source code a `$` stands in front: `$ff` is 255. You write binary with `%`: `%1010` is 10.

**Hires / Multicolor** - Two drawing kinds for character sets and sprites: *Hires* has fine dots with one color, *Multicolor* has double-wide dots, but four color values per dot. -> [Character set editor](kapitel:zeichensatz), [Sprite and PMG editor](kapitel:sprites)

## I

**IDE** - *Integrated Development Environment*: editor, translator, debugger and other tools in one program. VintageCoder is an IDE.

**Include** - putting another file into the source code. In the assembler with `.include "file.asm"` or `#include <path>` for the system library.

**Instrument / envelope (ADSR)** - the tone color of a sound; the envelope describes how the volume changes: Attack (rise), Decay (fall), Sustain (holding level), Release (fading out).

**Interleave** - the distance at which consecutive sectors of a file lie on the disk; it decides the loading time. -> [Disks](kapitel:disketten)

**Interrupt** - the processor interrupts the running program, runs a routine of its own and then continues where it was. Sources are, for example, the graphics chip or a timer.

**Interrupt Disable** - flag I of the processor. `sei` sets it and thereby blocks the IRQ, `cli` releases it.

## K

**KERNAL** - the operating system of the Commodore computers, fixed in ROM. It offers routines like `CHROUT` (print a character), which you call with `jsr`.

## L

**Label** - a name for a place in the program. In the assembler it stands for an address and ends with a colon (`start:`), local labels start with a period (`.loop:`). In BASIC it replaces a line number: `@loop:` and `goto @loop`.

**Leftover cell** - a cell of the screen that does not fit into the tile grid. -> [Screen and tiles](kapitel:bildschirm-kacheln)

**Listing** - the `.lst` file that shows the address and the generated bytes for each line of the source code.

## M

**Machine code** - the numbers that the processor runs. An assembler creates them from your source code.

**Machine panel** - the panel on the right in the main area Code: target, state and result of the last build (Cmd/Ctrl+Alt+B). -> [The user interface at a glance](kapitel:oberflaeche)

**Macro** - a named short form for several lines. The assembler inserts the text of the macro at each call. A macro is not a subroutine.

**Main area** - one of the seven areas that stand next to each other in the header bar: Home, Project, Code, Graphics, Music, Data and Debug. For Project, Graphics and Data the active button shows its subarea ("Graphics · Sprites ▾"); a click on it opens a menu with the subareas. -> [The user interface at a glance](kapitel:oberflaeche)

## N

**Nibble** - four bits, that is exactly one hexadecimal digit. A byte consists of two nibbles.

## O

**Onion Skin** - (English, is not translated) shows the previous frame as a pale shadow under the current one, so that you draw movements cleanly.

**Opcode** - the number that names a processor instruction. The listing shows it before the operand: in `a9 02`, `a9` is the opcode of `lda #`.

**Overflow** - flag V of the processor. It shows that the result of a signed calculation no longer fits into a byte.

## P

**Palette** - a table that assigns colors to color numbers. The MEGA65 has 256 freely changeable entries. -> [Palettes](kapitel:paletten)

**Pattern / order** - A pattern is a table with a fixed number of rows; the order decides in which sequence the patterns are played.

**PETSCII** - the character code of the Commodore computers (letters, graphic characters, control characters like "clear screen").

**Pixel value** - the "color" that a pixel carries as a number (for example 0 = transparent); which real color is behind it is decided by a register or the palette. -> [Sprite editor](kapitel:sprites)

**PLAY** - BASIC 65 command of the MEGA65 that plays a string of notes. -> [PLAY tracker](kapitel:play-tracker)

**PMG (Player/Missile Graphics)** - The sprites of the Atari: four players (8 dots wide) and four missiles. -> [Sprite and PMG editor](kapitel:sprites)

**Profile** - decides which system and which kind of file a character set, sprite or screen is (for example `c64.char.hires`). -> [Character set editor](kapitel:zeichensatz)

**Program Counter** - register PC with the address of the next instruction.

**Project** - a folder with a project file (`.vcprj`), your source files and the built programs.

**Project area** - the main area **Project** (Cmd/Ctrl+Alt+0) with the subareas Overview, Settings, Output and Export. Here you set what applies to the whole project. -> [Projects and files](kapitel:projekte)

**Property** (tile) - a freely named feature of a tile, for example "solid"; your program can query it. -> [Screen and tiles](kapitel:bildschirm-kacheln)

## R

**Raster interrupt** - an interruption that the graphics chip triggers at a certain screen line; ideal for calling a play routine exactly once per frame.

**Register** - a tiny memory cell in the processor (A, X, Y) or in a chip (for example the register of the border color at `$d020`).

**ROM** - fixed built-in memory of a computer with operating system, BASIC and character set. VintageCoder does not ship original ROMs; you provide your own images.

## S

**Screen code** - the numbers that the screen memory of the C64 and related computers expects. They differ from PETSCII. In the assembler, `.screencode` turns text into screen codes.

**Sector** - a piece of a disk (usually 256 bytes); track and sector give its position. -> [Disks](kapitel:disketten)

**Segment** - A connected block of generated bytes at a fixed address; `.segment` gives it a name and an allowed range (error E301 if violated).

**Setup assistant** - the guided dialog for setting up VintageCoder (systems, emulators, ROMs, hardware, design, project folder). It opens by itself on the first start, shows a list of changes before writing, and can be opened again from the **Help** menu. -> [Installation and first-time setup](kapitel:installation)

**SID / POKEY** - sound chips of the C64 (3 voices) and the Atari (4 voices).

**Sidebar** - the column on the left in the main areas Code, Graphics, Music and Data with the file tree of the project (Cmd/Ctrl+B). -> [The user interface at a glance](kapitel:oberflaeche)

**Snapshot** - in the Debug area it reads the screen, character set and sprites from the halted computer and stores them as files.

**Source code** - the text file that you write (`.asm` for assembler, `.bas` for BASIC).

**Speed** (tracker) - the number of frames per row; it decides the tempo. -> [Tracker](kapitel:tracker)

**Sprite pointer** - A byte (on the C64 `$07F8`+n) that tells the graphics chip in which 64-byte block the data of a sprite lies (address divided by 64).

**Start program** - the program of a project that F5 starts. You set it in the project area (subarea **Settings**, field **Start program**).

## T

**Target** - see *target system*. In the project file and in the source code (`.target c64`) stands the identifier of the target system.

**Target character set** - The character set that is created at export from all used characters of all tiles.

**Target system** - the old computer you program for: C64, C128, Plus/4 / C16, VIC-20, Atari 800 XL/XE or MEGA65.

**Tile / tile set / map** - A tile is a building block made of several characters (for example 2x2). A tile set collects tiles, a map (screen bank) says which tile stands where. -> [Screen and tile editor](kapitel:bildschirm-kacheln)

**Tracker** - a music program in which notes stand in tables: columns are voices, rows are steps in time. -> [The Tracker](kapitel:tracker)

**Tray** - the area below the editor with the tabs Problems, Output, Tests, Search and Outline (Cmd/Ctrl+J). -> [The user interface at a glance](kapitel:oberflaeche)

## V

**VC standard** - the own character sets of VintageCoder (free under CC0, may be passed on) that take the place of the original font without a ROM. -> [Character set editor](kapitel:zeichensatz)

**Video standard (PAL/NTSC)** - a television standard with 50 or 60 frames per second; it decides the color look (Atari) and the tempo of music.

**Voice (channel)** - a sound track that a sound chip can play at the same time as others. -> [Tracker](kapitel:tracker)

## Z

**Zen mode** - hides the sidebar, tray, panel and status bar so that only the editor remains (Cmd/Ctrl+Alt+Z). -> [The user interface at a glance](kapitel:oberflaeche)

**Zero page** - the first 256 bytes of memory (addresses `$00` to `$ff`). The processor reaches them with shorter and faster instructions.
