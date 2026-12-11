; =====================================================================================================================
; grund.asm - Maschinencode-Routine fürs BASIC: Hintergrundfarbe setzen
; =====================================================================================================================
; Dieses Programm wird vom BASIC mit  #asm "grund.asm" as grund  eingebunden. VintageCoder setzt es beim Bauen ein;
; das BASIC erreicht die Marken als  asm.grund.<marke>  (SYS asm.grund.setzen, POKE asm.grund.farbe,5).
; Der Code muss mit ".org asm_base" beginnen: asm_base ist die Adresse, die VintageCoder für dieses Programm vergibt.
.org asm_base

setzen:                  ; vom BASIC mit SYS aufgerufen
        lda farbe
        sta $D021            ; VIC-II: Hintergrundfarbe
        rts

farbe:  .byte 0          ; Datenbyte: das BASIC beschreibt es mit POKE asm.grund.farbe,wert
