; hello_basic.bas - Hello World in BASIC
;
; Begruesst dich und laesst den Rahmen durch alle 16 Farbtoene in 8 Helligkeiten laufen (der TED kennt 121 Farben),
; bis du eine Taste drueckst. Laeuft unveraendert auf dem C16 mit 16 KB und auf dem Plus/4.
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
#define PAUSE       40

; Hintergrund schwarz, Zeichen weiss in Helligkeit 7, loeschen und begruessen
color HINTERGRUND,1 : color 1,2,7
print "{clr}hallo c16 und plus/4!"
print "{down}121 farben. taste = ende"

; COLOR quelle,farbton,helligkeit: Farbton 1 ist Schwarz, deshalb ab 2; die Nummer steht mit Zeile 7 auf dem Schirm
@runde:
for ton = 2 to 16
  for hell = 0 to 7
    color RAHMEN,ton,hell
    print "{home}{down*6}farbton";ton;" helligkeit";hell;"  "
    for warte = 1 to PAUSE : next warte
    get taste$
    if taste$ <> "" then @schluss
  next hell
next ton
goto @runde

; Rahmen setzen und verabschieden
@schluss:
color RAHMEN,15,4 : print "{down}tschuess!"
