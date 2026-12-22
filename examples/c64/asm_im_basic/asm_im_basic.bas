; =====================================================================================================================
; asm_im_basic.bas - BASIC mit zwei Maschinencode-Routinen (#asm ... as name)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch alle 16 Farben.
;
; WAS DAS BEISPIEL ZEIGT
;   Derselbe Farbwechsel, aber der Assembler steht in eigenen Dateien: rahmen.asm (Rand) und grund.asm (Hintergrund). Das BASIC
;   bindet sie ein, startet sie mit SYS und gibt die Farbe mit POKE mit.
;
; ABLAUF
;   1. #asm "rahmen.asm" as rahmen   bindet die Datei ein und gibt ihr den Namen "rahmen".
;   2. Beim Build (F5) übersetzt VintageCoder die Datei in Maschinencode und hängt ihn hinter den BASIC-Text. Auf dem C64 steht
;      er damit schon im Speicher, sobald das Programm geladen ist.
;   3. GOSUB @asm_rahmen   ruft den Loader auf. Der Loader ist ein kleines BASIC-Stück, das der Build hinter dem Programm (nach END)
;      erzeugt, für jeden Namen eins. Auf dem C64 hat er nichts zu tun, weil der
;      Code schon im Speicher steht: Er besteht nur aus RETURN. Den Aufruf gibt es trotzdem, damit derselbe BASIC-Text auf allen
;      Systemen läuft (auf MEGA65 und Atari kopiert der Loader den Code aus DATA-Zeilen an seine Adresse).
;   4. SYS asm.rahmen.setzen   startet die Routine.
;   Die Loader benutzen die BASIC-Variablen ZA, ZN, ZI und ZB; nimm sie nicht für eigene Zwecke.
;
; LABEL UND NAMENSRAUM
;   Ein Label ist ein Name für eine Stelle im Assembler-Code, hier "setzen:" (Anfang der Routine) und "farbe:" (das Datenbyte).
;   asm.NAME.LABEL ist die Adresse dieses Labels, zum Beispiel asm.rahmen.farbe: das Label "farbe" im Teil "rahmen". Der Build setzt
;   die Zahl ein (aus asm.rahmen.farbe wird 2209). Jeder Name hat seinen eigenen Namensraum: "setzen" und "farbe"
;   gibt es in "rahmen" und in "grund", ohne dass sie sich stören.
;
; BUILD UND STARTEN
;   F5 startet den Build und dann das Programm.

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
