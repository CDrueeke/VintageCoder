; hello_basic.bas - hello world in BASIC
;
; Greets you and shows all combinations of 16 screen colors and 8 border colors until you press a key. Both live
; in ONE register: value = screen*16 + 8 + border. Fits into the unexpanded machine.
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
; Constants: color register of the VIC (36879), bit 3 = normal display, length of the delay loop
#define FARBREGISTER 36879
#define NORMAL       8
#define PAUSE        150

; clear the screen and greet in black
print "{clr}{blk}hello vc-20!"
print "{down}key = quit"

; all 16 x 8 combinations; GET reads a key without waiting
@runde:
for grund = 0 to 15
  for rand = 0 to 7
    poke FARBREGISTER, grund*16 + NORMAL + rand
    for warte = 1 to PAUSE : next warte
    get taste$
    if taste$ <> "" then @schluss
  next rand
next grund
goto @runde

; restore the power-on colors (27 = white screen, cyan border)
@schluss:
poke FARBREGISTER, 27 : print "{down}bye!"
