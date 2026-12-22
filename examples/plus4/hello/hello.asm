; ============================================================================================================
; hello.asm - Hallo auf dem C16 und Plus/4: ein farbiger Gruß
; ============================================================================================================
; Der TED kann 16 Farbtöne in 8 Helligkeiten (121 verschiedene Farben, denn Schwarz bleibt schwarz). Das Programm
; zeigt sie als Farbfeld und lässt sie als Streifen durch den Rahmen laufen. Passt in den C16 mit 16 KB und läuft
; unverändert auf dem Plus/4.
; Bedienung: mit F5 den Build und dann das Programm starten. Die Leertaste (oder der Feuerknopf) führt zurück zum BASIC.
;
; DIESES BEISPIEL ZEIGT DIESE ASSEMBLER-DIREKTIVEN UND -FUNKTIONEN VON VINTAGECODER (VCASM):
;   .target / .cpu      für welches System und welchen Prozessor übersetzt wird
;   #include <...>      bindet eine Datei der mitgelieferten Systembibliothek ein
;   .const              benannte Konstante
;   .org / .basicstub   Ladeadresse und die BASIC-Zeile mit SYS, damit RUN das Programm startet
;   .macro / .endmacro  eigene Befehlsfolge mit Parametern
;   .screencode         Text als Bildschirmcodes (so wie er im Bildschirmspeicher steht)
;   .fill               berechnete Tabelle; i ist die laufende Nummer
;   < und >             niedriges und hohes Byte einer Adresse
;   .assert             Prüfung beim Build: bricht mit Meldung ab, wenn die Bedingung nicht stimmt
;   lokale Labels       .name gilt nur bis zum nächsten Label ohne Punkt
; ============================================================================================================
; Zielsystem und Prozessor. "illegals = deny": undokumentierte Befehle sind hier ein Fehler.
.target c16
.cpu 7501 { illegals = deny }

; Die Systembibliothek kennt die Registernamen. Diese Datei enthält nur Konstanten, erzeugt also keinen Code.
#include <plus4/hardware.asm>

; Eigene Konstanten: so steht im Code ein Name statt einer Zahl.
.const SCREEN = SCREEN_RAM      ; Bildschirmspeicher
.const COLORS = COLOR_RAM      ; Farbspeicher
.const COLUMNS = 40
.const CHART_ROW = 6           ; erste Zeile des Farbfelds
.const CHART_COL = 4
.const CHROUT = $ffd2          ; KERNAL: ein Zeichen ausgeben
.const LAST_LINE = 251        ; hier, unter dem Bild, wird die Taste abgefragt

; Ladeadresse (Anfang des BASIC-Speichers) und BASIC-Zeile "10 SYS ...".
.org $1001
.basicstub start

; MAKRO: schreibt den Text bei "from" (Länge "length") nach Zeile "row", Spalte "col" in Farbe "color".
; Beim Build wird an jeder Aufrufstelle der ganze Code eingesetzt und die Adresse ausgerechnet.
; @loop ist ein Label, die in jedem Aufruf neu ist.
; Die Klammern um (col) sind wichtig: Parameter werden als Text eingesetzt.
; Die Länge ergibt sich aus Anfang und Ende des Textes: du kannst ihn ändern, ohne etwas nachzuzählen.
.macro print_at(row, col, from, to, color)
        ldx #to - from - 1
@loop:  lda from,x
        sta SCREEN + row * COLUMNS + (col),x
        lda #color
        sta COLORS + row * COLUMNS + (col),x
        dex
        bpl @loop
.endmacro

; MAKRO: ein Farbmuster aus zwei ausgefüllten Zeichen (Code $A0 = invertiertes Leerzeichen).
.macro swatch(row, col, color)
        lda #$a0
        sta SCREEN + row * COLUMNS + col
        sta SCREEN + row * COLUMNS + col + 1
        lda #color
        sta COLORS + row * COLUMNS + col
        sta COLORS + row * COLUMNS + col + 1
.endmacro

; MAKRO: Text mittig ausgeben. Die Spalte rechnet der Assembler aus (>> 1 = halbieren).
.macro centered(row, from, to, color)
        print_at(row, (COLUMNS - (to - from)) >> 1, from, to, color)
.endmacro

start:
        ; Interrupts aus: der Streifeneffekt braucht die Rechenzeit ganz für sich.
        sei
        jsr input_init          ; Eingabebibliothek vorbereiten
        jsr clear_screen
        lda #$00                ; Hintergrund schwarz
        sta TED_BGCOLOR

        ; Jetzt die Texte. Jeder Aufruf ist eine Zeile auf dem Schirm.
        centered(1, text0, text0_end, $71)
        centered(3, text1, text1_end, $55)
        centered(17, text2, text2_end, $57)
        centered(18, text3, text3_end, $53)
        centered(22, text4, text4_end, $71)
        jsr color_chart

; HAUPTSCHLEIFE: Die aktuelle Rasterzeile ist der Index in die Farbtabelle; die Rahmenfarbe folgt also dem Elektronenstrahl.
frame:  ldx TED_RASTER_LO
        lda bars,x
        sta TED_BORDERCOLOR
        cpx #LAST_LINE          ; unterhalb des Bildes angekommen?
        bne frame
        jsr input_poll          ; Bibliothek: Joystick und Tastatur lesen; A = Bitmaske
        and #IN_FIRE            ; Feuer oder Leertaste neu gedrückt?
        bne leave
.wait:  cpx TED_RASTER_LO       ; warten, bis die Zeile vorbei ist (nur einmal je Bild abfragen)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; erst weiter, wenn die Taste losgelassen ist
        lda #$ee
        sta TED_BORDERCOLOR
        lda #$71                ; heller Hintergrund wie nach dem Einschalten
        sta TED_BGCOLOR
        cli
        lda #147                ; Steuerzeichen "Bildschirm löschen"
        jmp CHROUT              ; ausgeben und mit dessen RTS ins BASIC zurück

; Bildschirm mit Leerzeichen füllen (4 Seiten zu 250 Byte = 1000 Zeichen).
clear_screen:
        ldx #250
        lda #$20
.loop:  sta SCREEN - 1,x
        sta SCREEN + 249,x
        sta SCREEN + 499,x
        sta SCREEN + 749,x
        dex
        bne .loop
        rts

; FARBFELD: 8 Zeilen (Helligkeit 0..7) zu je 16 Feldern (Farbton 0..15), jedes zwei Zeichen breit.
; Beim TED steht im Farbspeicher: Bits 4-6 Helligkeit, Bits 0-3 Farbton. ".repeat 8, row" wiederholt den Block
; beim Build achtmal; "row" zählt von 0 bis 7.
color_chart:
        ldx #31
.loop:  txa
        lsr                     ; X / 2 = Farbton
        sta hue
        .repeat 8, row
        lda #$a0
        sta SCREEN + (CHART_ROW + row) * COLUMNS + CHART_COL,x
        lda hue
        ora #row << 4
        sta COLORS + (CHART_ROW + row) * COLUMNS + CHART_COL,x
        .endrepeat
        dex
        bmi .done
        jmp .loop
.done:  rts
hue:    .byte 0

; DATEN. .screencode legt die Bildschirmcodes ab. Kleinbuchstaben in der Quelle erscheinen als Großbuchstaben
; (so ist der Computer nach dem Einschalten eingestellt).
text0:   .screencode "hallo c16 und plus/4!"
text0_end:
text1:   .screencode "121 farben warten auf dich"
text1_end:
text2:   .screencode "nach rechts: die farbtoene"
text2_end:
text3:   .screencode "nach unten: immer heller"
text3_end:
text4:   .screencode "leertaste: auf wiedersehen"
text4_end:

; FARBTABELLE für die Streifen: .fill 256, Ausdruck, i erzeugt 256 Bytes; der Ausdruck wird für jedes i
; (die Rasterzeile) beim BUILD ausgerechnet. Das Programm selbst rechnet nichts.
bars:   .fill 256, ((i >> 3) & 7) << 4 | (((i >> 3) / 8 + (i >> 3)) & 15), i

; Die Eingabebibliothek steht am Ende, weil hier echter Code eingefügt wird. Sie liefert input_init,
; input_poll und input_wait_release und die Konstanten IN_UP ... IN_FIRE. Tasten: Z links, X rechts, Q hoch,
; A runter, Leertaste Feuer.
#include <plus4/input.asm>

; Prüfung beim Build: "*" ist die aktuelle Adresse. So fällt es auf, wenn das Programm zu groß wird.
.assert * <= $4000, "Programm passt nicht in den freien Speicher"
