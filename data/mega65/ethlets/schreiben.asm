// schreiben.asm - Ethlet "Speicher schreiben": kopiert bis zu 1024 Byte aus dem Paket (ab Nutzteil-Byte $C0) per DMA an eine
// 28-Bit-Adresse des MEGA65 und schickt dann das Paket als Bestätigung zurück.
// Der PC trägt Megabyte, Bank, Adresse und Anzahl in die mit Marken versehenen Bytes ein (Lage siehe
// crates/vc-emu/src/m65eth.rs, Modul ethlet; ein Test prüft, dass beides übereinstimmt). Folgenummer: Nutzteil-Byte $BE/$BF.
.target mega65
.cpu 45gs02
#include "antwort.inc"
.org $6840
        lda #$02                        // Kennung (erstes Byte des Ethlets: $A9)
        ldx #$47                        // MEGA65-Register freischalten
        stx $d02f
        ldx #$53
        stx $d02f
        sta $d707
        .byte $80, $ff                  // Quelle: Megabyte $FF (Empfangspuffer)
        .byte $81                       // Ziel-Megabyte: nächstes Byte
ziel_mb:
        .byte $00
        .byte $0b                       // 12-Byte-Liste
        .byte $00                       // Ende der Optionen
        .byte $00                       // Kopieren, letzter Auftrag
anzahl:
        .word $0400
        .word $e900                     // Quelle: Nutzteil ab Byte $C0 im Empfangspuffer ($FFDE900)
        .byte $8d
ziel_adr:
        .word $0000                     // Ziel: Adresse Bit 0-15
ziel_bank:
        .byte $00                       // Ziel: Bank (Bit 16-19)
        .byte $00
        .word $0000
        antwort_senden()
        rts
.assert * <= $6840 + $be, "Code überschreitet die Folgenummer"
.org $6840 + $be
folge:
        .word $0000
daten:
        .fill 1024, 0
        .fill $500 - $c0 - 1024, 0
