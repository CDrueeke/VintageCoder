// SPDX-License-Identifier: MIT-0
// Zufallsbibliothek C64: kleine, schnelle Pseudozufallszahlen.  Einbinden: #include <c64/random.asm>
// (auch C128 und MEGA65: #include <c128/random.asm>, #include <mega65/random.asm>)
//
//   rnd8             A = nächste Zahl 0..255 (8-Bit-Schieberegister mit Rückkopplung, Länge 255, die 0 kommt nie vor).
//                    Verändert A und die Flags.
//   rnd16            A = niedriges, X = hohes Byte der nächsten 16-Bit-Zahl (Länge 65535, ohne 0).  Verändert A, X und die Flags.
//   rnd_seed_frame   setzt beide Zustände aus Rasterzeile und CIA-Zähler (ungleich 0); mit einer Wartezeit auf eine Taste
//                    aufgerufen, ist das Ergebnis bei jedem Start anders.  Verändert A und die Flags.
// Die Zustände (3 Byte, rnd_state8, rnd_state16 und +1) liegen im Programm, nicht in der Zeropage; vor dem ersten rnd8/rnd16
// ohne rnd_seed_frame gilt der Anfangswert 1 (immer dieselbe Folge: das ist für Tests gewollt).
// Das Verfahren ist für Spiele gedacht, nicht für Verschlüsselung.
// Am echten Gerät nicht geprüft; im Emulator mit einem .vctest-Test geprüft.

#include <c64/hardware.asm>

rnd8:
        lda rnd_state8
        asl
        bcc rnd8_ok
        eor #$1d
rnd8_ok:
        sta rnd_state8
        rts

rnd16:
        lsr rnd_state16 + 1
        ror rnd_state16
        bcc rnd16_ok
        lda rnd_state16 + 1
        eor #$b4
        sta rnd_state16 + 1
rnd16_ok:
        lda rnd_state16
        ldx rnd_state16 + 1
        rts

rnd_seed_frame:
        lda VIC_RASTER
        eor CIA1_TA_LO
        ora #1                  // nie 0
        sta rnd_state8
        eor CIA1_TA_HI
        sta rnd_state16
        lda VIC_RASTER
        eor #$5a
        ora #1
        sta rnd_state16 + 1
        rts

rnd_state8:  .byte 1
rnd_state16: .byte 1, 0
