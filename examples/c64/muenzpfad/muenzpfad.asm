; =====================================================================================================================
; Münzpfad - ein kleines Spiel mit einer Karte, die waagerecht scrollt
; =====================================================================================================================
; Die Karte (graphics/level.vcscreen) ist 160 x 10 Tiles groß, also 8 Bildschirme breit.  Die Scrollbibliothek
; <c64/scroll.asm> zeigt davon ein Fenster; darüber steht fest der Punktestand, darunter die Anleitung.
; Die Figur bleibt in der Bildmitte.  Boden, Stege und Leitern kommen aus den Eigenschaften der Tiles (solid, ladder),
; Münzen verschwinden beim Einsammeln aus der Karte.
;
; Steuerung: Joystick in Port 2 (links, rechts, hoch und runter an Leitern, Feuer springt).
; Ersatz über die Tastatur: Z links, X rechts, Q hoch, A runter, Leertaste springt.
;
; Aufbau einer Runde der Hauptschleife (die Reihenfolge ist wichtig):
;   1. view_wait    auf den richtigen Moment im Bild warten
;   2. Kamera       scroll_x schiebt das Fenster zur Figur
;   3. view_update  Fein-Register setzen und bei Bedarf den Bildschirm nachziehen
;   4. Spiel        Eingabe, Bewegung, Münzen für die nächste Runde
; Die Sprites setzt der Interrupt unter dem Bild (VIEW_IRQ_USER), passend zum gezeigten Ausschnitt.
; =====================================================================================================================

.const SCROLL_COLOR  = SCROLL_KACHEL    ; Farbe je Tile
.const VIEW_IRQ_USER = sprites_setzen
.const IN_ZP         = $02              ; die Vorgabe der Eingabe-Bibliothek läge in der Zeropage-Gruppe der Tiles

#include <c64/tiles.asm>
#include <c64/scroll.asm>

.const BILDSCHIRM = $0400
.const FARBE      = $d800
.const TEMPO      = 2                   ; Punkte je Runde
.const SPRUNG     = $0480               ; Anfangsgeschwindigkeit nach oben (8.8)
.const SCHWERE    = $0040
.const MUENZEN    = 30
.const T_MUENZE   = 11                  ; Tile-Nummer im Satz hg
.const KARTE_BREIT = 160 * 16           ; Punkte
.const ZIEL       = 156 * 16 - 8
.const HELD_PTR   = $a0                 ; $2800 / 64; dahinter 14 Bilder Umriss
.const P_SOLID    = 1                   ; Eigenschaftenbits des Satzes
.const P_LEITER   = 2

; ---- Zeropage (die Bibliothek nutzt $22-$29 und $f7-$fe; nach BASIC kehrt das Spiel nicht zurück)
.const px      = $2a                    ; 16 Bit: linke Kante der Figur in der Karte
.const py      = $2c                    ; Fußpunkt
.const pyf     = $2d                    ; Nachkomma dazu
.const vy      = $2e                    ; 16 Bit, 8.8
.const klettert = $30
.const links   = $31                    ; Blickrichtung
.const schritt = $32                    ; Zähler für die Laufbilder
.const punkte  = $33                    ; BCD
.const rest    = $34                    ; fehlende Münzen
.const sicher  = $35                    ; 16 Bit: letzter fester Stand (x)
.const sicher_y = $37
.const taste   = $38                    ; Eingabemaske dieser Runde
.const ton     = $39
.const fertig  = $3a
.const tmp     = $3b                    ; 2 Byte
.const spr_x   = $3d                    ; 16 Bit: Position für den Sprite-Interrupt
.const spr_y   = $3f
.const spr_bild = $40

.basicstub start

; ---------------------------------------------------------------- Daten an festen Adressen (der VIC sieht $0000-$3fff)
.org $1000                              ; die Karte liest und ändert nur der Prozessor
.include "graphics/level.vcscreen"
.org $2000 - 126                        ; davor liegen die Tabellen des Satzes (6 x 21 Byte)
.include "graphics/hg.vctiles"
.assert hg_chars == $2000
.org $2800
.include "graphics/hero_base.vcsprite"
.include "graphics/hero_over.vcsprite"
.assert hero_over == $2b80

#include <c64/input.asm>             ; erzeugt Code, deshalb erst hinter den Adressen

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
        lda #$18                        ; Bildschirm $0400, Zeichensatz $2000
        sta $d018
        lda $d016
        ora #$10                        ; Mehrfarbmodus (vor view_init, die Bibliothek merkt ihn sich)
        sta $d016
        ldx #0                          ; Bildschirm leeren, Textfarbe schwarz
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
        lda #0                          ; Klang: Stimme 1
        ldx #24
start_sid:   sta $d400,x
        dex
        bpl start_sid
        sta ton
        lda #15
        sta $d418
        lda #$09
        sta $d405
        ; Sprites: 0 = Umriss (hires), 1 = Figur (mehrfarbig)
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

; ---------------------------------------------------------------- Hauptschleife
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
        lda taste                       ; Ziel erreicht: Feuer beginnt von vorn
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

; Fenster an die Figur springen (Start und nach einem Sturz)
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
        jsr view_jump                   ; begrenzt auf die Karte
        jmp sprite_merken

; Die Figur soll bei x = 140 im Fenster stehen; höchstens TEMPO Punkte je Runde nachführen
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

; A = Bildnummer: 0 stehen, 1-3 laufen, 4 springen, 5-6 klettern; +7 = nach links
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

; Läuft als VIEW_IRQ_USER einmal je Bild unter dem Fenster; vz_sx ist die Position, die das nächste Bild zeigt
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

; ---------------------------------------------------------------- Karte unter der Figur
; A = Abstand von der linken Kante der Figur, Y = Höhe in der Karte -> A = Eigenschaften, X = Tile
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
        jmp view_prop                   ; Punkt im Fenster; die Karte beginnt oben, Y gilt unverändert

; Z = 0, wenn die Figur hier stehen kann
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
        jsr leiter_unten                ; oben auf einer Leiter
        beq steht_nein
        jsr leiter_oben
        bne steht_nein
steht_ja:    lda #1
        rts
steht_nein:  lda #0
        rts

leiter_oben:                            ; Z = 0: eine Leiter führt von hier nach oben
        ldy py
        dey
        lda #12
        jsr fuehlen
        and #P_LEITER
        rts
leiter_unten:                           ; Z = 0: unter den Füßen ist eine Leiter
        ldy py
        lda #12
        jsr fuehlen
        and #P_LEITER
        rts

; ---------------------------------------------------------------- Bewegung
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
an_die_leiter:                          ; mittig vor die Leiter stellen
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
        bmi fallen_fliegt                     ; aufwärts
        jsr steht
        beq fallen_fliegt
        lda #0                          ; fester Stand
        sta vy
        sta vy+1
        sta pyf
        jsr sicherer_stand              ; nach einem Sturz geht es von hier weiter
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
        lda #4                          ; Fallgeschwindigkeit begrenzen
        sta vy+1
        lda #0
        sta vy
fallen_runter:
        clc
        lda pyf
        adc vy
        sta pyf
        lda vy+1
        adc #0                          ; ganze Punkte in dieser Runde
        beq fallen_ende
        sta schritte
fallen_einer: inc py
        jsr steht
        bne fallen_ende                       ; gelandet
        dec schritte
        bne fallen_einer
        lda py
        cmp #172                        ; ins Loch gefallen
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

; Die Stelle merken, wenn beide Füße festen Boden haben (nicht nur einer an der Kante)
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

; ---------------------------------------------------------------- Münzen und Ziel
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
        lda vz_tx                       ; Ort merken (für das nächste Spiel)
        sta m_x_lo,x
        lda vz_tx+1
        sta m_x_hi,x
        lda vz_ty
        sta m_y,x
        lda #0
        jsr view_put                    ; Tile leeren, in der Karte und am Bildschirm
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

; ---------------------------------------------------------------- Klang (ein kurzer Ton)
pieps:  sta $d401
        lda #$11                        ; Dreieck, Gate an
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

; ---------------------------------------------------------------- Texte (graphics/schrift.tbl: Schrift aus dem Zeichensatz)
.const ZIFFER0       = 110              ; Zeichen "0" im Zeichensatz
.const PUNKTE_SPALTE = 32
.encoding "graphics/schrift.tbl"
t_kopf:   .text " MUENZPFAD              MUENZEN 00/30   "
t_hilfe1: .text "  JOYSTICK PORT 2 - FEUER SPRINGT       "
t_hilfe2: .text "  SAMMLE MUENZEN UND LAUF ZUR FAHNE!    "
t_ziel:   .text "  IM ZIEL! FEUER: NOCH EINMAL           "
t_alle:   .text "  ALLE 30 MUENZEN - GESCHAFFT!  FEUER   "
.assert * - t_alle == 40

m_x_lo: .fill MUENZEN, 0
m_x_hi: .fill MUENZEN, 0
m_y:    .fill MUENZEN, 0

        tiles_runtime
        scroll_runtime
