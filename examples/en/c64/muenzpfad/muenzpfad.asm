; =====================================================================================================================
; Coin Path - a small game with a map that scrolls horizontally
; =====================================================================================================================
; The map (graphics/level.vcscreen) is 160 x 10 tiles, i.e. 8 screens wide.  The scroll library
; <c64/scroll.asm> shows a window of it; the score stands still above it, the instructions below.
; The figure stays in the middle.  Floor, platforms and ladders come from the tile properties (solid, ladder),
; coins disappear from the map when collected.
;
; Controls: joystick in port 2 (left, right, up and down on ladders, fire jumps).
; Keyboard instead: Z left, X right, Q up, A down, space jumps.
;
; Structure of one pass of the main loop (the order matters):
;   1. view_wait    wait for the right moment in the frame
;   2. camera       scroll_x moves the window towards the figure
;   3. view_update  set the fine registers and move the screen if needed
;   4. game         input, movement, coins for the next pass
; The interrupt below the picture (VIEW_IRQ_USER) sets the sprites to match the visible section.
; =====================================================================================================================

.const SCROLL_COLOR  = SCROLL_KACHEL    ; colour per tile
.const VIEW_IRQ_USER = sprites_setzen
.const IN_ZP         = $02              ; the default of the input library would lie in the Zeropage group of the tiles

#include <c64/tiles.asm>
#include <c64/scroll.asm>

.const BILDSCHIRM = $0400
.const FARBE      = $d800
.const TEMPO      = 2                   ; pixels per pass
.const SPRUNG     = $0480               ; initial upward speed (8.8)
.const SCHWERE    = $0040
.const MUENZEN    = 30
.const T_MUENZE   = 11                  ; tile number in set hg
.const KARTE_BREIT = 160 * 16           ; pixels
.const ZIEL       = 156 * 16 - 8
.const HELD_PTR   = $a0                 ; $2800 / 64; followed by 14 outline images
.const P_SOLID    = 1                   ; property bits of the set
.const P_LEITER   = 2

; ---- Zeropage (the library uses $22-$29 and $f7-$fe; the game does not return to BASIC)
.const px      = $2a                    ; 16 bit: left edge of the figure in the map
.const py      = $2c                    ; foot position
.const pyf     = $2d                    ; its fraction
.const vy      = $2e                    ; 16 bit, 8.8
.const klettert = $30
.const links   = $31                    ; viewing direction
.const schritt = $32                    ; counter for the walking images
.const punkte  = $33                    ; BCD
.const rest    = $34                    ; missing coins
.const sicher  = $35                    ; 16 bit: last safe position (x)
.const sicher_y = $37
.const taste   = $38                    ; input mask of this pass
.const ton     = $39
.const fertig  = $3a
.const tmp     = $3b                    ; 2 bytes
.const spr_x   = $3d                    ; 16 bit: position for the sprite interrupt
.const spr_y   = $3f
.const spr_bild = $40

.basicstub start

; ---------------------------------------------------------------- data at fixed addresses (the VIC sees $0000-$3fff)
.org $1000                              ; only the processor reads and changes the map
.include "graphics/level.vcscreen"
.org $2000 - 126                        ; the tables of the set lie before it (6 x 21 bytes)
.include "graphics/hg.vctiles"
.assert hg_chars == $2000
.org $2800
.include "graphics/hero_base.vcsprite"
.include "graphics/hero_over.vcsprite"
.assert hero_over == $2b80

#include <c64/input.asm>             ; generates code, therefore only behind the addresses

; ---------------------------------------------------------------- Start
start:  sei
        cld
        ldx #$ff
        txs
        lda #0
        sta $d020
        lda #3
        sta $d021
        lda #9
        sta $d022
        lda #8
        sta $d023
        lda #$18                        ; screen $0400, character set $2000
        sta $d018
        lda $d016
        ora #$10                        ; multicolour mode (before view_init, the library remembers it)
        sta $d016
        ldx #0                          ; clear the screen, text colour black
start_cls:   lda #0
        sta BILDSCHIRM,x
        sta BILDSCHIRM+250,x
        sta BILDSCHIRM+500,x
        sta BILDSCHIRM+750,x
        lda #0
        sta FARBE,x
        sta FARBE+250,x
        sta FARBE+500,x
        sta FARBE+750,x
        inx
        cpx #250
        bne start_cls
        ldx #39
start_txt:   lda t_kopf,x
        sta BILDSCHIRM,x
        lda t_hilfe1,x
        sta BILDSCHIRM + 22 * 40,x
        lda t_hilfe2,x
        sta BILDSCHIRM + 23 * 40,x
        dex
        bpl start_txt
        lda #0                          ; sound: voice 1
        ldx #24
start_sid:   sta $d400,x
        dex
        bpl start_sid
        sta ton
        lda #15
        sta $d418
        lda #$09
        sta $d405
        ; sprites: 0 = outline (hires), 1 = figure (multicolour)
        lda #%00000010
        sta $d01c
        lda #10
        sta $d025
        lda #14
        sta $d026
        lda #0
        sta $d027
        lda #2
        sta $d028

        tiles_use hg_c0, hg_col, hg_props, hg_tw, hg_th, hg_count, level_screens_lo, level_screens_hi, level_weg_tiles_w, level_weg_tiles_h
        screen_select 0
        jsr input_init
        jsr neues_spiel
        view_init 1, 0, 40, 20
        jsr ansicht_setzen
        lda #%00000011
        sta $d015

; ---------------------------------------------------------------- Main loop
schleife:
        jsr view_wait
        jsr kamera
        jsr sprite_merken
        jsr view_update
        jsr input_poll
        sta taste
        jsr klang
        lda fertig
        beq schleife_spiel
        lda taste                       ; goal reached: fire starts again
        and #IN_FIRE
        beq schleife
        jsr muenzen_zurueck
        jsr neues_spiel
        ldx #39
schleife_k:     lda t_hilfe1,x
        sta BILDSCHIRM + 22 * 40,x
        dex
        bpl schleife_k
        jsr ansicht_setzen
        jmp schleife
schleife_spiel:
        jsr bewegen
        jsr muenze_pruefen
        jsr ziel_pruefen
        jmp schleife

neues_spiel:
        lda #<32
        sta px
        sta sicher
        lda #>32
        sta px+1
        sta sicher+1
        lda #128
        sta py
        sta sicher_y
        lda #0
        sta pyf
        sta vy
        sta vy+1
        sta klettert
        sta links
        sta schritt
        sta punkte
        sta fertig
        sta spr_bild
        lda #MUENZEN
        sta rest
        jmp punkte_zeigen

; jump the window to the figure (start and after a fall)
ansicht_setzen:
        sec
        lda px
        sbc #140
        sta vz_x
        lda px+1
        sbc #0
        sta vz_x+1
        lda #0
        sta vz_y
        sta vz_y+1
        jsr view_jump                   ; clamped to the map
        jmp sprite_merken

; The figure should be at x = 140 in the window; follow by at most TEMPO pixels per pass
kamera:
        sec
        lda px
        sbc vz_x
        sta tmp
        lda px+1
        sbc vz_x+1
        sta tmp+1
        sec
        lda tmp
        sbc #140
        sta tmp
        lda tmp+1
        sbc #0
        bmi kamera_nl
        bne kamera_rechts
        lda tmp
        cmp #TEMPO + 1
        bcc kamera_los
kamera_rechts:
        lda #TEMPO
        bne kamera_los
kamera_nl:    cmp #$ff
        bne kamera_links
        lda tmp
        cmp #$100 - TEMPO
        bcs kamera_los
kamera_links: lda #$100 - TEMPO
        bne kamera_x
kamera_los:
kamera_x:     cmp #0
        beq kamera_ende
        jsr scroll_x
kamera_ende:  rts

sprite_merken:
        sei
        lda px
        sta spr_x
        lda px+1
        sta spr_x+1
        lda py
        clc
        adc #VIEW_SPRITE_Y - 21
        sta spr_y
        jsr bild_waehlen
        sta spr_bild
        cli
        rts

; A = image number: 0 standing, 1-3 walking, 4 jumping, 5-6 climbing; +7 = to the left
bild_waehlen:
        lda klettert
        beq bild_waehlen_boden
        lda py
        lsr
        lsr
        lsr
        and #1
        clc
        adc #5
        bne bild_waehlen_richtung
bild_waehlen_boden: lda py
        and #15
        bne bild_waehlen_sprung
        lda vy+1
        bne bild_waehlen_sprung
        lda taste
        and #IN_LEFT | IN_RIGHT
        beq bild_waehlen_steht
        lda schritt
        lsr
        lsr
        and #3
        tax
        lda laufbild,x
        bne bild_waehlen_richtung
bild_waehlen_steht: lda #0
        beq bild_waehlen_richtung
bild_waehlen_sprung:
        lda #4
bild_waehlen_richtung:
        ldx links
        beq bild_waehlen_r
        clc
        adc #7
bild_waehlen_r:     rts
laufbild: .byte 1, 2, 3, 2

; Runs as VIEW_IRQ_USER once per frame below the window; vz_sx is the position shown by the next frame
sprites_setzen:
        sec
        lda spr_x
        sbc vz_sx
        tax
        lda spr_x+1
        sbc vz_sx+1
        tay
        txa
        clc
        adc #VIEW_SPRITE_X
        sta $d000
        sta $d002
        tya
        adc #0
        and #1
        beq sprites_setzen_hi
        lda #%00000011
sprites_setzen_hi:    sta $d010
        lda spr_y
        sta $d001
        sta $d003
        lda spr_bild
        clc
        adc #HELD_PTR
        view_sprite_ptr 1
        clc
        adc #14
        view_sprite_ptr 0
        rts

; ---------------------------------------------------------------- Map under the figure
; A = distance from the left edge of the figure, Y = height in the map -> A = properties, X = tile
fuehlen:
        clc
        adc px
        sta tmp
        lda px+1
        adc #0
        sta tmp+1
        sec
        lda tmp
        sbc vz_x
        pha
        lda tmp+1
        sbc vz_x+1
        tax
        pla
        jmp view_prop                   ; point in the window; the map starts at the top, Y applies unchanged

; Z = 0 if the figure can stand here
steht:  lda py
        and #15
        bne steht_nein
        ldy py
        lda #8
        jsr fuehlen
        and #P_SOLID
        bne steht_ja
        ldy py
        lda #16
        jsr fuehlen
        and #P_SOLID
        bne steht_ja
        jsr leiter_unten                ; on top of a ladder
        beq steht_nein
        jsr leiter_oben
        bne steht_nein
steht_ja:    lda #1
        rts
steht_nein:  lda #0
        rts

leiter_oben:                            ; Z = 0: a ladder leads up from here
        ldy py
        dey
        lda #12
        jsr fuehlen
        and #P_LEITER
        rts
leiter_unten:                           ; Z = 0: there is a ladder under the feet
        ldy py
        lda #12
        jsr fuehlen
        and #P_LEITER
        rts

; ---------------------------------------------------------------- Movement
bewegen:
        lda klettert
        bne kletternd
        lda taste
        and #IN_UP
        beq bewegen_runter
        jsr leiter_oben
        bne an_die_leiter
bewegen_runter:
        lda taste
        and #IN_DOWN
        beq laufen
        jsr steht
        beq laufen
        jsr leiter_unten
        beq laufen
an_die_leiter:                          ; stand centred in front of the ladder
        lda px
        clc
        adc #12
        and #$f0
        sta px
        lda px+1
        adc #0
        sta px+1
        sec
        lda px
        sbc #4
        sta px
        lda px+1
        sbc #0
        sta px+1
        lda #1
        sta klettert
        lda #0
        sta vy
        sta vy+1
        rts

kletternd:
        lda taste
        and #IN_UP
        beq kletternd_ab
        jsr leiter_oben
        beq kletternd_los
        dec py
        rts
kletternd_ab:    lda taste
        and #IN_DOWN
        beq kletternd_seit
        jsr leiter_unten
        beq kletternd_los
        inc py
        rts
kletternd_seit:  lda taste
        and #IN_LEFT | IN_RIGHT
        beq kletternd_ende
        jsr steht
        beq kletternd_ende
kletternd_los:   lda #0
        sta klettert
kletternd_ende:  rts

laufen:
        lda taste
        and #IN_LEFT
        beq laufen_r
        lda #1
        sta links
        sec
        lda px
        sbc #TEMPO
        sta px
        lda px+1
        sbc #0
        sta px+1
        bcs laufen_ging
        lda #0
        sta px
        sta px+1
        beq laufen_ging
laufen_r:     lda taste
        and #IN_RIGHT
        beq fallen
        lda #0
        sta links
        clc
        lda px
        adc #TEMPO
        sta px
        lda px+1
        adc #0
        sta px+1
        lda px
        cmp #<(KARTE_BREIT - 24)
        lda px+1
        sbc #>(KARTE_BREIT - 24)
        bcc laufen_ging
        lda #<(KARTE_BREIT - 24)
        sta px
        lda #>(KARTE_BREIT - 24)
        sta px+1
laufen_ging:  inc schritt

fallen:
        lda vy+1
        bmi fallen_fliegt                     ; upwards
        jsr steht
        beq fallen_fliegt
        lda #0                          ; firm footing
        sta vy
        sta vy+1
        sta pyf
        jsr sicherer_stand              ; after a fall the game continues from here
        lda taste
        and #IN_FIRE
        beq fallen_ende
        lda #<($10000 - SPRUNG)
        sta vy
        lda #>($10000 - SPRUNG)
        sta vy+1
        lda #$30
        jsr pieps
fallen_fliegt:
        clc
        lda vy
        adc #SCHWERE
        sta vy
        lda vy+1
        adc #0
        sta vy+1
        bmi fallen_hoch
        cmp #4
        bcc fallen_runter
        lda #4                          ; limit the falling speed
        sta vy+1
        lda #0
        sta vy
fallen_runter:
        clc
        lda pyf
        adc vy
        sta pyf
        lda vy+1
        adc #0                          ; whole pixels in this pass
        beq fallen_ende
        sta schritte
fallen_einer: inc py
        jsr steht
        bne fallen_ende                       ; landed
        dec schritte
        bne fallen_einer
        lda py
        cmp #172                        ; fell into the pit
        bcc fallen_ende
        jmp sturz
fallen_hoch:  clc
        lda pyf
        adc vy
        sta pyf
        lda py
        adc vy+1
        sta py
fallen_ende:  rts
schritte: .byte 0

; Remember the place if both feet are on firm ground (not just one at the edge)
sicherer_stand:
        ldy py
        lda #4
        jsr fuehlen
        and #P_SOLID
        beq sicherer_stand_nein
        ldy py
        lda #20
        jsr fuehlen
        and #P_SOLID
        beq sicherer_stand_nein
        lda px
        sta sicher
        lda px+1
        sta sicher+1
        lda py
        sta sicher_y
sicherer_stand_nein:
        rts

sturz:  lda sicher
        sta px
        lda sicher+1
        sta px+1
        lda sicher_y
        sta py
        lda #0
        sta vy
        sta vy+1
        lda #$08
        jsr pieps
        jmp ansicht_setzen

; ---------------------------------------------------------------- Coins and goal
muenze_pruefen:
        lda py
        sec
        sbc #10
        bcc muenze_pruefen_nein
        tay
        lda #12
        jsr fuehlen
        cpx #T_MUENZE
        bne muenze_pruefen_nein
        ldx rest
        dex
        stx rest
        lda vz_tx                       ; remember the place (for the next game)
        sta m_x_lo,x
        lda vz_tx+1
        sta m_x_hi,x
        lda vz_ty
        sta m_y,x
        lda #0
        jsr view_put                    ; empty the tile, in the map and on the screen
        sed
        lda punkte
        clc
        adc #1
        sta punkte
        cld
        lda #$60
        jsr pieps
        jmp punkte_zeigen
muenze_pruefen_nein:  rts

muenzen_zurueck:
        ldx rest
muenzen_zurueck_l:     cpx #MUENZEN
        bcs muenzen_zurueck_ende
        stx zaehler
        lda m_x_lo,x
        sta vz_tx
        lda m_x_hi,x
        sta vz_tx+1
        lda m_y,x
        sta vz_ty
        lda #0
        sta vz_ty+1
        lda #T_MUENZE
        jsr view_put
        ldx zaehler
        inx
        bne muenzen_zurueck_l
muenzen_zurueck_ende:  rts
zaehler: .byte 0

punkte_zeigen:
        lda punkte
        lsr
        lsr
        lsr
        lsr
        clc
        adc #ZIFFER0
        sta BILDSCHIRM + PUNKTE_SPALTE
        lda punkte
        and #15
        clc
        adc #ZIFFER0
        sta BILDSCHIRM + PUNKTE_SPALTE + 1
        rts

ziel_pruefen:
        lda px
        cmp #<ZIEL
        lda px+1
        sbc #>ZIEL
        bcc ziel_pruefen_nein
        jsr steht
        beq ziel_pruefen_nein
        lda #1
        sta fertig
        ldx #39
ziel_pruefen_t:     lda rest
        beq ziel_pruefen_alle
        lda t_ziel,x
        bne ziel_pruefen_s
        beq ziel_pruefen_s
ziel_pruefen_alle:  lda t_alle,x
ziel_pruefen_s:     sta BILDSCHIRM + 22 * 40,x
        dex
        bpl ziel_pruefen_t
        lda #$70
        jsr pieps
ziel_pruefen_nein:  rts

; ---------------------------------------------------------------- Sound (a short tone)
pieps:  sta $d401
        lda #$11                        ; triangle, gate on
        sta $d404
        lda #6
        sta ton
        rts
klang:  lda ton
        beq klang_aus
        dec ton
        bne klang_aus
        lda #$10
        sta $d404
klang_aus:   rts

; ---------------------------------------------------------------- Texts (graphics/schrift.tbl: font from the character set)
.const ZIFFER0       = 110              ; character "0" in the character set
.const PUNKTE_SPALTE = 32
.encoding "graphics/schrift.tbl"
t_kopf:   .text " COIN PATH              COINS   00/30   "
t_hilfe1: .text "  JOYSTICK PORT 2 - FIRE TO JUMP        "
t_hilfe2: .text "  COLLECT COINS AND RUN TO THE FLAG!    "
t_ziel:   .text "  GOAL! FIRE: PLAY AGAIN                "
t_alle:   .text "  ALL 30 COINS - WELL DONE!      FIRE   "
.assert * - t_alle == 40

m_x_lo: .fill MUENZEN, 0
m_x_hi: .fill MUENZEN, 0
m_y:    .fill MUENZEN, 0

        tiles_runtime
        scroll_runtime
