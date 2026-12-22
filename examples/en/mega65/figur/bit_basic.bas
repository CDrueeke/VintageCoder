; bit_basic.bas - Bit, the little robot, in BASIC on the MEGA65
;
; The DATA loader (#include ... loader) loads Bit from the sprite editor, keeps the memory for him free and switches
; him on. You write no DATA lines and no read loop. Bit walks across the screen; a key ends the program.
; Run: right-click bit_basic.bas in the project tree, "Set as start program", then F5.
;
#numbering start=10 step=10
; black background and border, title line
background 0 : border 0
print "{clr}{wht}bit in basic - press a key to stop"
; load Bit and switch him on (sprite 0)
gosub @load_bit
x = 24

; walk to the right, start again at the left edge
@weiter:
movspr 0,x,120
x = x + 1 : if x > 320 then x = 24
; has a key been pressed?
get a$ : if a$ = "" then @weiter
sprite 0,0
end

#include "graphics/bit.vcsprite" loader
