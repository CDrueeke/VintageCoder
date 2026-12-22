; bit_basic.bas - Bit, the little robot, in BASIC on the Atari
;
; The DATA loader (#include ... loader) loads Bit from the sprite editor, keeps the memory for him free and switches
; him on. You write no DATA lines and no read loop. Bit walks across the screen; a key ends the program.
; Run: right-click bit_basic.bas in the project tree, "Set as start program", then F5.
;
#numbering start=10 step=10
GRAPHICS 0
; black background and border
POKE 710,0 : POKE 712,0
PRINT "BIT IN BASIC - PRESS A KEY TO STOP"
; load Bit and switch him on (four players)
GOSUB @load_bit1
X=48

; walk to the right, start again at the left edge
@weiter:
; players 0 and 2 overlap, 1 and 3 sit to their right
POKE 53248,X : POKE 53250,X : POKE 53249,X+8 : POKE 53251,X+8
X=X+1 : IF X>196 THEN X=48
; has a key been pressed? 764 holds the last key, 255 means none
IF PEEK(764)=255 THEN @weiter
POKE 764,255 : POKE 53277,0
FOR P=0 TO 3 : POKE 53248+P,0 : NEXT P
END

#include "graphics/bit1.vcpmg" loader
