; bit_basic.bas - Bit, der kleine Roboter, in BASIC auf dem Atari
;
; Der DATA-Loader (#include ... loader) laedt Bit aus dem Sprite-Editor, haelt den Speicher dafuer frei und schaltet
; ihn ein. Du schreibst keine DATA-Zeilen und keine Leseschleife. Bit wandert ueber den Bildschirm; eine Taste beendet.
; Starten: Rechtsklick auf bit_basic.bas im Projektbaum, "Als Start-Programm", dann F5.
;
#numbering start=10 step=10
GRAPHICS 0
; schwarzer Hintergrund und Rand
POKE 710,0 : POKE 712,0
PRINT "BIT IN BASIC - EINE TASTE BEENDET"
; Bit laden und einschalten (vier Player)
GOSUB @load_bit1
X=48

; nach rechts wandern, am rand wieder von links
@weiter:
; Player 0 und 2 liegen uebereinander, 1 und 3 rechts daneben
POKE 53248,X : POKE 53250,X : POKE 53249,X+8 : POKE 53251,X+8
X=X+1 : IF X>196 THEN X=48
; eine taste gedrueckt? 764 haelt die letzte Taste, 255 heisst: keine
IF PEEK(764)=255 THEN @weiter
POKE 764,255 : POKE 53277,0
FOR P=0 TO 3 : POKE 53248+P,0 : NEXT P
END

#include "graphics/bit1.vcpmg" loader
