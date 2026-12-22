; ============================================================================================================
; music.inc - a small player for the TED (2 voices) for a song from the tracker
; ============================================================================================================
; Expects the names from the export of tune.vcsong (profile plus4.ted.song):
;   tune_order       order of the patterns; $FF = end, the byte after it is the position to continue at
;   tune_patterns    4 bytes per row: note and instrument for voice 1, then for voice 2
;   tune_ins         32 bytes per instrument; bytes 2..17 = envelope (16 steps, one per frame)
;   tune_speed       frames per row           tune_rows   rows per pattern
;   tune_patsize     bytes per pattern        tune_patterns_count   number of patterns
; Notes: 0 = keep sounding, $FF = voice off, 1..95 = tone (C-0 = 1). The tone values come from the table of the
; system library <plus4/notes.inc> (note_ted_lo, note_ted_hi).
; The TED has ONE volume for both voices; the envelope therefore only switches a voice on or off.
; Call: jsr music_init, then jsr music_play once per frame, jsr music_stop at the end.
; ============================================================================================================
.const VOLUME = 8                 ; full volume

; Macros: the same code for both voices (v = 0 or 1). Labels with @ are unique in every expansion.
.macro voice_envelope(v)
        lda mus_on + v
        beq @silent
        lda mus_ins + v          ; instrument * 32 + step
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
        ora #$10 << v            ; bit 4 = voice 1, bit 5 = voice 2
        sta mus_mix
@silent:
        lda mus_env + v
        cmp #15
        beq @hold
        inc mus_env + v
@hold:
.endmacro

.macro voice_row(v)
        lda (mus_ptr),y          ; note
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
        lda (mus_ptr),y          ; instrument ($FF = keep)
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

; One frame further: a new row every tune_speed frames, then the envelopes in every frame.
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

; Read the next row. pattern_lo/hi come from .lohitable: one address per pattern.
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
        lda mus_row              ; row * 4 bytes
        asl
        asl
        tay
        voice_row(0)
        voice_row(1)
; Write the tone values to the TED. $FF12 also belongs to the character set: change only the lower two bits.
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
