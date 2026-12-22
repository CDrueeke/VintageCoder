; hello_basic.bas - Hello World in BASIC
;
; Begruesst dich und streut 200 Sterne in zufaelligen Farben ueber den Bildschirm. Danach bleibt das Programm
; stehen; RUN/STOP beendet es. Zufallszahlen liefert RND(1).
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
; Konstanten (Adressen mit $ und dezimal): Rahmen, Hintergrund, Bildschirm, Farb-RAM, Zeichen und Anzahl
#define RAHMEN $d020
#define GRUND  $d021
#define BILD   1024
#define FARBEN 55296
#define STERN  42
#define ANZAHL 200

; schwarzer Rahmen und Hintergrund, Bildschirm loeschen, Begruessung in Weiss und Gelb
poke RAHMEN,0 : poke GRUND,0
print "{clr}{wht}hallo c64!"
print "{yel}sterne fuer den c64"

; Spalte 1..38 und Zeile 3..23 auswaehlen; Adresse = Anfang + Zeile*40 + Spalte (Wert 42 = "*")
@neu:
spalte = int(rnd(1)*38) + 1
zeile  = int(rnd(1)*21) + 3
poke BILD + zeile*40 + spalte, STERN
; Farbe 1..15 (0 = Schwarz waere unsichtbar); "anzahl" ist ohne Zuweisung zuerst 0
poke FARBEN + zeile*40 + spalte, int(rnd(1)*15) + 1
anzahl = anzahl + 1
if anzahl < ANZAHL then @neu

; Cursor nach links oben und 23 Zeilen nach unten, dann stehen bleiben, damit READY. nicht stoert
print "{home}{down*23}{wht}fertig";
@ende:
goto @ende
