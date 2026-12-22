; hello_basic.bas - Hello World in BASIC
;
; Begruesst dich und laesst den Rahmen durch die 16 Farben laufen, bis du eine Taste drueckst. BACKGROUND, BORDER und
; FOREGROUND sind eigene Befehle des BASIC 65.
; Build: F7 in der IDE oder "vcc build" im Projektordner.
;
; DIE ZUSAETZE VON VINTAGECODER (das Geraet selbst kennt sie nicht, sie wirken nur beim Build):
;   ;           Ein Semikolon am ZEILENANFANG macht die Zeile zum Kommentar. Sie bekommt keine Zeilennummer und
;               kommt nicht ins Programm (anders als REM, das Speicher und Zeit kostet). Mitten in der Zeile
;               ist ";" ganz normal das Anhaengezeichen von PRINT.
;   @name:      Label (Sprungziel) in einer eigenen Zeile. "goto @name", "gosub @name" und "then @name"
;               setzen beim Build die passende Zeilennummer ein. Du vergibst keine Zeilennummern.
;   #numbering  Legt fest, mit welcher Nummer und in welchem Abstand nummeriert wird.
;   #longnames  Lange, sprechende Variablennamen. Das BASIC unterscheidet nur die ersten zwei Zeichen;
;               der Build vergibt deshalb zu jedem langen Namen einen eindeutigen Kurznamen.
;   #define     Konstante: der Name wird VOR dem Nummerieren durch den Wert ersetzt. Kostet nichts.
;   $d020       Hexadezimalzahlen (und %00001110 binaer); der Build schreibt daraus die Dezimalzahl.
;   {clr}       Steuerzeichen in Zeichenketten mit Namen statt CHR$(147).
;
#numbering start=10 step=10
#longnames
; Konstanten: Zahl der Farben und Laenge der Warteschleife (der MEGA65 ist schnell)
#define ANZAHL 16
#define PAUSE  400

; schwarzer Hintergrund, weisse Schrift, loeschen und begruessen
background 0 : foreground 1
print "{clr}hallo mega65!"
print "{down}basic 65 mit labels. taste = ende"

; die 16 Farben nacheinander; GET liest eine Taste, ohne zu warten
@runde:
for farbe = 0 to ANZAHL - 1
  border farbe
  for warte = 1 to PAUSE : next warte
  get taste$
  if taste$ <> "" then @schluss
next farbe
goto @runde

; blauer Rahmen und Hintergrund, verabschieden
@schluss:
border 6 : background 6 : print "{down}tschuess!"
