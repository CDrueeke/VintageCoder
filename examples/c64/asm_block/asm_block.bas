; =====================================================================================================================
; asm_block.bas - Assembler direkt im BASIC-Text (#asm name ... #endasm)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch alle 16 Farben. Die Farbwerte setzen zwei kleine Assemblerroutinen, die direkt
;   in diesem Text stehen. Das BASIC übergibt die Farbe mit POKE in ein Datenbyte der Routine.
;
; WIE ES FUNKTIONIERT
;   #asm name ... #endasm   schreibt Assembler direkt in den Text. Der Name bildet einen eigenen Namensraum: asm.name.marke ist
;                           die Adresse einer Marke im Block (der Bau setzt die Zahl ein). Ein .org asm_base setzt der Bau selbst davor.
;   data hinter dem Namen    legt den Code als DATA-Zeilen ins Programm (auf dem C64 sonst unsichtbar hinter dem Text). So lässt er sich
;                           später am echten Rechner ändern. Der Lader senkt dafür die BASIC-Obergrenze ab.
;   GOSUB @asm_name         ruft den Lader des Programms auf, einmal genügt, am besten am Programmanfang.
;
; BAUEN UND STARTEN
;   F5 baut und startet das Programm.

#asm rahmen data
; Routine "rahmen": Farbwert aus dem Datenbyte nach $D020
setzen: lda farbe
        sta $D020
        rts
farbe:  .byte 0
#endasm
#asm grund data
; Routine "grund": Farbwert aus dem Datenbyte nach $D021
setzen: lda farbe
        sta $D021
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
