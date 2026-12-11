; =====================================================================================================================
; asm_block.bas - assembler directly in the BASIC text (#asm name ... #endasm)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through the 16 hues. The colour values are set by two small assembler routines that
;   are written directly in this text. BASIC passes the colour with POKE into a data byte of the routine.
;
; HOW IT WORKS
;   #asm name ... #endasm   writes assembler directly into the text. The name forms a namespace of its own: asm.name.label is
;                           the address of a label in the block (the build inserts the number). The build puts a .org asm_base in front.
;   The code lies as DATA lines below $A000; POKE 106 protects it from screen memory (before GRAPHICS 0).
;   GOSUB @asm_name         calls the loader of the program, once is enough, best at the start of the program.
;
; BUILD AND RUN
;   F5 builds and starts the program.
#numbering start=10 step=10
#asm rahmen
; routine "rahmen": colour value from the data byte to $02C8
; pla: BASIC pushes the argument count onto the stack, pull it before the rts
setzen: pla
        lda farbe
        sta $02C8
        rts
farbe:  .byte 0
#endasm
#asm grund
; routine "grund": colour value from the data byte to $02C6
; pla: BASIC pushes the argument count onto the stack, pull it before the rts
setzen: pla
        lda farbe
        sta $02C6
        rts
farbe:  .byte 0
#endasm
; set the top of memory below the code (before GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F * 16 + 4
  X = USR(asm.rahmen.setzen)
  POKE asm.grund.farbe, (15 - F) * 16 + 2
  X = USR(asm.grund.setzen)
  FOR W = 1 TO 40 : NEXT W
NEXT F
GOTO @neu
