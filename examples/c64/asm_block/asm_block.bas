; =====================================================================================================================
; asm_block.bas - Assembler direkt im BASIC-Text (#asm name ... #endasm)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch alle 16 Farben.
;
; WAS DAS BEISPIEL ZEIGT
;   Du schreibst Assembler (Maschinencode) direkt zwischen die BASIC-Zeilen. Zwei kleine Routinen setzen die Farben: "rahmen" für
;   den Rand, "grund" für den Hintergrund. Das BASIC gibt die Farbe mit POKE mit und startet die Routine mit SYS.
;
; ABLAUF
;   1. #asm rahmen data ... #endasm   Zwischen diesen Zeilen steht Assembler. "rahmen" ist der Name der Routine.
;   2. Beim Build (F5) übersetzt VintageCoder den Block in Maschinencode und legt die Bytes als DATA-Zeilen hinter das Programmende.
;      Das "data" hinter dem Namen sorgt dafür: So siehst du den Code im Listing und kannst ihn später am echten Rechner ändern.
;   3. GOSUB @asm_rahmen   ruft den Loader auf. Der Loader ist ein kleines BASIC-Stück, das der Build erzeugt: Es liest die
;      DATA-Zeilen und schreibt die Bytes mit POKE an ihre Adresse (auf dem C64 ganz oben im BASIC-Speicher, unter $A000). Dazu
;      senkt es die Obergrenze des BASIC-Speichers ab, damit Variablen den Code nicht überschreiben. Jeder Block hat seinen
;      eigenen Loader. Ruf ihn einmal auf, am besten am Programmanfang.
;   4. SYS asm.rahmen.setzen   startet die Routine.
;
; LABEL UND NAMENSRAUM
;   Ein Label ist ein Name für eine Stelle im Assembler-Code, hier "setzen:" (Anfang der Routine) und "farbe:" (das Datenbyte).
;   asm.NAME.LABEL ist die Adresse dieses Labels, zum Beispiel asm.rahmen.farbe: das Label "farbe" im Teil "rahmen". Der Build setzt
;   die Zahl ein (aus asm.rahmen.farbe wird 40711). Jeder Name hat seinen eigenen Namensraum: "setzen" und "farbe"
;   gibt es in "rahmen" und in "grund", ohne dass sie sich stören.
;
; BUILD UND STARTEN
;   F5 startet den Build und dann das Programm.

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
