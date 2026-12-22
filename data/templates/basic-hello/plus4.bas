REM {{name}} - natives BASIC 3.5 (Plus/4), ohne Zeilennummern
PRINT CHR$(147);"hallo von {{name_lower}}"
T=0
FOR I=1 TO 10
T=T+I
NEXT I
PRINT "summe=";T
@ende:
GOTO @ende
