; =====================================================================================================================
; asm_block.bas - assembler directly in the BASIC text (#asm name ... #endasm)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through all 16 colours.
;
; WHAT THE EXAMPLE SHOWS
;   You write assembler (machine code) directly between the BASIC lines. Two small routines set the colours: "rahmen" for the
;   border, "grund" for the background. BASIC passes the colour with POKE and starts the routine with SYS.
;
; STEP BY STEP
;   1. #asm rahmen data ... #endasm   Assembler stands between these lines. "rahmen" is the name of the routine.
;   2. When building (F5), VintageCoder translates the block into machine code and puts the bytes as DATA lines after the end of
;      the program. The "data" behind the name does this: you see the code in the listing and can change it later on the real computer.
;   3. GOSUB @asm_rahmen   calls the loader. The loader is a small piece of BASIC that the build generates: it reads the
;      DATA lines and writes the bytes to their address with POKE (on the C64 at the very top of BASIC memory, below $A000). For this
;      it lowers the top of BASIC memory so that variables do not overwrite the code. Every block has its own loader.
;      Call it once, best at the start of the program.
;   4. SYS asm.rahmen.setzen   starts the routine.
;
; LABEL AND NAMESPACE
;   A label is a name for a place in the assembler code, here "setzen:" (start of the routine) and "farbe:" (the data byte).
;   asm.NAME.LABEL is the address of that label, for example asm.rahmen.farbe: the label "farbe" in the part "rahmen". The build
;   inserts the number (asm.rahmen.farbe becomes 40711). Every name has its own namespace: "setzen" and "farbe"
;   exist in "rahmen" and in "grund" without getting in each other's way.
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
