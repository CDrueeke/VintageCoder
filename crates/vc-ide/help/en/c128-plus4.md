# C128 and Plus/4

Two more Commodore targets, both with their own BASIC dialect and emulator (VICE).

## Commodore 128 (`c128`)
- **C128 mode**, CPU `8502` (6502 instruction set like the 6510, processor port `$00/$01`). C64 mode stays the target `c64`.
- BASIC 7.0 (dialect `basic7`), programs start at `$1C01`; `.basicstub` creates `SYS 7181` at `.org $1c01`.
- Chips: `vic2`, `vic2e` (`$D02F` keyboard, `$D030` 2 MHz mode), `sid`, `cia1`, `cia2`, `mmu128` (`$D500`), `mmu128cfg` (`$FF00`-`$FF04`), `vdc` (80 columns, `$D600/$D601`).
- Graphics and sound: the VIC-II and SID profiles of the C64 (sprites, character sets, screens, tiles, tracker) are also available in a C128 project.
- F5 starts `x128 -autostart`; the debugger talks to the binary monitor of VICE.

## Plus/4 / C16 (`plus4`)
One target for the whole 264 series: Plus/4, C16 and C116. They have the same processor, the same TED and the same memory layout; they differ mainly in the amount of memory.

- CPU `7501` (6502 instruction set, port `$00/$01`), chip **TED** (`ted.*`: colors, raster `ted.raster_lo`, timers, two sound voices), `acia6551`, `plus4io`.
- BASIC 3.5 (dialect `basic35`), programs from `$1001`; `.basicstub` creates `SYS 4109` with `.org $1001`.
- The TED has no sprites and no SID. Character sets, screens, tiles and songs are available for all memory sizes.
- **Memory:** 16, 32 or 64 KB (default 64 KB). You choose it under **Project → Settings** in the field **Memory**; the dialog **Create new project** has the same field. In the project file it is `"memory": "16k"` at the target, on the command line `--memory 16k`.

| Memory | Computer | free for BASIC | RAM up to | Start in VICE |
|---|---|---|---|---|
| 16 KB | C16, C116 | 12277 bytes | `$3FFF` | `xplus4 -model c16 -ramsize 16` |
| 32 KB | upgraded C16 | 28661 bytes | `$7FFF` | `xplus4 -model c16 -ramsize 32` |
| 64 KB | Plus/4 | 60671 bytes | `$FCFF` | `xplus4 -model plus4 -ramsize 64` |

- With the video standard NTSC the model gets `ntsc` (`c16ntsc`, `plus4ntsc`). F5, debugger, tests and project preview start the emulator in the same way. Your own `-model` in the start parameters overrides the project setting.
- **C16 and C116** have no user port.
- **`c16` stays valid** as an alias for `plus4` with 16 KB: in `.target c16`, `--target c16`, `vcc new --target c16`, in test files and in older project files. If the project file names another memory size, the project file applies; the build log then names the memory.
- **BASIC:** with 16 KB `SYSTEM_C16` is true (and `{system}` is `c16`), otherwise `SYSTEM_PLUS4`. `basic2asm` works with 64 KB only.
- A program that fits into 16 KB also runs on the Plus/4 (example `examples/plus4/hello`, set to 16 KB).

## Notes
- The register lists come from the manuals, not from an emulator dump; the programs of the templates run in VICE (breakpoint test with `x128` and `xplus4`).
- Dialog **Create new project** in the user interface or on the command line: `vcc new proj --target c128,plus4 --template asm-hello`.
- Not included: Z80 mode, VDC graphics, bank switching (MMU) as an assembler aid, cassette and cartridge formats of these computers.
