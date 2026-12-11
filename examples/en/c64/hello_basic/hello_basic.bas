; hello_basic.bas - hello world in BASIC
;
; Greets you and scatters 200 stars in random colors over the screen. Then the program stays put; RUN/STOP ends
; it. RND(1) supplies the random numbers.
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
; Constants (addresses with $ and decimal): border, background, screen, color RAM, character and count
#define RAHMEN $d020
#define GRUND  $d021
#define BILD   1024
#define FARBEN 55296
#define STERN  42
#define ANZAHL 200

; black border and background, clear the screen, greeting in white and yellow
poke RAHMEN,0 : poke GRUND,0
print "{clr}{wht}hello c64!"
print "{yel}sterne fuer den c64"

; pick column 1..38 and row 3..23; address = start + row*40 + column (value 42 = "*")
@neu:
spalte = int(rnd(1)*38) + 1
zeile  = int(rnd(1)*21) + 3
poke BILD + zeile*40 + spalte, STERN
; color 1..15 (0 = black would be invisible); "anzahl" (count) starts at 0 without assignment
poke FARBEN + zeile*40 + spalte, int(rnd(1)*15) + 1
anzahl = anzahl + 1
if anzahl < ANZAHL then @neu

; cursor to the top left and 23 lines down, then stay put so READY. does not get in the way
print "{home}{down*23}{wht}fertig";
@ende:
goto @ende
