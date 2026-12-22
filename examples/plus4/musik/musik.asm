; ============================================================================================================
; musik.asm - Musik aus dem Tracker auf dem C16 und dem Plus/4 (TED, 2 Stimmen)
; ============================================================================================================
; Spielt den Song music/tune.vcsong. Öffne die Datei im Tracker, ändere Töne und drücke F7: der Assembler wandelt
; den Song beim Build selbst um. Zwei Farbfelder leuchten, wenn ihre Stimme klingt.
; Bedienung: F5 startet den Build und dann das Programm. Leertaste oder Feuerknopf: zurück zum BASIC. Läuft auf dem C16 mit 16 KB.
;
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .include "….vcsong"  Mediendatei aus dem Tracker: Daten tune_order, tune_patterns, tune_ins und Konstanten
;   .include "lib/…"     eine eigene Quelldatei einbinden
;   #include <...>       Systembibliothek: Notentabelle, Eingabe, Zeit
;   .lohitable           Adresstabelle (in lib/music.inc)    .macro / .endmacro  derselbe Code für beide Stimmen
;   .const / .org / .basicstub / .screencode / .assert
; ============================================================================================================
; Ziel Plus/4 mit 16 KB (C16). Das PRG läuft ebenso auf dem Plus/4; die Prüfung am Ende hält es in 16 KB.
.target plus4
.cpu 7501 { illegals = deny }
#include <plus4/hardware.asm>

.const CHROUT  = $ffd2
.const mus_ptr = $d8              ; zwei freie Byte in der Zeropage

.org $1001
.basicstub start

.macro show_voice(v)
        ldy #$11                 ; dunkel
        lda mus_mix
        and #$10 << v
        beq @off
        ldy #$55 + v * 8         ; leuchtend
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
        lda #$a0                 ; die Farbfelder: gefüllte Zeichen
.bars:  sta SCREEN_RAM + 10 * 40 + 20,x
        sta SCREEN_RAM + 14 * 40 + 20,x
        dex
        bpl .bars

; Einmal je Bild: eine Stufe Musik spielen, die Farbfelder zeigen, die Tasten lesen.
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

text0:  .screencode "musik aus dem tracker"
text0_end:
text1:  .screencode "stimme 1"
text1_end:
text2:  .screencode "stimme 2"
text3:  .screencode "leertaste: auf wiedersehen"
text3_end:

.include "lib/music.inc"
#include <plus4/notes.inc>
#include <plus4/input.asm>
#include <plus4/timing.asm>

; Die Songdaten: die Datei aus dem Tracker, beim Build umgewandelt.
.include "music/tune.vcsong"

.assert * <= $4000, "Programm passt nicht in den C16 mit 16 KB"
