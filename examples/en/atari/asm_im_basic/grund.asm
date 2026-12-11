; =====================================================================================================================
; grund.asm - machine code routine for Atari BASIC: set the background colour
; =====================================================================================================================
; BASIC includes this program with  #asm "grund.asm" as grund . VintageCoder inserts it at build time; BASIC reaches
; the labels as  asm.grund.<label>  (X = USR(asm.grund.setzen), POKE asm.grund.farbe,value).
; The code must begin with ".org asm_base": asm_base is the address VintageCoder assigns to this program.
.org asm_base

setzen:                  ; called from BASIC with USR
        pla                ; BASIC pushes the argument count onto the stack: pull it first
        lda farbe
        sta $02C6          ; COLOR2: shadow register of the operating system (takes effect at the next screen refresh)
        rts

farbe:  .byte 0          ; data byte: BASIC writes it with POKE asm.grund.farbe,value
