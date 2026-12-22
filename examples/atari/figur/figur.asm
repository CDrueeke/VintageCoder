; ============================================================================================================
; figur.asm - Bit, der kleine Roboter, auf dem Atari
; ============================================================================================================
; Der Atari hat PLAYER: senkrechte Streifen, 8 Punkte breit, die über dem Bild liegen. Bit ist aus VIER Playern
; zusammengesetzt: 0 und 1 zeichnen nebeneinander das weiße Gesicht, 2 und 3 darunter den ganzen Körper in Orange.
; Ein "Display-List-Interrupt" (DLI) färbt ab einer bestimmten Zeile den Hintergrund grün: der Boden.
; Bedienung: F5 startet den Build und dann das Programm. Joystick oder die Tasten Z (links), X (rechts), Q (hoch), A (runter). RESET beendet.
;
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .include "….vcpmg"  Mediendatei aus dem Sprite-Editor: vier Player zu je 256 Byte und die Konstanten
;                       bit1_p0 ... bit1_p3 (Farben)
;   #include <...>      Systembibliothek: Register (antic, gtia, os), Eingabe und Zeit
;   .const / .org / .screencode / .repeat / .endrepeat / .assert / .run     < und > (niedriges, hohes Byte)
; ============================================================================================================
.target atari8
.cpu sally { illegals = deny }
#include <atari8bit/antic.asm>
#include <atari8bit/gtia.asm>
#include <atari8bit/os.asm>

; Speicher der Player und Missiles: eine Seite, deren Nummer in PMBASE steht. Bei Einzelzeilen liegt Player 0 bei +$400.
.const PM       = $4000
.const PLAYER0  = PM + $400
.const HEIGHT   = 23              ; Zeilen der Figur samt leerem Rand
.const LEFT_END = 48
.const RIGHT_END = 196
.const TOP      = 48
.const FLOOR    = 154            ; tiefste Lage: die Füße stehen auf dem Boden
.const VDSLST   = $0200          ; Zeiger des Betriebssystems auf die DLI-Routine

.org $2000

start:  lda #<display_list
        sta SDLSTL
        lda #>display_list
        sta SDLSTH
        lda #<ground_dli
        sta VDSLST
        lda #>ground_dli
        sta VDSLST + 1
        lda #$c0                 ; DLI und Vertikalinterrupt erlauben
        sta NMIEN
        ; Farben: Schrift, Himmel, Rahmen (Schattenregister).
        lda #$0e
        sta COLOR1
        lda #$94
        sta COLOR2
        lda #$90
        sta COLOR4
        ; Player-Speicher leeren (4 Seiten) und die Player einschalten.
        lda #0
        tax
.clear: sta PLAYER0,x
        sta PLAYER0 + $100,x
        sta PLAYER0 + $200,x
        sta PLAYER0 + $300,x
        inx
        bne .clear
        lda #>PM
        sta PMBASE
        lda #3
        sta GRACTL               ; Grafik der Player und Missiles an
        lda #1
        sta GPRIOR               ; Player vor dem Hintergrund, Player 0 ganz oben
        lda #$3a                 ; Display-Liste an, Player-DMA, Einzelzeilen
        sta SDMCTL
        lda #bit1_p0             ; Farben aus der Mediendatei
        sta PCOLR0
        lda #bit1_p1
        sta PCOLR1
        lda #bit1_p2
        sta PCOLR2
        lda #bit1_p3
        sta PCOLR3
        jsr input_init
        lda #122
        sta posx
        lda #FLOOR
        sta posy

; HAUPTSCHLEIFE, einmal je Bild: lesen, bewegen, zeichnen.
loop:   jsr wait_frame
        jsr input_poll
        sta keys
        and #IN_LEFT
        beq .right
        lda posx
        cmp #LEFT_END
        beq .right
        dec posx
.right: lda keys
        and #IN_RIGHT
        beq .up
        lda posx
        cmp #RIGHT_END
        beq .up
        inc posx
.up:    lda keys
        and #IN_UP
        beq .down
        lda posy
        cmp #TOP
        beq .down
        dec posy
.down:  lda keys
        and #IN_DOWN
        beq .walk
        lda posy
        cmp #FLOOR
        beq .walk
        inc posy
.walk:  lda keys                 ; nur beim Laufen zählen
        and #IN_LEFT | IN_RIGHT | IN_UP | IN_DOWN
        beq .draw
        inc ticks
.draw:  lda posx                 ; waagrecht: nur die Position setzen
        sta HPOSP0
        sta HPOSP2
        clc
        adc #8
        sta HPOSP1
        sta HPOSP3
        ; Senkrecht: die Zeilen der Figur an die Stelle posy im Player-Speicher kopieren. Der leere Rand oben und unten
        ; löscht dabei die Spur der letzten Position. Bit 3 des Zählers wählt eines der zwei Laufbilder.
        ldx posy
        ldy #0
        lda ticks
        and #8
        bne .second
.first: .repeat 4, p
        lda bit1 + p * $100,y
        sta PLAYER0 + p * $100,x
        .endrepeat
        inx
        iny
        cpy #HEIGHT
        bne .first
        jmp loop
.second:
        .repeat 4, p
        lda bit2 + p * $100,y
        sta PLAYER0 + p * $100,x
        .endrepeat
        inx
        iny
        cpy #HEIGHT
        bne .second
        jmp loop

; DLI: läuft am Ende der markierten Zeile. WSYNC wartet auf den Zeilenanfang, dann wird der Hintergrund grün.
ground_dli:
        pha
        lda #$c6
        sta WSYNC
        sta COLPF2
        pla
        rti

; Display-Liste: 24 Textzeilen (Modus 2). $82 = diese Zeile löst den DLI aus.
display_list:
        .byte $70, $70, $70
        .byte $42, <screen, >screen
        .repeat 16
        .byte $02
        .endrepeat
        .byte $82
        .repeat 6
        .byte $02
        .endrepeat
        .byte $41, <display_list, >display_list

screen: .screencode "                                        "
        .screencode "           bit auf dem atari            "
        .repeat 19
        .screencode "                                        "
        .endrepeat
        .screencode "  steuere mich: joystick oder z x q a   "
        .repeat 2
        .screencode "                                        "
        .endrepeat

posx:   .byte 0
posy:   .byte 0
ticks:  .byte 0
keys:   .byte 0

#include <atari8bit/input.asm>
#include <atari8bit/timing.asm>

.assert * <= $3000, "Programm zu groß"
; Die beiden Laufbilder aus dem Sprite-Editor. Jede Datei legt ein Label mit ihrem Namen an.
.org $3000
.include "graphics/bit1.vcpmg"
.include "graphics/bit2.vcpmg"
.run start
