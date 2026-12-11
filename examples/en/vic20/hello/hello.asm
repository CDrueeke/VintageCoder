; ============================================================================================================
; hello.asm - hello on the VIC-20: a colorful greeting
; ============================================================================================================
; Greeting, color names and border bars in the eight border colors. Runs on an UNEXPANDED VIC-20 (screen at $1E00,
; color memory at $9600).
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
.target vic20
.cpu nmos6502 { illegals = deny }

; The system library knows the register names. This file contains constants only, so it generates no code.
#include <vic20/hardware.asm>

; Our own constants: the code shows a name instead of a number.
.const SCREEN = $1e00      ; screen memory
.const COLORS = $9600      ; color memory
.const COLUMNS = 22
.const CHROUT = $ffd2          ; KERNAL: print one character
.const LAST_LINE = 140        ; here, below the picture, we read the key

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
        lda #$08                ; black screen and border (bit 3: normal display)
        sta $900f

        ; Now the texts. Every call is one item on screen.
        centered(1, text0, text0_end, 1)
        centered(3, text1, text1_end, 3)
        swatch(6, 6, 0)
        print_at(6, 9, text2, text2_end, 1)
        swatch(7, 6, 1)
        print_at(7, 9, text3, text3_end, 1)
        swatch(8, 6, 2)
        print_at(8, 9, text4, text4_end, 2)
        swatch(9, 6, 3)
        print_at(9, 9, text5, text5_end, 3)
        swatch(10, 6, 4)
        print_at(10, 9, text6, text6_end, 4)
        swatch(11, 6, 5)
        print_at(11, 9, text7, text7_end, 5)
        swatch(12, 6, 6)
        print_at(12, 9, text8, text8_end, 6)
        swatch(13, 6, 7)
        print_at(13, 9, text9, text9_end, 7)
        centered(17, text10, text10_end, 7)
        centered(20, text11, text11_end, 1)

; MAIN LOOP: the current raster line is the index into the color table, so the border color follows the electron beam.
frame:  ldx $9004
        lda bars,x
        sta $900f
        cpx #LAST_LINE          ; reached the area below the picture?
        bne frame
        jsr input_poll          ; library: read joystick and keyboard; A = bit mask
        and #IN_FIRE            ; fire or space bar newly pressed?
        bne leave
.wait:  cpx $9004       ; wait until the line is over (read only once per frame)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; continue only after the key is released
        lda #27                 ; white screen, cyan border
        sta $900f
        cli
        lda #147                ; control character "clear screen"
        jmp CHROUT              ; print it and return to BASIC with its RTS

; Fill the screen with spaces (22 x 23 = 506 characters).
clear_screen:
        ldx #253
        lda #$20
.loop:  sta SCREEN - 1,x
        sta SCREEN + 252,x
        dex
        bne .loop
        rts

; DATA. .screencode stores screen codes. Lower case letters in the source appear as capitals (that is how the
; computer is set up after power on).
text0:   .screencode "hello vic-20!"
text0_end:
text1:   .screencode "eight colors for you"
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
text10:  .screencode "watch the border"
text10_end:
text11:  .screencode "space bar: goodbye"
text11_end:

; COLOR TABLE for the bars: .fill 256, expression, i creates 256 bytes; the expression is evaluated WHILE BUILDING
; for every i (the raster line). The program itself calculates nothing.
bars:   .fill 256, $08 | ((i >> 2) & 7), i

; The input library goes at the end because it inserts real code. It provides input_init, input_poll and
; input_wait_release and the constants IN_UP ... IN_FIRE. Keys: Z left, X right, Q up, A down, space bar fire.
;
#include <vic20/input.asm>

; Check while building: "*" is the current address. This way you notice when the program grows too large.
.assert * <= $1e00, "program does not fit into free memory"
