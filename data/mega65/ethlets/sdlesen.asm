// sdlesen.asm - Ethlet "Sektor lesen": liest einen Sektor der SD-Karte und schickt ihn im Datenbereich der Antwort zurück.
// Verändert nichts auf der Karte. UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
#include "antwort.inc"
#include "sd.inc"
#include "udpsumme.inc"
.const ZUSTAND = $f8                    // Zustandsbyte der Karte, einmal gelesen
.const ZEIGER  = $f2                    // vier Byte: 32-Bit-Zeiger auf den Sektorpuffer

.org $6840
        lda #$05                        // Kennung (erstes Byte des Ethlets: $A9)
        jmp los
sektor:
        .fill 4, 0                      // vom PC: Sektornummer
gegensektor:
        .fill 4, $ff                    // vom PC: Sektornummer invertiert

.org $6840 + $be
folge:
        .word $0000
daten:
        .fill 512, 0                    // in der Antwort: Inhalt des Sektors
ergebnis:
        .byte $ff
karte:
        .byte $00

los:
        lda #$47                        // MEGA65-Register freischalten
        sta $d02f
        lda #$53
        sta $d02f
        lda SD_PUFFERWAHL
        sta PUFFERMERKER
        lda #$00
        sta ERGEBNIS
        sektor_pruefen(sektor, gegensektor, antworten)
        sd_warten(antworten)
        sdhc_pruefen(antworten)
        lda #$80
        tsb SD_PUFFERWAHL
        sd_sektor_setzen(sektor)
        lda #$02                        // Sektor lesen
        sta SD_BEFEHL
        sd_anlaufen()
        sd_warten(antworten)
        lda SD_BEFEHL
        and #$60                        // Fehlerbits
        beq antworten
        lda #$02
        sta ERGEBNIS
antworten:
        antwort_vorbereiten()
        lda SD_BEFEHL
        sta ZUSTAND
        udp_beginnen()
        lda ERGEBNIS
        bne ohne_daten
        sta $d707
        .byte $80, $ff                  // Quelle: Megabyte $FF
        .byte $81, $ff                  // Ziel: Megabyte $FF
        .byte $0b
        .byte $00
        .byte $00                       // Kopieren, einziger Auftrag
        .word 512
        .word SD_PUFFER
        .byte $0d
        .word $e800 + 62 + $c0          // Datenbereich der Antwort im Sendepuffer
        .byte $8d
        .byte $00
        .word $0000
        lda #$00                        // Prüfsumme: Zeiger auf $FFD6E00
        sta ZEIGER
        lda #$6e
        sta ZEIGER + 1
        lda #$fd
        sta ZEIGER + 2
        lda #$0f
        sta ZEIGER + 3
        ldx #$00
        ldz #$00
        udp_seite_ersetzen(daten, ZEIGER)
        inc ZEIGER + 1
        udp_seite_ersetzen(daten + 256, ZEIGER)
ohne_daten:
        udp_wort_ersetzen(ergebnis, ERGEBNIS, ZUSTAND)
        udp_schreiben()
        lda ERGEBNIS
        sta ergebnis - 2                // - 2: Sendepuffer, siehe antwort.inc
        lda ZUSTAND
        sta karte - 2
        lda PUFFERMERKER
        sta SD_PUFFERWAHL
        antwort_los()
        rts
.assert * <= $6840 + $500, "Ethlet länger als das Paket"
