// SPDX-License-Identifier: MIT-0
// Zeitbibliothek Plus/4 (TED): auf das Bild oder eine Rasterzeile warten.  Einbinden: #include <plus4/timing.asm>
//
//   wait_frame           (Unterprogramm, jsr) wartet auf einen Bildanfang: erst bis der Zähler TED_RASTER_LO den Wert $fa zeigt, dann bis er
//                        ihn wieder verlassen hat; zwei Aufrufe nacheinander liegen ein Bild auseinander.  Verändert A und die Flags.
//   wait_raster zeile    (Makro) wartet, bis TED_RASTER_LO den Wert zeile (0..255) zeigt.  Verändert A und die Flags.
//   delay_frames n       (Makro) wartet n Bilder (n = 1..255; 0 wartet 256 Bilder).  Verändert A, X und die Flags.
// Der Zähler hat nur die unteren acht Bit der Rasterzeile (TED_RASTER_HI liefert Bit 8): bei PAL kommen die Zeilen 0..55 zweimal vor.
// Zeropage: keine.  Gilt für PAL und NTSC (der gewählte Wert kommt in beiden Normen vor).
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft.

#include <plus4/hardware.asm>

wait_frame:
wf_start:
        lda TED_RASTER_LO
        cmp #$fa
        bne wf_start
wf_leave:
        lda TED_RASTER_LO
        cmp #$fa
        beq wf_leave
        rts

.macro wait_raster(zeile)
@w:     lda TED_RASTER_LO
        cmp #zeile
        bne @w
.endmacro

.macro delay_frames(n)
        ldx #n
@d:     jsr wait_frame
        dex
        bne @d
.endmacro
