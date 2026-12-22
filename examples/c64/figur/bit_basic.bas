; bit_basic.bas - Bit, der kleine Roboter, in BASIC auf dem C64
;
; Der DATA-Loader (#include ... loader) laedt Bit aus dem Sprite-Editor, haelt den Speicher dafuer frei und schaltet
; ihn ein. Du schreibst keine DATA-Zeilen und keine Leseschleife. Bit wandert ueber den Bildschirm; eine Taste beendet.
; Starten: Rechtsklick auf bit_basic.bas im Projektbaum, "Als Start-Programm", dann F5.
;
#numbering start=10 step=10
; schwarzer Rahmen und Hintergrund, Titelzeile
poke 53280,0 : poke 53281,0
print "{clr}{wht}bit in basic - eine taste beendet"
; Bit laden und einschalten (Sprite 0)
gosub @load_bit
x = 24

; nach rechts wandern, am rand wieder von links
@weiter:
poke 53248,x
x = x + 2 : if x > 250 then x = 24
; eine taste gedrueckt?
get a$ : if a$ = "" then @weiter
poke 53269,0
end

#include "graphics/bit.vcsprite" loader
