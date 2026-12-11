// echo.asm - Ethlet "Echo": schickt das Paket zurück. Dient als Lebenszeichen (ping) und zum Prüfen der Strecke.
.target mega65
.cpu 45gs02
#include "antwort.inc"
.org $6840
        lda #$01                        // Kennung des Ethlets (muss das erste Byte $A9 ergeben)
        antwort_senden()
        rts
