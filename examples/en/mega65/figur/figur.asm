; ============================================================================================================
; figur.asm - Bit, the little robot, on the MEGA65
; ============================================================================================================
; Bit consists of TWO sprites on top of each other: below a multicolor one (12 wide pixels, 3 colors) for the body,
; above it a single color one with double resolution (24 pixels) for outline, eyes and mouth. Two walking frames
; alternate while you move it.
; Usage: F5 builds and runs. Joystick (port 2) or the keys Z (left), X (right), Q (up), A (down).
; Use the reset button to get back.
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .include "....vcsprite"  media file: the assembler converts the sprite from the sprite editor while building
;                            and creates constants: bit_sprite, bit_mc1, bit_mc2 (colors), bit_count (frames)
;   #include <...>           system library: input (input_poll, IN_LEFT ...) and timing (wait_frame)
;   ld16                     macro from <common/types.asm>: write a 16-bit value into two bytes
;   .const / .org / .basicstub / .screencode / .macro / .assert
;   < and >                  low and high byte              expressions like  (address / 64) are computed by the assembler
; ============================================================================================================
.target mega65
.cpu 45gs02 { illegals = deny }
#include <common/types.asm>
#include <mega65/gs4502.asm>     ; macro mega65_enable_vic4

; Registers of the VIC-II graphics chip. On the C128 and the MEGA65 they are at the same addresses.
.const SPRITE0_X  = $d000         ; sprite 0: X and Y
.const SPRITE1_X  = $d002         ; sprite 1: X and Y
.const X_MSB      = $d010         ; bit 8 of the X positions
.const ENABLE     = $d015         ; sprites on
.const MULTICOLOR = $d01c         ; which sprites are multicolor
.const BORDER     = $d020         ; border color
.const BACKGROUND = $d021         ; background color
.const MC1        = $d025         ; shared multicolor 1
.const MC2        = $d026         ; shared multicolor 2
.const COLOR0     = $d027         ; color sprite 0
.const COLOR1     = $d028         ; color sprite 1
.const SCREEN     = $0400         ; screen memory
.const COLORS     = $d800         ; color memory
.const POINTERS   = SCREEN + $3f8 ; sprite pointers: data address / 64

; Room to move in sprite coordinates (the visible area starts at X = 24, Y = 50).
.const LEFT_EDGE  = 24
.const RIGHT_EDGE = 320
.const TOP        = 66
.const GROUND_ROW = 19
.const FLOOR      = 50 + GROUND_ROW * 8 - 21   ; the feet stand on the ground
.const WALK_SPEED = 8             ; frames per walking step

.org $2001
.basicstub start

; MACRO: write a text centered in line "row". Parameters are inserted as text, hence the parentheses.
.macro centered(row, from, to, color)
        ldx #to - from - 1
@loop:  lda from,x
        sta SCREEN + row * 40 + ((40 - (to - from)) >> 1),x
        lda #color
        sta COLORS + row * 40 + ((40 - (to - from)) >> 1),x
        dex
        bpl @loop
.endmacro

start:  sei
        ; Set the MEGA65 to behave "like a C64": remove the memory mapping, unlock the VIC-IV, 40 characters per line,
        ; screen at $0400 in the first bank of the graphics chip.
        lda #0
        tax
        tay
        taz
        map
        eom
        lda #$35
        sta $01
        mega65_enable_vic4
        lda #0
        sta $d030
        sta $d031
        sta $d054
        sta $d059
        lda #40
        sta $d058
        sta $d05e
        lda $dd02
        ora #$03
        sta $dd02
        lda $dd00
        ora #$03
        sta $dd00
        lda #$14
        sta $d018
        lda #$08
        sta $d016
        lda #$1b
        sta $d011
        jsr input_init
        jsr draw_scene
        ; Switch both sprites on; only sprite 1 (the body) is multicolor. Sprite 0 has priority and therefore lies on top.
        ; The colors come as constants from the media file: change them in the sprite editor and after F7 they apply here too.
        lda #%00000011
        sta ENABLE
        lda #%00000010
        sta MULTICOLOR
        lda #bit_mc1
        sta MC1
        lda #bit_mc2
        sta MC2
        lda #bit_sprite
        sta COLOR1
        lda #0
        sta COLOR0
        ld16(posx, 172)
        lda #FLOOR
        sta posy
        lda #0
        sta frame
        sta ticks

; MAIN LOOP: once per frame (50 times a second): read input, move, display.
loop:   jsr wait_frame
        jsr input_poll
        sta keys
        lda keys                ; left?
        and #IN_LEFT
        beq .right
        lda posx
        cmp #<LEFT_EDGE
        bne .dec
        lda posx + 1
        beq .right
.dec:   lda posx                ; decrease 16 bits by one
        bne +
        dec posx + 1
+       dec posx
.right: lda keys                ; right?
        and #IN_RIGHT
        beq .up
        lda posx + 1
        beq .inc
        lda posx
        cmp #<RIGHT_EDGE
        bcs .up
.inc:   inc posx
        bne .up
        inc posx + 1
.up:    lda keys                ; up?
        and #IN_UP
        beq .down
        lda posy
        cmp #TOP
        beq .down
        dec posy
.down:  lda keys                ; down?
        and #IN_DOWN
        beq .walk
        lda posy
        cmp #FLOOR
        beq .walk
        inc posy
; Walking frame: only while a direction is pressed, switch every WALK_SPEED frames.
.walk:  lda keys
        and #IN_LEFT | IN_RIGHT | IN_UP | IN_DOWN
        beq .show
        inc ticks
        lda ticks
        cmp #WALK_SPEED
        bne .show
        lda #0
        sta ticks
        lda frame
        eor #1
        sta frame
; Display: pointer = block number of the sprite data (address / 64). Frame 0/1 = body, 2/3 = outline.
.show:  lda frame
        clc
        adc #bit / 64
        sta POINTERS + 1
        adc #2
        sta POINTERS
        lda posx
        sta SPRITE0_X
        sta SPRITE1_X
        lda posy
        sta SPRITE0_X + 1
        sta SPRITE1_X + 1
        ldx #0
        lda posx + 1
        beq +
        ldx #%00000011
+       stx X_MSB
        jmp loop

; The scene: blue sky, green ground (solid characters) and the texts.
draw_scene:
        lda #14
        sta BORDER
        lda #6
        sta BACKGROUND
        ldx #250
.clear: lda #$20
        sta SCREEN - 1,x
        sta SCREEN + 249,x
        sta SCREEN + 499,x
        sta SCREEN + 749,x
        lda #1
        sta COLORS - 1,x
        sta COLORS + 249,x
        sta COLORS + 499,x
        sta COLORS + 749,x
        dex
        bne .clear
        ldx #39
.ground:
        .repeat 3, row
        lda #$a0
        sta SCREEN + (GROUND_ROW + row) * 40,x
        lda #5
        sta COLORS + (GROUND_ROW + row) * 40,x
        .endrepeat
        dex
        bpl .ground
        centered(2, title, title_end, 1)
        centered(23, help, help_end, 15)
        rts

title:  .screencode "bit takes a walk"
title_end:
help:   .screencode "steer me: joystick or z x q a"
help_end:

posx:   .word 0
posy:   .byte 0
frame:  .byte 0
ticks:  .byte 0
keys:   .byte 0

#include <mega65/input.asm>
#include <mega65/timing.asm>

.assert * <= $2800, "program runs into the sprite data"
; Sprite data on a 64 byte boundary. .include of a .vcsprite file creates the label "bit".
.org $2800
.include "graphics/bit.vcsprite"
