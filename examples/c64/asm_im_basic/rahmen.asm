; =====================================================================================================================
; rahmen.asm - Maschinencode-Routine fürs BASIC: Rahmenfarbe setzen
; =====================================================================================================================
; Dieses Programm wird vom BASIC mit  #asm "rahmen.asm" as rahmen  eingebunden. VintageCoder setzt es beim Bauen ein;
; das BASIC erreicht die Marken als  asm.rahmen.<marke>  (SYS asm.rahmen.setzen, POKE asm.rahmen.farbe,5).
; Der Code muss mit ".org asm_base" beginnen: asm_base ist die Adresse, die VintageCoder für dieses Programm vergibt.
.org asm_base

setzen:                  ; vom BASIC mit SYS aufgerufen
        lda farbe
        sta $D020            ; VIC-II: Rahmenfarbe
        rts

farbe:  .byte 0          ; Datenbyte: das BASIC beschreibt es mit POKE asm.rahmen.farbe,wert
