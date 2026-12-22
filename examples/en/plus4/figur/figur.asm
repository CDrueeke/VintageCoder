; ============================================================================================================
; figur.asm - Bit, the little robot, on the C16 and Plus/4: a shape without sprites
; ============================================================================================================
; This machine has no sprites. So Bit is a SHAPE: a picture made of redefined characters that the processor moves
; itself, so that Bit moves smoothly point by point (horizontally in multicolor pixels, vertically in lines).
;
; This is how it works, once per frame:
;   1. A window of 4 x 4 characters (32 x 32 points) sits at the character position of the figure.
;   2. The lines of the figure are drawn into a buffer, shifted by the remainder (0..3 multicolor pixels, 0..7 lines).
;   3. The buffer is copied into the characters that are NOT visible right now (two sets of 16 codes each).
;   4. Below the picture the old cells are erased and the new ones set. That way nothing flickers.
; Usage: F5 builds and runs. Joystick or the keys Z (left), X (right), Q (up), A (down).
; Space bar or fire button: back to BASIC.
; Runs on a C16 with 16 KB and unchanged on a Plus/4.
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .target / .cpu / #include <...> / .const / .org / .basicstub
;   .lohitable n, expression  two tables with the low and high bytes: here the line addresses of the screen
;   .repeat n, i              insert a block n times, i counts along
;   .fill n, value            reserve n bytes
;   .byte %........           bytes written in binary: this way the picture is visible in the source
;   .screencode / .macro / .assert / .align   < and >
; ============================================================================================================
.target c16
.cpu 7501 { illegals = deny }
#include <plus4/hardware.asm>

.const SCREEN     = SCREEN_RAM
.const COLORS     = COLOR_RAM
.const COLUMNS    = 40
.const ROWS       = 25
.const CHARSET    = $3000          ; our character set in RAM
.const CHARROM    = $d000          ; character set in ROM
.const SET_A      = 64             ; character codes 64..79: first half of the double buffer
.const SET_B      = 80             ; 80..95: second half
.const GROUND_CHAR = 96            ; solid character for the ground
.const GROUND_ROW = 20
.const TOP        = 4 * 8
.const FLOOR      = GROUND_ROW * 8 - 21
.const X_MAX      = 147            ; right edge in multicolor pixels
.const WALK_SPEED = 8
.const pointer    = $d8           ; two bytes in the zero page
.const PART       = (COLUMNS * ROWS + 3) >> 2
.const CHROUT     = $ffd2
.const SKY        = $26           ; TED color: luminance 2, hue 6 (blue)

.org $1001
.basicstub start

; MACRO: text centered in line "row".
.macro centered(row, from, to, color)
        ldx #to - from - 1
@loop:  lda from,x
        sta SCREEN + row * COLUMNS + ((COLUMNS - (to - from)) >> 1),x
        lda #color
        sta COLORS + row * COLUMNS + ((COLUMNS - (to - from)) >> 1),x
        dex
        bpl @loop
.endmacro

start:  sei
        jsr input_init
        ; Copy the text characters from ROM into our character set in RAM; the shape characters go there too.
        ldx #0
.copy:
        .repeat 4, page
        lda CHARROM + page * $100,x
        sta CHARSET + page * $100,x
        .endrepeat
        inx
        bne .copy
        ldx #127
        lda #0
.wipe:  sta CHARSET + SET_A * 8,x
        sta CHARSET + SET_B * 8,x
        dex
        bpl .wipe
        ldx #7
        lda #$ff
.solid: sta CHARSET + GROUND_CHAR * 8,x
        dex
        bpl .solid
        jsr draw_scene
        ; Switch the TED graphics chip over and remember the old values. $FF12 bit 2 = 0: character set from RAM; $FF13: its
        ; address; $FF07 bit 4: multicolor mode. Pixel pairs: 00 = sky, 01 = $FF16 (white), 10 = $FF17 (light blue), 11 = character color.
        lda TED_BITMAP_BASE
        sta old_bitmap
        and #%11111011
        sta TED_BITMAP_BASE
        lda TED_CHARSET_BASE
        sta old_charset
        and #%00000011
        ora #>CHARSET
        sta TED_CHARSET_BASE
        lda TED_CTRL2
        sta old_ctrl
        ora #%00010000
        sta TED_CTRL2
        lda #SKY
        sta TED_BGCOLOR
        lda #$71
        sta TED_COLOR1
        lda #$5d
        sta TED_COLOR2
        lda #$36
        sta TED_BORDERCOLOR
        lda #74
        sta posx
        lda #FLOOR
        sta posy
        lda #0
        sta ticks
        sta frame
        sta page
        sta old_col
        lda #FLOOR >> 3
        sta old_row

; MAIN LOOP: read, move, draw, switch while the beam is outside the picture.
loop:   jsr input_poll
        sta keys
        and #IN_FIRE
        beq +
        jmp leave
+       lda keys
        and #IN_LEFT
        beq .right
        lda posx
        beq .right
        dec posx
.right: lda keys
        and #IN_RIGHT
        beq .up
        lda posx
        cmp #X_MAX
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
.walk:  lda keys
        and #IN_LEFT | IN_RIGHT | IN_UP | IN_DOWN
        beq .draw
        inc ticks
        lda ticks
        and #WALK_SPEED
        sta frame               ; 0 or 8: which walking frame
.draw:  jsr render
        jsr copy_chars
        jsr wait_frame
        jsr erase_window
        jsr show_window
        jmp loop

; DRAW: clear the buffer, then write the 21 picture lines into it, shifted. The buffer is organized by columns:
; 32 bytes below each other per character column, so a line only needs the index sy + line number.
render: ldx #127
        lda #0
.clear: sta buffer,x
        dex
        bpl .clear
        lda posy
        and #7
        sta target              ; target line in the buffer
        lda frame
        beq .first
        ldy #63                 ; the second picture starts 63 bytes later (21 * 3)
        .byte $2c               ; BIT absolute: skips the following LDY
.first: ldy #0
        lda #21
        sta lines
.line:  lda shape,y
        sta t0
        lda shape + 1,y
        sta t1
        lda shape + 2,y
        sta t2
        lda #0
        sta t3
        lda posx
        and #3
        tax                     ; shift: 2 bits per multicolor pixel
        beq .store
.shift: .repeat 2
        lsr t0
        ror t1
        ror t2
        ror t3
        .endrepeat
        dex
        bne .shift
.store: ldx target
        .repeat 4, col
        lda t0 + col
        sta buffer + col * 32,x
        .endrepeat
        inc target
        iny
        iny
        iny
        dec lines
        bne .line
        rts

; Copy the buffer into the invisible half of the characters.
copy_chars:
        ldx #127
        lda page
        bne .to_a
.to_b:  lda buffer,x
        sta CHARSET + SET_B * 8,x
        dex
        bpl .to_b
        rts
.to_a:  lda buffer,x
        sta CHARSET + SET_A * 8,x
        dex
        bpl .to_a
        rts

; Fill the 4 x 4 cells of the old position with spaces. Lines from the ground downwards stay untouched.
erase_window:
        ldx old_row
        lda #4
        sta lines
.row:   cpx #GROUND_ROW
        bcs .done
        lda screen_lo,x
        sta pointer
        lda screen_hi,x
        sta pointer + 1
        ldy old_col
        lda #$20
        .repeat 4
        sta (pointer),y
        iny
        .endrepeat
        inx
        dec lines
        bne .row
.done:  rts

; Set the new cells. Character code = base + column * 4 + row (by columns, matching the buffer).
; Then we remember the position and switch the buffer half.
show_window:
        lda page
        eor #1
        sta page
        beq .a
        lda #SET_B
        .byte $2c
.a:     lda #SET_A
        sta base
        lda posx
        lsr
        lsr
        sta old_col             ; character column = x / 4
        lda posy
        lsr
        lsr
        lsr
        sta old_row             ; character line = y / 8
        tax
        lda #0
        sta lines
.row:   cpx #GROUND_ROW
        bcs .done
        lda screen_lo,x
        sta pointer
        lda screen_hi,x
        sta pointer + 1
        ldy old_col
        lda base
        clc
        adc lines
        .repeat 4
        sta (pointer),y
        iny
        clc
        adc #4
        .endrepeat
        inx
        inc lines
        lda lines
        cmp #4
        bne .row
.done:  rts

leave:  jsr input_wait_release
        lda old_bitmap
        sta TED_BITMAP_BASE
        lda old_charset
        sta TED_CHARSET_BASE
        lda old_ctrl
        sta TED_CTRL2
        lda #$71
        sta TED_BGCOLOR
        lda #$ee
        sta TED_BORDERCOLOR
        cli
        lda #147
        jmp CHROUT

; Scene: sky (spaces, color memory already set to multicolor), ground, texts.
draw_scene:
        ldx #0                  ; fill in four equal parts, so a byte counter is enough
.sky:   .repeat 4, part
        lda #$20
        sta SCREEN + part * PART,x
        lda #$08
        sta COLORS + part * PART,x
        .endrepeat
        inx
        cpx #PART
        bne .sky
        ldx #COLUMNS - 1
.ground:
        .repeat 2, row
        lda #GROUND_CHAR
        sta SCREEN + (GROUND_ROW + row) * COLUMNS,x
        lda #$55
        sta COLORS + (GROUND_ROW + row) * COLUMNS,x
        .endrepeat
        dex
        bpl .ground
        centered(3, title, title_end, $71)
        centered(22, help, help_end, $71)
        rts

title:  .screencode "bit takes a walk"
title_end:
help:   .screencode "joystick or z x q a"
help_end:

; .lohitable builds two tables from the expression: first all low bytes, then all high bytes (i = 0 .. ROWS-1).
screen_lo:
        .lohitable ROWS, SCREEN + i * COLUMNS, i
.const screen_hi = screen_lo + ROWS

; The two walking pictures: 21 lines of 3 bytes = 12 multicolor pixels each. 00 = transparent (sky).
shape:
        .byte %00000000, %00001100, %00000000
        .byte %00000000, %00001100, %00000000
        .byte %00000010, %10101010, %10000000
        .byte %00001010, %10101010, %10100000
        .byte %00001001, %01010101, %01100000
        .byte %00001001, %11010111, %01100000
        .byte %00001001, %01010101, %01100000
        .byte %00001010, %10101010, %10100000
        .byte %00000011, %11111111, %11000000
        .byte %00000000, %11111111, %00000000
        .byte %00001010, %10101010, %10100000
        .byte %00101010, %10010110, %10101000
        .byte %00101000, %10010110, %00101000
        .byte %00101000, %10101010, %00101000
        .byte %00010100, %10101010, %00010100
        .byte %00000000, %11111111, %00000000
        .byte %00000010, %10000010, %10000000
        .byte %00000010, %10000010, %10000000
        .byte %00000010, %10000010, %10000000
        .byte %00001111, %11000011, %11110000
        .byte %00001111, %11000011, %11110000
shape2:
        .byte %00000000, %00001100, %00000000
        .byte %00000000, %00001100, %00000000
        .byte %00000010, %10101010, %10000000
        .byte %00001010, %10101010, %10100000
        .byte %00001001, %01010101, %01100000
        .byte %00001001, %11010111, %01100000
        .byte %00001001, %01010101, %01100000
        .byte %00001010, %10101010, %10100000
        .byte %00000011, %11111111, %11000000
        .byte %00000000, %11111111, %00000000
        .byte %00001010, %10101010, %10100000
        .byte %00101010, %10010110, %10101000
        .byte %00101000, %10010110, %00101000
        .byte %00101000, %10101010, %00101000
        .byte %00010100, %10101010, %00010100
        .byte %00000000, %11111111, %00000000
        .byte %00000010, %10101010, %00000000
        .byte %00001010, %00000010, %10000000
        .byte %00101000, %00000000, %10100000
        .byte %00111111, %00000000, %10100000
        .byte %00000000, %00000000, %11111100

posx:   .byte 0
posy:   .byte 0
frame:  .byte 0
ticks:  .byte 0
keys:   .byte 0
page:   .byte 0
base:   .byte 0
old_col: .byte 0
old_row: .byte 0
old_charset: .byte 0
old_bitmap: .byte 0
old_ctrl: .byte 0
target: .byte 0
lines:  .byte 0
t0:     .byte 0
t1:     .byte 0
t2:     .byte 0
t3:     .byte 0
buffer: .fill 128, 0

#include <plus4/input.asm>
#include <plus4/timing.asm>

; Check while building: the program must not reach the character set in RAM.
.assert * <= CHARSET, "program runs into the character set"
