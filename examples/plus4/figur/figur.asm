; ============================================================================================================
; figur.asm - Bit, der kleine Roboter, auf dem C16 und Plus/4: eine "Shape" ohne Sprites
; ============================================================================================================
; Dieses System hat keine Sprites. Bit ist deshalb eine SHAPE: ein Bild aus umdefinierten Zeichen, das der Prozessor
; selbst verschiebt, so dass Bit sich weich Punkt für Punkt bewegt (waagrecht in Mehrfarbpunkten, senkrecht in Zeilen).
;
; So geht es, einmal je Bild:
;   1. Ein Fenster von 4 x 4 Zeichen (32 x 32 Punkte) liegt an der Zeichenposition der Figur.
;   2. Die Bildzeilen der Figur werden um den Rest (0..3 Mehrfarbpunkte, 0..7 Zeilen) verschoben in einen Puffer gemalt.
;   3. Der Puffer wird in die Zeichen kopiert, die gerade NICHT zu sehen sind (zwei Zeichensätze zu je 16 Codes).
;   4. Unterhalb des Bildes werden die alten Zellen gelöscht und die neuen gesetzt. So flackert nichts.
; Bedienung: F5 startet den Build und dann das Programm. Joystick oder die Tasten Z (links), X (rechts), Q (hoch), A (runter).
; Leertaste oder Feuerknopf: zurück zum BASIC.
; Läuft auf dem C16 mit 16 KB und unverändert auf dem Plus/4.
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .target / .cpu / #include <...> / .const / .org / .basicstub
;   .lohitable n, ausdruck   zwei Tabellen mit den niedrigen und hohen Bytes: hier die Zeilenadressen des Bildschirms
;   .repeat n, i             Block n-mal einsetzen, i zählt mit
;   .fill n, wert            n Bytes reservieren
;   .byte %........           Bytes binär geschrieben: so ist das Bild im Quelltext zu erkennen
;   .screencode / .macro / .assert / .align   < und >
; ============================================================================================================
.target c16
.cpu 7501 { illegals = deny }
#include <plus4/hardware.asm>

.const SCREEN     = SCREEN_RAM
.const COLORS     = COLOR_RAM
.const COLUMNS    = 40
.const ROWS       = 25
.const CHARSET    = $3000          ; unser Zeichensatz im RAM
.const CHARROM    = $d000          ; Zeichensatz im ROM
.const SET_A      = 64             ; Zeichencodes 64..79: erste Hälfte des Doppelpuffers
.const SET_B      = 80             ; 80..95: zweite Hälfte
.const GROUND_CHAR = 96            ; volles Zeichen für den Boden
.const GROUND_ROW = 20
.const TOP        = 4 * 8
.const FLOOR      = GROUND_ROW * 8 - 21
.const X_MAX      = 147            ; rechter Rand in Mehrfarbpunkten
.const WALK_SPEED = 8
.const pointer    = $d8           ; zwei Byte in der Zeropage
.const PART       = (COLUMNS * ROWS + 3) >> 2
.const CHROUT     = $ffd2
.const SKY        = $26           ; TED-Farbe: Helligkeit 2, Farbton 6 (blau)

.org $1001
.basicstub start

; MAKRO: Text mittig in Zeile "row".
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
        ; Textzeichen aus dem ROM in unseren Zeichensatz im RAM kopieren, danach die Shape-Zeichen dort ablegen.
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
        ; Den Grafikchip TED umstellen und die alten Werte merken. $FF12 Bit 2 = 0: Zeichensatz aus dem RAM; $FF13: dessen
        ; Adresse; $FF07 Bit 4: Mehrfarbmodus. Farbpaare: 00 = Himmel, 01 = $FF16 (weiß), 10 = $FF17 (hellblau), 11 = Zeichenfarbe.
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

; HAUPTSCHLEIFE: lesen, bewegen, malen, im unsichtbaren Teil des Bildes umschalten.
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
        sta frame               ; 0 oder 8: welches Laufbild
.draw:  jsr render
        jsr copy_chars
        jsr wait_frame
        jsr erase_window
        jsr show_window
        jmp loop

; MALEN: Puffer leeren, dann die 21 Bildzeilen verschoben hineinschreiben. Der Puffer ist spaltenweise aufgebaut:
; je Zeichenspalte 32 Bytes untereinander, deshalb braucht eine Zeile nur den Index sy + Zeilennummer.
render: ldx #127
        lda #0
.clear: sta buffer,x
        dex
        bpl .clear
        lda posy
        and #7
        sta target              ; Zielzeile im Puffer
        lda frame
        beq .first
        ldy #63                 ; zweites Bild beginnt 63 Bytes später (21 * 3)
        .byte $2c               ; BIT absolut: überspringt das folgende LDY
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
        tax                     ; Verschiebung: je Mehrfarbpunkt 2 Bit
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

; Puffer in die unsichtbare Zeichenhälfte kopieren.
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

; Die 4 x 4 Zellen der alten Position mit Leerzeichen füllen. Zeilen ab dem Boden bleiben unberührt.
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

; Die neuen Zellen setzen. Zeichencode = Grundcode + Spalte * 4 + Zeile (spaltenweise, passend zum Puffer).
; Danach merken wir die Position und wechseln die Puffer-Hälfte.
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
        sta old_col             ; Zeichenspalte = x / 4
        lda posy
        lsr
        lsr
        lsr
        sta old_row             ; Zeichenzeile = y / 8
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

; Szene: Himmel (Leerzeichen, Farbspeicher schon auf Mehrfarbe), Boden, Texte.
draw_scene:
        ldx #0                  ; in vier gleichen Teilen füllen, so reicht ein Byte-Zähler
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

title:  .screencode "bit geht spazieren"
title_end:
help:   .screencode "joystick oder z x q a"
help_end:

; .lohitable baut aus dem Ausdruck zwei Tabellen: erst alle niedrigen, dann alle hohen Bytes (i = 0 .. ROWS-1).
screen_lo:
        .lohitable ROWS, SCREEN + i * COLUMNS, i
.const screen_hi = screen_lo + ROWS

; Die zwei Laufbilder: je 21 Zeilen zu 3 Bytes = 12 Mehrfarbpunkte. 00 = durchsichtig (Himmel).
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

; Prüfung beim Build: das Programm darf den Zeichensatz im RAM nicht erreichen.
.assert * <= CHARSET, "Programm reicht in den Zeichensatz"
