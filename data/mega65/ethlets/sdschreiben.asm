// sdschreiben.asm - Ethlet "Sektor schreiben": schreibt die 512 Byte aus dem Datenbereich in einen Sektor der SD-Karte.
// Vorher wird auf dem Gerät geprüft: Sektornummer doppelt gleich, nicht 0, innerhalb des vom PC freigegebenen Bereichs
// (die FAT-Partition ohne ihren Startsektor), Prüfsumme der Daten stimmt, Karte frei und im SDHC-Modus. Nur das allgemeine
// Schreib-Tor ($57) wird geöffnet, nie das für Sektor 0. Der PC liest jeden geschriebenen Sektor zurück und vergleicht.
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
.target mega65
.cpu 45gs02
#include "antwort.inc"
#include "sd.inc"
#include "udpsumme.inc"
.const ZUSTAND = $f8                    // Zustandsbyte der Karte, einmal gelesen

.org $6840
        lda #$06                        // Kennung (erstes Byte des Ethlets: $A9)
        jmp los
sektor:
        .fill 4, 0                      // vom PC: Sektornummer
gegensektor:
        .fill 4, $ff                    // vom PC: Sektornummer invertiert
erster:
        .fill 4, $ff                    // vom PC: kleinster erlaubter Sektor
letzter:
        .fill 4, 0                      // vom PC: größter erlaubter Sektor
pruefsumme:
        .word $0000                     // vom PC: Summe und Summe der Summen (je modulo 256) über die 512 Byte

// hier, weil vor der Folgenummer Platz ist
.org $6840 + $20
summe_nachfuehren:
        udp_beginnen()
        udp_wort_ersetzen(ergebnis, ERGEBNIS, ZUSTAND)
        udp_schreiben()
        rts

.org $6840 + $be
folge:
        .word $0000
daten:
        .fill 512, 0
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

        lda sektor                      // Sektor 0 nie
        ora sektor + 1
        ora sektor + 2
        ora sektor + 3
        beq verboten
        sec                             // sektor - erster: Carry heißt "zu klein"
        lda sektor
        sbc erster
        lda sektor + 1
        sbc erster + 1
        lda sektor + 2
        sbc erster + 2
        lda sektor + 3
        sbc erster + 3
        bcc verboten
        sec                             // letzter - sektor: Carry heißt "zu groß"
        lda letzter
        sbc sektor
        lda letzter + 1
        sbc sektor + 1
        lda letzter + 2
        sbc sektor + 2
        lda letzter + 3
        sbc sektor + 3
        bcs erlaubt
verboten:
        lda #$04
        sta ERGEBNIS
        jmp antworten

erlaubt:
        lda #$00                        // Prüfsumme der Daten
        sta ZAEHLER                     // Summe
        sta ZAEHLER + 1                 // Summe der Summen
        ldx #$00
summe1:
        clc
        lda daten,x
        adc ZAEHLER
        sta ZAEHLER
        clc
        adc ZAEHLER + 1
        sta ZAEHLER + 1
        inx
        bne summe1
summe2:
        clc
        lda daten + 256,x
        adc ZAEHLER
        sta ZAEHLER
        clc
        adc ZAEHLER + 1
        sta ZAEHLER + 1
        inx
        bne summe2
        lda ZAEHLER
        cmp pruefsumme
        bne beschaedigt
        lda ZAEHLER + 1
        cmp pruefsumme + 1
        beq bereit
beschaedigt:
        lda #$03
        sta ERGEBNIS
        jmp antworten

bereit:
        sd_warten(antworten)
        sdhc_pruefen(antworten)
        lda #$80
        tsb SD_PUFFERWAHL
        sta $d707
        .byte $80, $ff                  // Quelle: Megabyte $FF (Empfangspuffer)
        .byte $81, $ff                  // Ziel: Megabyte $FF (Sektorpuffer)
        .byte $0b
        .byte $00
        .byte $00                       // Kopieren, einziger Auftrag
        .word 512
        .word $e802 + 62 + $c0          // Datenbereich im Empfangspuffer ($FFDE900)
        .byte $8d
        .word SD_PUFFER
        .byte $0d
        .byte $00
        .word $0000
        sd_sektor_setzen(sektor)
        lda #$57                        // Schreib-Tor (nicht für Sektor 0), gilt etwa 1 ms
        sta SD_BEFEHL
        lda #$03                        // Sektor schreiben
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
        jsr summe_nachfuehren
        lda ERGEBNIS
        sta ergebnis - 2                // - 2: Sendepuffer, siehe antwort.inc
        lda ZUSTAND
        sta karte - 2
        lda PUFFERMERKER
        sta SD_PUFFERWAHL
        antwort_los()
        rts
.assert * <= $6840 + $500, "Ethlet länger als das Paket"
