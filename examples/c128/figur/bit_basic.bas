; bit_basic.bas - Bit, der kleine Roboter, in BASIC auf dem C128
;
; Der DATA-Loader (#include ... loader) laedt Bit aus dem Sprite-Editor, haelt den Speicher dafuer frei und schaltet
; ihn ein. Du schreibst keine DATA-Zeilen und keine Leseschleife. Bit wandert ueber den Bildschirm; eine Taste beendet.
; Starten: Rechtsklick auf bit_basic.bas im Projektbaum, "Als Start-Programm", dann F5.
;
#numbering start=10 step=10
; schwarzer Hintergrund und Rahmen, Titelzeile
color 0,1 : color 4,1
print "{clr}{wht}bit in basic - eine taste beendet"
; Bit laden und einschalten (Sprite 1)
gosub @load_bit
x = 24

; nach rechts wandern, am rand wieder von links
@weiter:
movspr 1,x,120
x = x + 2 : if x > 320 then x = 24
; eine taste gedrueckt?
get a$ : if a$ = "" then @weiter
sprite 1,0
end

#include "graphics/bit.vcsprite" loader
