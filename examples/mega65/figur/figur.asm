; ============================================================================================================
; figur.asm - Bit, der kleine Roboter, auf dem MEGA65
; ============================================================================================================
; Bit besteht aus ZWEI Sprites übereinander: unten ein mehrfarbiges (12 breite Punkte, 3 Farben) für den Körper,
; darüber ein einfarbiges mit doppelter Auflösung (24 Punkte) für Umriss, Augen und Mund. Zwei Laufbilder wechseln,
; solange du ihn bewegst.
; Bedienung: F5 startet den Build und dann das Programm. Joystick (Port 2) oder die Tasten Z (links), X (rechts), Q (hoch), A (runter).
; Zurück geht es mit der Reset-Taste.
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .include "….vcsprite"  Mediendatei: der Assembler wandelt das Sprite aus dem Sprite-Editor beim Build selbst um
;                          und legt Konstanten an: bit_sprite, bit_mc1, bit_mc2 (Farben), bit_count (Bilder)
;   #include <...>         Systembibliothek: Eingabe (input_poll, IN_LEFT ...) und Zeit (wait_frame)
;   ld16                   Makro aus <common/types.asm>: einen 16-Bit-Wert in zwei Bytes schreiben
;   .const / .org / .basicstub / .screencode / .macro / .assert
;   < und >                niedriges und hohes Byte         Ausdrücke wie  (adresse / 64) rechnet der Assembler aus
; ============================================================================================================
.target mega65
.cpu 45gs02 { illegals = deny }
#include <common/types.asm>
#include <mega65/gs4502.asm>     ; Makro mega65_enable_vic4

; Register des Grafikchips VIC-II. Beim C128 und beim MEGA65 liegen sie an denselben Adressen.
.const SPRITE0_X  = $d000         ; Sprite 0: X und Y
.const SPRITE1_X  = $d002         ; Sprite 1: X und Y
.const X_MSB      = $d010         ; Bit 8 der X-Positionen
.const ENABLE     = $d015         ; Sprites ein
.const MULTICOLOR = $d01c         ; welche Sprites mehrfarbig sind
.const BORDER     = $d020         ; Rahmenfarbe
.const BACKGROUND = $d021         ; Hintergrundfarbe
.const MC1        = $d025         ; gemeinsame Mehrfarbe 1
.const MC2        = $d026         ; gemeinsame Mehrfarbe 2
.const COLOR0     = $d027         ; Farbe Sprite 0
.const COLOR1     = $d028         ; Farbe Sprite 1
.const SCREEN     = $0400         ; Bildschirmspeicher
.const COLORS     = $d800         ; Farbspeicher
.const POINTERS   = SCREEN + $3f8 ; Sprite-Zeiger: Adresse der Daten / 64

; Bewegungsraum in Sprite-Koordinaten (der sichtbare Bereich beginnt bei X = 24, Y = 50).
.const LEFT_EDGE  = 24
.const RIGHT_EDGE = 320
.const TOP        = 66
.const GROUND_ROW = 19
.const FLOOR      = 50 + GROUND_ROW * 8 - 21   ; die Füße stehen auf dem Boden
.const WALK_SPEED = 8             ; Bilder je Laufschritt

.org $2001
.basicstub start

; MAKRO: Text mittig in Zeile "row" schreiben. Parameter werden als Text eingesetzt, darum die Klammern.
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
        ; MEGA65 auf "wie ein C64" stellen: Speicherabbildung aufheben, VIC-IV freischalten, 40 Zeichen je Zeile,
        ; Bildschirm bei $0400 in der ersten Bank des Grafikchips.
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
        ; Beide Sprites einschalten; nur Sprite 1 (der Körper) ist mehrfarbig. Sprite 0 hat Vorrang und liegt deshalb oben.
        ; Die Farben kommen als Konstanten aus der Mediendatei: im Sprite-Editor geändert, gilt es nach F7 auch hier.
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

; HAUPTSCHLEIFE: einmal je Bild (50-mal in der Sekunde): Eingabe lesen, bewegen, anzeigen.
loop:   jsr wait_frame
        jsr input_poll
        sta keys
        lda keys                ; links?
        and #IN_LEFT
        beq .right
        lda posx
        cmp #<LEFT_EDGE
        bne .dec
        lda posx + 1
        beq .right
.dec:   lda posx                ; 16 Bit um eins verringern
        bne +
        dec posx + 1
+       dec posx
.right: lda keys                ; rechts?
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
.up:    lda keys                ; hoch?
        and #IN_UP
        beq .down
        lda posy
        cmp #TOP
        beq .down
        dec posy
.down:  lda keys                ; runter?
        and #IN_DOWN
        beq .walk
        lda posy
        cmp #FLOOR
        beq .walk
        inc posy
; Laufbild: nur wenn eine Richtung gedrückt ist, alle WALK_SPEED Bilder wechseln.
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
; Anzeigen: Zeiger = Blocknummer der Sprite-Daten (Adresse / 64). Bild 0/1 = Körper, 2/3 = Umriss.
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

; Die Szene: blauer Himmel, grüner Boden (gefüllte Zeichen) und die Texte.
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

title:  .screencode "bit geht spazieren"
title_end:
help:   .screencode "steuere mich: joystick oder z x q a"
help_end:

posx:   .word 0
posy:   .byte 0
frame:  .byte 0
ticks:  .byte 0
keys:   .byte 0

#include <mega65/input.asm>
#include <mega65/timing.asm>

.assert * <= $2800, "Programm reicht in die Sprite-Daten"
; Sprite-Daten auf einer 64-Byte-Grenze. .include mit einer .vcsprite-Datei legt das Label "bit" an.
.org $2800
.include "graphics/bit.vcsprite"
