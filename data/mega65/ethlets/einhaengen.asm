// einhaengen.asm - Ethlet "Einhängen": hängt ein D81-Abbild aus dem Stammverzeichnis der SD-Karte über den Hypervisor in
// Laufwerk 0 ein. Der Name (8.3, Großbuchstaben, mit $00 abgeschlossen) steht im Datenbereich. Schreibt nichts auf die Karte.
// Ergebnis $2C0: $00 eingehängt, $06 Hypervisor meldet einen Fehler (Code in $2C2), $03 kein Name.
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
#include "antwort.inc"
#include "udpsumme.inc"
.const ERGEBNIS = $fe
.const FEHLER   = $fd
.const NAME     = $0200                 // Name für den Hypervisor (muss unter $7E00 liegen)

.org $6840
        lda #$07                        // Kennung (erstes Byte des Ethlets: $A9)
        jmp los

.org $6840 + $be
folge:
        .word $0000
name:
        .fill 16, 0

.org $6840 + $2c0
ergebnis:
        .byte $ff
karte:
        .byte $00
fehlercode:
        .byte $00

los:
        lda #$47
        sta $d02f
        lda #$53
        sta $d02f
        lda #$00
        sta FEHLER
        lda #$03
        sta ERGEBNIS
        lda name
        beq antworten
        sta $d707
        .byte $80, $ff                  // Quelle: Megabyte $FF (Empfangspuffer)
        .byte $81, $00                  // Ziel: Bank 0
        .byte $0b
        .byte $00
        .byte $00
        .word 16
        .word $e802 + 62 + $c0
        .byte $8d
        .word NAME
        .byte $00
        .byte $00
        .word $0000
        lda #$00                        // sicher abgeschlossen
        sta NAME + 15
        lda #$22                        // alle Dateien schließen
        sta $d640
        clv
        lda #$04                        // aktuelles Laufwerk nach A
        sta $d640
        clv
        tax
        lda #$3c                        // ins Stammverzeichnis (Laufwerk in X)
        sta $d640
        clv
        bcc misslungen
        ldy #>NAME
        lda #$2e                        // Namen setzen
        sta $d640
        clv
        bcc misslungen
        lda #$40                        // D81 in Laufwerk 0 einhängen
        sta $d640
        clv
        bcc misslungen
        lda #$00
        sta ERGEBNIS
        jmp antworten
misslungen:
        lda #$38                        // Fehlercode des Hypervisors holen
        sta $d640
        clv
        sta FEHLER
        lda #$06
        sta ERGEBNIS
antworten:
        antwort_vorbereiten()
        udp_beginnen()                  // zwei geänderte Worte: Ergebnis/Karte und Fehlercode
        udp_wort_ersetzen(ergebnis, ERGEBNIS, karte)
        udp_wort_ersetzen(fehlercode, FEHLER, fehlercode + 1)
        udp_schreiben()
        lda ERGEBNIS
        sta ergebnis - 2                // - 2: Sendepuffer, siehe antwort.inc
        lda FEHLER
        sta fehlercode - 2
        antwort_los()
        rts
.assert * <= $6840 + $500, "Ethlet länger als das Paket"
