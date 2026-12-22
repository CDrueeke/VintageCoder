; hello_basic.bas - hello world in BASIC
;
; Greets you and cycles the border through all 16 hues in 8 luminances (the TED knows 121 colors) until you press
; a key. Runs unchanged on a 16 KB C16 and on the Plus/4.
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
#define PAUSE       40

; black background, white text at luminance 7, clear and greet
color HINTERGRUND,1 : color 1,2,7
print "{clr}hello c16 and plus/4!"
print "{down}121 colors. key = quit"

; COLOR source,hue,luminance: hue 1 is black, so start at 2; the numbers are shown on line 7
@runde:
for ton = 2 to 16
  for hell = 0 to 7
    color RAHMEN,ton,hell
    print "{home}{down*6}hue";ton;" luminance";hell;"  "
    for warte = 1 to PAUSE : next warte
    get taste$
    if taste$ <> "" then @schluss
  next hell
next ton
goto @runde

; set the border and say goodbye
@schluss:
color RAHMEN,15,4 : print "{down}bye!"
