; hello_basic.bas - hello world in BASIC
;
; Greets you and cycles the border through the 16 colors until you press a key. BACKGROUND, BORDER and FOREGROUND
; are commands of BASIC 65.
; Build: F7 in the IDE or "vcc build" in the project folder.
;
; THE VINTAGECODER ADDITIONS (the machine itself does not know them, they only act while building):
;   ;           A semicolon at the START OF A LINE turns the line into a comment. It gets no line number and
;               does not end up in the program (unlike REM, which costs memory and time). In the middle of a
;               line ";" is simply the usual PRINT separator.
;   @name:      Jump label on a line of its own. "goto @name", "gosub @name" and "then @name" receive the
;               matching line number while building. You never number lines yourself.
;   #numbering  Sets the first line number and the step.
;   #longnames  Long, meaningful variable names. BASIC only distinguishes the first two characters, so the
;               build assigns a unique short name to every long one.
;   #define     Constant: the name is replaced by its value BEFORE numbering. Costs nothing.
;   $d020       Hexadecimal numbers (and %00001110 binary); the build writes the decimal number.
;   {clr}       Control characters in strings by name instead of CHR$(147).
;
#numbering start=10 step=10
#longnames
; Constants: number of colors and the length of the delay loop (the MEGA65 is fast)
#define ANZAHL 16
#define PAUSE  400

; black background, white text, clear and greet
background 0 : foreground 1
print "{clr}hello mega65!"
print "{down}basic 65 with jump labels. key = quit"

; the 16 colors one after the other; GET reads a key without waiting
@runde:
for farbe = 0 to ANZAHL - 1
  border farbe
  for warte = 1 to PAUSE : next warte
  get taste$
  if taste$ <> "" then @schluss
next farbe
goto @runde

; blue border and background, say goodbye
@schluss:
border 6 : background 6 : print "{down}bye!"
