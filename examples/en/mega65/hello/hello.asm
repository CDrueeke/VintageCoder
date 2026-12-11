; ============================================================================================================
; hello.asm - hello on the MEGA65: all 256 colors in the border
; ============================================================================================================
; The program greets you and runs the 256 colors of the palette as bars through the border. On the way it shows two
; features of the 45GS02 processor: the 32-bit pointer [zp],z and the 32-bit register Q.
; Usage: F5 builds and runs. Use the reset button to get back.
;
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .target / .cpu      system and processor        #include <...>   file of the system library
;   .const              named constant              .org             load address
;   .basicstub          BASIC line with SYS         .petscii         text for KERNAL output
;   .assert             check while building        vic2.border      register name from the hardware database
;   mega65_enable_vic4  library macro, unlocks the VIC-IV registers
; ============================================================================================================
.target mega65
.cpu 45gs02 { illegals = deny }
#include <mega65/gs4502.asm>     ; macro mega65_enable_vic4 and the register names

.const CHROUT = $ffd2            ; KERNAL: print one character
.const RASTER = $d012            ; current raster line (low 8 bits)
.const POINTER = $40             ; 4 bytes in the zero page for the 32-bit pointer

.org $2001                       ; BASIC memory of BASIC 65 starts here
.basicstub start                 ; "10 SYS ...", so that RUN starts the program

start:
        ; Print the greeting through the operating system: one character after the other until the byte 0.
        ldx #0
print:  lda message,x
        beq ready
        phx                      ; save X: CHROUT may change it
        jsr CHROUT
        plx
        inx
        bne print

ready:  sei                      ; interrupts off, the bar effect needs all the time
        mega65_enable_vic4       ; unlock the VIC-IV ($47, $53 to $D02F): now all 8 bits of the color registers count

        ; 32-BIT POINTER: four bytes in the zero page, lowest first. It reaches the whole memory, here $0001_0000.
        lda #$00
        sta POINTER
        sta POINTER + 1
        sta POINTER + 3
        lda #$01
        sta POINTER + 2
        ldz #$00                 ; Z is the index of the pointer
        lda #$ff
        sta [POINTER],z          ; write one byte to $0001_0000
        ldq POINTER              ; load the pointer as ONE 32-bit value into register Q
        inq                      ; increase by one
        stq POINTER              ; and write it back

        ; MAIN LOOP: raster line = color number. All 256 colors appear one below the other in the border.
bars:   lda RASTER
        sta vic2.border          ; $D020 with the name from the hardware database
        bra bars                 ; BRA always branches (45GS02)

; .petscii stores the text the way CHROUT expects it. 147 = clear screen, 13 = new line.
message:
        .byte 147, 13, 13
        .petscii "  hello mega65!"
        .byte 13, 13
        .petscii "  256 colors are dancing in your border."
        .byte 13, 13
        .petscii "  have fun programming!"
        .byte 13, 0

.assert * < $a000, "program too large"
