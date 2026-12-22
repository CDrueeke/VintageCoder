; ============================================================================================================
; hello.asm - Hallo Atari: große Schrift vor allen Farben
; ============================================================================================================
; Der Atari hat zwei Dinge, die hier zusammenkommen:
;  1. ANTIC liest eine DISPLAY-LISTE: ein kleines Programm, das Zeile für Zeile bestimmt, was auf dem Schirm steht.
;     Hier gibt es Zeilen mit sehr großer Schrift (ANTIC-Modus 7) und mit breiter Schrift (Modus 6).
;  2. Die Hintergrundfarbe COLBK lässt sich in JEDER Rasterzeile neu setzen. So erscheinen weit mehr Farben auf
;     einmal, als der Chip Farbregister hat. Der Farbverlauf wandert langsam.
; Bedienung: F5 startet den Build und dann das Programm. Zurück geht es mit RESET.
;
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .target / .cpu      System und Prozessor        #include <...>   Datei der Systembibliothek
;   .const              benannte Konstante          .org             Ladeadresse
;   .screencode         Text als Bildschirmcodes    < und >          niedriges und hohes Byte einer Adresse
;   .for / .endfor      Tabelle beim Build erzeugen .if / .else      Entscheidung beim Build
;   .assert             Prüfung beim Build          .run             Startadresse der XEX-Datei
; ============================================================================================================
.target atari8
.cpu sally { illegals = deny }
#include <atari8bit/antic.asm>   ; Register des ANTIC (WSYNC, VCOUNT ...)
#include <atari8bit/gtia.asm>    ; Register des GTIA (COLBK ...)
#include <atari8bit/os.asm>      ; Variablen des Betriebssystems (SDLSTL, COLOR0 ...)

; Der Textbereich ist schwarz. Die Zahlen zählen wie VCOUNT in Doppelzeilen.
.const BOX_TOP    = 41
.const BOX_BOTTOM = 76

.org $2000

start:
        ; Eigene Display-Liste anmelden. Das Betriebssystem übernimmt SDLSTL/H im nächsten Bild.
        lda #<display_list
        sta SDLSTL
        lda #>display_list
        sta SDLSTH
        ; Schriftfarben (Schattenregister). In den Modi 6/7 wählen die oberen zwei Bit des Zeichens die Farbe.
        lda #$0e                 ; weiß
        sta COLOR0
        lda #$38                 ; orange
        sta COLOR1
        lda #$0a                 ; hellgrau
        sta COLOR2
        ; Die zweite große Zeile auf Farbe 1 umstellen: Bit 6 jedes Zeichens setzen.
        ldx #19
.tint:  lda line2,x
        ora #$40
        sta line2,x
        dex
        bpl .tint
        ldx #19                  ; und die Unterzeile auf Farbe 2 (Bit 7)
.grey:  lda line3,x
        ora #$80
        sta line3,x
        dex
        bpl .grey

        ; HAUPTSCHLEIFE ("Kernel"): VCOUNT sagt, wo der Elektronenstrahl ist. WSYNC hält den Prozessor bis zum
        ; Ende der Rasterzeile an; danach wird die Farbe gesetzt, also immer am Zeilenrand. RTCLOK+2 zählt die Bilder und
        ; verschiebt den Verlauf.
kernel: ldx VCOUNT
        lda box,x                ; 0 im Textbereich, sonst $FF
        beq .set
        txa
        asl                      ; Zeile * 2: Farbton im oberen Nibble, Helligkeit im unteren
        clc
        adc RTCLOK + 2
.set:   sta WSYNC
        sta COLBK
        jmp kernel

; DISPLAY-LISTE. $70 = 8 leere Zeilen. $40 + Modus = "lade neue Bildschirmadresse" (LMS). $41 = Sprung an den Anfang.
display_list:
        .byte $70, $70, $70                  ; oberer Rand
        .byte $70, $70, $70, $70, $70, $70, $70
        .byte $40 + 7, <line1, >line1        ; große Zeile 1
        .byte $70
        .byte $40 + 7, <line2, >line2        ; große Zeile 2
        .byte $70
        .byte $40 + 6, <line3, >line3        ; breite Unterzeile
        .byte $41, <display_list, >display_list

; Je 20 Zeichen pro Zeile.
line1:  .screencode "       HALLO        "
line2:  .screencode "       ATARI!       "
line3:  .screencode "  FARBEN OHNE ENDE  "

; .for läuft beim BUILD von 0 bis 155 (so weit zählt VCOUNT bei PAL); .if wählt je Durchlauf, welches
; Byte in die Tabelle kommt.
box:
.for v = 0, v < 156, v += 1
  .if v >= BOX_TOP && v < BOX_BOTTOM
        .byte $00
  .else
        .byte $ff
  .endif
.endfor

.assert * < $4000, "Programm zu gross"
.run start
