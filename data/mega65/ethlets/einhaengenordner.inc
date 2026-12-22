// SPDX-License-Identifier: GPL-3.0-or-later
// einhaengenordner.inc - gemeinsamer Rumpf der Ethlets "Einhängen aus einem Ordner" (einhaengenordner.asm,
// einhaengenordner9.asm). Die einbindende Datei setzt DIENST wie bei einhaengen.inc.
//
// Ablauf: ins Stammverzeichnis, je Ebene Name setzen, suchen und hineinwechseln (chdir nimmt immer nur eine Ebene), dann das
// Abbild einhängen und wieder ins Stammverzeichnis. Die Dienste samt Verhalten stehen in mega65-core, src/hyppo/dos.asm.
#include "antwort.inc"
#include "udpsumme.inc"
.const ERGEBNIS = $fe
.const FEHLER   = $fd
.const EBENEN   = $fc                   // noch zu gehende Ordnerebenen
.const LAGE     = $fb                   // Lage des nächsten Ordnernamens
.const NAME     = $0200                 // Name für den Hypervisor (muss unter $7E00 liegen)

.org $6840
        lda #$07                        // Kennung (erstes Byte des Ethlets: $A9)
        jmp los

.org $6840 + $be
folge:
        .word $0000
name:
        .fill 16, 0                     // Dateiname
zahl:
        .fill 16, 0                     // erstes Byte: Zahl der Ordnerebenen
ordner:
        .fill 6 * 16, 0                 // je Ebene ein Name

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
        sta LAGE
        lda #$03
        sta ERGEBNIS
        lda name
        beq antworten
        lda zahl
        beq antworten
        sta EBENEN
        lda #$22                        // alle Dateien schließen
        sta $d640
        clv
        jsr stamm
        bcc ordner_fehlt
stufe:
        ldx LAGE
        ldy #$00
ebene:
        lda ordner,x
        sta NAME,y
        inx
        iny
        cpy #$10
        bne ebene
        stx LAGE
        jsr benennen
        bcc ordner_fehlt
        lda #$34                        // Eintrag suchen
        sta $d640
        clv
        bcc ordner_fehlt
        lda #$0c                        // hineinwechseln
        sta $d640
        clv
        bcc ordner_fehlt
        dec EBENEN
        bne stufe
        ldy #$00
datei:
        lda name,y
        sta NAME,y
        iny
        cpy #$10
        bne datei
        jsr benennen
        bcc misslungen
        lda #DIENST                     // Abbild einhängen ($40 Laufwerk 0 = Einheit 8, $46 Laufwerk 1 = Einheit 9)
        sta $d640
        clv
        bcc misslungen
        lda #$00
        sta ERGEBNIS
        jmp zurueck
ordner_fehlt:
        lda #$07
        sta ERGEBNIS
        jmp fehler_holen
misslungen:
        lda #$06
        sta ERGEBNIS
fehler_holen:
        lda #$38                        // Fehlercode des Hypervisors holen
        sta $d640
        clv
        sta FEHLER
zurueck:
        jsr stamm                       // das Verzeichnis bleibt nicht im Ordner stehen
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

stamm:                                  // ins Stammverzeichnis des aktuellen Laufwerks; Carry: gelungen
        lda #$04                        // aktuelles Laufwerk nach A
        sta $d640
        clv
        tax
        lda #$3c
        sta $d640
        clv
        rts
benennen:                               // NAME abschließen und dem Hypervisor geben; Carry: gelungen
        lda #$00
        sta NAME + 15
        ldy #>NAME
        lda #$2e
        sta $d640
        clv
        rts
.assert * <= $6840 + $500, "Ethlet länger als das Paket"
