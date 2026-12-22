; =====================================================================================================================
; asm_im_basic.bas - Atari BASIC mit zwei Maschinencode-Routinen (#asm ... as name)
; =====================================================================================================================
; WAS ZU SEHEN IST
;   Rand und Hintergrund wechseln nacheinander durch die 16 Farbtöne.
;
; WAS DAS BEISPIEL ZEIGT
;   Derselbe Farbwechsel, aber der Assembler steht in eigenen Dateien: rahmen.asm (Rand) und grund.asm (Hintergrund). Das BASIC
;   bindet sie ein, startet sie mit USR und gibt die Farbe mit POKE mit.
;
; ABLAUF
;   1. #asm "rahmen.asm" as rahmen   bindet die Datei ein und gibt ihr den Namen "rahmen".
;   2. Beim Build (F5) übersetzt VintageCoder die Datei in Maschinencode und legt die Bytes als DATA-Zeilen hinter das Programmende.
;   3. GOSUB @asm_rahmen   ruft den Loader auf. Der Loader ist ein kleines BASIC-Stück, das der Build hinter dem Programm (nach END)
;      erzeugt, für jeden Namen eins. Er liest die DATA-Zeilen und schreibt die Bytes
;      mit POKE an ihre Adresse (unter $A000). Ruf ihn einmal auf, am besten am Programmanfang. Davor steht
;      POKE 106, asm.rahmen.base_page: Das schützt den Platz für den Code und muss VOR GRAPHICS 0 geschehen, sonst legt der
;      Bildschirm seinen Speicher dorthin.
;   4. X = USR(asm.rahmen.setzen)   startet die Routine.
;   Die Loader benutzen die BASIC-Variablen ZA, ZN, ZI und ZB; nimm sie nicht für eigene Zwecke.
;
; LABEL UND NAMENSRAUM
;   Ein Label ist ein Name für eine Stelle im Assembler-Code, hier "setzen:" (Anfang der Routine) und "farbe:" (das Datenbyte).
;   asm.NAME.LABEL ist die Adresse dieses Labels, zum Beispiel asm.rahmen.farbe: das Label "farbe" im Teil "rahmen". Der Build setzt
;   die Zahl ein (aus asm.rahmen.farbe wird 40712). Jeder Name hat seinen eigenen Namensraum: "setzen" und "farbe"
;   gibt es in "rahmen" und in "grund", ohne dass sie sich stören.
;
; BUILD UND STARTEN
;   F5 startet den Build und dann das Programm; im Atari BASIC läuft es mit RUN.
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
