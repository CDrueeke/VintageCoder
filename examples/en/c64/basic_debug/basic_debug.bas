; basic_debug.bas - a small program for debugging (C64, BASIC V2, VICE)
;
; It evaluates eight rounds of a game: points, bar, total and best round. The subroutine from line 1000
; runs once per round - just right for getting to know breakpoints, conditions and variables.
;
; TRY IT (F6 builds and starts it under the debugger):
;   1. Click left of line 1020: stop in every round. "Step into" and "Step out" walk through the program.
;   2. Change the point with the pen and give it the condition  r=3  or  p(r)>50
;   3. Ignore 4: the next four passes run through, the program stops on the fifth.
;   4. Breakpoint on line 1040 with the condition  best=58 and len(balken$)>5
;   5. Under "Variables" you see the array p(), the total and the bar.
;
#longnames
10 dim p(7)
20 summe=0:best=0:runde=0
30 print "{clr}points per round"
40 for r=0 to 7
50 gosub 1000
60 next r
70 print "total:";summe
80 print "best:";best;"in round";runde
90 end
; evaluate one round: points, total, best value, bar
1000 rem ---
1010 p(r)=(r*37+11) and 63
1020 summe=summe+p(r)
1030 if p(r)>best then best=p(r):runde=r
1040 balken$=left$("************",p(r)/5)
1050 print r;p(r);balken$
1060 return
