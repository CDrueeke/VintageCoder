; ============================================================================================================
; music.inc - kleine Spielroutine für den TED (2 Stimmen) zu einem Song aus dem Tracker
; ============================================================================================================
; Erwartet die Namen aus dem Export der Datei tune.vcsong (Profil plus4.ted.song):
;   tune_order       Reihenfolge der Muster; $FF = Ende, das Byte danach ist die Stelle, an der es weitergeht
;   tune_patterns    je Zeile 4 Byte: Note und Instrument für Stimme 1, dann für Stimme 2
;   tune_ins         je Instrument 32 Byte; Byte 2..17 = Hüllkurve (16 Schritte, einer je Bild)
;   tune_speed       Bilder je Zeile          tune_rows   Zeilen je Muster
;   tune_patsize     Byte je Muster           tune_patterns_count   Zahl der Muster
; Noten: 0 = weiterklingen, $FF = Stimme aus, 1..95 = Ton (C-0 = 1). Die Tonwerte stehen in der Tabelle der
; Systembibliothek <plus4/notes.inc> (note_ted_lo, note_ted_hi).
; Der TED hat EINE Lautstärke für beide Stimmen; die Hüllkurve schaltet deshalb eine Stimme nur ein oder aus.
; Aufruf: jsr music_init, danach einmal je Bild jsr music_play, am Ende jsr music_stop.
; ============================================================================================================
.const VOLUME = 8                 ; volle Lautstärke

; Makros: derselbe Code für beide Stimmen (v = 0 oder 1). Marken mit @ sind in jedem Aufruf neu.
.macro voice_envelope(v)
        lda mus_on + v
        beq @silent
        lda mus_ins + v          ; Instrument * 32 + Schritt
        asl
        asl
        asl
        asl
        asl
        clc
        adc mus_env + v
        tax
        lda tune_ins + 2,x
        beq @silent
        lda mus_mix
        ora #$10 << v            ; Bit 4 = Stimme 1, Bit 5 = Stimme 2
        sta mus_mix
@silent:
        lda mus_env + v
        cmp #15
        beq @hold
        inc mus_env + v
@hold:
.endmacro

.macro voice_row(v)
        lda (mus_ptr),y          ; Note
        beq @skip
        cmp #$ff
        bne @note
        lda #0
        sta mus_on + v
        beq @skip
@note:  tax
        lda note_ted_lo,x
        sta mus_lo + v
        lda note_ted_hi,x
        sta mus_hi + v
        lda #1
        sta mus_on + v
        lda #0
        sta mus_env + v
@skip:  iny
        lda (mus_ptr),y          ; Instrument ($FF = beibehalten)
        cmp #$ff
        beq @same
        sta mus_ins + v
@same:  iny
.endmacro

music_init:
        ldx #0
        stx mus_order
        stx mus_row
        stx mus_tick
        stx mus_on
        stx mus_on + 1
        stx mus_env
        stx mus_env + 1
        rts

music_stop:
        lda #0
        sta TED_SOUND
        rts

; Ein Bild weiter: alle tune_speed Bilder eine neue Zeile, danach in jedem Bild die Hüllkurven.
music_play:
        lda mus_tick
        bne .env
        jsr new_row
.env:   inc mus_tick
        lda mus_tick
        cmp #tune_speed
        bne .sound
        lda #0
        sta mus_tick
.sound: lda #VOLUME
        sta mus_mix
        voice_envelope(0)
        voice_envelope(1)
        lda mus_mix
        sta TED_SOUND
        rts

; Die nächste Zeile lesen. pattern_lo/hi kommen aus .lohitable: je Muster seine Adresse.
new_row:
        ldx mus_order
        lda tune_order,x
        cmp #$ff
        bne .play
        lda tune_order + 1,x
        sta mus_order
        tax
        lda tune_order,x
.play:  tax
        lda pattern_lo,x
        sta mus_ptr
        lda pattern_hi,x
        sta mus_ptr + 1
        lda mus_row              ; Zeile * 4 Byte
        asl
        asl
        tay
        voice_row(0)
        voice_row(1)
; Tonwerte in den TED schreiben. $FF12 gehört auch dem Zeichensatz: nur die unteren zwei Bit ändern.
        lda mus_lo
        sta TED_VOICE1_LO
        lda TED_BITMAP_BASE
        and #%11111100
        ora mus_hi
        sta TED_BITMAP_BASE
        lda mus_lo + 1
        sta TED_VOICE2_LO
        lda mus_hi + 1
        sta TED_VOICE2_HI
        inc mus_row
        lda mus_row
        cmp #tune_rows
        bne .done
        lda #0
        sta mus_row
        inc mus_order
.done:  rts

pattern_lo:
        .lohitable tune_patterns_count, tune_patterns + i * tune_patsize, i
.const pattern_hi = pattern_lo + tune_patterns_count

mus_order: .byte 0
mus_row:   .byte 0
mus_tick:  .byte 0
mus_mix:   .byte 0
mus_on:    .byte 0, 0
mus_env:   .byte 0, 0
mus_ins:   .byte 0, 0
mus_lo:    .byte 0, 0
mus_hi:    .byte 0, 0
