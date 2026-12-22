# Assembler: including media files

You draw and compose sprites, character sets, screens, tiles, palettes and songs in the editors. In the source code you include the file directly. During the build the assembler turns it into data and constants; you do not need an export for that.

```asm project=examples/c64/figur
        .byte bit_count, bit_sprite     ; number of images, colour
.include "graphics/bit.vcsprite"
;=* 04 0e
```

## Which files

| Extension | Contents | Result (with the name `n`) |
|---|---|---|
| `.vcchar` | character set | `n:` data, `n_len`, colours `n_fg`, `n_bg`, `n_mc1`, `n_mc2` |
| `.vcsprite` | sprites | `n:` data, `n_len`, `n_count`, colour `n_sprite`, with multicolor the colours `n_mc1`, `n_mc2` and `n_multicolor_mask` |
| `.vcpmg` | player/missile graphics (Atari) | `n:` data (`n_len` 1024), `n_p0` ... `n_p3`, `n_sizep0` ... `n_sizep3`, `n_prior` |
| `.vcscreen` | screen | `n_chars:`, `n_attrs:`, `n_len`, `n_border`, `n_bg`, `n_fg`, `n_width`, `n_height` |
| `.vctiles` | tiles | `n_c0` ... `n_c3`, `n_col`, `n_props`, `n_chars` with `_len`, `n_tw`, `n_th`, `n_count`, `n_glyphs` |
| `.vcpal` | palette (MEGA65) | `n_red`, `n_green`, `n_blue` (256 bytes each, with `_len`) |
| `.vcsong` | song (SID, POKEY and others) | tables and values with the prefix `n_` (for a POKEY song for RMT the module `n_rmt:`) |

The name `n` is the **name inside the media file**, not the file name; a `-` becomes `_`. You recognise a screen with several levels (screen bank) by the tables `n_map0` ..., `n_screens_lo`/`_hi` and `n_count`.

Further constants depend on the contents. Sprites with mixed modes come with the table `n_modes:`. For every animation there are `n_anim_<name>_ptr:`, `_delay:`, `_len` and `_mode` (0 repeats, 1 once).

**The exact names** are visible in the file the assembler generates, under `build/.media-cache/`. It lies in the project folder (the nearest folder with a project file), is safe to delete and is only generated again when the contents of the media file change.

## Showing sprites

The data are placed where you include the file. On the C64 a sprite must start on a 64-byte boundary, and the sprite pointer takes the block number, that is, the address divided by 64. `n_sprite`, `n_mc1` and `n_mc2` are the colours from the editor, not block numbers.

```asm project=examples/c64/figur
*= $0800
        lda #bit / 64       ; block number
        sta $07f8           ; sprite pointer 0
        lda #bit_sprite     ; colour
        sta $d027
        rts

*= $0c00                    ; divisible by 64
.include "graphics/bit.vcsprite"
;=* a9 30 8d f8 07 a9 0e 8d 27 d0 60
```

## Your own name and including twice

`.include "file" as name` puts everything into the scope `name`:

```asm project=examples/c64/figur
        .byte hero.bit_count
.include "graphics/bit.vcsprite" as hero
;=* 04
```

If you include the same file twice without your own name, the labels are duplicated (**E204**); the message points to the `.include` line that fetches them a second time. With `#include` instead of `.include` it is included only once per scope.

## What is checked

- If the medium belongs to the wrong system, the assembler reports **E219**. A C64 medium also works for C128 and MEGA65.
- If the file is missing, it reports **E212**.

```asm error project=examples/c64/figur
.target atari8
.include "graphics/bit.vcsprite"
```

```text
error[E219]: Media file graphics/bit.vcsprite is for c64, the build target is atari8
```

- `.vcplay` (PLAY songs of the MEGA65) cannot be included by the assembler; it reports **E219**. They are exported as a BASIC program.
- An old include from `build/export/` gives the warning **W208**.

## Export instead of include

If you want to choose format, name or load address yourself, export the file: in the editor with **Export ...** or on the command line in the project folder with `vcc media export file --format asm|inc|bin|prg|data` (see [Export](help:export)).

See also: [Directives](help:asm-directives) (`.include`, `.incbin`), [segments and banks](help:cartridges).
