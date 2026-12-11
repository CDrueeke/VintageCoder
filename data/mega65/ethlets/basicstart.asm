// basicstart.asm - Ethlet "BASIC-Start": startet ein Programm ab $2001 so, als hätte man es geladen und RUN getippt.
//
// Ablauf: Paket bestätigen; eine kleine Nachlauf-Routine in den Bereich $C700 des Arbeitsspeichers legen, der einen Reset
// übersteht; sich merken, was der Kaltstart überschreibt; den BASIC-Einsprung bei $2006 auf die Routine umbiegen; Kaltstart.
// Hat BASIC fertig initialisiert, läuft die Routine: sie stellt alles wieder her, setzt das Programmende, legt auf Wunsch
// "RUN" in den Tastaturpuffer und springt ins BASIC zurück. Geflasht wird nichts; nach einem Reset ist alles wie vorher.
//
// Die Adressen im BASIC 65 ($2006, $82/$83, $02B0, $D0) sind nicht öffentlich dokumentiert; sie stammen aus der
// Beschreibung des Verhaltens der offiziellen Werkzeuge. Der PC trägt Programmende und RUN-Wunsch bei den Marken ein.
.target mega65
.cpu 45gs02
#include "antwort.inc"

.const BASIC_START   = $2001           // Anfang des BASIC-Programms (Bank 0)
.const MODULKENNUNG  = $8004           // Byte der Modulerkennung, die der Reset prüft (Bank 0)
.const SPRUNGOPERAND = $2007           // Operand des JMP bei $2006, in Bank 3 ($32007)
.const NACHLAUF      = $c700           // Platz der Nachlauf-Routine, physisch $2C700 (Bank 2)

.org $6840
        lda #$04                        // Kennung
        antwort_senden()
        jmp vorbereiten

.org $6840 + $be
folge:
        .word $0000

vorbereiten:
        lda #$02                        // ROM-Bereich (Bank 2 und 3) beschreibbar machen
        sta $d641
        clv
        sta $d707
        .byte $80, $ff, $81, $00, $0b, $00
        // 1) Nachlauf-Routine aus dem Empfangspuffer nach $2C700
        .byte $04
        .word nachlauf_ende - NACHLAUF
        .word $e800 + 2 + 62 + (nachlauf_quelle - $6840)
        .byte $8d
        .word NACHLAUF
        .byte $02
        .byte $00
        .word $0000
        // 2) bisherigen Sprungoperanden merken
        .byte $80, $00, $00
        .byte $04
        .word 2
        .word SPRUNGOPERAND
        .byte $03
        .word merker_sprung
        .byte $02
        .byte $00
        .word $0000
        // 3) Programmanfang merken (der Kaltstart löscht ihn)
        .byte $00
        .byte $04
        .word 4
        .word BASIC_START
        .byte $00
        .word merker_programm
        .byte $02
        .byte $00
        .word $0000
        // 4) Modulkennung merken
        .byte $00
        .byte $04
        .word 1
        .word MODULKENNUNG
        .byte $00
        .word merker_modul
        .byte $02
        .byte $00
        .word $0000
        // 5) Modulkennung löschen, damit der Reset nicht in ein "Modul" abbiegt
        .byte $00
        .byte $07                       // Füllen, weiter
        .word 1
        .word $0000
        .byte $00
        .word MODULKENNUNG
        .byte $00
        .byte $00
        .word $0000
        // 6) Sprungoperanden auf die Nachlauf-Routine stellen
        .byte $00
        .byte $00                       // letzter Auftrag
        .word 2
        .word einsprung
        .byte $02
        .word SPRUNGOPERAND
        .byte $03
        .byte $00
        .word $0000
        lda #$00                        // ROM wieder schützen
        sta $d641
        clv

        // Hardware auf den Stand eines Kaltstarts bringen
        lda #$82
        sta $d680                       // SD-Sektorpuffer ausblenden
        lda #$d7
        trb $d054
        lda #$ff
        sta $d070
        lda #$00
        sta $d076
        lda #$20
        trb $d07a
        lda #$20
        tsb $d030                       // Bereich $C000 (mit der Nachlauf-Routine) sichtbar
        lda #$00
        sta $d031
        lda #$c0
        sta $d05d
        lda $dd00
        ora #$03
        sta $dd00
        lda #$1b
        sta $d011
        lda #$c8
        sta $d016
        lda #$14
        sta $d018
        ldx #reset_ende - reset - 1
kopieren:
        lda reset,x
        sta $0334,x
        dex
        bpl kopieren
        lda #$00
        sta $d02f
        lda #$3f
        sta $00
        sta $01
        ldx #$ff
        ldy #$01
        txs
        tys
        see
        lda #$40
        sta $00
        jmp $0334

reset:                                  // läuft bei $0334: alle MAP-Fenster aus, dann Kaltstart
        lda #$00
        ldx #$0f
        ldy #$00
        ldz #$0f
        map
        ldx #$00
        ldz #$00
        map
        eom
        jmp ($fffc)
reset_ende:

nachlauf_quelle:
.relocate NACHLAUF
programmende:                           // vom PC eingetragen: erste Adresse hinter dem Programm
        .word $0000
starten:                                // vom PC eingetragen: 1 = RUN, 0 = nur laden
        .byte $00
merker_sprung:
        .word $0000
merker_programm:
        .fill 4, 0
merker_modul:
        .byte $00
einsprung:
        .word nachlauf
nachlauf:
        sei
        lda #$47
        sta $d02f
        lda #$53
        sta $d02f
        lda #$02
        sta $d641
        clv
        sta $d707
        .byte $80, $00, $81, $00, $0b, $00
        // Sprungoperanden zurück
        .byte $04
        .word 2
        .word merker_sprung
        .byte $02
        .word SPRUNGOPERAND
        .byte $03
        .byte $00
        .word $0000
        // Programmanfang zurück
        .byte $00
        .byte $04
        .word 4
        .word merker_programm
        .byte $02
        .word BASIC_START
        .byte $00
        .byte $00
        .word $0000
        // Modulkennung zurück
        .byte $00
        .byte $00
        .word 1
        .word merker_modul
        .byte $02
        .word MODULKENNUNG
        .byte $00
        .byte $00
        .word $0000
        lda #$00
        sta $d641
        clv
        lda #$00
        tab
        lda programmende
        sta $82
        lda programmende + 1
        sta $83
        lda starten
        beq weiter
        lda #$52                        // R
        sta $02b0
        lda #$55                        // U
        sta $02b1
        lda #$4e                        // N
        sta $02b2
        lda #$0d                        // Eingabetaste
        sta $02b3
        lda #$04
        sta $d0
weiter:
        cli
        jmp $2006
nachlauf_ende:
.endrelocate
.assert * <= $6840 + $500, "Ethlet länger als das Paket"
