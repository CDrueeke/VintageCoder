; =====================================================================================================================
; grund.asm - machine code routine for BASIC: set the background colour
; =====================================================================================================================
; BASIC includes this program with  #asm "grund.asm" as grund . VintageCoder inserts it at build time; BASIC reaches
; the labels as  asm.grund.<label>  (SYS asm.grund.setzen, POKE asm.grund.farbe,value).
; The code must begin with ".org asm_base": asm_base is the address VintageCoder assigns to this program.
.org asm_base

setzen:                  ; called from BASIC with SYS
        lda farbe
        sta $D021            ; VIC-II: background colour
        rts

farbe:  .byte 0          ; data byte: BASIC writes it with POKE asm.grund.farbe,value
