; =====================================================================================================================
; asm_im_basic.bas - BASIC with two machine code routines (#asm ... as name)
; =====================================================================================================================
; WHAT YOU SEE
;   Border and background change through all 16 colours. The colour values are set by two small assembler routines
;   (rahmen.asm, grund.asm) that BASIC calls with SYS; BASIC passes the colour with POKE into a data byte of the routine.
;
; HOW IT WORKS
;   #asm "file.asm" as name    includes an assembler file and gives it a name. The name forms a namespace of its own:
;                              asm.name.label is the address of a label in the code (the build inserts the number).
;   GOSUB @asm_name            calls the program's loader, once is enough. On the C64 the code is already in memory after loading,
;                              so the call does nothing; the same program runs on every system.
;   After the program text the build adds an END and the loaders. The loaders use the variables ZA, ZN, ZI, ZB.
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
