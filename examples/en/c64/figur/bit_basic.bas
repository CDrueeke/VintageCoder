; bit_basic.bas - Bit, the little robot, in BASIC on the C64
;
; The DATA loader (#include ... loader) loads Bit from the sprite editor, keeps the memory for him free and switches
; him on. You write no DATA lines and no read loop. Bit walks across the screen; a key ends the program.
; Run: right-click bit_basic.bas in the project tree, "Set as start program", then F5.
;
#numbering start=10 step=10
; black border and background, title line
poke 53280,0 : poke 53281,0
print "{clr}{wht}bit in basic - press a key to stop"
; load Bit and switch him on (sprite 0)
gosub @load_bit
x = 24

; walk to the right, start again at the left edge
@weiter:
poke 53248,x
x = x + 2 : if x > 250 then x = 24
; has a key been pressed?
get a$ : if a$ = "" then @weiter
poke 53269,0
end

#include "graphics/bit.vcsprite" loader
