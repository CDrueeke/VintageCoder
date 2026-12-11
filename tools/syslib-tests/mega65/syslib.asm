// SPDX-License-Identifier: MIT-0
// Prüfprogramm für die Systembibliothek mega65: input.asm, timing.asm und random.asm.  Gehört zu syslib.vctest (vcc test).
// Die Prüfroutinen t_* werden vom Läufer einzeln aufgerufen; start selbst tut nichts.
.target mega65
.cpu 45gs02 { illegals = deny }
.org $2001
.basicstub start

.const IN_ZP = $f8

start:  jmp start

#include <mega65/input.asm>
#include <mega65/timing.asm>
#include <mega65/random.asm>
#include <mega65/hardware.asm>

// Eingabe: ohne gedrückte Taste und ohne Joystick bleibt die Maske 0, und Feuer wird nicht gemeldet.
t_joy_read:
        jsr input_init
        joy_read
        rts

t_fire_none:
        jsr input_init
        fire_pressed
        beq t_fire_none_ok
        lda #1
        rts
t_fire_none_ok:
        lda #0
        rts

// wait_fire wird hier nur übersetzt (es würde auf einen Tastendruck warten).
t_wait_fire_nur_bauen:
        wait_fire
        rts

// Zeit
t_wait_frame:
        jsr wait_frame
        jsr wait_frame
        lda #0
        rts

t_wait_raster:
        wait_raster 100
        lda VIC_RASTER
        rts

t_delay_frames:
        delay_frames 3
        lda #0
        rts

// Zufall: feste Folgen ab Zustand 1 sind für Tests gewollt.
t_rnd8_periode:
        lda #1
        sta rnd_state8
        ldx #0
t_rnd8_loop:
        jsr rnd8
        inx
        cmp #1
        bne t_rnd8_loop
        rts

t_rnd16_periode:
        lda #1
        sta rnd_state16
        lda #0
        sta rnd_state16 + 1
        sta zaehl
        sta zaehl + 1
t_rnd16_loop:
        jsr rnd16
        inc zaehl
        bne t_rnd16_c
        inc zaehl + 1
t_rnd16_c:
        cmp #1
        bne t_rnd16_loop
        cpx #0
        bne t_rnd16_loop
        lda zaehl
        ldx zaehl + 1
        rts

t_seed:
        jsr rnd_seed_frame
        lda rnd_state8
        beq t_seed_bad
        lda rnd_state16 + 1
        ora rnd_state16
        beq t_seed_bad
        lda #0
        rts
t_seed_bad:
        lda #1
        rts

zaehl:  .byte 0, 0
