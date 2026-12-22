; =====================================================================================================================
; asm_block.bas - Assembler direkt im BASIC-Text (#asm name ... #endasm)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch die 16 Farbtöne.
;
; WAS DAS BEISPIEL ZEIGT
;   Du schreibst Assembler (Maschinencode) direkt zwischen die BASIC-Zeilen. Zwei kleine Routinen setzen die Farben: "rahmen" für
;   den Rand, "grund" für den Hintergrund. Das BASIC gibt die Farbe mit POKE mit und startet die Routine mit USR.
;
; ABLAUF
;   1. #asm rahmen ... #endasm   Zwischen diesen Zeilen steht Assembler. "rahmen" ist der Name der Routine.
;   2. Beim Build (F5) übersetzt VintageCoder den Block in Maschinencode und legt die Bytes als DATA-Zeilen hinter das Programmende.
;      Auf dem Atari geschieht das immer; ein "data" hinter dem Namen ist nicht nötig.
;   3. POKE 106, asm.rahmen.base_page   schützt den Platz für den Code (unter $A000). Das muss VOR GRAPHICS 0 geschehen,
;      sonst legt der Bildschirm seinen Speicher dorthin.
;   4. GOSUB @asm_rahmen   ruft den Loader auf. Der Loader ist ein kleines BASIC-Stück, das der Build erzeugt: Es liest die
;      DATA-Zeilen und schreibt die Bytes mit POKE an ihre Adresse. Jeder Block hat seinen eigenen Loader. Ruf ihn einmal auf,
;      am besten am Programmanfang.
;   5. X = USR(asm.rahmen.setzen)   startet die Routine. Sie beginnt mit "pla", weil BASIC bei USR die Zahl der Argumente auf den
;      Stack legt und sie vor dem "rts" wieder herunter muss.
;
; LABEL UND NAMENSRAUM
;   Ein Label ist ein Name für eine Stelle im Assembler-Code, hier "setzen:" (Anfang der Routine) und "farbe:" (das Datenbyte).
;   asm.NAME.LABEL ist die Adresse dieses Labels, zum Beispiel asm.rahmen.farbe: das Label "farbe" im Teil "rahmen". Der Build setzt
;   die Zahl ein (aus asm.rahmen.farbe wird 40712). Jeder Name hat seinen eigenen Namensraum: "setzen" und "farbe"
;   gibt es in "rahmen" und in "grund", ohne dass sie sich stören.
;
; BUILD UND STARTEN
;   F5 startet den Build und dann das Programm.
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
