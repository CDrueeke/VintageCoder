; hello_basic.bas - hello world in BASIC
;
; Greets you on the 40 column screen and cycles the border through the 16 colors until you press a key.
; COLOR and GETKEY are commands of BASIC 7.0.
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
; Constants: color sources of COLOR (0 = background, 4 = border) and the length of the delay loop
#define HINTERGRUND 0
#define RAHMEN      4
#define PAUSE       200

; black background (color 1), white text (source 5, color 2), clear and greet
color HINTERGRUND,1 : color 5,2
print "{clr}hello c128!"
print "{down}basic 7.0 with jump labels. key = quit"

; the 16 colors one after the other; GET reads a key without waiting
@runde:
for farbe = 1 to 16
  color RAHMEN,farbe
  for warte = 1 to PAUSE : next warte
  get taste$
  if taste$ <> "" then @schluss
next farbe
goto @runde

; gray border and goodbye
@schluss:
color RAHMEN,12 : print "{down}bye!"
