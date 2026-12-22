; =====================================================================================================================
; asm_im_basic.bas - BASIC with two machine code routines (#asm ... as name)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through all 16 colours.
;
; WHAT THE EXAMPLE SHOWS
;   The same colour change, but the assembler lives in files of its own: rahmen.asm (border) and grund.asm (background). BASIC
;   includes them, starts them with SYS and passes the colour with POKE.
;
; STEP BY STEP
;   1. #asm "rahmen.asm" as rahmen   includes the file and gives it the name "rahmen".
;   2. When building (F5), VintageCoder translates the file into machine code and puts the bytes as DATA lines after the end of the program.
;   3. GOSUB @asm_rahmen   calls the loader. The loader is a small piece of BASIC that the build generates after the program
;      (after END), one for each name. It reads the DATA lines and writes the bytes
;      to their address ($1800) with POKE. For this it sets BANK 0, which stays set afterwards. Call it once, best at the start of the program.
;   4. SYS asm.rahmen.setzen   starts the routine.
;   The loaders use the BASIC variables ZA, ZN, ZI and ZB; do not use them for anything else.
;
; LABEL AND NAMESPACE
;   A label is a name for a place in the assembler code, here "setzen:" (start of the routine) and "farbe:" (the data byte).
;   asm.NAME.LABEL is the address of that label, for example asm.rahmen.farbe: the label "farbe" in the part "rahmen". The build
;   inserts the number (asm.rahmen.farbe becomes 6151). Every name has its own namespace: "setzen" and "farbe"
;   exist in "rahmen" and in "grund" without getting in each other's way.
;
; BUILD AND RUN
;   F5 builds and starts the program.

#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  ; write the data byte of the routine "rahmen" and call the routine: border colour
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  ; the same for the routine "grund": background colour
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  ; short pause
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
