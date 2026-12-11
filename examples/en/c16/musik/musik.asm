; ============================================================================================================
; musik.asm - music from the tracker on the C16 and the Plus/4 (TED, 2 voices)
; ============================================================================================================
; Plays the song music/tune.vcsong. Open the file in the tracker, change notes and press F7: the assembler converts the
; song while building. Two color fields light up when their voice is sounding.
; Usage: F5 builds and runs. Space bar or fire button: back to BASIC. Runs on a C16 with 16 KB.
;
; THESE DIRECTIVES AND FUNCTIONS OF VINTAGECODER (VCASM) APPEAR:
;   .include "....vcsong"  media file from the tracker: data tune_order, tune_patterns, tune_ins and constants
;   .include "lib/..."     include a source file of your own
;   #include <...>         system library: note table, input, timing
;   .lohitable             address table (in lib/music.inc)    .macro / .endmacro  the same code for both voices
;   .const / .org / .basicstub / .screencode / .assert
; ============================================================================================================
; Target Plus/4, because song files carry the profile plus4.ted.song. The PRG runs on the C16 just as well (check at the end).
.target plus4
.cpu 7501 { illegals = deny }
#include <plus4/hardware.asm>

.const CHROUT  = $ffd2
.const mus_ptr = $d8              ; two free bytes in the zero page

.org $1001
.basicstub start

.macro show_voice(v)
        ldy #$11                 ; dark
        lda mus_mix
        and #$10 << v
        beq @off
        ldy #$55 + v * 8         ; bright
@off:   tya
        ldx #11
@fill:  sta COLOR_RAM + (10 + v * 4) * 40 + 20,x
        dex
        bpl @fill
.endmacro

start:  sei
        jsr input_init
        jsr music_init
        lda #147
        jsr CHROUT
        sei
        lda #$00
        sta TED_BGCOLOR
        sta TED_BORDERCOLOR
        ldx #text0_end - text0 - 1
.t0:    lda text0,x
        sta SCREEN_RAM + 4 * 40 + 9,x
        lda #$71
        sta COLOR_RAM + 4 * 40 + 9,x
        dex
        bpl .t0
        ldx #text1_end - text1 - 1
.t1:    lda text1,x
        sta SCREEN_RAM + 10 * 40 + 8,x
        lda text2,x
        sta SCREEN_RAM + 14 * 40 + 8,x
        lda #$55
        sta COLOR_RAM + 10 * 40 + 8,x
        lda #$5d
        sta COLOR_RAM + 14 * 40 + 8,x
        dex
        bpl .t1
        ldx #text3_end - text3 - 1
.t3:    lda text3,x
        sta SCREEN_RAM + 22 * 40 + 6,x
        lda #$51
        sta COLOR_RAM + 22 * 40 + 6,x
        dex
        bpl .t3
        ldx #11
        lda #$a0                 ; the color fields: solid characters
.bars:  sta SCREEN_RAM + 10 * 40 + 20,x
        sta SCREEN_RAM + 14 * 40 + 20,x
        dex
        bpl .bars

; Once per frame: play one step of music, show the color fields, read the keys.
loop:   jsr wait_frame
        jsr music_play
        show_voice(0)
        show_voice(1)
        jsr input_poll
        and #IN_FIRE
        beq loop

        jsr music_stop
        jsr input_wait_release
        lda #$71
        sta TED_BGCOLOR
        lda #$ee
        sta TED_BORDERCOLOR
        cli
        lda #147
        jmp CHROUT

text0:  .screencode "music from the tracker"
text0_end:
text1:  .screencode "voice 1"
text1_end:
text2:  .screencode "voice 2"
text3:  .screencode "space bar: see you soon"
text3_end:

.include "lib/music.inc"
#include <plus4/notes.inc>
#include <plus4/input.asm>
#include <plus4/timing.asm>

; The song data: the file from the tracker, converted while building.
.include "music/tune.vcsong"

.assert * <= $4000, "program does not fit into a 16 KB C16"
