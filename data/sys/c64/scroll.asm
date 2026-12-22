// SPDX-License-Identifier: MIT-0
// Scrollbibliothek für den C64: ein Fenster auf eine Karte, die größer ist als der Bildschirm.  Einbinden:
//
//   #include <c64/tiles.asm>
//   #include <c64/scroll.asm>
//
// Sie nutzt Kachelsatz, Screen-Bank und Karte der Tile-Bibliothek (tiles_use, screen_select).
//
// ---------------------------------------------------------------- Aufrufe
//           tiles_use ...                 ; wie bisher (erzeugt der Export)
//           screen_select 0
//           view_init 1, 0, 40, 24        ; Fenster ab Bildzeile 1, Spalte 0, 40 x 24 Zeichen (Konstanten)
//           view_set 0, 0                 ; an eine Kartenposition springen (Punkte, links oben) und zeichnen
//   loop:   jsr view_wait                 ; auf den richtigen Moment im Bild warten
//           lda #1
//           jsr scroll_x                  ; A = Punkte mit Vorzeichen (-8 .. 8)
//           jsr view_update               ; Fein-Register setzen, bei Überlauf um eine Zelle nachziehen
//           jmp loop
//           tiles_runtime
//           scroll_runtime                ; EINMAL, hinter dem Programm
//
//   view_init zeile, spalte, breite, höhe   Fenster festlegen und den Raster-Interrupt einschalten (ein Fenster je Programm)
//   view_set x, y                           an die Kartenposition (x, y) in Punkten springen und neu zeichnen (dauert mehrere Bilder)
//   jsr view_jump                           wie view_set, Position steht in vz_x / vz_y (je 16 Bit)
//   jsr view_wait                           holt die nächsten Kartenränder vorab und wartet, bis der Elektronenstrahl die erste
//                                           Zeilengruppe des Fensters gezeichnet hat (sofort zurück, wenn das seit dem
//                                           letzten Aufruf schon geschehen ist)
//   jsr scroll_x / jsr scroll_y             Position um A Punkte verschieben; am Kartenrand wird angehalten (Carry = 1)
//   jsr view_update                         je Schleifendurchlauf einmal, direkt nach view_wait und den scroll-Aufrufen
//   jsr view_cell                           Punkt im Fenster (A = x low, X = x high, Y = y) -> Kartenzelle vz_cell_x/_y und
//                                           Kachel vz_tx/vz_ty; Carry = 1: außerhalb der Karte
//   jsr view_prop                           wie view_cell, dazu A = Eigenschaftenbyte, X = Kachelnummer (außerhalb: beide 0)
//   jsr view_put                            A = Kachelnummer: Kachel vz_tx/vz_ty in der Karte ändern und sichtbar nachzeichnen
//   view_sprite_ptr nr                      Sprite-Zeiger A für Sprite nr setzen (mit SCROLL_BUFFER in beide Bildschirme)
//   jsr view_off                            Interrupt abschalten, Register wiederherstellen
//
// Position: vz_x / vz_y sind die Kartenpunkte links oben im SICHTBAREN Fenster.  view_init setzt die Konstanten VIEW_WIDTH und
// VIEW_HEIGHT (sichtbare Punkte; mit SCROLL_Y sind es höhe * 8 - 11, bei zeile = 0 höhe * 8 - 8), VIEW_SPRITE_X und VIEW_SPRITE_Y (Sprite-Koordinaten des Fensterpunkts 0, 0).
//
// ---------------------------------------------------------------- Schalter (vor dem Einbinden setzen, oder -D NAME=wert)
//   SCROLL_X=1         waagerecht (Vorgabe 1).  Nur eingebaute Richtungen kosten Platz.
//   SCROLL_Y=0         senkrecht (Vorgabe 0).  Verlangt: das Fenster reicht bis zur letzten Bildzeile (zeile + höhe = 25).
//   SCROLL_COLOR       SCROLL_FEST (Vorgabe): eine Farbe für das ganze Fenster (VIEW_COLOR), Vielfalt aus dem Mehrfarbmodus.
//                      SCROLL_KACHEL: Farbe je Kachel; der Farbspeicher wird beim Grobschritt mitkopiert.  Ohne SCROLL_BUFFER
//                      kostet das mehr als ein Bild Rechenzeit: nur waagerecht geht es dann in voller Höhe, mit SCROLL_Y
//                      höchstens 18 Zeilen.  Mit SCROLL_BUFFER geht es in voller Höhe in alle Richtungen.
//   VIEW_COLOR=1       Farb-RAM-Wert für SCROLL_FEST (8-15: Mehrfarbzeichen)
//   SCROLL_BUFFER=adr  zweiter Bildschirmspeicher (gleiche VIC-Bank, durch $0400 teilbar, 1 KB frei halten): der Grobschritt
//                      wird unsichtbar in den anderen Speicher kopiert und dann umgeschaltet.  Mit SCROLL_KACHEL baut view_wait
//                      den verdeckten Speicher schon in den Bildern davor auf (vorhergesagt aus der letzten Bewegung), und beim
//                      Grobschritt wird nur noch der Farbspeicher hinter dem Elektronenstrahl kopiert.  Die Bibliothek braucht
//                      dann mit allen Richtungen rund 12 KB.
//   SCROLL_ZP=adr      Zeropage-Gruppe, 8 Byte, Standard $22 (BASIC-Zwischenspeicher; nicht nutzen, wenn du nach BASIC zurückkehrst)
//   VIEW_IRQ_USER      Label einer Routine, die je Bild einmal unter dem Fenster läuft (Musik); Register brauchen nicht gesichert
//                      zu werden.  Mit -D geht das nicht, das Label definierst du im Programm (.const VIEW_IRQ_USER = musik).
//
// ---------------------------------------------------------------- Wie gescrollt wird
// Die Fein-Scroll-Register ($D016 Bit 0-2, $D011 Bit 0-2) schieben bis 7 Punkte; der Rand wird mit 38 Spalten bzw. 24 Zeilen
// verdeckt.  Danach wird der Bildschirmspeicher (und bei SCROLL_KACHEL der Farbspeicher) um eine Zelle verschoben und die neue
// Spalte oder Zeile aus der Karte ergänzt.  view_update kopiert in Zeilengruppen HINTER dem Elektronenstrahl her; deshalb
// gehört view_wait direkt davor, und zwischen beiden darf nur wenig Rechenzeit liegen.  Ohne SCROLL_BUFFER wartet view_update
// vor einem Grobschritt notfalls auf das nächste Bild.
// Rechenzeit je view_update (PAL, 19656 Takte je Bild; gemessen): ohne Grobschritt rund 300 Takte; Grobschritt mit SCROLL_FEST
// bei 24 Zeilen rund 13000 (waagerecht) bis 20000 (schräg), mit SCROLL_KACHEL ohne SCROLL_BUFFER mehr als ein Bild.  Zahl der
// Punkte je Bild entsprechend wählen: ein Grobschritt fällt alle 8 Punkte an.
// SCROLL_KACHEL mit SCROLL_BUFFER (gemessen in VICE, PAL und NTSC, 25 Zeilen, schräg): Aufbau des verdeckten Bildschirms
// rund 12000 Takte in den Bildern davor, Farbkopie rund 12000 Takte samt Warten auf den Strahl im Bild des Grobschritts.
// Ohne stehendes Bild liefen waagerecht und senkrecht bis 4 Punkte je Bild (PAL und NTSC) und schräg auf PAL bis 4 Punkte,
// wenn x und y die Zellgrenze gleichzeitig überschreiten.  Je Grobschritt bleibt ein Bild stehen (ohne Zerreißen) auf NTSC,
// wenn x und y gleichzeitig wechseln, und immer dann, wenn die Bewegung anders weitergeht als vorhergesagt oder zwei
// Grobschritte ohne Pause aufeinander folgen (schräg mit 4 Punkten und versetzten Zellgrenzen).
// Liegt über dem Fenster eine feste Zeile (zeile > 0, z. B. Punktestand), schaltet ein Raster-Interrupt die Fein-Register
// am oberen Fensterrand um.  Bei SCROLL_Y bleibt dort zusätzlich ein schwarzer Trennstreifen von 7 Rasterzeilen.
// Bei einem Fenster, das schmaler ist als der Bildschirm, verschieben sich beim Fein-Scrollen auch die Zeichen neben dem
// Fenster (bis 7 Punkte): dort sollte nur Hintergrund stehen.
//
// Interrupt: view_init hängt sich an den KERNAL-Vektor $0314 und schaltet den CIA-1-Zeitgeber ab (keine Tastaturabfrage des
// KERNAL, also kein GETIN; Joystick und eigene Tastaturabfrage über die CIA funktionieren).  view_off stellt alles wieder her.
// Mit fester Zeile und SCROLL_Y: liegen mehrere Sprites auf der Höhe der Fensteroberkante, kann je eine Rasterzeile am Anfang
// und am Ende des Trennstreifens stellenweise falsch erscheinen; mit allen 8 auf einer Höhe kann bei SCROLL_KACHEL mit
// SCROLL_BUFFER auch die feste Zeile für ein Bild fehlen.
// Grenzen: Karte ohne 16-Bit-Kachelindex, zeilenweise, planar (Vorgabe des Exports), bis 4096 Zellen je Richtung (Speicher).
// Freie Zellen (Patches) der Screen-Bank werden beim Scrollen nicht gezeigt.  Gemessen in VICE (PAL; SCROLL_KACHEL mit
// SCROLL_BUFFER auch NTSC), an echtem Gerät nicht geprüft.  Die Verfahren ohne SCROLL_BUFFER sind für PAL ausgelegt: auf NTSC
// kann bei ihnen vereinzelt ein Bild zerreißen.

.ifndef TILE_COLS
.error "SCROLL: erst <c64/tiles.asm> einbinden"
.endif

// ---- Voreinstellungen
.const SCROLL_FEST = 0
.const SCROLL_KACHEL = 1
.ifndef SCROLL_X
.const SCROLL_X = 1
.endif
.ifndef SCROLL_Y
.const SCROLL_Y = 0
.endif
.ifndef SCROLL_COLOR
.const SCROLL_COLOR = SCROLL_FEST
.endif
.ifndef VIEW_COLOR
.const VIEW_COLOR = 1
.endif
.ifndef SCROLL_ZP
.const SCROLL_ZP = $22
.endif

// ---- Zeropage (8 Byte)
.const vz_mp = SCROLL_ZP          ; Zeiger in die Karte
.const vz_ct = SCROLL_ZP + 2      ; Zeiger auf die Zeichentabelle der Zelle
.const vz_sp = SCROLL_ZP + 4      ; Zeiger in den Bildschirm
.const vz_tt = SCROLL_ZP + 6      ; 16-Bit-Zwischenwert

// ---- Fenster (setzt view_init)
.var VIEW_ROW = 0
.var VIEW_COL = 0
.var VIEW_W = 40
.var VIEW_H = 25
.var VIEW_WIDTH = 0
.var VIEW_HEIGHT = 0
.var VIEW_SPRITE_X = 0
.var VIEW_SPRITE_Y = 0

.macro view_init(zeile, spalte, breite, hoehe)
        .set VIEW_ROW = zeile
        .set VIEW_COL = spalte
        .set VIEW_W = breite
        .set VIEW_H = hoehe
        .set VIEW_WIDTH = (breite) * 8 - SCROLL_X * 16
        .if SCROLL_Y
        .if (zeile) == 0
        .set VIEW_HEIGHT = (hoehe) * 8 - 8
        .set VIEW_SPRITE_Y = 54
        .else
        .set VIEW_HEIGHT = (hoehe) * 8 - 11
        .set VIEW_SPRITE_Y = 57 + 8 * (zeile)
        .endif
        .else
        .set VIEW_HEIGHT = (hoehe) * 8
        .set VIEW_SPRITE_Y = 50 + 8 * (zeile)
        .endif
        .set VIEW_SPRITE_X = 24 + 8 * (spalte) + 7 * SCROLL_X
        jsr view_init_rt
.endmacro

.macro view_set(x, y)
        lda #<(x)
        sta vz_x
        lda #>(x)
        sta vz_x+1
        lda #<(y)
        sta vz_y
        lda #>(y)
        sta vz_y+1
        jsr view_jump
.endmacro

.macro view_sprite_ptr(nr)
        sta TILE_SCREEN + $3f8 + (nr)
.ifdef SCROLL_BUFFER
        sta SCROLL_BUFFER + $3f8 + (nr)
.endif
.endmacro

// ---------------------------------------------------------------- Hilfsmakros
// A/X = Wert (16 Bit) ab adr um 3 Bit nach rechts: Punkte -> Zellen, Ergebnis in vz_tt
.macro vz_px2cell(adr)
        lda adr+1
        sta vz_tt+1
        lda adr
        lsr vz_tt+1
        ror
        lsr vz_tt+1
        ror
        lsr vz_tt+1
        ror
        sta vz_tt
.endmacro

// vz_tt = vz_tt / teiler (Konstante 1..16), A = Rest
.macro vz_divc(teiler)
        .if teiler == 1
        lda #0
        .elseif teiler == 2
        lda vz_tt
        and #1
        lsr vz_tt+1
        ror vz_tt
        .elseif teiler == 4
        lda vz_tt
        and #3
        lsr vz_tt+1
        ror vz_tt
        lsr vz_tt+1
        ror vz_tt
        .elseif teiler == 8
        lda vz_tt
        and #7
        lsr vz_tt+1
        ror vz_tt
        lsr vz_tt+1
        ror vz_tt
        lsr vz_tt+1
        ror vz_tt
        .else
        lda #teiler
        jsr vz_div
        .endif
.endmacro

// Zeilengruppe g der Kopie um (dx, dy) Zellen (Inhalt wandert nach -dx, -dy): src -> dst.  inpl = 1: Ziel ist die Quelle.
.macro vz_group(dx, dy, src, dst, g, save, inpl)
        .var ga = (g) * vz_grp
        .var gb = ga + vz_grp
        .if gb > VIEW_H
        .set gb = VIEW_H
        .endif
        .var lo = ga
        .var hi = gb
        .if (dy) < 0 && lo == 0
        .set lo = 1
        .endif
        .if (dy) > 0 && hi == VIEW_H
        .set hi = VIEW_H - 1
        .endif
        .var sofs = 0
        .var dofs = 0
        .var n = VIEW_W
        .if (dx) > 0
        .set sofs = 1
        .set n = VIEW_W - 1
        .elseif (dx) < 0
        .set dofs = 1
        .set n = VIEW_W - 1
        .endif
        // Kopie nach unten an Ort und Stelle: die letzte Zeile dieser Gruppe für die nächste merken
        .if (inpl) && (dy) < 0 && gb < VIEW_H
        ldx #VIEW_W - 1
@sv:    lda src + 40 * (VIEW_ROW + gb - 1) + VIEW_COL,x
        sta save + ((g) & 1) * 40,x
        dex
        bpl @sv
        .endif
        .if hi > lo
        .var r = 0
        .if (dx) >= 0
        ldx #0
        .else
        ldx #n - 1
        .endif
@l:     .repeat hi - lo, i
        .if (dy) < 0
        .set r = hi - 1 - i
        .else
        .set r = lo + i
        .endif
        .if (inpl) && (dy) < 0 && r == ga && ga > 0
        lda save + (((g) - 1) & 1) * 40 + sofs,x
        .else
        lda src + 40 * (VIEW_ROW + r + (dy)) + VIEW_COL + sofs,x
        .endif
        sta dst + 40 * (VIEW_ROW + r) + VIEW_COL + dofs,x
        .endrepeat
        .if (dx) >= 0
        inx
        cpx #n
        bne @l
        .else
        dex
        bpl @l
        .endif
        .endif
.endmacro

// Neue Spalte (Zeilen der Gruppe g) und neue Zeile (nur in der passenden Gruppe) nach dst schreiben
.macro vz_edges(dx, dy, dst, g, colbuf, rowbuf)
        .var ea = (g) * vz_grp
        .var eb = ea + vz_grp
        .if eb > VIEW_H
        .set eb = VIEW_H
        .endif
        .var spo = 0
        .if (dx) > 0
        .set spo = VIEW_W - 1
        .endif
        .if (dx) != 0
        .var r = 0
        .repeat eb - ea, i
        .set r = ea + i
        .if !(((dy) > 0 && r == VIEW_H - 1) || ((dy) < 0 && r == 0))
        lda colbuf + r
        sta dst + 40 * (VIEW_ROW + r) + VIEW_COL + spo
        .endif
        .endrepeat
        .endif
        .if ((dy) > 0 && eb == VIEW_H) || ((dy) < 0 && ea == 0)
        .var zr = 0
        .if (dy) > 0
        .set zr = VIEW_H - 1
        .endif
        ldx #VIEW_W - 1
@rz:    lda rowbuf,x
        sta dst + 40 * (VIEW_ROW + zr) + VIEW_COL,x
        dex
        bpl @rz
        .endif
.endmacro

// Eine komplette Kopie um (dx, dy): Bildschirm (und bei SCROLL_KACHEL Farbe) in Zeilengruppen
.macro vz_body(dx, dy, src, dst, inpl)
        .for g = 0, g < vz_ngrp, g += 1
        vz_group dx, dy, src, dst, g, vz_save, inpl
        .if SCROLL_COLOR == SCROLL_KACHEL && vz_bufk == 0
        vz_group dx, dy, TILE_COLORRAM, TILE_COLORRAM, g, vz_savec, 1
        vz_edges dx, dy, TILE_COLORRAM, g, vz_ecc, vz_erc
        .endif
        vz_edges dx, dy, dst, g, vz_ec, vz_er
        .endfor
        rts
.endmacro

// Sprungverteiler und die bis zu acht Richtungen; X = (dy + 1) * 3 + (dx + 1)
.macro vz_set(src, dst, inpl)
        lda @tlo,x
        sta vz_tt
        lda @thi,x
        sta vz_tt+1
        jmp (vz_tt)
@tlo:   .byte <@c0, <@c1, <@c2, <@c3, <@c4, <@c5, <@c6, <@c7, <@c8
@thi:   .byte >@c0, >@c1, >@c2, >@c3, >@c4, >@c5, >@c6, >@c7, >@c8
@c0:    .if SCROLL_X && SCROLL_Y
        vz_body -1, -1, src, dst, inpl
        .endif
@c1:    .if SCROLL_Y
        vz_body 0, -1, src, dst, inpl
        .endif
@c2:    .if SCROLL_X && SCROLL_Y
        vz_body 1, -1, src, dst, inpl
        .endif
@c3:    .if SCROLL_X
        vz_body -1, 0, src, dst, inpl
        .endif
@c4:    rts
@c5:    .if SCROLL_X
        vz_body 1, 0, src, dst, inpl
        .endif
@c6:    .if SCROLL_X && SCROLL_Y
        vz_body -1, 1, src, dst, inpl
        .endif
@c7:    .if SCROLL_Y
        vz_body 0, 1, src, dst, inpl
        .endif
@c8:    .if SCROLL_X && SCROLL_Y
        vz_body 1, 1, src, dst, inpl
        .endif
.endmacro

// Farbe mit SCROLL_BUFFER: auf den Strahl warten, bis er die Zeilen der Gruppe g gelesen hat (Badline der letzten Zeile).
// Liegt der Strahl schon wieder über der Gruppe, hat das nächste Bild begonnen: sofort weiter.
.macro vz_beam(g)
        .var ga = (g) * vz_grp
        .var gb = ga + vz_grp
        .if gb > VIEW_H
        .set gb = VIEW_H
        .endif
        .var vz_ziel = vz_zofs + 8 * (VIEW_ROW + gb)
        .if vz_ziel > 251
        .set vz_ziel = 251
        .endif
@w:     bit $d011
        bmi @ok
        lda $d012
        .if (g) > 0
        cmp #51 + 8 * (VIEW_ROW + ga)
        bcc @ok
        .endif
        cmp #vz_ziel
        bcc @w
@ok:
.endmacro

// Farbspeicher um (dx, dy) an Ort und Stelle verschieben, Gruppe für Gruppe hinter dem Strahl
.macro vz_cbody(dx, dy)
        .for g = 0, g < vz_ngrp, g += 1
        vz_beam g
        vz_group dx, dy, TILE_COLORRAM, TILE_COLORRAM, g, vz_savec, 1
        vz_edges dx, dy, TILE_COLORRAM, g, vz_ecc, vz_erc
        .endfor
        rts
.endmacro

.macro vz_cset()
        lda @tlo,x
        sta vz_tt
        lda @thi,x
        sta vz_tt+1
        jmp (vz_tt)
@tlo:   .byte <@c0, <@c1, <@c2, <@c3, <@c4, <@c5, <@c6, <@c7, <@c8
@thi:   .byte >@c0, >@c1, >@c2, >@c3, >@c4, >@c5, >@c6, >@c7, >@c8
@c0:    .if SCROLL_X && SCROLL_Y
        vz_cbody -1, -1
        .endif
@c1:    .if SCROLL_Y
        vz_cbody 0, -1
        .endif
@c2:    .if SCROLL_X && SCROLL_Y
        vz_cbody 1, -1
        .endif
@c3:    .if SCROLL_X
        vz_cbody -1, 0
        .endif
@c4:    rts
@c5:    .if SCROLL_X
        vz_cbody 1, 0
        .endif
@c6:    .if SCROLL_X && SCROLL_Y
        vz_cbody -1, 1
        .endif
@c7:    .if SCROLL_Y
        vz_cbody 0, 1
        .endif
@c8:    .if SCROLL_X && SCROLL_Y
        vz_cbody 1, 1
        .endif
.endmacro

// Position um A (mit Vorzeichen) verschieben und begrenzen.  Carry = 1: am Kartenrand angehalten.
.macro vz_scroll(pos, shown, max)
        ldx #0
        cmp #$80
        bcc @pl
        dex
@pl:    clc
        adc pos
        sta pos
        txa
        adc pos+1
        sta pos+1
        bmi @zero                       ; unter 0
        lda pos
        cmp #<(max)
        lda pos+1
        sbc #>(max)
        bcc @in
        lda pos
        cmp #<(max)
        bne @over
        lda pos+1
        cmp #>(max)
        bne @over
        beq @in
@over:  lda #<(max)
        sta pos
        lda #>(max)
        sta pos+1
        jsr @near
        sec
        rts
@zero:  lda #0
        sta pos
        sta pos+1
        jsr @near
        sec
        rts
@in:    jsr @near
        clc
        rts
        // höchstens 8 Punkte von der gezeigten Position entfernt: je view_update höchstens ein Grobschritt
@near:  lda pos
        sec
        sbc shown
        tax
        lda pos+1
        sbc shown+1
        beq @pos
        cmp #$ff
        bne @done                       ; weiter als 255: kommt nicht vor
        cpx #$f8
        bcs @done                       ; -8 .. -1
        lda shown
        sec
        sbc #8
        sta pos
        lda shown+1
        sbc #0
        sta pos+1
        rts
@pos:   cpx #9
        bcc @done
        lda shown
        clc
        adc #8
        sta pos
        lda shown+1
        adc #0
        sta pos+1
@done:  rts
.endmacro

// Vorhersage: nach wie vielen Bildern mit der Bewegung v (mit Vorzeichen) die Position pos die nächste Zelle erreicht.
// n = 255: nie (keine Bewegung oder Kartenrand)
.macro vz_steps(pos, v, max, n)
        lda #255
        sta n
        lda v
        beq @end
        bmi @neg
        sta vz_vv
        lda pos
        and #7
        eor #7
        clc
        adc #1                          ; Abstand zur nächsten Zelle: 8 - (pos & 7)
        tay
        ldx pos+1
        clc
        adc pos
        bcc @nc
        inx
@nc:    sta vz_tt
        stx vz_tt+1
        lda #<(max)
        cmp vz_tt
        lda #>(max)
        sbc vz_tt+1
        bcc @end
        jmp @div
@neg:   eor #$ff
        clc
        adc #1
        sta vz_vv
        lda pos
        and #7
        clc
        adc #1                          ; nach links bzw. oben: (pos & 7) + 1
        tay
        lda pos+1
        bne @div
        cpy pos
        beq @div
        bcs @end
@div:   ldx #0
        tya
@l:     inx
        sec
        sbc vz_vv
        beq @d
        bcs @l
@d:     stx n
@end:
.endmacro

// Position in 0..max begrenzen (ohne Geschwindigkeitsgrenze, für view_jump)
.macro vz_clampj(pos, max)
        lda pos+1
        bpl @p
        lda #0
        sta pos
        sta pos+1
@p:     lda #<(max)
        cmp pos
        lda #>(max)
        sbc pos+1
        bcs @ok
        lda #<(max)
        sta pos
        lda #>(max)
        sta pos+1
@ok:
.endmacro

// A = d(Zelle) = neue Zelle - gezeigte: Ergebnis in "d" (-1, 0, 1); bei größerem Abstand Sprung nach "weit"
.macro vz_delta(pos, cell, d, weit)
        vz_px2cell pos
        lda vz_tt
        sec
        sbc cell
        tax
        lda vz_tt+1
        sbc cell+1
        beq @p
        cmp #$ff
        bne @far
        cpx #$ff
        bne @far
        stx d
        jmp @end
@p:     cpx #2
        bcs @far
        stx d
        jmp @end
@far:   jmp weit
@end:   lda vz_tt
        sta cell
        lda vz_tt+1
        sta cell+1
.endmacro

// ---------------------------------------------------------------- Laufzeit
.macro scroll_runtime
        .assert VIEW_W >= 3 && VIEW_COL + VIEW_W <= 40, "view_init: Fensterbreite/Spalte ungültig"
        .assert VIEW_H >= 2 && VIEW_ROW + VIEW_H <= 25, "view_init: Fensterzeile/Höhe ungültig"
        .if SCROLL_Y
        .assert VIEW_ROW + VIEW_H == 25, "SCROLL_Y: das Fenster muss bis zur letzten Zeile reichen (zeile + höhe = 25)"
.ifndef SCROLL_BUFFER
        .if SCROLL_COLOR == SCROLL_KACHEL
        .assert VIEW_H <= 18, "SCROLL_KACHEL mit SCROLL_Y ohne SCROLL_BUFFER: höchstens 18 Zeilen"
        .endif
.endif
        .endif
        .assert TILE_TW > 0, "tiles_use fehlt vor scroll_runtime"
        .assert TILE_COUNT <= 256, "mehr als 256 Kacheln"
        .assert TILE_MW * TILE_TW <= 4096 && TILE_MH * TILE_TH <= 4096, "Karte größer als 4096 Zellen je Richtung"
        .ifdef SCROLL_BUFFER
        .assert (SCROLL_BUFFER & $3ff) == 0 && (SCROLL_BUFFER & $c000) == (TILE_SCREEN & $c000) && SCROLL_BUFFER != TILE_SCREEN, "SCROLL_BUFFER: andere $0400-Grenze derselben VIC-Bank"
        .endif

        .var vz_bufk = 0                        ; 1: Farbe je Kachel mit zweitem Bildschirm (Farbe hinter dem Strahl)
        .var vz_usesync = 1
.ifdef SCROLL_BUFFER
        .set vz_usesync = 0
        .if SCROLL_COLOR == SCROLL_KACHEL
        .set vz_bufk = 1
        .set vz_usesync = 1
        .endif
.endif
        .var vz_zofs = 51                       ; Wartezeile je Gruppe: 51 + 8 * Zeile, mit Trennstreifen 7 Zeilen später
        .if SCROLL_Y && VIEW_ROW > 0
        .set vz_zofs = 58
        .endif
        .var vz_grp = 6                         ; Zeilen je Kopiergruppe: kleiner = mehr Zeit für den Wettlauf mit dem Strahl
        .if SCROLL_COLOR == SCROLL_KACHEL
        .set vz_grp = 4
        .endif
        .var vz_ngrp = (VIEW_H + vz_grp - 1) / vz_grp
        .var vz_slack = 64                      ; so viele Rasterzeilen nach der Marke darf eine Kopie noch beginnen
        .if SCROLL_COLOR == SCROLL_KACHEL
        .set vz_slack = 12
        .if SCROLL_Y == 0
        .set vz_slack = 40                      ; nur Spalten: auch eine spätere Kopie bleibt hinter dem Strahl
        .endif
        .endif
        .if vz_bufk
        .set vz_slack = 100                     ; nur die Farbe läuft gegen den Strahl
        .endif
        .var vz_maxx = (TILE_MW * TILE_TW) * 8 - VIEW_WIDTH
        .var vz_maxy = (TILE_MH * TILE_TH) * 8 - VIEW_HEIGHT
        .assert vz_maxx >= 0 && vz_maxy >= 0, "Karte kleiner als das Fenster"
        .var vz_cw = TILE_MW * TILE_TW          ; Kartenbreite in Zellen
        .var vz_ch = TILE_MH * TILE_TH
        // Rasterzeilen
        .var vz_l0 = 40
        .if VIEW_ROW > 0
        .set vz_l0 = 48 + 8 * VIEW_ROW          ; zwei Zeilen vor dem Umschalten
        .endif
        .var vz_lend = 50 + 8 * (VIEW_ROW + VIEW_H)
        .var vz_split_end = SCROLL_X
.ifdef SCROLL_BUFFER
        .set vz_split_end = 1
.endif
        .var vz_need_end = 0
        .if SCROLL_Y == 0 && VIEW_ROW + VIEW_H < 25 && vz_split_end != 0
        .set vz_need_end = 1
        .endif
        .var vz_first = VIEW_H
        .if vz_first > vz_grp
        .set vz_first = vz_grp
        .endif
        .var vz_lm = 58 + 8 * VIEW_ROW + 8 * vz_first
        .var vz_mark_end = 0
        .if vz_need_end && vz_lm >= vz_lend - 4
        .set vz_mark_end = 1
        .endif
        .var vz_lb = 251
        .var vz_mark_b = 0
        .if vz_lm > 246 && vz_need_end == 0
        .set vz_mark_b = 1
        .endif

view_init_rt:
        sei
        lda $0314
        sta vz_oldirq
        lda $0315
        sta vz_oldirq+1
        lda #$7f
        sta $dc0d
        lda $dc0d
        lda $d016
        and #$10                        ; Mehrfarbbit merken
        ora #$08
        sta vz_s016
        lda $d018
        sta vz_s018
        lda #<vz_irq
        sta $0314
        lda #>vz_irq
        sta $0315
        lda #0
        sta vz_phase
        sta vz_front
        sta vz_frame
        sta vz_seen
        sta vz_vx
        sta vz_vy
        sta vz_kc_ok
        sta vz_kr_ok
        .if vz_bufk
        sta vz_pk_ok
        .endif
        sta vz_x
        sta vz_x+1
        sta vz_y
        sta vz_y+1
        sta vz_sx
        sta vz_sx+1
        sta vz_sy
        sta vz_sy+1
        sta vz_col
        sta vz_col+1
        sta vz_row
        sta vz_row+1
        jsr vz_regs
        lda $d011
        and #$7f
        sta $d011
        lda #vz_l0
        sta $d012
        lda #1
        sta $d019
        sta $d01a
.ifdef SCROLL_BUFFER
        ldx #0                          ; Bildschirm in den zweiten Speicher kopieren (Ränder neben dem Fenster)
@bc:    lda TILE_SCREEN,x
        sta SCROLL_BUFFER,x
        lda TILE_SCREEN+250,x
        sta SCROLL_BUFFER+250,x
        lda TILE_SCREEN+500,x
        sta SCROLL_BUFFER+500,x
        lda TILE_SCREEN+750,x
        sta SCROLL_BUFFER+750,x
        inx
        cpx #250
        bne @bc
        ldx #7
@sp:    lda TILE_SCREEN+$3f8,x
        sta SCROLL_BUFFER+$3f8,x
        dex
        bpl @sp
.endif
        cli
        rts

view_off:
        sei
        lda #0
        sta $d01a
        lda #1
        sta $d019
        lda vz_oldirq
        sta $0314
        lda vz_oldirq+1
        sta $0315
        lda #$81
        sta $dc0d
        lda #$1b
        sta $d011
        lda vz_s016
        sta $d016
        lda vz_s018
        sta $d018
        cli
        rts

view_wait:                              ; kam seit dem letzten view_wait schon eine Marke, geht es sofort weiter
        .if vz_bufk
        jsr vz_prepare                  ; den verdeckten Bildschirm für den nächsten Grobschritt aufbauen
        .else
        jsr vz_prefetch                 ; vorher die Ränder des nächsten Grobschritts holen: beim Kopieren zählt jede Rasterzeile
        .endif
        lda vz_frame
        cmp vz_seen
        bne @done
@w:     cmp vz_frame
        beq @w
        lda vz_frame
@done:  sta vz_seen
        rts

.if vz_usesync
// Vor einer Kopie im sichtbaren Speicher: nur kurz nach der Marke beginnen, sonst auf die nächste warten
vz_sync:
        lda $d011
        bmi @wait
        lda $d012
        sec
        sbc #vz_lm
        cmp #vz_slack
        bcc @ok
@wait:  lda vz_frame
@w:     cmp vz_frame
        beq @w
        sta vz_seen
        inc vz_seen
@ok:    rts
.endif

// Schattenregister aus der Position berechnen (der Interrupt übernimmt sie am oberen Fensterrand); sx/sy = gezeigte Position
vz_regs:
        php
        sei
        .if SCROLL_X
        lda vz_x
        and #7
        eor #7
        ora vz_s016
        and #$17                        ; 38 Spalten
        sta vz_r016
        .endif
        .if SCROLL_Y
        lda vz_y
        and #7
        eor #7
        .if VIEW_ROW > 0
        clc
        adc #3
        and #7
        .endif
        ora #$10                        ; Bild an, 24 Zeilen (der untere Rand beginnt bei Rasterzeile 247: danach keine Badline mehr)
        sta vz_r011
        ora #$60                        ; Trennstreifen: ungültiger Modus, also schwarz
        sta vz_r011m
        lda vz_y
        and #7
        eor #7
        sta vz_fine_y
        .endif
.ifdef SCROLL_BUFFER
        lda vz_front
        beq @a
        lda vz_s018
        and #$0f
        ora #((SCROLL_BUFFER & $3c00) >> 6)
        bne @set
@a:     lda vz_s018
@set:   sta vz_r018
.endif
        lda vz_x
        sta vz_sx
        lda vz_x+1
        sta vz_sx+1
        lda vz_y
        sta vz_sy
        lda vz_y+1
        sta vz_sy+1
        plp
        rts

scroll_x:
        .if SCROLL_X
        vz_scroll vz_x, vz_sx, vz_maxx
        .else
        clc
        rts
        .endif
scroll_y:
        .if SCROLL_Y
        vz_scroll vz_y, vz_sy, vz_maxy
        .else
        clc
        rts
        .endif

view_jump:
        vz_clampj vz_x, vz_maxx
        vz_clampj vz_y, vz_maxy
        .if SCROLL_X == 0
        lda vz_x
        and #$f8
        sta vz_x
        .endif
        .if SCROLL_Y == 0
        lda vz_y
        and #$f8
        sta vz_y
        .endif
        vz_px2cell vz_x
        lda vz_tt
        sta vz_col
        lda vz_tt+1
        sta vz_col+1
        vz_px2cell vz_y
        lda vz_tt
        sta vz_row
        lda vz_tt+1
        sta vz_row+1
view_redraw:                            ; das ganze Fenster an der Position vz_col/vz_row neu zeichnen
        lda #0
        .if vz_bufk
        sta vz_pk_ok
        .endif
        sta vz_kc_ok
        sta vz_kr_ok
        sta vz_vx
        sta vz_vy
        sta vz_i
@row:   ldx vz_i
        jsr vz_fetch_row
        ldx vz_i
        lda vz_rows_lo,x
        sta vz_sp
        lda vz_rows_hi,x
        jsr vz_page                     ; High-Byte des sichtbaren Bildschirms
        sta vz_sp+1
        ldy #VIEW_W - 1
@sc:    lda vz_er,y
        sta (vz_sp),y
        dey
        bpl @sc
        ldx vz_i
        lda vz_rows_lo,x
        sta vz_sp
        lda vz_rows_hi,x
        clc
        adc #>(TILE_COLORRAM - TILE_SCREEN)
        sta vz_sp+1
        ldy #VIEW_W - 1
@cc:    .if SCROLL_COLOR == SCROLL_KACHEL
        lda vz_erc,y
        .else
        lda #VIEW_COLOR
        .endif
        sta (vz_sp),y
        dey
        bpl @cc
        inc vz_i
        lda vz_i
        cmp #VIEW_H
        bne @row
        jmp vz_regs

view_update:
        sec                             ; Bewegung seit dem letzten Mal (höchstens 8 Punkte), für das Vorab-Holen
        lda vz_x
        sbc vz_sx
        sta vz_vx
        sec
        lda vz_y
        sbc vz_sy
        sta vz_vy
        lda #0
        sta vz_dx
        sta vz_dy
        .if SCROLL_X
        vz_delta vz_x, vz_col, vz_dx, vz_far
        .endif
        .if SCROLL_Y
        vz_delta vz_y, vz_row, vz_dy, vz_far
        .endif
        lda vz_dx
        ora vz_dy
        bne @coarse
        jmp vz_regs                     ; nur Fein-Scrollen
@coarse:
        ldx #3
@pc:    lda vz_col,x                    ; vz_col / vz_row -> vz_pc / vz_pr
        sta vz_pc,x
        dex
        bpl @pc
        .if SCROLL_X
        lda vz_dx
        beq @nocol
        jsr vz_get_col                  ; schon vorab geholt? dann kostet das nichts
@nocol:
        .endif
        .if SCROLL_Y
        lda vz_dy
        beq @norow
        jsr vz_get_row
@norow:
        .endif
        .if vz_bufk
        jsr vz_ensure                   ; der verdeckte Bildschirm: meist schon in view_wait aufgebaut
        jsr vz_sync                     ; die Farbe beginnt nur kurz nach der Marke
        lda vz_front
        eor #1
        sta vz_front
        jsr vz_regs                     ; der Interrupt zeigt Bildschirm und Fein-Werte am nächsten Fensterrand
        lda #0
        sta vz_pk_ok
        jsr vz_dir
        jmp vz_ccopy                    ; jetzt die Farbe, hinter dem Strahl
        .else
.ifndef SCROLL_BUFFER
        jsr vz_sync                     ; erst nach dem Holen: lieber ein Bild später als ein zerrissenes
.endif
        lda vz_dy                       ; X = (dy + 1) * 3 + (dx + 1)
        clc
        adc #1
        sta vz_tt
        asl
        adc vz_tt
        clc
        adc #1
        clc
        adc vz_dx
        tax
.ifdef SCROLL_BUFFER
        lda vz_front
        bne @ba
        jsr vz_copy_ab
        jmp @flip
@ba:    jsr vz_copy_ba
@flip:  lda vz_front
        eor #1
        sta vz_front
        jmp vz_regs
.else
        stx vz_i
        jsr vz_regs                     ; zuerst: der Interrupt übernimmt die Register am nächsten Fensterrand
        ldx vz_i
        jmp vz_copy
.endif

        .endif

vz_far: ; mehr als eine Zelle: alles neu zeichnen
        vz_px2cell vz_x
        lda vz_tt
        sta vz_col
        lda vz_tt+1
        sta vz_col+1
        vz_px2cell vz_y
        lda vz_tt
        sta vz_row
        lda vz_tt+1
        sta vz_row+1
        jmp view_redraw

.if vz_bufk
vz_dir:                                 ; X = (dy + 1) * 3 + (dx + 1)
        lda vz_dy
        clc
        adc #1
        sta vz_tt
        asl
        adc vz_tt
        clc
        adc #1
        clc
        adc vz_dx
        tax
        rts

vz_ccopy:
        vz_cset

// Verdeckten Bildschirm für das Ziel (vz_col, vz_row nach dem Schritt = vz_pc, vz_pr) aufbauen, wenn er dort nicht schon steht.
// vz_dx / vz_dy und die Ränder müssen passen.
vz_ensure:
        lda vz_pk_ok
        beq @do
        ldx #3
@c:     lda vz_pc,x
        cmp vz_pk,x
        bne @do
        dex
        bpl @c
        rts
@do:    ldx #3
@k:     lda vz_pc,x
        sta vz_pk,x
        dex
        bpl @k
        lda #1
        sta vz_pk_ok
        jsr vz_dir
        lda vz_front
        bne @ba
        jmp vz_copy_ab
@ba:    jmp vz_copy_ba

// Den nächsten Grobschritt aus der letzten Bewegung vorhersagen (höchstens 8 Bilder weit) und vorbereiten
vz_prepare:
        lda vz_vx
        ora vz_vy
        bne @go
        rts
@go:    lda #255
        sta vz_nx
        sta vz_ny
        .if SCROLL_X
        vz_steps vz_sx, vz_vx, vz_maxx, vz_nx
        .endif
        .if SCROLL_Y
        vz_steps vz_sy, vz_vy, vz_maxy, vz_ny
        .endif
        ldx #3
@pc:    lda vz_col,x
        sta vz_pc,x
        dex
        bpl @pc
        lda #0
        sta vz_dx
        sta vz_dy
        lda vz_nx
        and vz_ny
        cmp #255
        bne @some
        rts                             ; kein Schritt in Sicht (z. B. am Kartenrand)
@some:
        .if SCROLL_X
        lda vz_ny                       ; die Spalte wechselt beim nächsten Schritt, wenn x nicht später dran ist als y
        cmp vz_nx
        bcc @noch
        ldx #1
        lda vz_vx
        bpl @xp
        ldx #$ff
@xp:    stx vz_dx
        txa
        bmi @xm
        inc vz_pc
        bne @noch
        inc vz_pc+1
        jmp @noch
@xm:    lda vz_pc
        bne @x1
        dec vz_pc+1
@x1:    dec vz_pc
@noch:
        .endif
        .if SCROLL_Y
        lda vz_nx
        cmp vz_ny
        bcc @nozl
        ldx #1
        lda vz_vy
        bpl @yp
        ldx #$ff
@yp:    stx vz_dy
        txa
        bmi @ym
        inc vz_pr
        bne @nozl
        inc vz_pr+1
        jmp @nozl
@ym:    lda vz_pr
        bne @y1
        dec vz_pr+1
@y1:    dec vz_pr
@nozl:
        .endif
        .if SCROLL_X
        lda vz_dx
        beq @nocol
        jsr vz_get_col
@nocol:
        .endif
        .if SCROLL_Y
        lda vz_dy
        beq @norow
        jsr vz_get_row
@norow:
        .endif
        jmp vz_ensure
.endif

.ifdef SCROLL_BUFFER
vz_copy_ab:
        vz_set TILE_SCREEN, SCROLL_BUFFER, 0
vz_copy_ba:
        vz_set SCROLL_BUFFER, TILE_SCREEN, 0
.else
vz_copy:
        vz_set TILE_SCREEN, TILE_SCREEN, 1
.endif

// A = High-Byte einer Zeile des ersten Bildschirms -> High-Byte im sichtbaren Speicher
vz_page:
.ifdef SCROLL_BUFFER
        ldy vz_front
        beq @n
        clc
        adc #>(SCROLL_BUFFER - TILE_SCREEN)
@n:
.endif
        rts

// ---- Karte lesen
// vz_mp = Anfang der Kachelzeile vz_tyw (16 Bit); Karte: TILE_MAPRAM oder das gewählte Feld der Screen-Bank
vz_rowaddr:
.ifdef TILE_MAPRAM
        lda #<TILE_MAPRAM
        sta vz_mp
        lda #>TILE_MAPRAM
        sta vz_mp+1
.else
        ldx tz_idx
        lda TILE_LO,x
        sta vz_mp
        lda TILE_HI,x
        sta vz_mp+1
.endif
        lda vz_tyw                      ; vz_mp += vz_tyw * TILE_MW (MW ist fest: Addition je gesetztem Bit)
        sta vz_mul
        lda vz_tyw+1
        sta vz_mul+1
        .for bit = 0, (1 << bit) <= TILE_MW, bit += 1
        .if (TILE_MW >> bit) & 1
        clc
        lda vz_mp
        adc vz_mul
        sta vz_mp
        lda vz_mp+1
        adc vz_mul+1
        sta vz_mp+1
        .endif
        asl vz_mul
        rol vz_mul+1
        .endfor
        rts

// Kachelposition aus Zellposition: vz_tt = Zellspalte -> vz_txw/vz_cx;  vz_tt = Zellzeile -> vz_tyw/vz_cy
vz_split_x:
        lda vz_tt+1                     ; Spalten hinter der Karte: letzte Spalte wiederholen
        cmp #>vz_cw
        bcc @in
        bne @out
        lda vz_tt
        cmp #<vz_cw
        bcc @in
@out:   lda #<(vz_cw - 1)
        sta vz_tt
        lda #>(vz_cw - 1)
        sta vz_tt+1
@in:    vz_divc TILE_TW
        sta vz_cx
        lda vz_tt
        sta vz_txw
        lda vz_tt+1
        sta vz_txw+1
        rts

vz_split_y:
        lda vz_tt+1
        cmp #>vz_ch
        bcc @in
        bne @out
        lda vz_tt
        cmp #<vz_ch
        bcc @in
@out:   lda #<(vz_ch - 1)
        sta vz_tt
        lda #>(vz_ch - 1)
        sta vz_tt+1
@in:    vz_divc TILE_TH
        sta vz_cy
        lda vz_tt
        sta vz_tyw
        lda vz_tt+1
        sta vz_tyw+1
        rts

.if (TILE_TW != 1 && TILE_TW != 2 && TILE_TW != 4 && TILE_TW != 8) || (TILE_TH != 1 && TILE_TH != 2 && TILE_TH != 4 && TILE_TH != 8)
vz_div:                                 ; vz_tt / A -> vz_tt, Rest in A
        sta vz_divisor
        lda #0
        ldx #16
@l:     asl vz_tt
        rol vz_tt+1
        rol
        cmp vz_divisor
        bcc @s
        sbc vz_divisor
        inc vz_tt
@s:     dex
        bne @l
        rts
vz_divisor: .byte 0
.endif

// vz_mp auf die Kachelspalte vz_txw, vz_ct auf die Zeichentabelle der Zelle (vz_cx, vz_cy)
vz_setup:
        jsr vz_rowaddr
        clc
        lda vz_mp
        adc vz_txw
        sta vz_mp
        lda vz_mp+1
        adc vz_txw+1
        sta vz_mp+1
        lda #<TILE_C0
        sta vz_ct
        lda #>TILE_C0
        sta vz_ct+1
        ldx vz_cx                       ; + cx * COUNT
        beq @y
@x:     clc
        lda vz_ct
        adc #<TILE_COUNT
        sta vz_ct
        lda vz_ct+1
        adc #>TILE_COUNT
        sta vz_ct+1
        dex
        bne @x
@y:     ldx vz_cy                       ; + cy * TW * COUNT
        beq @done
@yl:    clc
        lda vz_ct
        adc #<(TILE_COUNT * TILE_TW)
        sta vz_ct
        lda vz_ct+1
        adc #>(TILE_COUNT * TILE_TW)
        sta vz_ct+1
        dex
        bne @yl
@done:  rts

// Ränder holen.  vz_pc / vz_pr = Zellposition des Fensters, A = Richtung (negativ: linker bzw. oberer Rand).
// vz_get_col / vz_get_row holen nur, wenn der Puffer nicht schon genau diesen Rand enthält (Schlüssel vz_kc / vz_kr).
.if SCROLL_X
vz_get_col:
        ldx #0                          ; fc = Spalte des Randes, fr = erste Zeile
        cmp #$80
        bcs @l
        ldx #VIEW_W - 1
@l:     txa
        clc
        adc vz_pc
        sta vz_fc
        lda vz_pc+1
        adc #0
        sta vz_fc+1
        lda vz_pr
        sta vz_fr
        lda vz_pr+1
        sta vz_fr+1
        lda vz_kc_ok
        beq @get
        ldx #3
@c:     lda vz_fc,x
        cmp vz_kc,x
        bne @get
        dex
        bpl @c
        rts
@get:   ldx #3
@k:     lda vz_fc,x
        sta vz_kc,x
        dex
        bpl @k
        lda #1
        sta vz_kc_ok
        // weiter in vz_fetch_col
vz_fetch_col:                           ; Zellspalte vz_fc ab Zeile vz_fr nach vz_ec / vz_ecc
        lda vz_fc
        sta vz_tt
        lda vz_fc+1
        sta vz_tt+1
        jsr vz_split_x
        lda vz_fr
        sta vz_tt
        lda vz_fr+1
        sta vz_tt+1
        jsr vz_split_y
        jsr vz_setup
        ldx #0
@cell:  ldy #0
        lda (vz_mp),y
        tay
        lda (vz_ct),y
        sta vz_ec,x
        .if SCROLL_COLOR == SCROLL_KACHEL
        lda TILE_COL,y
        sta vz_ecc,x
        .endif
        inc vz_cy
        lda vz_cy
        cmp #TILE_TH
        bcs @next
        clc
        lda vz_ct
        adc #<(TILE_COUNT * TILE_TW)
        sta vz_ct
        lda vz_ct+1
        adc #>(TILE_COUNT * TILE_TW)
        sta vz_ct+1
        jmp @adv
@next:  lda vz_tyw                      ; nächste Kachelzeile, am Ende der Karte: letzte Zeile wiederholen
        cmp #<(TILE_MH - 1)
        lda vz_tyw+1
        sbc #>(TILE_MH - 1)
        bcc @go
        dec vz_cy
        jmp @adv
@go:    lda #0
        sta vz_cy
        inc vz_tyw
        bne @n1
        inc vz_tyw+1
@n1:    sec                             ; Tabelle zurück auf Zeile 0 der Kachel
        lda vz_ct
        sbc #<(TILE_COUNT * TILE_TW * (TILE_TH - 1))
        sta vz_ct
        lda vz_ct+1
        sbc #>(TILE_COUNT * TILE_TW * (TILE_TH - 1))
        sta vz_ct+1
        clc
        lda vz_mp
        adc #<TILE_MW
        sta vz_mp
        lda vz_mp+1
        adc #>TILE_MW
        sta vz_mp+1
@adv:   inx
        cpx #VIEW_H
        bne @cell
        rts
.endif

vz_get_row:
        ldx #0                          ; fr = Zeile des Randes, fc = erste Spalte
        cmp #$80
        bcs @l
        ldx #VIEW_H - 1
@l:     txa
        clc
        adc vz_pr
        sta vz_fr
        lda vz_pr+1
        adc #0
        sta vz_fr+1
        lda vz_pc
        sta vz_fc
        lda vz_pc+1
        sta vz_fc+1
        lda vz_kr_ok
        beq @get
        ldx #3
@c:     lda vz_fc,x
        cmp vz_kr,x
        bne @get
        dex
        bpl @c
        rts
@get:   ldx #3
@k:     lda vz_fc,x
        sta vz_kr,x
        dex
        bpl @k
        lda #1
        sta vz_kr_ok
        bne vz_fetch_at

// Zeile X (0 = oberste Fensterzeile) der Position vz_col/vz_row nach vz_er / vz_erc
vz_fetch_row:
        lda #0
        sta vz_kr_ok
        txa
        clc
        adc vz_row
        sta vz_fr
        lda vz_row+1
        adc #0
        sta vz_fr+1
        lda vz_col
        sta vz_fc
        lda vz_col+1
        sta vz_fc+1
vz_fetch_at:                            ; Zellzeile vz_fr ab Spalte vz_fc nach vz_er / vz_erc
        lda vz_fr
        sta vz_tt
        lda vz_fr+1
        sta vz_tt+1
        jsr vz_split_y
        lda vz_fc
        sta vz_tt
        lda vz_fc+1
        sta vz_tt+1
        jsr vz_split_x
        jsr vz_setup
        ldx #0
@cell:  ldy #0
        lda (vz_mp),y
        tay
        lda (vz_ct),y
        sta vz_er,x
        .if SCROLL_COLOR == SCROLL_KACHEL
        lda TILE_COL,y
        sta vz_erc,x
        .endif
        inc vz_cx
        lda vz_cx
        cmp #TILE_TW
        bcs @next
        clc
        lda vz_ct
        adc #<TILE_COUNT
        sta vz_ct
        lda vz_ct+1
        adc #>TILE_COUNT
        sta vz_ct+1
        jmp @adv
@next:  lda vz_txw
        cmp #<(TILE_MW - 1)
        lda vz_txw+1
        sbc #>(TILE_MW - 1)
        bcc @go
        dec vz_cx                       ; hinter der Karte: letzte Zelle wiederholen
        jmp @adv
@go:    lda #0
        sta vz_cx
        inc vz_txw
        bne @n1
        inc vz_txw+1
@n1:    sec
        lda vz_ct
        sbc #<(TILE_COUNT * (TILE_TW - 1))
        sta vz_ct
        lda vz_ct+1
        sbc #>(TILE_COUNT * (TILE_TW - 1))
        sta vz_ct+1
        inc vz_mp
        bne @adv
        inc vz_mp+1
@adv:   inx
        cpx #VIEW_W
        bne @cell
        rts

// ---- Vorab holen: bei gleichbleibender Bewegung liegt der Rand des nächsten Grobschritts schon bereit
vz_prefetch:
        lda vz_vx
        ora vz_vy
        bne @go
        rts
@go:    clc                             ; erwartete Position = Position + letzte Bewegung, als Zelle in vz_pc / vz_pr
        ldx #0
        lda vz_vx
        bpl @px
        dex
@px:    adc vz_x
        sta vz_tt
        txa
        adc vz_x+1
        sta vz_tt+1
        jsr vz_cells
        lda vz_tt
        sta vz_pc
        lda vz_tt+1
        sta vz_pc+1
        clc
        ldx #0
        lda vz_vy
        bpl @py
        dex
@py:    adc vz_y
        sta vz_tt
        txa
        adc vz_y+1
        sta vz_tt+1
        jsr vz_cells
        lda vz_tt
        sta vz_pr
        lda vz_tt+1
        sta vz_pr+1
        .if SCROLL_X
        lda vz_pc
        cmp vz_col
        bne @col
        lda vz_pc+1
        cmp vz_col+1
        beq @nocol
@col:   lda vz_vx
        jsr vz_get_col
@nocol:
        .endif
        .if SCROLL_Y
        lda vz_pr
        cmp vz_row
        bne @row
        lda vz_pr+1
        cmp vz_row+1
        beq @norow
@row:   lda vz_vy
        jsr vz_get_row
@norow:
        .endif
        rts

vz_cells:                               ; vz_tt / 8, negative Werte -> 0
        lda vz_tt+1
        bpl @p
        lda #0
        sta vz_tt
        sta vz_tt+1
        rts
@p:     .repeat 3
        lsr vz_tt+1
        ror vz_tt
        .endrepeat
        rts

// ---- Punkt im Fenster -> Kartenzelle
view_cell:                              ; A = x low, X = x high, Y = y
        clc
        adc vz_x
        sta vz_cell_x
        txa
        adc vz_x+1
        sta vz_cell_x+1
        tya
        clc
        adc vz_y
        sta vz_cell_y
        lda vz_y+1
        adc #0
        sta vz_cell_y+1
        .repeat 3
        lsr vz_cell_x+1
        ror vz_cell_x
        lsr vz_cell_y+1
        ror vz_cell_y
        .endrepeat
        lda vz_cell_x                   ; außerhalb der Karte?
        cmp #<vz_cw
        lda vz_cell_x+1
        sbc #>vz_cw
        bcs @out
        lda vz_cell_y
        cmp #<vz_ch
        lda vz_cell_y+1
        sbc #>vz_ch
        bcs @out
        lda vz_cell_x
        sta vz_tt
        lda vz_cell_x+1
        sta vz_tt+1
        vz_divc TILE_TW
        lda vz_tt
        sta vz_tx
        lda vz_tt+1
        sta vz_tx+1
        lda vz_cell_y
        sta vz_tt
        lda vz_cell_y+1
        sta vz_tt+1
        vz_divc TILE_TH
        lda vz_tt
        sta vz_ty
        lda vz_tt+1
        sta vz_ty+1
        clc
        rts
@out:   sec
        rts

// vz_mp = Adresse der Kachel vz_tx/vz_ty in der Karte
vz_tileaddr:
        lda vz_ty
        sta vz_tyw
        lda vz_ty+1
        sta vz_tyw+1
        jsr vz_rowaddr
        clc
        lda vz_mp
        adc vz_tx
        sta vz_mp
        lda vz_mp+1
        adc vz_tx+1
        sta vz_mp+1
        rts

view_prop:
        jsr view_cell
        bcs @out
        jsr vz_tileaddr
        ldy #0
        lda (vz_mp),y
        tax
        lda TILE_PROPS,x
        clc
        rts
@out:   lda #0
        tax
        sec
        rts

view_put:                               ; A = Kachel, Ort vz_tx/vz_ty
        sta vz_tile
        lda #0                          ; die Karte ändert sich: vorab geholte Ränder verwerfen
        .if vz_bufk
        sta vz_pk_ok
        .endif
        sta vz_kc_ok
        sta vz_kr_ok
        lda vz_tile
        jsr vz_tileaddr
        ldy #0
        lda vz_tile
        sta (vz_mp),y
        // linke obere Zelle relativ zum Fenster (mit Vorzeichen), in vz_rx/vz_ry
        lda vz_tx
        sta vz_rx
        lda vz_tx+1
        sta vz_rx+1
        lda vz_ty
        sta vz_ry
        lda vz_ty+1
        sta vz_ry+1
        .var m = 1
        .for k = 1, k < TILE_TW, k += 1
        clc
        lda vz_rx
        adc vz_tx
        sta vz_rx
        lda vz_rx+1
        adc vz_tx+1
        sta vz_rx+1
        .endfor
        .for k = 1, k < TILE_TH, k += 1
        clc
        lda vz_ry
        adc vz_ty
        sta vz_ry
        lda vz_ry+1
        adc vz_ty+1
        sta vz_ry+1
        .endfor
        sec
        lda vz_rx
        sbc vz_col
        sta vz_rx
        lda vz_rx+1
        sbc vz_col+1
        sta vz_rx+1
        sec
        lda vz_ry
        sbc vz_row
        sta vz_ry
        lda vz_ry+1
        sbc vz_row+1
        sta vz_ry+1
        lda #0
        sta vz_cyl                      ; Zeile in der Kachel
        sta vz_k                        ; laufende Zelle k
@zl:    lda vz_ry+1                     ; Zeile im Fenster?
        bne @zout
        lda vz_ry
        cmp #VIEW_H
        bcc @zin
@zout:  jmp @zskip
@zin:   tax
        lda vz_rows_lo,x
        sta vz_sp
        lda vz_rows_hi,x
        jsr vz_page
        sta vz_sp+1
        sta vz_hi
        lda vz_rows_hi,x
        clc
        adc #>(TILE_COLORRAM - TILE_SCREEN)
        sta vz_chi
        lda vz_rx
        sta vz_i
        lda vz_rx+1
        sta vz_j
        ldx #0
@sl:    lda vz_j
        bne @sskip
        lda vz_i
        cmp #VIEW_W
        bcs @sskip
        stx vz_divx
        txa                             ; Zeichen = C0 + (k + x) * COUNT + Kachel
        clc
        adc vz_k
        sta vz_tmpk
        lda #<TILE_C0
        sta vz_ct
        lda #>TILE_C0
        sta vz_ct+1
        ldx vz_tmpk
        beq @t
@tl:    clc
        lda vz_ct
        adc #<TILE_COUNT
        sta vz_ct
        lda vz_ct+1
        adc #>TILE_COUNT
        sta vz_ct+1
        dex
        bne @tl
@t:     ldy vz_tile
        lda (vz_ct),y
        ldy vz_i
        ldx vz_hi
        stx vz_sp+1
        sta (vz_sp),y
        .if SCROLL_COLOR == SCROLL_KACHEL
        ldx vz_tile
        lda TILE_COL,x
        ldx vz_chi
        stx vz_sp+1
        sta (vz_sp),y
        .endif
        ldx vz_divx
@sskip: inc vz_i
        bne @s1
        inc vz_j
@s1:    inx
        cpx #TILE_TW
        bne @sl
@zskip: lda vz_k
        clc
        adc #TILE_TW
        sta vz_k
        inc vz_ry
        bne @z1
        inc vz_ry+1
@z1:    inc vz_cyl
        lda vz_cyl
        cmp #TILE_TH
        beq @end
        jmp @zl
@end:   rts

// ---- Interrupt (über den KERNAL-Vektor $0314; A/X/Y sind gesichert)
vz_irq:
        lda #1
        sta $d019
        ldx vz_phase
        beq @split
        jmp @other
@split:
        .if VIEW_ROW == 0
        // Fenster ab der obersten Zeile: die Werte liegen lange vor dem Bild an, kein Zeitdruck
        .if SCROLL_Y
        lda vz_r011
        sta $d011
        .endif
        .if SCROLL_X
        lda vz_r016
        sta $d016
        .endif
.ifdef SCROLL_BUFFER
        lda vz_r018
        sta $d018
.endif
        .else
        // Feste Zeilen darüber: in den rechten Rand ihrer letzten Rasterzeile (50 + 8 * zeile) schreiben
.ifdef SCROLL_BUFFER
        lda vz_r018                     ; wirkt erst bei der nächsten Badline: sofort setzen ist unsichtbar
        sta $d018
.endif
        .if SCROLL_Y
        // Sofort, noch im normalen Modus, einen Y-Wert setzen, der bis Rasterzeile 58 + 8 * zeile nirgends passt und in der
        // Folgezeile nur den gewollten: Sprites, die den Prozessor anhalten, können die Umschaltung unten verspäten, und mit
        // dem alten Wert begänne dann in 51 + 8 * zeile die nächste Zeichenzeile (das ganze Fenster verrutschte)
        lda vz_r011
        and #7
        cmp #3
        lda vz_r011
        bcs @neu
        ora #7
@neu:   sta $d011
        ldy vz_r011m
        lda vz_fine_y
        cmp #7                          ; der Wert passte zur laufenden Zeile: erst ein neutraler, der richtige eine Zeile später
        bne @y1
        ldy #$77                        ; ungültiger Modus, 24 Zeilen, Y-Scroll 7
@y1:
        .endif
        .if SCROLL_X
        ldx vz_r016
        .endif
        lda #50 + 8 * VIEW_ROW
@p0:    cmp $d012
        bne @p0
        .repeat 25
        nop
        .endrepeat
        .if SCROLL_Y
        sty $d011
        .endif
        .if SCROLL_X
        stx $d016
        .endif
        .if SCROLL_Y
        lda vz_fine_y
        cmp #7
        bne @y2
        lda #51 + 8 * VIEW_ROW
@p3:    cmp $d012
        bne @p3
        lda vz_r011m
        sta $d011
@y2:    // Trennstreifen bis Rasterzeile 58 + 8 * zeile, dann der normale Modus
        ldy vz_r011
        lda vz_fine_y
        cmp #6                          ; bei 6 ist Zeile 57+8z eine Badline: dann erst in der Folgezeile schreiben
        beq @late
        lda #57 + 8 * VIEW_ROW
@p1:    cmp $d012
        bne @p1
        ldx #10
@d1:    dex
        bne @d1
        sty $d011
        jmp @um
@late:  lda #58 + 8 * VIEW_ROW
@p2:    cmp $d012
        bne @p2
        sty $d011
@um:
        .endif
        .endif
        .if vz_mark_end
        lda #1                          ; nächste Phase: Fensterende (meldet auch view_wait)
        ldx #vz_lend - 2
        .elseif vz_mark_b
        lda #2
        ldx #vz_lb
        .else
        lda #3
        ldx #vz_lm
        .endif
        sta vz_phase
        stx $d012
        jmp $ea81
@other:
        cpx #3
        bne @o2
        inc vz_frame                    ; Phase 3: Marke für view_wait
        .if vz_need_end
        lda #1
        ldx #vz_lend - 2
        .else
        lda #2
        ldx #vz_lb
        .endif
        sta vz_phase
        stx $d012
        jmp $ea81
@o2:    cpx #1
        bne @bottom
        // Phase 1: Fensterende, feste Zeilen darunter wieder in Ruhelage
        .if vz_need_end
        ldx vz_s016
        lda #vz_lend
@p4:    cmp $d012
        bne @p4
        .repeat 25
        nop
        .endrepeat
        .if SCROLL_X
        stx $d016
        .endif
.ifdef SCROLL_BUFFER
        lda vz_s018
        sta $d018
.endif
        .if vz_mark_end
        inc vz_frame
        .endif
        .endif
        lda #2
        sta vz_phase
        lda #vz_lb
        sta $d012
        jmp $ea81
@bottom:                                ; Phase 2: unter dem Bild
        .if SCROLL_Y && VIEW_ROW > 0
        lda #$1b
        sta $d011
        .endif
        .if SCROLL_X
        lda vz_s016
        sta $d016
        .endif
.ifdef SCROLL_BUFFER
        lda vz_s018
        sta $d018
.endif
        .if vz_mark_b
        inc vz_frame
        .endif
        lda #0
        sta vz_phase
        lda #vz_l0
        sta $d012
.ifdef VIEW_IRQ_USER
        jsr VIEW_IRQ_USER
.endif
        jmp $ea81

// ---- Daten
vz_x:       .word 0
vz_y:       .word 0
vz_sx:      .word 0
vz_sy:      .word 0
vz_col:     .word 0
vz_row:     .word 0
vz_cell_x:  .word 0
vz_cell_y:  .word 0
vz_tx:      .word 0
vz_ty:      .word 0
vz_txw:     .word 0
vz_tyw:     .word 0
vz_mul:     .word 0
vz_rx:      .word 0
vz_ry:      .word 0
vz_oldirq:  .word 0
vz_dx:      .byte 0
vz_dy:      .byte 0
vz_cx:      .byte 0
vz_cy:      .byte 0
vz_cyl:     .byte 0
vz_k:       .byte 0
vz_tmpk:    .byte 0
vz_tile:    .byte 0
vz_i:       .byte 0
vz_j:       .byte 0
vz_divx:    .byte 0
vz_hi:      .byte 0
vz_chi:     .byte 0
vz_fine_y:  .byte 0
vz_frame:   .byte 0
vz_vx:      .byte 0
vz_vy:      .byte 0
vz_pc:      .word 0             ; (vz_pc, vz_pr) und (vz_fc, vz_fr) stehen hintereinander
vz_pr:      .word 0
vz_fc:      .word 0
vz_fr:      .word 0
vz_kc:      .word 0, 0
vz_kr:      .word 0, 0
vz_kc_ok:   .byte 0
vz_kr_ok:   .byte 0
vz_seen:    .byte 0
.if vz_bufk
vz_pk:      .word 0, 0          ; Ziel, für das der verdeckte Bildschirm aufgebaut ist
vz_pk_ok:   .byte 0
vz_nx:      .byte 0             ; Bilder bis zum nächsten Grobschritt je Richtung (Vorhersage)
vz_ny:      .byte 0
vz_vv:      .byte 0
.endif
vz_phase:   .byte 0
vz_front:   .byte 0
vz_s016:    .byte 0
vz_s018:    .byte 0
vz_r011:    .byte 0
vz_r011m:   .byte 0
vz_r016:    .byte 0
vz_r018:    .byte 0
vz_rows_lo:
        .repeat VIEW_H, i
        .byte <(TILE_SCREEN + 40 * (VIEW_ROW + i) + VIEW_COL)
        .endrepeat
vz_rows_hi:
        .repeat VIEW_H, i
        .byte >(TILE_SCREEN + 40 * (VIEW_ROW + i) + VIEW_COL)
        .endrepeat
vz_ec:      .fill 25
vz_er:      .fill 40
.if SCROLL_COLOR == SCROLL_KACHEL
vz_ecc:     .fill 25
vz_erc:     .fill 40
.endif
.if SCROLL_Y
vz_save:    .fill 80
.if SCROLL_COLOR == SCROLL_KACHEL
vz_savec:   .fill 80
.endif
.endif
.ifdef SCROLL_BUFFER
        .assert * <= SCROLL_BUFFER || view_init_rt >= SCROLL_BUFFER + $400, "SCROLL_BUFFER überschneidet sich mit der Scrollbibliothek"
.endif
.endmacro
