; basic_debug.bas - ein kleines Programm zum Debuggen (C64, BASIC V2, VICE)
;
; Es wertet acht Runden eines Spiels aus: Punkte, Balken, Summe und beste Runde. Das Unterprogramm ab
; Zeile 1000 laeuft je Runde einmal - genau richtig, um Haltepunkte, Bedingungen und Variablen kennenzulernen.
;
; SO PROBIERST DU ES AUS (F6 baut und startet unter dem Debugger):
;   1. Klick links neben Zeile 1020: Halt in jeder Runde. "Hinein" und "Raus" schreiten durch das Programm.
;   2. Aendere den Punkt mit dem Stift und gib ihm die Bedingung  r=3  oder  p(r)>50
;   3. Ignorieren 4: die naechsten vier Durchlaeufe laufen durch, gehalten wird beim fuenften.
;   4. Haltepunkt auf Zeile 1040 mit der Bedingung  best=58 and len(balken$)>5
;   5. Unter "Variablen" siehst du das Feld p(), die Summe und den Balken.
;
#longnames
10 dim p(7)
20 summe=0:best=0:runde=0
30 print "{clr}punkte je runde"
40 for r=0 to 7
50 gosub 1000
60 next r
70 print "summe:";summe
80 print "bestwert:";best;"in runde";runde
90 end
; eine Runde auswerten: Punkte bestimmen, summieren, Bestwert merken, Balken zeigen
1000 rem ---
1010 p(r)=(r*37+11) and 63
1020 summe=summe+p(r)
1030 if p(r)>best then best=p(r):runde=r
1040 balken$=left$("************",p(r)/5)
1050 print r;p(r);balken$
1060 return
