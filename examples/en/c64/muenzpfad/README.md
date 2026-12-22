# Coin Path

A small game for the C64 with a map that scrolls horizontally. It shows the scroll library `<c64/scroll.asm>` together with the tile library.

The map is 160 x 10 tiles, i.e. 8 screens wide. The figure stays in the middle of the picture, the counter stands still at the top. Run from left to right, jump over the pits, climb the ladders, collect the 30 coins and reach the flag.

## Controls

| Joystick in port 2 | Keyboard | Effect |
|---|---|---|
| left, right | Z, X | run |
| fire | space | jump |
| up, down | Q, A | climb up and down a ladder |

After the goal, fire starts again.

## Files

| File | Content |
|---|---|
| `muenzpfad.asm` | the whole program with explanations |
| `graphics/level.vcscreen` | the map: one screen of 320 x 20 character cells |
| `graphics/hg.vctiles`, `graphics/chars.vcchar` | tiles and character set (as in the `jumprun` example) |
| `graphics/hero_*.vcsprite` | the figure |
| `graphics/schrift.tbl` | character table for `.encoding`: letters and digits of the character set |

## Things to try

- Move coins, platforms and ladders in the map. The tile properties `solid` and `ladder` decide what the figure stands on and where it climbs.
- Change `TEMPO` and `SPRUNG` at the start of the program.

Tested in the VICE emulator (PAL); not tested on a real C64 and not with NTSC.
