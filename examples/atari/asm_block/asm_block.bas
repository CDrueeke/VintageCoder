; =====================================================================================================================
; asm_block.bas - Assembler direkt im BASIC-Text (#asm name ... #endasm)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch die 16 Farbtöne. Die Farbwerte setzen zwei kleine Assemblerroutinen, die direkt
;   in diesem Text stehen. Das BASIC übergibt die Farbe mit POKE in ein Datenbyte der Routine.
;
; WIE ES FUNKTIONIERT
;   #asm name ... #endasm   schreibt Assembler direkt in den Text. Der Name bildet einen eigenen Namensraum: asm.name.marke ist
;                           die Adresse einer Marke im Block (der Bau setzt die Zahl ein). Ein .org asm_base setzt der Bau selbst davor.
;   Der Code liegt als DATA-Zeilen unter $A000; POKE 106 schützt ihn vor dem Bildschirmspeicher (vor GRAPHICS 0).
;   GOSUB @asm_name         ruft den Lader des Programms auf, einmal genügt, am besten am Programmanfang.
;
; BAUEN UND STARTEN
;   F5 baut und startet das Programm.
#numbering start=10 step=10
#asm rahmen
; Routine "rahmen": Farbwert aus dem Datenbyte nach $02C8
; pla: BASIC legt die Argumentanzahl auf den Stack, sie muss vor dem rts herunter
setzen: pla
        lda farbe
        sta $02C8
        rts
farbe:  .byte 0
#endasm
#asm grund
; Routine "grund": Farbwert aus dem Datenbyte nach $02C6
; pla: BASIC legt die Argumentanzahl auf den Stack, sie muss vor dem rts herunter
setzen: pla
        lda farbe
        sta $02C6
        rts
farbe:  .byte 0
#endasm
; Obergrenze unter den Code setzen (vor GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F * 16 + 4
  X = USR(asm.rahmen.setzen)
  POKE asm.grund.farbe, (15 - F) * 16 + 2
  X = USR(asm.grund.setzen)
  FOR W = 1 TO 40 : NEXT W
NEXT F
GOTO @neu
