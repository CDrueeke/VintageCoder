; ============================================================================================================
; hello.asm - hello Atari: big letters in front of all colors
; ============================================================================================================
; Two features of the Atari come together here:
;  1. ANTIC reads a DISPLAY LIST: a little program that decides line by line what appears on screen.
;     Here there are lines with very big letters (ANTIC mode 7) and with wide letters (mode 6).
;  2. The background color COLBK can be set anew in EVERY raster line. This puts far more colors on screen at once
;     than the chip has color registers. The color gradient slowly moves.
; Usage: F5 builds and runs. RESET gets you back.
;
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .target / .cpu      system and processor        #include <...>   file of the system library
;   .const              named constant              .org             load address
;   .screencode         text as screen codes        < and >          low and high byte of an address
;   .for / .endfor      build a table while building .if / .else     decision while building
;   .assert             check while building        .run             start address of the XEX file
; ============================================================================================================
.target atari8
.cpu sally { illegals = deny }
#include <atari8bit/antic.asm>   ; ANTIC registers (WSYNC, VCOUNT ...)
#include <atari8bit/gtia.asm>    ; GTIA registers (COLBK ...)
#include <atari8bit/os.asm>      ; operating system variables (SDLSTL, COLOR0 ...)

; The text area is black. The numbers count double lines like VCOUNT does.
.const BOX_TOP    = 41
.const BOX_BOTTOM = 76

.org $2000

start:
        ; Install our display list. The operating system picks up SDLSTL/H in the next frame.
        lda #<display_list
        sta SDLSTL
        lda #>display_list
        sta SDLSTH
        ; Text colors (shadow registers). In modes 6/7 the top two bits of a character select the color.
        lda #$0e                 ; white
        sta COLOR0
        lda #$38                 ; orange
        sta COLOR1
        lda #$0a                 ; light grey
        sta COLOR2
        ; Switch the second big line to color 1: set bit 6 of every character.
        ldx #19
.tint:  lda line2,x
        ora #$40
        sta line2,x
        dex
        bpl .tint
        ldx #19                  ; and the subtitle to color 2 (bit 7)
.grey:  lda line3,x
        ora #$80
        sta line3,x
        dex
        bpl .grey

        ; MAIN LOOP ("kernel"): VCOUNT tells where the electron beam is. WSYNC halts the processor until the end of the
        ; raster line; then the color is set, always at the edge of the line. RTCLOK+2 counts the frames and moves the gradient.
        ;
kernel: ldx VCOUNT
        lda box,x                ; 0 inside the text area, otherwise $FF
        beq .set
        txa
        asl                      ; line * 2: hue in the upper nibble, luminance in the lower
        clc
        adc RTCLOK + 2
.set:   sta WSYNC
        sta COLBK
        jmp kernel

; DISPLAY LIST. $70 = 8 blank lines. $40 + mode = "load a new screen address" (LMS). $41 = jump to the start.
display_list:
        .byte $70, $70, $70                  ; top margin
        .byte $70, $70, $70, $70, $70, $70, $70
        .byte $40 + 7, <line1, >line1        ; big line 1
        .byte $70
        .byte $40 + 7, <line2, >line2        ; big line 2
        .byte $70
        .byte $40 + 6, <line3, >line3        ; wide subtitle
        .byte $41, <display_list, >display_list

; 20 characters per line.
line1:  .screencode "       HELLO        "
line2:  .screencode "       ATARI!       "
line3:  .screencode " COLORS WITHOUT END "

; .for runs WHILE BUILDING from 0 to 155 (that is how far VCOUNT counts with PAL); .if picks the byte for the
; table in every pass.
box:
.for v = 0, v < 156, v += 1
  .if v >= BOX_TOP && v < BOX_BOTTOM
        .byte $00
  .else
        .byte $ff
  .endif
.endfor

.assert * < $4000, "program too large"
.run start
