; SPDX-License-Identifier: GPL-3.0-or-later
; Treiber für die Emulator-Gegenprobe (AUTORUN.SYS auf einer DOS-Diskette, Start $3000).
; Führt Befehle aus einer Tabelle aus, die der Test hinter den Code anhängt:
;   Eintrag: Befehl(1) Argument(1) Text1 $9B Text2 $9B ;   Tabellenende: Befehl 0
;   'C'  Kopieren: Text1 lesen (Modus 4), nach Text2 schreiben (Modus 8)
;   'L'  Verzeichnis Text1 (Modus 6) nach Text2 schreiben
;   'X'  CIO-Befehl <Argument> mit Dateiname Text1 (32 Umbenennen, 33 Löschen, 34 Verzeichnis anlegen)
;   'Y'  wie 'X', aber AUX1/AUX2 aus den ersten zwei Zeichen von Text2 (z. B. 254 Formatieren)
; Je Schritt steht der CIO-Status als zwei Hexziffern und EOL in H1:LOG.TXT; am Ende entsteht H1:DONE.TXT.
        .org $3000
start:  LDA #<logn
        STA $80
        LDA #>logn
        STA $81
        LDX #$30
        LDA #8
        JSR open
        LDA #<table
        STA $82
        LDA #>table
        STA $83
loop:   LDX #$10
        JSR close
        LDX #$20
        JSR close
        LDY #0
        LDA ($82),Y
        BNE go
        JMP fin
go:     STA $85
        INY
        LDA ($82),Y
        STA $86
        LDA $82
        CLC
        ADC #2
        STA $80
        LDA $83
        ADC #0
        STA $81
        LDY #2
scan1:  LDA ($82),Y
        INY
        CMP #$9B
        BNE scan1
        TYA
        CLC
        ADC $82
        STA $87
        LDA $83
        ADC #0
        STA $88
scan2:  LDA ($82),Y
        INY
        CMP #$9B
        BNE scan2
        STY $89
        LDA $85
        CMP #$58
        BEQ dox
        CMP #$59
        BEQ dox
        LDA #4
        LDX $85
        CPX #$4C
        BNE src
        LDA #6
src:    LDX #$10
        JSR open
        STY $84
        JSR logst
        LDA $84
        CMP #1
        BNE next
        LDA $87
        STA $80
        LDA $88
        STA $81
        LDX #$20
        LDA #8
        JSR open
        STY $84
        JSR logst
        JSR copy
        LDX #$20
        JSR close
        LDX #$10
        JSR close
        JMP next
dox:    LDX #$10
        LDA $86
        STA $0342,X
        LDA $80
        STA $0344,X
        LDA $81
        STA $0345,X
        LDA #0
        STA $034A,X
        STA $034B,X
        LDA $85
        CMP #$59
        BNE doio
        LDY #0
        LDA ($87),Y
        STA $034A,X
        INY
        LDA ($87),Y
        STA $034B,X
doio:   JSR $E456
        STY $84
        JSR logst
next:   LDA $82
        CLC
        ADC $89
        STA $82
        BCC again
        INC $83
again:  JMP loop
fin:    LDX #$30
        JSR close
        LDA #<donen
        STA $80
        LDA #>donen
        STA $81
        LDX #$20
        LDA #8
        JSR open
        LDX #$20
        JSR close
hang:   JMP hang
copy:   LDX #$10
        JSR getc
        CPY #$80
        BCS cdone
        LDX #$20
        JSR putc
        JMP copy
cdone:  RTS
open:   STA $034A,X
        LDA #0
        STA $034B,X
        LDA #3
        STA $0342,X
        LDA $80
        STA $0344,X
        LDA $81
        STA $0345,X
        JMP $E456
close:  LDA #12
        STA $0342,X
        LDA #0
        STA $0348,X
        STA $0349,X
        JMP $E456
getc:   LDA #7
        STA $0342,X
        LDA #0
        STA $0348,X
        STA $0349,X
        JMP $E456
putc:   PHA
        LDA #11
        STA $0342,X
        LDA #0
        STA $0348,X
        STA $0349,X
        PLA
        JMP $E456
logst:  LDA $84
        PHA
        LSR A
        LSR A
        LSR A
        LSR A
        JSR hexd
        LDX #$30
        JSR putc
        PLA
        AND #$0F
        JSR hexd
        LDX #$30
        JSR putc
        LDA #$9B
        LDX #$30
        JSR putc
        RTS
hexd:   ORA #$30
        CMP #$3A
        BCC hx
        ADC #6
hx:     RTS
logn:   .str "H1:LOG.TXT"
        .byte $9B
donen:  .str "H1:DONE.TXT"
        .byte $9B
table:
