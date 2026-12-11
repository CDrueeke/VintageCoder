; =====================================================================================================================
; asm_block.bas - assembler directly in the BASIC text (#asm name ... #endasm)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through all 16 colours. The colour values are set by two small assembler routines that
;   are written directly in this text. BASIC passes the colour with POKE into a data byte of the routine.
;
; HOW IT WORKS
;   #asm name ... #endasm   writes assembler directly into the text. The name forms a namespace of its own: asm.name.label is
;                           the address of a label in the block (the build inserts the number). The build puts a .org asm_base in front.
;   data after the name       puts the code into the program as DATA lines (on the C64 it otherwise sits invisibly behind the text). This way it
;                           can be changed later on the real computer. The loader lowers the top of BASIC memory for it.
;   GOSUB @asm_name         calls the loader of the program, once is enough, best at the start of the program.
;
; BUILD AND RUN
;   F5 builds and starts the program.

#asm rahmen data
; routine "rahmen": colour value from the data byte to $D020
setzen: lda farbe
        sta $D020
        rts
farbe:  .byte 0
#endasm
#asm grund data
; routine "grund": colour value from the data byte to $D021
setzen: lda farbe
        sta $D021
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
