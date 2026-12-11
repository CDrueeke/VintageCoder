; =====================================================================================================================
; rahmen.asm - Maschinencode-Routine fürs Atari BASIC: Rahmenfarbe setzen
; =====================================================================================================================
; Dieses Programm wird vom BASIC mit  #asm "rahmen.asm" as rahmen  eingebunden. VintageCoder setzt es beim Bauen ein;
; das BASIC erreicht die Marken als  asm.rahmen.<marke>  (X = USR(asm.rahmen.setzen), POKE asm.rahmen.farbe,wert).
; Der Code muss mit ".org asm_base" beginnen: asm_base ist die Adresse, die VintageCoder für dieses Programm vergibt.
.org asm_base

setzen:                  ; vom BASIC mit USR aufgerufen
        pla                ; BASIC legt die Argumentanzahl auf den Stack: erst abholen
        lda farbe
        sta $02C8          ; COLOR4: Schattenregister des Betriebssystems (wirkt beim nächsten Bildaufbau)
        rts

farbe:  .byte 0          ; Datenbyte: das BASIC beschreibt es mit POKE asm.rahmen.farbe,wert
