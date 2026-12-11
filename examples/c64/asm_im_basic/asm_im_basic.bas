; =====================================================================================================================
; asm_im_basic.bas - BASIC mit zwei Maschinencode-Routinen (#asm ... as name)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch alle 16 Farben. Die Farbwerte setzt zwei kleine Assemblerroutinen
;   (rahmen.asm, grund.asm), die das BASIC mit SYS aufruft; das BASIC übergibt die Farbe mit POKE in ein Datenbyte der Routine.
;
; WIE ES FUNKTIONIERT
;   #asm "datei.asm" as name   bindet eine Assemblerdatei ein und gibt ihr einen Namen. Der Name bildet einen eigenen Namensraum:
;                              asm.name.marke ist die Adresse einer Marke des Codes (der Bau setzt die Zahl ein).
;   GOSUB @asm_name            ruft den Lader des Programms auf, einmal genügt. Auf dem C64 steht der Code beim Laden schon im Speicher,
;                              der Aufruf tut nichts; so läuft dasselbe Programm auf jedem System.
;   Hinter dem Programmtext fügt der Bau ein END und die Lader an. Die Lader benutzen die Variablen ZA, ZN, ZI, ZB.
;
; BAUEN UND STARTEN
;   F5 baut und startet das Programm.

#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  ; Datenbyte der Routine "rahmen" beschreiben und die Routine aufrufen: Rahmenfarbe
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  ; dasselbe für die Routine "grund": Hintergrundfarbe
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  ; kurze Pause
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
