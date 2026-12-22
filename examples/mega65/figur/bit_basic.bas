; bit_basic.bas - Bit, der kleine Roboter, in BASIC auf dem MEGA65
;
; Der DATA-Loader (#include ... loader) laedt Bit aus dem Sprite-Editor, haelt den Speicher dafuer frei und schaltet
; ihn ein. Du schreibst keine DATA-Zeilen und keine Leseschleife. Bit wandert ueber den Bildschirm; eine Taste beendet.
; Starten: Rechtsklick auf bit_basic.bas im Projektbaum, "Als Start-Programm", dann F5.
;
#numbering start=10 step=10
; schwarzer Hintergrund und Rahmen, Titelzeile
background 0 : border 0
print "{clr}{wht}bit in basic - eine taste beendet"
; Bit laden und einschalten (Sprite 0)
gosub @load_bit
x = 24

; nach rechts wandern, am rand wieder von links
@weiter:
movspr 0,x,120
x = x + 1 : if x > 320 then x = 24
; eine taste gedrueckt?
get a$ : if a$ = "" then @weiter
sprite 0,0
end

#include "graphics/bit.vcsprite" loader
