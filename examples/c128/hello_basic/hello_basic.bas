; hello_basic.bas - Hello World in BASIC
;
; Begruesst dich im 40-Zeichen-Bild und laesst den Rahmen durch die 16 Farben laufen, bis du eine Taste drueckst.
; COLOR und GETKEY sind eigene Befehle des BASIC 7.0.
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
; Konstanten: Farbquellen von COLOR (0 = Hintergrund, 4 = Rahmen) und Laenge der Warteschleife
#define HINTERGRUND 0
#define RAHMEN      4
#define PAUSE       200

; Hintergrund schwarz (Farbe 1), Zeichen weiss (Quelle 5, Farbe 2), loeschen und begruessen
color HINTERGRUND,1 : color 5,2
print "{clr}hallo c128!"
print "{down}basic 7.0 mit labels. taste = ende"

; die 16 Farben nacheinander; GET liest eine Taste, ohne zu warten
@runde:
for farbe = 1 to 16
  color RAHMEN,farbe
  for warte = 1 to PAUSE : next warte
  get taste$
  if taste$ <> "" then @schluss
next farbe
goto @runde

; Rahmen grau setzen und verabschieden
@schluss:
color RAHMEN,12 : print "{down}tschuess!"
