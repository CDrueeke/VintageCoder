// SPDX-License-Identifier: MIT-0
// Zeitbibliothek C64: auf das Bild oder eine Rasterzeile warten.  Einbinden: #include <c64/timing.asm>
// (gilt unverändert auch für C128 im 40-Spalten-Betrieb und MEGA65: #include <c128/timing.asm>, #include <mega65/timing.asm>)
//
//   wait_frame           (Unterprogramm, jsr) wartet, bis der VIC-II die Rasterzeile 255 verlassen hat, also genau einen Bildanfang;
//                        zwei Aufrufe nacheinander liegen ein Bild auseinander.  Verändert A und die Flags.
//   wait_raster zeile    (Makro) wartet, bis die Rasterzeile 0..255 erreicht ist (nur die unteren acht Bit werden verglichen).
//                        Verändert A und die Flags.  Zeilen ab 256 siehe VIC_CTRL1 Bit 7 in <c64/hardware.asm>.
//   delay_frames n       (Makro) wartet n Bilder (n = 1..255; 0 wartet 256 Bilder).  Verändert A, X und die Flags.
// Zeropage: keine.  Die Rasterzeilen 0..55 kommen bei PAL (312 Zeilen) zweimal vor, weil nur die unteren acht Bit verglichen werden.
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft.

#include <c64/hardware.asm>

wait_frame:
wf_start:
        lda VIC_RASTER
        cmp #$ff
        bne wf_start            // auf Zeile 255 warten
wf_leave:
        lda VIC_RASTER
        cmp #$ff
        beq wf_leave            // Zeile 255 verlassen: das Bild beginnt
        rts

.macro wait_raster(zeile)
@w:     lda VIC_RASTER
        cmp #zeile
        bne @w
.endmacro

.macro delay_frames(n)
        ldx #n
@d:     jsr wait_frame
        dex
        bne @d
.endmacro
