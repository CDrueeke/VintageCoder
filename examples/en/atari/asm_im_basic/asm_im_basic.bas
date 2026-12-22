; =====================================================================================================================
; asm_im_basic.bas - Atari BASIC with two machine code routines (#asm ... as name)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through the 16 hues.
;
; WHAT THE EXAMPLE SHOWS
;   The same colour change, but the assembler lives in files of its own: rahmen.asm (border) and grund.asm (background). BASIC
;   includes them, starts them with USR and passes the colour with POKE.
;
; STEP BY STEP
;   1. #asm "rahmen.asm" as rahmen   includes the file and gives it the name "rahmen".
;   2. When building (F5), VintageCoder translates the file into machine code and puts the bytes as DATA lines after the end of the program.
;   3. GOSUB @asm_rahmen   calls the loader. The loader is a small piece of BASIC that the build generates after the program
;      (after END), one for each name. It reads the DATA lines and writes the bytes
;      to their address (below $A000) with POKE. Call it once, best at the start of the program. Before it comes
;      POKE 106, asm.rahmen.base_page: this protects the space for the code and must happen BEFORE GRAPHICS 0, otherwise the
;      screen puts its memory there.
;   4. X = USR(asm.rahmen.setzen)   starts the routine.
;   The loaders use the BASIC variables ZA, ZN, ZI and ZB; do not use them for anything else.
;
; LABEL AND NAMESPACE
;   A label is a name for a place in the assembler code, here "setzen:" (start of the routine) and "farbe:" (the data byte).
;   asm.NAME.LABEL is the address of that label, for example asm.rahmen.farbe: the label "farbe" in the part "rahmen". The build
;   inserts the number (asm.rahmen.farbe becomes 40712). Every name has its own namespace: "setzen" and "farbe"
;   exist in "rahmen" and in "grund" without getting in each other's way.
;
; BUILD AND RUN
;   F5 builds and starts the program; in Atari BASIC it runs with RUN.
#numbering start=10 step=10
#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
; set the top of memory below the code (before GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  ; colour value = hue * 16 + luminance; routine "rahmen" sets the border
  POKE asm.rahmen.farbe, F * 16 + 4
  X = USR(asm.rahmen.setzen)
  ; routine "grund" sets the background
  POKE asm.grund.farbe, (15 - F) * 16 + 2
  X = USR(asm.grund.setzen)
  ; short pause
  FOR W = 1 TO 40 : NEXT W
NEXT F
GOTO @neu
