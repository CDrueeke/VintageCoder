// SPDX-License-Identifier: MIT-0
// Zeitbibliothek VC-20 (VIC): auf das Bild oder eine Rasterzeile warten.  Einbinden: #include <vic20/timing.asm>
//
//   wait_frame           (Unterprogramm, jsr) wartet auf einen Bildanfang: erst bis der Zähler VIC_RASTER den Wert $40 zeigt, dann bis er
//                        ihn wieder verlassen hat; zwei Aufrufe nacheinander liegen ein Bild auseinander.  Verändert A und die Flags.
//   wait_raster zeile    (Makro) wartet, bis VIC_RASTER den Wert zeile (0..255) zeigt.  Verändert A und die Flags.
//   delay_frames n       (Makro) wartet n Bilder (n = 1..255; 0 wartet 256 Bilder).  Verändert A, X und die Flags.
// Der Zähler zählt halbe Zeilen: der Wert ist die Rasterzeile geteilt durch 2 (0..155 bei PAL, 0..130 bei NTSC).
// Zeropage: keine.  Gilt für PAL und NTSC (der gewählte Wert kommt in beiden Normen vor).
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft.

#include <vic20/hardware.asm>

wait_frame:
wf_start:
        lda VIC_RASTER
        cmp #$40
        bne wf_start
wf_leave:
        lda VIC_RASTER
        cmp #$40
        beq wf_leave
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
