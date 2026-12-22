// SPDX-License-Identifier: MIT-0
// Zeitbibliothek Atari 8 Bit (ANTIC): auf das Bild oder eine Rasterzeile warten.  Einbinden: #include <atari8bit/timing.asm>
//
//   wait_frame           (Unterprogramm, jsr) wartet auf einen festen Punkt im Bild (VCOUNT = $40, also Rasterzeile 128, nicht den Bildanfang): erst bis der
//                        Zähler VCOUNT den Wert $40 zeigt, dann bis er ihn wieder verlassen hat; zwei Aufrufe nacheinander liegen ein Bild auseinander.
//                        Verändert A und die Flags.
//   wait_raster zeile    (Makro) wartet, bis VCOUNT den Wert zeile zeigt (sinnvoll 0..155 bei PAL, 0..130 bei NTSC: größere Werte kommen nie vor, dann hängt das Programm).  Verändert A und die Flags.
//   delay_frames n       (Makro) wartet n Bilder (n = 1..255; 0 wartet 256 Bilder).  Verändert A, X und die Flags.
// VCOUNT zählt halbe Zeilen: der Wert ist die Rasterzeile geteilt durch 2 (0..155 bei PAL, 0..130 bei NTSC).
// Zeropage: keine.  Gilt für PAL und NTSC (der gewählte Wert kommt in beiden Normen vor).
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft.

#include <atari8bit/antic.asm>

wait_frame:
wf_start:
        lda VCOUNT
        cmp #$40
        bne wf_start
wf_leave:
        lda VCOUNT
        cmp #$40
        beq wf_leave
        rts

.macro wait_raster(zeile)
@w:     lda VCOUNT
        cmp #zeile
        bne @w
.endmacro

.macro delay_frames(n)
        ldx #n
@d:     jsr wait_frame
        dex
        bne @d
.endmacro
