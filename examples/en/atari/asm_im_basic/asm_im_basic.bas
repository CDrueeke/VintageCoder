; =====================================================================================================================
; asm_im_basic.bas - Atari BASIC with two machine code routines (#asm ... as name)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through the 16 hues. The colour values are set by two small assembler routines (rahmen.asm,
;   grund.asm) that BASIC calls with USR; BASIC passes the colour with POKE into a data byte of the routine.
;
; HOW IT WORKS
;   #asm "file.asm" as name    includes an assembler file and gives it a name. asm.name.label is the address of a label in
;                              the code (the build inserts the number).
;   GOSUB @asm_name            calls the program's loader, once is enough: it reads the code from DATA lines into memory.
;                              The code sits below $A000 on a page boundary; POKE 106 protects it from screen memory
;                              (this must happen BEFORE GRAPHICS 0).
;   After the program text the build adds an END and the loaders. The loaders use the variables ZA, ZN, ZI, ZB.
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
