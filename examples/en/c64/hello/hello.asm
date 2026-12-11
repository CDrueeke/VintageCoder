; ============================================================================================================
; hello.asm - hello on the C64: a colorful greeting
; ============================================================================================================
; The program writes a greeting and all 16 colors with their names to the screen and paints the border line by line
; (raster bars).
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
.target c64
.cpu 6510 { illegals = deny }

; The system library knows the register names. This file contains constants only, so it generates no code.
#include <c64/hardware.asm>

; Our own constants: the code shows a name instead of a number.
.const SCREEN = SCREEN_RAM      ; screen memory
.const COLORS = COLOR_RAM      ; color memory
.const COLUMNS = 40
.const CHROUT = $ffd2          ; KERNAL: print one character
.const LAST_LINE = 251        ; here, below the picture, we read the key

; Load address (start of BASIC memory) and the BASIC line "10 SYS ...".
.org $0801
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
        sta VIC_BGCOLOR0

        ; Now the texts. Every call is one item on screen.
        centered(2, text0, text0_end, 1)
        centered(4, text1, text1_end, 15)
        swatch(7, 8, 0)
        print_at(7, 11, text2, text2_end, 11)
        swatch(8, 8, 1)
        print_at(8, 11, text3, text3_end, 1)
        swatch(9, 8, 2)
        print_at(9, 11, text4, text4_end, 2)
        swatch(10, 8, 3)
        print_at(10, 11, text5, text5_end, 3)
        swatch(11, 8, 4)
        print_at(11, 11, text6, text6_end, 4)
        swatch(12, 8, 5)
        print_at(12, 11, text7, text7_end, 5)
        swatch(13, 8, 6)
        print_at(13, 11, text8, text8_end, 6)
        swatch(14, 8, 7)
        print_at(14, 11, text9, text9_end, 7)
        swatch(7, 23, 8)
        print_at(7, 26, text10, text10_end, 8)
        swatch(8, 23, 9)
        print_at(8, 26, text11, text11_end, 9)
        swatch(9, 23, 10)
        print_at(9, 26, text12, text12_end, 10)
        swatch(10, 23, 11)
        print_at(10, 26, text13, text13_end, 11)
        swatch(11, 23, 12)
        print_at(11, 26, text14, text14_end, 12)
        swatch(12, 23, 13)
        print_at(12, 26, text15, text15_end, 13)
        swatch(13, 23, 14)
        print_at(13, 26, text16, text16_end, 14)
        swatch(14, 23, 15)
        print_at(14, 26, text17, text17_end, 15)
        centered(19, text18, text18_end, 7)
        centered(22, text19, text19_end, 12)

; MAIN LOOP: the current raster line is the index into the color table, so the border color follows the electron beam.
frame:  ldx VIC_RASTER
        lda bars,x
        sta VIC_BORDERCOLOR
        cpx #LAST_LINE          ; reached the area below the picture?
        bne frame
        jsr input_poll          ; library: read joystick and keyboard; A = bit mask
        and #IN_FIRE            ; fire or space bar newly pressed?
        bne leave
.wait:  cpx VIC_RASTER       ; wait until the line is over (read only once per frame)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; continue only after the key is released
        lda #14                 ; colors as after power on
        sta VIC_BORDERCOLOR
        lda #6
        sta VIC_BGCOLOR0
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

; DATA. .screencode stores screen codes. Lower case letters in the source appear as capitals (that is how the
; computer is set up after power on).
text0:   .screencode "hello c64!"
text0_end:
text1:   .screencode "look how colorful your border is"
text1_end:
text2:   .screencode "black"
text2_end:
text3:   .screencode "white"
text3_end:
text4:   .screencode "red"
text4_end:
text5:   .screencode "cyan"
text5_end:
text6:   .screencode "purple"
text6_end:
text7:   .screencode "green"
text7_end:
text8:   .screencode "blue"
text8_end:
text9:   .screencode "yellow"
text9_end:
text10:  .screencode "orange"
text10_end:
text11:  .screencode "brown"
text11_end:
text12:  .screencode "light red"
text12_end:
text13:  .screencode "dark grey"
text13_end:
text14:  .screencode "grey"
text14_end:
text15:  .screencode "light green"
text15_end:
text16:  .screencode "light blue"
text16_end:
text17:  .screencode "light grey"
text17_end:
text18:  .screencode "have fun programming!"
text18_end:
text19:  .screencode "space bar: see you soon"
text19_end:

; COLOR TABLE for the bars: .fill 256, expression, i creates 256 bytes; the expression is evaluated WHILE BUILDING
; for every i (the raster line). The program itself calculates nothing.
bars:   .fill 256, (i >> 3) & 15, i

; The input library goes at the end because it inserts real code. It provides input_init, input_poll and
; input_wait_release and the constants IN_UP ... IN_FIRE. Keys: Z left, X right, Q up, A down, space bar fire.
;
#include <c64/input.asm>

; Check while building: "*" is the current address. This way you notice when the program grows too large.
.assert * <= $a000, "program does not fit into free memory"
