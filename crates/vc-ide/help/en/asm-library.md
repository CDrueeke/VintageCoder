# Assembler: System library

This page belongs to the [assembler manual](help:assembler).

A **system library** saves you from typing addresses and routines. With `#include <path>` you include ready-made lists of constants for the target system: hardware registers, operating system entry points, system variables and vectors. The files are in `data/sys/`; a file of the same name in the project takes precedence. `//` counts as a comment like `;`.

```asm
#include <c64/hardware.asm>
#include <c64/kernal.asm>

    lda #15              // also // is a comment
    sta VIC_BORDERCOLOR
    jsr CHROUT
```

| File | Contents |
|---|---|
| `c64/hardware.asm` | VIC-II, SID, CIA 1/2, color RAM, color names `COL_*` |
| `c64/kernal.asm` | KERNAL jump table (`CHROUT`, `GETIN` ...), vectors, zero page, RAM vectors |
| `c64/basic.asm` | BASIC pointers, floating-point registers, ROM routines (`STROUT` ...) |
| `c128/hardware.asm` `kernal.asm` | VIC-IIe, MMU, VDC (80 columns), KERNAL extensions (`JSRFAR`, `INDFET` ...), macro `mmu_config` |
| `plus4/hardware.asm` `kernal.asm` | TED, ACIA, ROM bank selection, colors `TED_COL_*`, KERNAL jump table (also for the C16) |
| `mega65/hardware.asm` | like C64, plus VIC-III/IV (`VIC4_*`), DMAgic (`DMA_*`), hypervisor/system (`M65_*`), colour names 16–31 of the system palette (`COL_*`) |
| `mega65/gs4502.asm` | macros `mega65_enable_vic4`, `mega65_fast`, `ld32` |
| `mega65/kernal.asm` | jump table (the same in all ROM versions) |
| `mega65/rom_920418.asm` | system variables of the closed ROM version 920418 |
| `mega65/rom_open.asm` | OpenROMs: only the jump table is guaranteed |
| `atari8bit/antic.asm` `gtia.asm` `pokey.asm` | chip registers with the standard Atari names (`DMACTL`, `COLPF0`, `AUDF1` ...) |
| `atari8bit/os.asm` | PIA, zero page, shadow registers (`SDMCTL`, `COLOR0` ...), IOCB, `CIOV`, `SETVBV` |
| `common/types.asm` | bit masks `BIT0`-`BIT7`, status bits `P_*`, macros `set_bits`, `ld16`, `ptr_set`, `mov16`, `mov8`/`movx8`/`movy8` (copy a byte), `add8`/`sub8` ... |
| `common/math.asm` | 16-bit macros (`add16`, `sub16`, `cmp16`, `inc16` ...) and the subroutines `mul16`/`div16` (insert them with `math_routines`; zero page selectable with `MATH_ZP`) |
| `c64/tiles.asm` (with `common/tiles.asm`) | tile library: `tiles_use`, `tile_draw`, `tile_draw_color`, `tile_fill`, `screen_select`, `screen_draw` (macros) and, with `tiles_runtime`, the subroutines `tile_put`, `screen_draw_all`, `screen_draw_rows`, `screen_map_get`, `tile_prop`; also restoring the background and filling rows: `tile_erase` (X, Y), `tile_restore` (macro, rectangle from the map) with `tile_restore_a`, `tile_row` (macro) with `tile_row_a`; with the switch `TILE_RLE` the maps are run-length encoded (export option `"rle": true` of the screen bank) and `screen_select` unpacks them to `TILE_MAPRAM` (`screen_load_rle`); any tile size W x H, switches `TILE_SMC`, `TILE_ZP`, `TILE_SCREEN`, `TILE_MAPRAM`, `TILE_RLE`. |
| `c64/scroll.asm` | scroll library: a window onto a map that is larger than the screen, see "Scrolling maps" below |
| `atari8bit/tiles.asm`, `plus4/tiles.asm`, `vic20/tiles.asm`, `c128/tiles.asm`, `mega65/tiles.asm` | the same tile library (`common/tiles.asm`) for the other systems, same commands and switches; only the system parts differ (see below). |
| `c64/input.asm` `timing.asm` `random.asm` (likewise `c128/`, `mega65/`, `plus4/`, `vic20/`, `atari8bit/`) | input (`input_poll`, `joy_read`, `fire_pressed`, `wait_fire` …), timing (`wait_frame`, `wait_raster`, `delay_frames`) and random numbers (`rnd8`, `rnd16`, `rnd_seed_frame`); example and contract in the manual, assembler chapter. `input_paddle` (C64, C128, MEGA65) leaves interrupts enabled; the system's keyboard scan can then occasionally yield the value of port 1. The switch `IN_PADDLE_SEI=1` (before the include, with `vcc asm -D` or via `"defines"` in the target) disables them while it measures: raster interrupts can then be delayed by up to 12 PAL lines, with 8 sprites by up to 16 (measured on the C64 in VICE; C128, NTSC and MEGA65 not measured) |
| `c64/notes.inc`, `c128/notes.inc`, `mega65/notes.inc`, `plus4/notes.inc`, `vic20/notes.inc`, `atari8bit/notes.inc` | note constants `NOTE_C0` ... `NOTE_B7` and the frequency table of the sound chip (PAL/NTSC), see the section "Notes and frequency tables" below |

**Tile library per system.** Everything shared is in `common/tiles.asm`; the system file only sets `TILE_COLS`, `TILE_ROWS`, `TILE_SCREEN` and `TILE_COLORRAM` (all can be overridden before including, e.g. with `vcc asm -D TILE_SCREEN=$0800`).

| System | Screen | Color memory | Special feature |
|---|---|---|---|
| C64 | 40x25 at `$0400` | `$D800`, 4 bits | bit 3 = multicolor |
| Atari 8-bit | 40x24 at `$4000` | none (`TILE_NOCOLOR`) | color choice in multicolor mode 4 via character bit 7 (cell flag `sel` in the export); the screen must lie in a 4 KB block (the file checks this); `tile_draw_color` draws only the character |
| Plus/4, C16 | 40x25 at `$0C00` | `$0800` (before the screen, distance -`$0400`) | attribute byte = brightness*16 + hue, `col` in the export is the finished byte |
| VIC-20 | 22x23, basic machine `$1E00` (from +8 KB `$1000`) | `$9600` (from +8 KB `$9400`), 4 bits | addresses from `vic20/hardware.asm` according to the memory expansion of the project; tile width 3 gives 7 tiles per row |
| C128 | 40x25 (VIC-IIe) at `$0400` | `$D800` | the VDC (80 columns) is not supported; `TILE_MAPRAM` must not lie in a ROM window (`$4000`-`$BFFF` shows BASIC ROM) |
| MEGA65 | 40x25 at `$0800` | `$D800` | VIC-II behavior of the VIC-IV; cycle budgets with `TILE_CYC_LDA = 5` (40 MHz table of the 45GS02) |

Tested (`vcc test`, emulator): C64, Plus/4, VIC-20 and C128 with VICE (trap mode), Atari 8-bit with atari800 (mailbox mode); MEGA65 only built and checked statically (Xemu did not start here), the cycles come from the `.cycles` block. The VIC-20 example is built for the basic machine. The zero page group `TILE_ZP` (`$F7`-`$FE`) has not yet been checked against the KERNAL usage on Plus/4, C128, VIC-20 and MEGA65 (the examples run with the I flag set and without KERNAL).


**Including and names.** `#include <...>` includes each file only once per namespace, so libraries can include each other. The same names can have different addresses on different systems (e.g. `SPIN_SPOUT` on the C128 and on the MEGA65). So include only the library of your target system, otherwise the assembler reports "symbol defined twice". If you want several systems in one file, give each one a namespace: `#include <c128/kernal.asm> as c128` and then `jsr c128.SPIN_SPOUT`.

**MEGA65 ROMs.** The jump table (`mega65/kernal.asm`) is the same in all ROM versions. Variables and internal addresses depend on the ROM version: include exactly one of the files `mega65/rom_*.asm` (two at the same time give an error). In the source you can query the version with `.if MEGA65_ROM == 920418`; for the OpenROMs the value is 1.

## Scrolling maps (C64)

`#include <c64/scroll.asm>` (after `<c64/tiles.asm>`) shows a window onto a map that is larger than the screen and moves it pixel by pixel. Tile set, screen bank and map are those of the tile library; a screen may be up to 4096 character cells wide or high.

```asm
.target c64
.basicstub start

.const VIEW_COLOR = 7

#include <c64/tiles.asm>
#include <c64/scroll.asm>

start:  lda #0
        sta $d020
        sta $d021
        tiles_use chars, colours, props, 1, 1, 2, map_lo, map_hi, 120, 25
        screen_select 0
        view_init 0, 0, 40, 25          ; window: screen row 0, column 0, 40 x 25 characters
        view_set 0, 0                   ; to the start of the map
loop:
        jsr view_wait
        lda #1
        jsr scroll_x                    ; 1 pixel to the right; carry = 1: edge of the map
        jsr view_update
        jmp loop

chars:  .byte 32, 160                 ; tile 0: empty, tile 1: block
colours:   .byte 7, 7
props: .byte 0, 1
map_lo: .byte <map
map_hi: .byte >map
map:      .for z = 0, z < 25, z += 1    ; 120 x 25 tiles: three screens wide
          .for s = 0, s < 120, s += 1
          .byte (s + z) % 9 == 0
          .endfor
          .endfor

        tiles_runtime
        scroll_runtime
```

| Call | Effect |
|---|---|
| `view_init row, column, width, height` | define the window and enable the raster interrupt (one window per program) |
| `view_set x, y` | jump to a map position in pixels and redraw (takes several frames) |
| `jsr view_wait` | wait for the right moment in the frame |
| `jsr scroll_x`, `jsr scroll_y` | move the position by A pixels (−8 to 8); stops at the edge of the map, carry = 1 |
| `jsr view_update` | set the fine registers and move the screen; once per pass, right after `view_wait` and the `scroll` calls |
| `jsr view_cell`, `jsr view_prop` | map cell, tile and properties under a point of the window (A/X = x, Y = y) |
| `jsr view_put` | A = tile number: change the tile at the place of `view_cell` in map and picture |
| `view_sprite_ptr nr` | set a sprite pointer (in both screens with a second screen memory) |
| `jsr view_off` | disable the interrupt, restore the registers |

The switches come before the `#include`:

| Switch | Meaning |
|---|---|
| `SCROLL_X` (1), `SCROLL_Y` (0) | directions; only enabled ones take up space. With `SCROLL_Y` the window reaches the last screen row (`row + height = 25`) |
| `SCROLL_COLOR` | `SCROLL_FEST` (default): one colour for the window (`VIEW_COLOR`). `SCROLL_KACHEL`: colour per tile |
| `SCROLL_BUFFER` | address of a second screen memory (1 KB, same VIC bank, divisible by `$0400`): the coarse step is prepared invisibly. With `SCROLL_KACHEL` this is the method for full height (see below) |
| `VIEW_IRQ_USER` | routine that runs once per frame below the window (sprites, music) |
| `SCROLL_ZP` | 8 bytes of zero page, default `$22` |

Keep in mind:

- Only little CPU time may lie between `view_wait` and `view_update`; the game logic belongs after `view_update`.
- Every 8 pixels the screen is moved by one cell (coarse step). With `SCROLL_FEST` this costs about 13000 to 20000 cycles for 24 rows, with `SCROLL_KACHEL` without a second screen more than one frame (19656 cycles on PAL). So without a second screen `SCROLL_KACHEL` works horizontally at full height, with `SCROLL_Y` only up to 18 rows.
- If rows stand still above the window (`row` > 0), the interrupt switches the fine registers at the top edge of the window. With `SCROLL_Y` a black stripe of 7 raster lines lies there.
- `view_init` turns off the CIA 1 timer: the KERNAL keyboard scan rests, `<c64/input.asm>` works.
- Free cells (patches) of a screen are not shown.
- With `SCROLL_Y` and fixed rows: if several sprites sit at the height of the top edge of the window, one raster line at the start and one at the end of the black stripe can show wrong in places. With all 8 sprites at one height, with colour per tile and a second screen the fixed row can also be missing for one frame.
- Tested in VICE (PAL; colour per tile with a second screen on NTSC as well). Not tested on a real C64.
- With NTSC use colour per tile with a second screen: the methods without a second screen are made for PAL, with NTSC a frame can tear now and then with them.

The example `examples/c64/muenzpfad` is a whole game with a fixed counter, platforms, ladders and coins.

### Colour per tile at full height

With `SCROLL_COLOR = SCROLL_KACHEL` **and** `SCROLL_BUFFER`, colour per tile works at full height in all directions. `view_wait` builds the hidden screen in the frames before the coarse step, predicted from the last movement. On the coarse step `view_update` switches screens and only copies colour memory, behind the raster beam. Your calls stay the same.

```
.const SCROLL_COLOR = SCROLL_KACHEL
.const SCROLL_BUFFER = $0c00          ; your program then starts at $1000 (* = $1000)
```

**Memory:** with all directions the library needs about 12 KB, horizontal only about 5 KB, plus 1 KB for the second screen. The screen must not overlap your program; only the overlap with the library itself is checked.

**CPU time:** per coarse step about 12000 cycles for building the screen (in `view_wait`) and 12000 cycles for the colour (in `view_update`, including waiting). In those frames your game has less than half of the time.

**Speed** (measured with 25 rows; "smooth": the map moves in every frame):

| Movement per frame | PAL | NTSC |
|---|---|---|
| horizontal or vertical up to 4 pixels | smooth | smooth |
| diagonal up to 4 pixels, x and y change cell in the same frame | smooth | one frame stands still per coarse step |
| diagonal 1 or 2 pixels, x and y change cell in different frames | smooth | smooth |
| diagonal 4 pixels, x and y change cell in different frames | about half speed | not measured |

If the movement changes differently than predicted (jump, change of direction), that coarse step takes one frame longer. Faster than 4 pixels per frame, a frame can stand still per coarse step. The picture does not tear.

## Example: using constants and macros

```asm
#include <c64/hardware.asm>
#include <c64/kernal.asm>
#include <common/types.asm>

        lda #COL_RED                 ; color name instead of number
        sta VIC_BORDERCOLOR          ; register with standard name
        ld16 $fb, $0400              ; 16-bit value to $fb/$fc
        set_bits $d015, %00000011    ; turn on sprites 0 and 1
        jsr CHROUT
;=* a9 02 8d 20 d0 a9 00 85 fb a9 04 85 fc
```

The chip registers are also available without `#include` as `chip.register` (for example `vic2.border`), as long as the target system knows them; with **Alt** (Mac: **Option**) held, the description appears when you point at it with the mouse.

Back to: [Assembler manual](help:assembler), [Macros](help:asm-macros), [Cheat sheet](help:asm-index).

## Notes and frequency tables

Every system with sound generation has a file `notes.inc` with named note constants and the matching frequency table of the sound chip:

```
#include <c64/notes.inc>        ; or c128, mega65, plus4, vic20, atari8bit
```

The files are generated by `tools/gen_notes.py` from the physical formulas (equal temperament, A4 = 440 Hz) and are not changed by hand; `python3 tools/gen_notes.py --check` checks whether they still match the script.

**Constants.** The note value counts as in the tracker: `NOTE_C0 = 1`, `NOTE_A4 = 58` (440 Hz), `NOTE_B7 = 96`. The names are English: `NOTE_CS4` is C sharp (C#), `NOTE_DB4` is D flat - the same pitch as `NOTE_CS4`; `NOTE_B4` is B natural (called H in German), `NOTE_BB4` is B flat (called B in German, the same pitch as `NOTE_AS4`). With calculation you get intervals: `NOTE_C4 + 7` is the fifth, `NOTE_C4 + 12` the next octave. Also `NOTE_HOLD = 0` (hold the note), `NOTE_REST = 96` (rest), `NOTE_FIRST`, `NOTE_LAST`. In the song format of the player routines (`sound.asm`, `music.inc`), 96 is the rest: so as a song note you can write `NOTE_C0` to `NOTE_AS7` (1..95), and `NOTE_B7` only as a table index.

**Tables.** They are indexed with the note value (entry 0 = no note). PAL is the default; `vcc asm -D NTSC=1` (or `.const NTSC = 1` before the include) selects NTSC. `NOTES_NO_TABLE` (defined before) includes only the constants. Including more than once is harmless.

| System | Tables | Value range and limits |
|---|---|---|
| C64, C128, MEGA65 | `note_sid_lo`, `note_sid_hi` | 16-bit frequency counter `Fn = f * 2^24 / clock` (PAL 985248 Hz, NTSC 1022727 Hz). `NOTE_TABLE_HIGHEST`: PAL `NOTE_AS7`, NTSC `NOTE_B7`; above that the counter is full (65535) |
| Plus/4 | `note_ted_lo`, `note_ted_hi` | 10-bit tone value `N = 1024 - clock/8 / f`. Below about 108 Hz the TED runs out of range: notes below `NOTE_TABLE_LOWEST` (A2) sound whole octaves higher |
| VIC-20 | `note_vic_sopr`, `note_vic_alto`, `note_vic_bass` | register values `$80 \| N` for `$900C`, `$900B`, `$900A`; each voice has about seven octaves, notes outside are moved by octaves |
| Atari 8-bit | `note_pokey8`, `note_pokey16_lo`, `note_pokey16_hi` | 8 bits (64 kHz): from `NOTE_POKEY8_LOWEST` (PAL C3, NTSC C#3), below that `$FF`; 16 bits (linked channels): all 96 notes |

Example, a C major scale on SID voice 1 (C64): get the pitch and write it to `$D400`/`$D401`.

```
#include <c64/notes.inc>

scale:  ldy #0
@next:  ldx major,y             ; note value
        lda note_sid_lo,x
        sta $d400
        lda note_sid_hi,x
        sta $d401
        ; ... set gate and wait ...
        iny
        cpy #8
        bne @next
        rts
major:  .byte NOTE_C4, NOTE_D4, NOTE_E4, NOTE_F4, NOTE_G4, NOTE_A4, NOTE_B4, NOTE_C5
```
