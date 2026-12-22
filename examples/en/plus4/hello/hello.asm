; ============================================================================================================
; hello.asm - hello on the C16 and Plus/4: a colorful greeting
; ============================================================================================================
; The TED offers 16 hues in 8 luminances (121 different colors, because black stays black). The program shows them as
; a color chart and runs them as bars through the border. Fits a C16 with 16 KB and runs unchanged on the Plus/4.
;
; Usage: press F5 to build and run. The space bar (or the fire button) returns to BASIC.
;
; THIS EXAMPLE SHOWS THESE ASSEMBLER DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM):
;   .target / .cpu      which system and processor the code is assembled for
;   #include <...>      includes a file of the system library that comes with VintageCoder
;   .const              named constant
;   .org / .basicstub   load address and the BASIC line with SYS, so that RUN starts the program
;   .macro / .endmacro  your own instruction sequence with parameters
;   .screencode         text as screen codes (the way it sits in screen memory)
;   .fill               computed table; i is the running number
;   < and >             low and high byte of an address
;   .assert             check while building: stops with a message if the condition is false
;   local labels        .name is only valid up to the next label without a dot
; ============================================================================================================
; Target system and processor. "illegals = deny": undocumented instructions are an error here.
.target c16
.cpu 7501 { illegals = deny }

; The system library knows the register names. This file contains constants only, so it generates no code.
#include <plus4/hardware.asm>

; Our own constants: the code shows a name instead of a number.
.const SCREEN = SCREEN_RAM      ; screen memory
.const COLORS = COLOR_RAM      ; color memory
.const COLUMNS = 40
.const CHART_ROW = 6           ; first row of the color chart
.const CHART_COL = 4
.const CHROUT = $ffd2          ; KERNAL: print one character
.const LAST_LINE = 251        ; here, below the picture, we read the key

; Load address (start of BASIC memory) and the BASIC line "10 SYS ...".
.org $1001
.basicstub start

; MACRO: writes the text at "from" (length "length") to row "row", column "col" in color "color".
; While building, the whole code is inserted at every call and the address is computed.
; @loop is a label that is unique in every expansion.
; The parentheses around (col) matter: parameters are inserted as text.
; The length follows from the start and the end of the text: you can change it without counting anything.
.macro print_at(row, col, from, to, color)
        ldx #to - from - 1
@loop:  lda from,x
        sta SCREEN + row * COLUMNS + (col),x
        lda #color
        sta COLORS + row * COLUMNS + (col),x
        dex
        bpl @loop
.endmacro

; MACRO: a color swatch of two solid characters (code $A0 = inverted space).
.macro swatch(row, col, color)
        lda #$a0
        sta SCREEN + row * COLUMNS + col
        sta SCREEN + row * COLUMNS + col + 1
        lda #color
        sta COLORS + row * COLUMNS + col
        sta COLORS + row * COLUMNS + col + 1
.endmacro

; MACRO: print a text centered. The assembler computes the column (>> 1 = halve).
.macro centered(row, from, to, color)
        print_at(row, (COLUMNS - (to - from)) >> 1, from, to, color)
.endmacro

start:
        ; Interrupts off: the bar effect needs all the processor time.
        sei
        jsr input_init          ; prepare the input library
        jsr clear_screen
        lda #$00                ; black background
        sta TED_BGCOLOR

        ; Now the texts. Every call is one item on screen.
        centered(1, text0, text0_end, $71)
        centered(3, text1, text1_end, $55)
        centered(17, text2, text2_end, $57)
        centered(18, text3, text3_end, $53)
        centered(22, text4, text4_end, $71)
        jsr color_chart

; MAIN LOOP: the current raster line is the index into the color table, so the border color follows the electron beam.
frame:  ldx TED_RASTER_LO
        lda bars,x
        sta TED_BORDERCOLOR
        cpx #LAST_LINE          ; reached the area below the picture?
        bne frame
        jsr input_poll          ; library: read joystick and keyboard; A = bit mask
        and #IN_FIRE            ; fire or space bar newly pressed?
        bne leave
.wait:  cpx TED_RASTER_LO       ; wait until the line is over (read only once per frame)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; continue only after the key is released
        lda #$ee
        sta TED_BORDERCOLOR
        lda #$71                ; light background as after power on
        sta TED_BGCOLOR
        cli
        lda #147                ; control character "clear screen"
        jmp CHROUT              ; print it and return to BASIC with its RTS

; Fill the screen with spaces (4 blocks of 250 bytes = 1000 characters).
clear_screen:
        ldx #250
        lda #$20
.loop:  sta SCREEN - 1,x
        sta SCREEN + 249,x
        sta SCREEN + 499,x
        sta SCREEN + 749,x
        dex
        bne .loop
        rts

; COLOR CHART: 8 rows (luminance 0..7) of 16 fields (hue 0..15), each two characters wide.
; On the TED a color byte is: bits 4-6 luminance, bits 0-3 hue. ".repeat 8, row" repeats the block eight times while
; building; "row" counts from 0 to 7.
color_chart:
        ldx #31
.loop:  txa
        lsr                     ; X / 2 = hue
        sta hue
        .repeat 8, row
        lda #$a0
        sta SCREEN + (CHART_ROW + row) * COLUMNS + CHART_COL,x
        lda hue
        ora #row << 4
        sta COLORS + (CHART_ROW + row) * COLUMNS + CHART_COL,x
        .endrepeat
        dex
        bmi .done
        jmp .loop
.done:  rts
hue:    .byte 0

; DATA. .screencode stores screen codes. Lower case letters in the source appear as capitals (that is how the
; computer is set up after power on).
text0:   .screencode "hello c16 and plus/4!"
text0_end:
text1:   .screencode "121 colors are waiting for you"
text1_end:
text2:   .screencode "to the right: the hues"
text2_end:
text3:   .screencode "downwards: ever brighter"
text3_end:
text4:   .screencode "space bar: see you soon"
text4_end:

; COLOR TABLE for the bars: .fill 256, expression, i creates 256 bytes; the expression is evaluated WHILE BUILDING
; for every i (the raster line). The program itself calculates nothing.
bars:   .fill 256, ((i >> 3) & 7) << 4 | (((i >> 3) / 8 + (i >> 3)) & 15), i

; The input library goes at the end because it inserts real code. It provides input_init, input_poll and
; input_wait_release and the constants IN_UP ... IN_FIRE. Keys: Z left, X right, Q up, A down, space bar fire.
;
#include <plus4/input.asm>

; Check while building: "*" is the current address. This way you notice when the program grows too large.
.assert * <= $4000, "program does not fit into free memory"
