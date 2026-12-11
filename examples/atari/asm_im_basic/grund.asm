; =====================================================================================================================
; grund.asm - Maschinencode-Routine fürs Atari BASIC: Hintergrundfarbe setzen
; =====================================================================================================================
; Dieses Programm wird vom BASIC mit  #asm "grund.asm" as grund  eingebunden. VintageCoder setzt es beim Bauen ein;
; das BASIC erreicht die Marken als  asm.grund.<marke>  (X = USR(asm.grund.setzen), POKE asm.grund.farbe,wert).
; Der Code muss mit ".org asm_base" beginnen: asm_base ist die Adresse, die VintageCoder für dieses Programm vergibt.
.org asm_base

setzen:                  ; vom BASIC mit USR aufgerufen
        pla                ; BASIC legt die Argumentanzahl auf den Stack: erst abholen
        lda farbe
        sta $02C6          ; COLOR2: Schattenregister des Betriebssystems (wirkt beim nächsten Bildaufbau)
        rts

farbe:  .byte 0          ; Datenbyte: das BASIC beschreibt es mit POKE asm.grund.farbe,wert
