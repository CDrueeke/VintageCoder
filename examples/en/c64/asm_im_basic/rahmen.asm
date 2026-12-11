; =====================================================================================================================
; rahmen.asm - machine code routine for BASIC: set the border colour
; =====================================================================================================================
; BASIC includes this program with  #asm "rahmen.asm" as rahmen . VintageCoder inserts it at build time; BASIC reaches
; the labels as  asm.rahmen.<label>  (SYS asm.rahmen.setzen, POKE asm.rahmen.farbe,value).
; The code must begin with ".org asm_base": asm_base is the address VintageCoder assigns to this program.
.org asm_base

setzen:                  ; called from BASIC with SYS
        lda farbe
        sta $D020            ; VIC-II: border colour
        rts

farbe:  .byte 0          ; data byte: BASIC writes it with POKE asm.rahmen.farbe,value
