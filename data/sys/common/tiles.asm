// SPDX-License-Identifier: MIT-0
// Tile-Bibliothek, systemneutraler Teil (Konzept Tile- und Screen-Editor, Abschnitt 6).
// Nicht direkt einbinden: #include <c64/tiles.asm> (oder das Verzeichnis des Zielsystems) setzt die Systemkonstanten
// und bindet diese Datei ein.
//
// ---------------------------------------------------------------- Überblick
// Ein Tile ist B x H Zeichenzellen. Die Daten kommen aus dem Export des Tile-Editors (Format: Anhang A im Konzept):
//   <satz>_c0, _c1, ... eine Tabelle je Zelle (planar), Index = Tile-Nummer, unmittelbar hintereinander im Speicher
//   <satz>_col         Farbe je Tile     <satz>_props   Eigenschaftenbyte je Tile
//   <satz>_tw, _th, _count                 Tile-Breite, -höhe (Zellen) und Anzahl (Konstanten)
//   <bank>_screens_lo/_hi                  Adressen der Map-Felder (Tile-Nummern, zeilenweise), Screen n = Eintrag n
//   <bank>_tiles_w, _tiles_h               Map-Größe in Tiles (für alle Screens der Bank gleich)
//
//   #include <c64/tiles.asm>
//   .include "graphics/hg.vctiles"
//   .include "graphics/levels.vcscreen"
//           tiles_use hg_c0, hg_col, hg_props, hg_tw, hg_th, hg_count, levels_screens_lo, levels_screens_hi, levels_tiles_w, levels_tiles_h
//           ...
//           screen_draw 1               ; Screen 1 wählen und komplett zeichnen
//           tile_draw 5, 10, 3          ; Tile 5 an Tile-Position (10, 3), Konstanten, ohne Unterprogramm
//           lda #1 : ldx #4 : ldy #6
//           jsr tile_put                ; A = Tile, X = Spalte, Y = Zeile (Tile-Position)
//   tiles_runtime                       ; EINMAL, hinter dem Programm: die Unterprogramme
//
// Warum tiles_use so lang ist: Der Assembler kann aus "hg" kein "hg_c0" bilden (Makroargumente sind Textersatz ohne
// Zusammensetzen von Namen). Die Zeile lässt sich aus dem Export erzeugen; ohne Screen-Bank genügt tiles_use_set.
//
// ---------------------------------------------------------------- Befehle
//   tiles_use c0, col, props, tw, th, count, lo, hi, mw, mh   verbindet Satz und Bank (beliebig oft; gilt für alles, was danach steht)
//   tiles_use_set c0, col, props, tw, th, count               nur den Satz
//   tiles_use_bank lo, hi, mw, mh                             nur die Bank
//   tile_draw tn, tx, ty             Makro, Konstanten: Zeichen und Farbe des Tiles tn nach (tx, ty) (Tile-Position)
//   tile_draw_color tn, tx, ty, f    wie tile_draw, aber Farbe f statt der Tile-Farbe
//   tile_fill tn, tx, ty, w, h       Makro, entrollt: Rechteck w x h Tiles (Konstanten)
//   screen_select sn                 Makro: Screen sn wählen (kopiert die Map, wenn TILE_MAPRAM gesetzt ist)
//   screen_draw [sn]                 Makro: optional Screen wählen, dann die ganze Tile-Ebene zeichnen
//   jsr tile_put                     A = Tile, X = Spalte, Y = Zeile; verändert A, X, Y, tz_sp, tz_cp, tz_t
//   jsr screen_select_a              A = Screen-Nummer
//   jsr screen_draw_all              alle Tile-Zeilen des gewählten Screens
//   jsr screen_draw_rows             A = erste Tile-Zeile, X = Anzahl der Zeilen (mindestens 1)
//   tile_row ty, tn                  Makro: ganze Tile-Zeile ty (MW Tiles, Breite der Map) mit Tile tn füllen (Schleife, kein entrollter Code)
//   jsr tile_row_a                   A = Tile, Y = Tile-Zeile (Laufzeitversion von tile_row)
//   jsr tile_erase                   X = Spalte, Y = Zeile (Tile-Position): zeichnet dort das Tile der Map neu (Hintergrund wiederherstellen)
//   tile_restore tx, ty, tw, th      Makro, Konstanten: Rechteck tw x th Tiles aus der Map neu zeichnen
//   jsr tile_restore_a               A = Breite, X = Spalte, Y = Zeile, tz_t = Höhe (alles in Tiles, Breite und Höhe mindestens 1)
//   jsr screen_load_rle              A = Screen-Nummer: entpackt die RLE-Map nach TILE_MAPRAM (nur mit TILE_RLE=1; screen_select tut dasselbe)
//   jsr screen_map_get               X = Spalte, Y = Zeile (Map, in Tiles) -> A = Tile-Nummer
//   jsr tile_prop                    X = Spalte, Y = Zeile -> A = Eigenschaftenbyte des Tiles an dieser Stelle
// Register: A, X, Y und Flags werden verändert. Zeropage: nur die Gruppe TILE_ZP (8 Byte, Standard $F7-$FE).
// Achtung: Die Standardgruppe überschneidet sich mit IN_ZP ($F8-$FB, input.asm) und MATH_ZP ($F7-$FC, math.asm). Nutzt du Tiles
// zusammen mit Eingabe oder Mathematik, verschiebe eine der Gruppen (zum Beispiel -D TILE_ZP=...).
//
// ---------------------------------------------------------------- Schalter (vor dem Einbinden setzen, oder vcc asm -D NAME=wert)
//   TILE_SMC=1     screen_draw/screen_draw_rows ändern ihren eigenen Code (schneller, nur im RAM, nicht im ROM/Modul).
//                  Ohne den Schalter (oder mit 0) arbeitet die Zeigerversion über Zeropage-Zeiger: ROM-tauglich.
//                  tile_put arbeitet in beiden Fällen mit Zeigern.
//   TILE_ZP=adr    Zeropage-Gruppe, Standard $F7 (belegt adr bis adr+7)
//   TILE_SCREEN    Adresse des Bildschirmspeichers (Standard laut Systemdatei)
//   TILE_COLORRAM  Adresse des Farbspeichers; ohne Farbspeicher TILE_NOCOLOR definieren
//   TILE_RLE=1     Die Maps der Bank sind lauflängenkodiert (Export-Option "rle": true der Screen-Bank): Paare Tile-Nummer, Anzahl
//                  (Anzahl 1-255, über die ganze Map, ohne Endemarke). Verlangt TILE_MAPRAM: screen_select entpackt dorthin.
//   TILE_MAPRAM    Adresse eines RAM-Puffers: screen_select kopiert die Map dorthin (Spiellogik darf sie ändern;
//                  screen_draw zeichnet dann aus dem Puffer). Ohne den Schalter liest alles direkt aus dem Map-Feld.
//
// tile_erase und tile_restore lesen die Map (bei TILE_MAPRAM den Puffer, den die Spiellogik ändern darf) und zeichnen mit tile_put;
// sie brauchen den zuletzt gewählten Screen (screen_select) und benutzen den Stack (bis zu 8 Byte) zusätzlich.
//
// Grenzen: höchstens 256 Tiles (Index 1 Byte); Map-Feld bis 64 KB. Karten, die größer sind als der Bildschirm, zeigt die
// Scrollbibliothek (c64/scroll.asm); tile_row gibt es nur bis 128 Tiles Breite, screen_draw bei breiten Karten nur, solange die
// Spaltenpositionen in ein Byte passen. screen_map_get, tile_prop, tile_erase rechnen mit Byte-Positionen.
// Zeigerversion von screen_draw: Tile-Höhe höchstens 6 (Offset in einem Byte). tile_put und der Rest haben kein Limit.

// ---- Voreinstellungen
.ifndef TILE_ZP
.const TILE_ZP = $f7
.endif

.ifndef TILE_SMC
.const TILE_SMC = 0
.endif

// Zyklen von lda/sta (absolut) für die Zyklenbudgets der Makros: 6502 4 und 4; der MEGA65 (40-MHz-Tabelle des 45GS02) liest in 5
.ifndef TILE_CYC_LDA
.const TILE_CYC_LDA = 4
.endif
.ifndef TILE_CYC_STA
.const TILE_CYC_STA = 4
.endif

.ifndef TILE_RLE
.const TILE_RLE = 0
.endif
.if TILE_RLE
.ifndef TILE_MAPRAM
.error "TILE_RLE=1 verlangt TILE_MAPRAM (Ziel des Entpackens)"
.endif
.endif

.ifndef TILE_COLS
.error "TILE_COLS fehlt: <system>/tiles.asm einbinden, nicht common/tiles.asm"
.endif

// ---- Zeropage-Belegung (8 Byte)
.const tz_sp  = TILE_ZP          ; Zeiger auf die Bildschirmzelle (SMC: Zeilenadresse)
.const tz_cp  = TILE_ZP + 2      ; Zeiger auf die Farbzelle
.const tz_mp  = TILE_ZP + 4      ; Zeiger in der Map
.const tz_t   = TILE_ZP + 6      ; Zwischenspeicher
.const tz_idx = TILE_ZP + 7      ; gewählter Screen (muss zwischen den Aufrufen erhalten bleiben)

// ---- Bindung an Satz und Bank (Variablen, damit tiles_use mehrfach aufgerufen werden darf)
.var TILE_C0    = 0
.var TILE_COL   = 0
.var TILE_PROPS = 0
.var TILE_TW    = 1
.var TILE_TH    = 1
.var TILE_COUNT = 1
.var TILE_LO    = 0
.var TILE_HI    = 0
.var TILE_MW    = 1
.var TILE_MH    = 1
.var tz_pg      = 0
.var tz_sz      = 0

.macro tiles_use_set(c0, col, props, tw, th, count)
        .set TILE_C0 = c0
        .set TILE_COL = col
        .set TILE_PROPS = props
        .set TILE_TW = tw
        .set TILE_TH = th
        .set TILE_COUNT = count
.endmacro

.macro tiles_use_bank(lo, hi, mw, mh)
        .set TILE_LO = lo
        .set TILE_HI = hi
        .set TILE_MW = mw
        .set TILE_MH = mh
.endmacro

.macro tiles_use(c0, col, props, tw, th, count, lo, hi, mw, mh)
        tiles_use_set c0, col, props, tw, th, count
        tiles_use_bank lo, hi, mw, mh
.endmacro

// ---------------------------------------------------------------- Zeichnen mit Konstanten
// Adresse der Zelle (cy, cx) des Tiles an (tx, ty): TILE_SCREEN + (ty*TH + cy)*COLS + tx*TW + cx
// Je Zelle: lda <satz>_c<k> + tn ; sta Bildschirm.  Dazu je Zelle Farbe (4 + 4 Zyklen; 2x2 mit Farbe: 52 Zyklen, 39 Byte).
.macro tile_draw(tn, tx, ty)
.cycles tile_draw max=((TILE_CYC_LDA+2*TILE_CYC_STA)*TILE_TW*TILE_TH+TILE_CYC_LDA)
        .repeat TILE_TW * TILE_TH, k
        lda TILE_C0 + k * TILE_COUNT + tn
        sta TILE_SCREEN + ((ty) * TILE_TH + k / TILE_TW) * TILE_COLS + (tx) * TILE_TW + k % TILE_TW
        .endrepeat
.ifndef TILE_NOCOLOR
        lda TILE_COL + tn
        .repeat TILE_TW * TILE_TH, k
        sta TILE_COLORRAM + ((ty) * TILE_TH + k / TILE_TW) * TILE_COLS + (tx) * TILE_TW + k % TILE_TW
        .endrepeat
.endif
.endcycles
.endmacro

.macro tile_draw_color(tn, tx, ty, fc)
.cycles tile_draw_color max=((TILE_CYC_LDA+2*TILE_CYC_STA)*TILE_TW*TILE_TH+2)
        .repeat TILE_TW * TILE_TH, k
        lda TILE_C0 + k * TILE_COUNT + tn
        sta TILE_SCREEN + ((ty) * TILE_TH + k / TILE_TW) * TILE_COLS + (tx) * TILE_TW + k % TILE_TW
        .endrepeat
.ifndef TILE_NOCOLOR
        lda #fc
        .repeat TILE_TW * TILE_TH, k
        sta TILE_COLORRAM + ((ty) * TILE_TH + k / TILE_TW) * TILE_COLS + (tx) * TILE_TW + k % TILE_TW
        .endrepeat
.endif
.endcycles
.endmacro

// Rechteck aus Tile tn: w x h Tiles ab (tx, ty); entrollt, also nur für kleine Flächen; sonst Schleife mit tile_put.
.macro tile_fill(tn, tx, ty, fw, fh)
        .repeat fh, fy
        .repeat fw, fx
        tile_draw tn, tx + fx, ty + fy
        .endrepeat
        .endrepeat
.endmacro

// Ganze Tile-Zeile (Breite der Map) mit Tile tn füllen; Schleife über tile_put (jsr tile_row_a).
.macro tile_row(ty, tn)
        lda #tn
        ldy #ty
        jsr tile_row_a
.endmacro

// Rechteck der Map neu zeichnen (Hintergrund wiederherstellen), Konstanten.
.macro tile_restore(tx, ty, tw, th)
        lda #th
        sta tz_t
        lda #tw
        ldx #tx
        ldy #ty
        jsr tile_restore_a
.endmacro

// ---------------------------------------------------------------- Screens
.macro screen_select(sn)
        lda #sn
        jsr screen_select_a
.endmacro

.macro screen_draw(sn=255)
        .if sn != 255
        lda #sn
        jsr screen_select_a
        .endif
        jsr screen_draw_all
.endmacro

// ---------------------------------------------------------------- Laufzeit
// Ein Zeichen nach (tz_sp),y / Farbe nach (tz_cp),y: Offsets über 255 verlangen einen Seitenwechsel des Zeigers.
// Die Zelle k des Tiles liegt bei Offset (k / TW) * COLS + k % TW.
.macro tz_rt_put
tile_put:                                  ; A = Tile, X = Spalte, Y = Zeile
.cycles tile_put max=(50+22*TILE_TW*TILE_TH)
        sta tz_t
.if TILE_TW == 1
        txa
.elseif TILE_TW == 2
        txa
        asl
.elseif TILE_TW == 4
        txa
        asl
        asl
.elseif TILE_TW == 8
        txa
        asl
        asl
        asl
.else
        lda tile_colofs,x
.endif
        clc
        adc tile_row_lo,y
        sta tz_sp
.ifndef TILE_NOCOLOR
        sta tz_cp
.endif
        lda tile_row_hi,y
        adc #0
        sta tz_sp+1
.ifndef TILE_NOCOLOR
        clc
        adc #>(TILE_COLORRAM - TILE_SCREEN)
        sta tz_cp+1
.endif
        ldx tz_t
        .set tz_pg = 0
        .repeat TILE_TW * TILE_TH, k
        .if ((k / TILE_TW) * TILE_COLS + k % TILE_TW) / 256 != tz_pg
        .set tz_pg = ((k / TILE_TW) * TILE_COLS + k % TILE_TW) / 256
        inc tz_sp+1
        .endif
        ldy #(((k / TILE_TW) * TILE_COLS + k % TILE_TW) & 255)
        lda TILE_C0 + k * TILE_COUNT,x
        sta (tz_sp),y
        .endrepeat
.ifndef TILE_NOCOLOR
        lda TILE_COL,x
        .set tz_pg = 0
        .repeat TILE_TW * TILE_TH, k
        .if ((k / TILE_TW) * TILE_COLS + k % TILE_TW) / 256 != tz_pg
        .set tz_pg = ((k / TILE_TW) * TILE_COLS + k % TILE_TW) / 256
        inc tz_cp+1
        .endif
        ldy #(((k / TILE_TW) * TILE_COLS + k % TILE_TW) & 255)
        sta (tz_cp),y
        .endrepeat
.endif
        rts
.endcycles
.endmacro

// Map der Tile-Zeile Y (Zeiger tz_mp = Anfang der Zeile); verändert A, X; Y bleibt
.macro tz_rt_setmp
tz_setmp:
.ifdef TILE_MAPRAM
        clc
        lda tile_maprow_lo,y
        adc #<TILE_MAPRAM
        sta tz_mp
        lda tile_maprow_hi,y
        adc #>TILE_MAPRAM
        sta tz_mp+1
.else
        ldx tz_idx
        clc
        lda tile_maprow_lo,y
        adc TILE_LO,x
        sta tz_mp
        lda tile_maprow_hi,y
        adc TILE_HI,x
        sta tz_mp+1
.endif
        rts
.endmacro

.macro tz_rt_select
screen_select_a:                           ; A = Screen-Nummer
.if TILE_RLE
        jmp screen_load_rle
.endif
        sta tz_idx
.ifdef TILE_MAPRAM
        tax
        lda TILE_LO,x
        sta tz_sp
        lda TILE_HI,x
        sta tz_sp+1
        lda #<TILE_MAPRAM
        sta tz_cp
        lda #>TILE_MAPRAM
        sta tz_cp+1
        .if (TILE_MW * TILE_MH) >= 256
        ldx #(TILE_MW * TILE_MH) / 256
        ldy #0
.pgl:  lda (tz_sp),y
        sta (tz_cp),y
        iny
        bne .pgl
        inc tz_sp+1
        inc tz_cp+1
        dex
        bne .pgl
        .endif
        .if ((TILE_MW * TILE_MH) & 255) != 0
        ldy #0
.rst:  lda (tz_sp),y
        sta (tz_cp),y
        iny
        cpy #((TILE_MW * TILE_MH) & 255)
        bne .rst
        .endif
.endif
        rts
.endmacro

.macro tz_rt_map
screen_map_get:                            ; X = Spalte, Y = Zeile -> A = Tile-Nummer
        stx tz_t
        jsr tz_setmp
        ldy tz_t
        lda (tz_mp),y
        rts

tile_prop:                                 ; X = Spalte, Y = Zeile -> A = Eigenschaftenbyte
        jsr screen_map_get
        tax
        lda TILE_PROPS,x
        rts
.endmacro

// RLE-Entpacker: A = Screen-Nummer; Paare (Tile, Anzahl) aus dem Map-Feld nach TILE_MAPRAM, bis MW * MH Tiles da sind.
.macro tz_rt_rle
.if TILE_RLE
screen_load_rle:
        sta tz_idx
        tax
        lda TILE_LO,x
        sta tz_sp
        lda TILE_HI,x
        sta tz_sp+1
        lda #<TILE_MAPRAM
        sta tz_cp
        lda #>TILE_MAPRAM
        sta tz_cp+1
        lda #<(TILE_MW * TILE_MH)
        sta tz_mp
        lda #>(TILE_MW * TILE_MH)
        sta tz_mp+1
.pair:  ldy #0
        lda (tz_sp),y
        tax                                ; Tile-Nummer
        iny
        lda (tz_sp),y
        sta tz_t                           ; Anzahl
        clc
        lda tz_sp
        adc #2
        sta tz_sp
        bcc .put
        inc tz_sp+1
.put:   ldy #0
        txa
        sta (tz_cp),y
        inc tz_cp
        bne .c1
        inc tz_cp+1
.c1:    lda tz_mp
        bne .c2
        dec tz_mp+1
.c2:    dec tz_mp
        lda tz_mp
        ora tz_mp+1
        beq .end
        dec tz_t
        bne .put
        jmp .pair
.end:   rts
.endif
.endmacro

// Map lesen und neu zeichnen: tile_erase (X = Spalte, Y = Zeile), tile_restore_a (Rechteck), tile_row_a (ganze Zeile)
.macro tz_rt_erase
tile_erase:                                ; X = Spalte, Y = Zeile
.cycles tile_erase max=(40+50+22*TILE_TW*TILE_TH+20)
        txa
        pha
        tya
        pha
        jsr screen_map_get                 ; X, Y unverändert bis hierher
        sta tz_t
        pla
        tay
        pla
        tax
        lda tz_t
        jmp tile_put
.endcycles

tile_restore_a:                            ; A = Breite, X = Spalte, Y = Zeile, tz_t = Höhe
        pha                                ; Stack (von unten): Breite
        txa
        pha                                ; erste Spalte
        lda tz_t
        pha                                ; Zeilen übrig
        tya
        pha                                ; aktuelle Zeile
        tsx
        lda $0104,x
        pha                                ; Spalten übrig in dieser Zeile (oben)
.cell:  tsx
        lda $0105,x                        ; Breite
        sec
        sbc $0101,x                        ; - übrige Spalten
        clc
        adc $0104,x                        ; + erste Spalte = aktuelle Spalte
        ldy $0102,x                        ; aktuelle Zeile
        tax
        jsr tile_erase
        tsx
        dec $0101,x
        bne .cell
        lda $0105,x                        ; neue Zeile: Spalten zurücksetzen
        sta $0101,x
        inc $0102,x
        dec $0103,x
        bne .cell
        pla
        pla
        pla
        pla
        pla
        rts

.if TILE_MW <= 128
tile_row_a:                                ; A = Tile, Y = Tile-Zeile; füllt MW Tiles
        pha
        sty tz_mp+1
        ldx #TILE_MW - 1
        stx tz_mp
.col:   tsx
        lda $0101,x
        ldx tz_mp
        ldy tz_mp+1
        jsr tile_put
        dec tz_mp
        bpl .col
        pla
        rts
.endif
.endmacro

// Zeigerversion: alle Zellen eines Tiles mit einem Zeiger, Zellspalte in tz_t
.macro tz_rt_draw_ptr
screen_draw_all:
        lda #0
        ldx #TILE_MH
screen_draw_rows:                          ; A = erste Tile-Zeile, X = Anzahl
        tay
        txa
        pha                                ; Stack: Anzahl
        tya
        pha                                ; Stack: Zeile (oben)
        jsr tz_setmp                       ; Y = Zeile
.row:   tsx
        ldy $0101,x                        ; Y = aktuelle Tile-Zeile
        lda tile_row_lo,y
        sta tz_sp
.ifndef TILE_NOCOLOR
        sta tz_cp
.endif
        lda tile_row_hi,y
        sta tz_sp+1
.ifndef TILE_NOCOLOR
        clc
        adc #>(TILE_COLORRAM - TILE_SCREEN)
        sta tz_cp+1
.endif
        lda #0
        sta tz_t
.col:
.cycles screen_draw_tile max=(45+24*TILE_TW*TILE_TH+8*(TILE_TH-1))
        ldy #0
        lda (tz_mp),y
        tax
        inc tz_mp
        bne .nc
        inc tz_mp+1
.nc:    ldy tz_t
        .repeat TILE_TW * TILE_TH, k
        lda TILE_C0 + k * TILE_COUNT,x
        sta (tz_sp),y
.ifndef TILE_NOCOLOR
        lda TILE_COL,x
        sta (tz_cp),y
.endif
        .if k + 1 < TILE_TW * TILE_TH
        .if (k + 1) % TILE_TW != 0
        iny
        .else
        tya
        clc
        adc #TILE_COLS - TILE_TW + 1
        tay
        .endif
        .endif
        .endrepeat
        tya
        clc
        adc #((1 - (TILE_TH - 1) * TILE_COLS) & 255)
        sta tz_t
        cmp #TILE_MW * TILE_TW
.endcycles
        bcs .rowend
        jmp .col
.rowend:
        tsx
        inc $0101,x                        ; nächste Tile-Zeile
        dec $0102,x                        ; Anzahl - 1
        beq .done
        jmp .row
.done:  pla
        pla
        rts
.endmacro

// SMC-Version: je Tile-Zeile werden die Operanden der Schreibbefehle auf die Zeilenadresse gesetzt,
// die Schleife über die Tiles braucht dann nur noch Y = Zellspalte und X = Tile-Nummer.
// Aufbau des Schleifenkörpers (Abstände werden mit .assert geprüft):
//   +0 ldx tz_t (2)  +2 lda map,x (3, Operand bei +3)  +5 tax (1)
//   +6+6k: lda c_k,x (3), sta bild_k,y (3, Operand bei +10+6k)
//   +6+6N: lda col,x (3), +9+6N+3j: sta farbe_j,y (3, Operand bei +10+6N+3j)
.macro tz_rt_draw_smc
screen_draw_all:
        lda #0
        ldx #TILE_MH
screen_draw_rows:                          ; A = erste Tile-Zeile, X = Anzahl
        stx tz_cp+1                        ; Anzahl der Zeilen
        sta tz_cp                          ; aktuelle Zeile
        tay
        jsr tz_setmp
.row:   ldy tz_cp
        lda tile_row_lo,y
        sta tz_sp
        lda tile_row_hi,y
        sta tz_sp+1
        lda tz_mp                          ; Map
        sta @body + 3
        lda tz_mp+1
        sta @body + 4
        .repeat TILE_TW * TILE_TH, k
        lda tz_sp
        .if ((k / TILE_TW) * TILE_COLS + k % TILE_TW) != 0
        clc
        adc #<((k / TILE_TW) * TILE_COLS + k % TILE_TW)
        .endif
        sta @body + 10 + 6 * k
        lda tz_sp+1
        .if ((k / TILE_TW) * TILE_COLS + k % TILE_TW) != 0
        adc #>((k / TILE_TW) * TILE_COLS + k % TILE_TW)
        .endif
        sta @body + 11 + 6 * k
        .endrepeat
.ifndef TILE_NOCOLOR
        .repeat TILE_TW * TILE_TH, k
        lda tz_sp
        clc
        adc #<((k / TILE_TW) * TILE_COLS + k % TILE_TW + TILE_COLORRAM - TILE_SCREEN)
        sta @body + 10 + 6 * TILE_TW * TILE_TH + 3 * k
        lda tz_sp+1
        adc #>((k / TILE_TW) * TILE_COLS + k % TILE_TW + TILE_COLORRAM - TILE_SCREEN)
        sta @body + 11 + 6 * TILE_TW * TILE_TH + 3 * k
        .endrepeat
.endif
        lda #TILE_MW - 1
        sta tz_t
        ldy #(TILE_MW - 1) * TILE_TW
@body:
.cycles screen_draw_tile max=(25+16*TILE_TW*TILE_TH)
        ldx tz_t
        lda $0200,x
        tax
        .repeat TILE_TW * TILE_TH, k
        lda TILE_C0 + k * TILE_COUNT,x
        sta $0200,y
        .endrepeat
.ifndef TILE_NOCOLOR
        lda TILE_COL,x
        .repeat TILE_TW * TILE_TH, k
        sta $0200,y
        .endrepeat
.endif
        dec tz_t
        .repeat TILE_TW
        dey
        .endrepeat
.endcycles
.ifndef TILE_NOCOLOR
        .assert * - @body == 9 + 9 * TILE_TW * TILE_TH + 2 + TILE_TW, "SMC-Schleifenkörper: Abstände stimmen nicht mehr"
.else
        .assert * - @body == 6 + 6 * TILE_TW * TILE_TH + 2 + TILE_TW, "SMC-Schleifenkörper: Abstände stimmen nicht mehr"
.endif
        bmi .rowdone
        jmp @body
.rowdone:
        clc                                ; Map: nächste Zeile
        lda tz_mp
        adc #TILE_MW
        sta tz_mp
        bcc .nc
        inc tz_mp+1
.nc:    inc tz_cp
        dec tz_cp+1
        beq .done
        jmp .row
.done:  rts
.endmacro

.macro tiles_runtime
        .assert TILE_TW > 0 && TILE_TH > 0, "tiles_use fehlt vor tiles_runtime"
        .assert TILE_COUNT <= 256, "mehr als 256 Kacheln: Index passt nicht in ein Byte"
.ifndef TILE_NOCOLOR
        .assert (TILE_COLORRAM - TILE_SCREEN) & 255 == 0, "Bildschirm- und Farbspeicher müssen dasselbe Low-Byte haben"
.endif
        // Karten, die breiter als der Bildschirm sind und nicht in die Byte-Grenzen von screen_draw passen (oder höher als 255 Kacheln
        // sind), zeigt nur die Scrollbibliothek: dann fehlen screen_draw und screen_draw_rows.
        .var tz_draw = 1
        .if TILE_MH > 255 || (TILE_MW * TILE_TW > TILE_COLS && (TILE_MW > 128 || (TILE_MW - 1) * TILE_TW + TILE_TW - 1 + (1 - TILE_SMC) * (TILE_TH - 1) * TILE_COLS > 255))
        .set tz_draw = 0
        .endif
        .if TILE_SMC == 0 && tz_draw
        .assert (TILE_MW - 1) * TILE_TW + (TILE_TH - 1) * TILE_COLS + TILE_TW - 1 <= 255, "Zeigerversion von screen_draw: Kachel zu hoch (Offset über 255), TILE_SMC=1 benutzen"
        .endif
        tz_rt_put
        tz_rt_setmp
        tz_rt_select
        tz_rt_map
        tz_rt_erase
        tz_rt_rle
        .if tz_draw
        .if TILE_SMC
        tz_rt_draw_smc
        .else
        tz_rt_draw_ptr
        .endif
        .endif
        // Tabellen: Adresse der ersten Zelle jeder Tile-Zeile, Map-Zeilen, Spaltenversatz
tile_row_lo:
        .repeat TILE_ROWS / TILE_TH, i
        .byte <(TILE_SCREEN + TILE_COLS * TILE_TH * i)
        .endrepeat
tile_row_hi:
        .repeat TILE_ROWS / TILE_TH, i
        .byte >(TILE_SCREEN + TILE_COLS * TILE_TH * i)
        .endrepeat
tile_maprow_lo:
        .repeat TILE_MH, i
        .byte <(TILE_MW * i)
        .endrepeat
tile_maprow_hi:
        .repeat TILE_MH, i
        .byte >(TILE_MW * i)
        .endrepeat
        .if TILE_TW != 1 && TILE_TW != 2 && TILE_TW != 4 && TILE_TW != 8
tile_colofs:
        .repeat TILE_COLS / TILE_TW + 1, i
        .byte i * TILE_TW
        .endrepeat
        .endif
.endmacro
