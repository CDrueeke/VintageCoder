; =====================================================================================================================
; asm_block.bas - assembler directly in the BASIC text (#asm name ... #endasm)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through the 16 hues.
;
; WHAT THE EXAMPLE SHOWS
;   You write assembler (machine code) directly between the BASIC lines. Two small routines set the colours: "rahmen" for the
;   border, "grund" for the background. BASIC passes the colour with POKE and starts the routine with USR.
;
; STEP BY STEP
;   1. #asm rahmen ... #endasm   Assembler stands between these lines. "rahmen" is the name of the routine.
;   2. When building (F5), VintageCoder translates the block into machine code and puts the bytes as DATA lines after the end of
;      the program. On the Atari this always happens; a "data" behind the name is not needed.
;   3. POKE 106, asm.rahmen.base_page   protects the space for the code (below $A000). This must happen BEFORE GRAPHICS 0,
;      otherwise the screen puts its memory there.
;   4. GOSUB @asm_rahmen   calls the loader. The loader is a small piece of BASIC that the build generates: it reads the
;      DATA lines and writes the bytes to their address with POKE. Every block has its own loader. Call it once,
;      best at the start of the program.
;   5. X = USR(asm.rahmen.setzen)   starts the routine. It begins with "pla" because with USR BASIC pushes the number of
;      arguments onto the stack and it must come off again before the "rts".
;
; LABEL AND NAMESPACE
;   A label is a name for a place in the assembler code, here "setzen:" (start of the routine) and "farbe:" (the data byte).
;   asm.NAME.LABEL is the address of that label, for example asm.rahmen.farbe: the label "farbe" in the part "rahmen". The build
;   inserts the number (asm.rahmen.farbe becomes 40712). Every name has its own namespace: "setzen" and "farbe"
;   exist in "rahmen" and in "grund" without getting in each other's way.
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
