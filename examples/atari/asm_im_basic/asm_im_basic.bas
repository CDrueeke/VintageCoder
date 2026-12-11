; =====================================================================================================================
; asm_im_basic.bas - Atari BASIC mit zwei Maschinencode-Routinen (#asm ... as name)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln durch die 16 Farbtöne. Die Farbwerte setzt zwei kleine Assemblerroutinen (rahmen.asm,
;   grund.asm), die das BASIC mit USR aufruft; das BASIC übergibt die Farbe mit POKE in ein Datenbyte der Routine.
;
; WIE ES FUNKTIONIERT
;   #asm "datei.asm" as name   bindet eine Assemblerdatei ein und gibt ihr einen Namen. asm.name.marke ist die Adresse einer
;                              Marke des Codes (der Bau setzt die Zahl ein).
;   GOSUB @asm_name            ruft den Lader des Programms auf, einmal genügt: Er liest den Code aus DATA-Zeilen in den
;                              Speicher. Der Code liegt unter $A000 an einer Seitengrenze; POKE 106 schützt ihn vor dem
;                              Bildschirmspeicher (das muss VOR GRAPHICS 0 geschehen).
;   Hinter dem Programmtext fügt der Bau ein END und die Lader an. Die Lader benutzen die Variablen ZA, ZN, ZI, ZB.
;
; BAUEN UND STARTEN
;   F5 baut und startet das Programm; im Atari BASIC läuft es mit RUN.
#numbering start=10 step=10
#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
; oberes Ende des Speichers unter den Code setzen (vor GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  ; Farbwert = Farbton * 16 + Helligkeit; Routine "rahmen" setzt den Rand
  POKE asm.rahmen.farbe, F * 16 + 4
  X = USR(asm.rahmen.setzen)
  ; Routine "grund" setzt den Hintergrund
  POKE asm.grund.farbe, (15 - F) * 16 + 2
  X = USR(asm.grund.setzen)
  ; kurze Pause
  FOR W = 1 TO 40 : NEXT W
NEXT F
GOTO @neu
