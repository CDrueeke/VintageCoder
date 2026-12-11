// springen.asm - Ethlet "Springen": bestätigt das Paket, setzt die Speicherbelegung zurück und springt an eine Adresse.
// Eine Rückkehr gibt es nicht. Das Programm läuft ohne KERNAL-Kaltstart (Interrupts bleiben gesperrt, bis es selbst CLI ausführt).
// Die Zieladresse trägt der PC in das Operandenpaar bei Marke ziel ein.
.target mega65
.cpu 45gs02
#include "antwort.inc"
.org $6840
        lda #$03                        // Kennung
        antwort_senden()
        ldx #rout_ende - rout - 1       // Sprungroutine in den normalen Speicher kopieren: nach dem MAP ist der Ethernet-Puffer weg
kopieren:
        lda rout,x
        sta $0334,x
        dex
        bpl kopieren
        jmp $0334
rout:
        lda #$00                        // alle MAP-Bereiche zurücksetzen
        tax
        tay
        taz
        map
        eom
        lda #$40                        // Zwangs-Schnelltakt aus
        sta $00
        jmp $0000
ziel_ende:
rout_ende:
