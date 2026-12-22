; hello_basic.bas - Hello World in BASIC
;
; Begruesst dich und zeigt nacheinander alle Kombinationen aus 16 Bildschirmfarben und 8 Rahmenfarben, bis du eine
; Taste drueckst. Beides steckt in EINEM Register: Wert = Bildschirm*16 + 8 + Rahmen. Passt in das Grundgeraet.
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
; Konstanten: Farbregister des VIC (36879), Bit 3 = normale Darstellung, Laenge der Warteschleife
#define FARBREGISTER 36879
#define NORMAL       8
#define PAUSE        150

; Bildschirm loeschen und in Schwarz begruessen
print "{clr}{blk}hallo vc-20!"
print "{down}taste = ende"

; alle 16 x 8 Kombinationen; GET liest eine Taste, ohne zu warten
@runde:
for grund = 0 to 15
  for rand = 0 to 7
    poke FARBREGISTER, grund*16 + NORMAL + rand
    for warte = 1 to PAUSE : next warte
    get taste$
    if taste$ <> "" then @schluss
  next rand
next grund
goto @runde

; Einschaltfarben (27 = weisser Grund, tuerkiser Rahmen) wiederherstellen
@schluss:
poke FARBREGISTER, 27 : print "{down}tschuess!"
