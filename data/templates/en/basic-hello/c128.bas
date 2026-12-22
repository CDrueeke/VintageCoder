REM {{name}} - native BASIC 7.0 (C128), without line numbers
PRINT CHR$(147);"hello from {{name_lower}}"
T=0
FOR I=1 TO 10
T=T+I
NEXT I
PRINT "sum=";T
@ende:
GOTO @ende
