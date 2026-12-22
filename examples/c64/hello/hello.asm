; ============================================================================================================
; hello.asm - Hallo auf dem C64: ein farbiger Gruß
; ============================================================================================================
; Das Programm schreibt eine Begrüßung und alle 16 Farben mit Namen auf den Bildschirm und färbt den Rahmen
; Zeile für Zeile ein (Rasterstreifen).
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
.target c64
.cpu 6510 { illegals = deny }

; Die Systembibliothek kennt die Registernamen. Diese Datei enthält nur Konstanten, erzeugt also keinen Code.
#include <c64/hardware.asm>

; Eigene Konstanten: so steht im Code ein Name statt einer Zahl.
.const SCREEN = SCREEN_RAM      ; Bildschirmspeicher
.const COLORS = COLOR_RAM      ; Farbspeicher
.const COLUMNS = 40
.const CHROUT = $ffd2          ; KERNAL: ein Zeichen ausgeben
.const LAST_LINE = 251        ; hier, unter dem Bild, wird die Taste abgefragt

; Ladeadresse (Anfang des BASIC-Speichers) und BASIC-Zeile "10 SYS ...".
.org $0801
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
        sta VIC_BGCOLOR0

        ; Jetzt die Texte. Jeder Aufruf ist eine Zeile auf dem Schirm.
        centered(2, text0, text0_end, 1)
        centered(4, text1, text1_end, 15)
        swatch(7, 8, 0)
        print_at(7, 11, text2, text2_end, 11)
        swatch(8, 8, 1)
        print_at(8, 11, text3, text3_end, 1)
        swatch(9, 8, 2)
        print_at(9, 11, text4, text4_end, 2)
        swatch(10, 8, 3)
        print_at(10, 11, text5, text5_end, 3)
        swatch(11, 8, 4)
        print_at(11, 11, text6, text6_end, 4)
        swatch(12, 8, 5)
        print_at(12, 11, text7, text7_end, 5)
        swatch(13, 8, 6)
        print_at(13, 11, text8, text8_end, 6)
        swatch(14, 8, 7)
        print_at(14, 11, text9, text9_end, 7)
        swatch(7, 23, 8)
        print_at(7, 26, text10, text10_end, 8)
        swatch(8, 23, 9)
        print_at(8, 26, text11, text11_end, 9)
        swatch(9, 23, 10)
        print_at(9, 26, text12, text12_end, 10)
        swatch(10, 23, 11)
        print_at(10, 26, text13, text13_end, 11)
        swatch(11, 23, 12)
        print_at(11, 26, text14, text14_end, 12)
        swatch(12, 23, 13)
        print_at(12, 26, text15, text15_end, 13)
        swatch(13, 23, 14)
        print_at(13, 26, text16, text16_end, 14)
        swatch(14, 23, 15)
        print_at(14, 26, text17, text17_end, 15)
        centered(19, text18, text18_end, 7)
        centered(22, text19, text19_end, 12)

; HAUPTSCHLEIFE: Die aktuelle Rasterzeile ist der Index in die Farbtabelle; die Rahmenfarbe folgt also dem Elektronenstrahl.
frame:  ldx VIC_RASTER
        lda bars,x
        sta VIC_BORDERCOLOR
        cpx #LAST_LINE          ; unterhalb des Bildes angekommen?
        bne frame
        jsr input_poll          ; Bibliothek: Joystick und Tastatur lesen; A = Bitmaske
        and #IN_FIRE            ; Feuer oder Leertaste neu gedrückt?
        bne leave
.wait:  cpx VIC_RASTER       ; warten, bis die Zeile vorbei ist (nur einmal je Bild abfragen)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; erst weiter, wenn die Taste losgelassen ist
        lda #14                 ; Farben wie nach dem Einschalten
        sta VIC_BORDERCOLOR
        lda #6
        sta VIC_BGCOLOR0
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

; DATEN. .screencode legt die Bildschirmcodes ab. Kleinbuchstaben in der Quelle erscheinen als Großbuchstaben
; (so ist der Computer nach dem Einschalten eingestellt).
text0:   .screencode "hallo c64!"
text0_end:
text1:   .screencode "schau, wie bunt dein rahmen ist"
text1_end:
text2:   .screencode "schwarz"
text2_end:
text3:   .screencode "weiss"
text3_end:
text4:   .screencode "rot"
text4_end:
text5:   .screencode "tuerkis"
text5_end:
text6:   .screencode "violett"
text6_end:
text7:   .screencode "gruen"
text7_end:
text8:   .screencode "blau"
text8_end:
text9:   .screencode "gelb"
text9_end:
text10:  .screencode "orange"
text10_end:
text11:  .screencode "braun"
text11_end:
text12:  .screencode "hellrot"
text12_end:
text13:  .screencode "dunkelgrau"
text13_end:
text14:  .screencode "grau"
text14_end:
text15:  .screencode "hellgruen"
text15_end:
text16:  .screencode "hellblau"
text16_end:
text17:  .screencode "hellgrau"
text17_end:
text18:  .screencode "viel spass beim programmieren!"
text18_end:
text19:  .screencode "leertaste: auf wiedersehen"
text19_end:

; FARBTABELLE für die Streifen: .fill 256, Ausdruck, i erzeugt 256 Bytes; der Ausdruck wird für jedes i
; (die Rasterzeile) beim BUILD ausgerechnet. Das Programm selbst rechnet nichts.
bars:   .fill 256, (i >> 3) & 15, i

; Die Eingabebibliothek steht am Ende, weil hier echter Code eingefügt wird. Sie liefert input_init,
; input_poll und input_wait_release und die Konstanten IN_UP ... IN_FIRE. Tasten: Z links, X rechts, Q hoch,
; A runter, Leertaste Feuer.
#include <c64/input.asm>

; Prüfung beim Build: "*" ist die aktuelle Adresse. So fällt es auf, wenn das Programm zu groß wird.
.assert * <= $a000, "Programm passt nicht in den freien Speicher"
