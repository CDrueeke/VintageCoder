; SPDX-License-Identifier: GPL-3.0-or-later
; Prüfquelltext für W10 (vcc asm wertet .target/.cpu aus): das Ziel steht im Quelltext.
.target mega65
.cpu 45gs02
* = $2001
        ldz #$00            ; Befehl nur der 45GS02 (MEGA65); auf c64/6510 unbekannt (E205)
        lda #$41
        sta $d020
        rts
