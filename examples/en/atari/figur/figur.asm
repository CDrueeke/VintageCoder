; ============================================================================================================
; figur.asm - Bit, the little robot, on the Atari
; ============================================================================================================
; The Atari has PLAYERS: vertical strips, 8 pixels wide, that lie above the picture. Bit is built from FOUR players:
; 0 and 1 draw the white face side by side, 2 and 3 below them the whole body in orange.
; A "display list interrupt" (DLI) turns the background green from a certain line on: the ground.
; Usage: F5 builds and runs. Joystick or the keys Z (left), X (right), Q (up), A (down). RESET quits.
;
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .include "....vcpmg"  media file from the sprite editor: four players of 256 bytes each and the constants
;                         bit1_p0 ... bit1_p3 (colors)
;   #include <...>        system library: registers (antic, gtia, os), input and timing
;   .const / .org / .screencode / .repeat / .endrepeat / .assert / .run     < and > (low, high byte)
; ============================================================================================================
.target atari8
.cpu sally { illegals = deny }
#include <atari8bit/antic.asm>
#include <atari8bit/gtia.asm>
#include <atari8bit/os.asm>

; Memory of players and missiles: one page whose number goes into PMBASE. With single line resolution player 0 is at +$400.
.const PM       = $4000
.const PLAYER0  = PM + $400
.const HEIGHT   = 23              ; lines of the figure including the empty margin
.const LEFT_END = 48
.const RIGHT_END = 196
.const TOP      = 48
.const FLOOR    = 154            ; lowest position: the feet stand on the ground
.const VDSLST   = $0200          ; operating system pointer to the DLI routine

.org $2000

start:  lda #<display_list
        sta SDLSTL
        lda #>display_list
        sta SDLSTH
        lda #<ground_dli
        sta VDSLST
        lda #>ground_dli
        sta VDSLST + 1
        lda #$c0                 ; enable DLI and vertical blank interrupt
        sta NMIEN
        ; Colors: text, sky, border (shadow registers).
        lda #$0e
        sta COLOR1
        lda #$94
        sta COLOR2
        lda #$90
        sta COLOR4
        ; Clear the player memory (4 pages) and switch the players on.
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
        sta GRACTL               ; player and missile graphics on
        lda #1
        sta GPRIOR               ; players in front of the background, player 0 on top
        lda #$3a                 ; display list on, player DMA, single line
        sta SDMCTL
        lda #bit1_p0             ; colors from the media file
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

; MAIN LOOP, once per frame: read, move, draw.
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
.walk:  lda keys                 ; count only while walking
        and #IN_LEFT | IN_RIGHT | IN_UP | IN_DOWN
        beq .draw
        inc ticks
.draw:  lda posx                 ; horizontally: just set the position
        sta HPOSP0
        sta HPOSP2
        clc
        adc #8
        sta HPOSP1
        sta HPOSP3
        ; Vertically: copy the lines of the figure to position posy in player memory. The empty margin at top and bottom
        ; erases the trace of the last position. Bit 3 of the counter picks one of the two walking frames.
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

; DLI: runs at the end of the marked line. WSYNC waits for the start of the next line, then the background turns green.
ground_dli:
        pha
        lda #$c6
        sta WSYNC
        sta COLPF2
        pla
        rti

; Display list: 24 text lines (mode 2). $82 = this line triggers the DLI.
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
        .screencode "            bit on the atari            "
        .repeat 19
        .screencode "                                        "
        .endrepeat
        .screencode "     steer me: joystick or z x q a      "
        .repeat 2
        .screencode "                                        "
        .endrepeat

posx:   .byte 0
posy:   .byte 0
ticks:  .byte 0
keys:   .byte 0

#include <atari8bit/input.asm>
#include <atari8bit/timing.asm>

.assert * <= $3000, "program too large"
; The two walking frames from the sprite editor. Each file creates a label with its name.
.org $3000
.include "graphics/bit1.vcpmg"
.include "graphics/bit2.vcpmg"
.run start
