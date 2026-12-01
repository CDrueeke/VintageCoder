; SPDX-License-Identifier: GPL-3.0-or-later
; Prüfquelltext für W3 (Lückenwarnung W218): zwei Segmente mit mehr als 4096 Byte Lücke dazwischen.
.target c64
* = $0801
        .byte $0b,$08,$0a,$00,$9e,$32,$30,$36,$31,$00,$00,$00   ; BASIC-Zeile: SYS 2061
        rts
* = $4000
        .byte 1,2,3
