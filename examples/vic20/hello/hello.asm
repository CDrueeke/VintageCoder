; ============================================================================================================
; hello.asm - Hallo auf dem VC-20: ein farbiger Gruß
; ============================================================================================================
; Begrüßung, Farbnamen und Rahmenstreifen in den acht Rahmenfarben. Läuft auf dem VC-20 OHNE Speichererweiterung
; (Bildschirm bei $1E00, Farbspeicher bei $9600).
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
.target vic20
.cpu nmos6502 { illegals = deny }

; Die Systembibliothek kennt die Registernamen. Diese Datei enthält nur Konstanten, erzeugt also keinen Code.
#include <vic20/hardware.asm>

; Eigene Konstanten: so steht im Code ein Name statt einer Zahl.
.const SCREEN = $1e00      ; Bildschirmspeicher
.const COLORS = $9600      ; Farbspeicher
.const COLUMNS = 22
.const CHROUT = $ffd2          ; KERNAL: ein Zeichen ausgeben
.const LAST_LINE = 140        ; hier, unter dem Bild, wird die Taste abgefragt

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
        lda #$08                ; Bildschirm und Rahmen schwarz (Bit 3: normale Darstellung)
        sta $900f

        ; Jetzt die Texte. Jeder Aufruf ist eine Zeile auf dem Schirm.
        centered(1, text0, text0_end, 1)
        centered(3, text1, text1_end, 3)
        swatch(6, 6, 0)
        print_at(6, 9, text2, text2_end, 1)
        swatch(7, 6, 1)
        print_at(7, 9, text3, text3_end, 1)
        swatch(8, 6, 2)
        print_at(8, 9, text4, text4_end, 2)
        swatch(9, 6, 3)
        print_at(9, 9, text5, text5_end, 3)
        swatch(10, 6, 4)
        print_at(10, 9, text6, text6_end, 4)
        swatch(11, 6, 5)
        print_at(11, 9, text7, text7_end, 5)
        swatch(12, 6, 6)
        print_at(12, 9, text8, text8_end, 6)
        swatch(13, 6, 7)
        print_at(13, 9, text9, text9_end, 7)
        centered(17, text10, text10_end, 7)
        centered(20, text11, text11_end, 1)

; HAUPTSCHLEIFE: Die aktuelle Rasterzeile ist der Index in die Farbtabelle; die Rahmenfarbe folgt also dem Elektronenstrahl.
frame:  ldx $9004
        lda bars,x
        sta $900f
        cpx #LAST_LINE          ; unterhalb des Bildes angekommen?
        bne frame
        jsr input_poll          ; Bibliothek: Joystick und Tastatur lesen; A = Bitmaske
        and #IN_FIRE            ; Feuer oder Leertaste neu gedrückt?
        bne leave
.wait:  cpx $9004       ; warten, bis die Zeile vorbei ist (nur einmal je Bild abfragen)
        beq .wait
        jmp frame

leave:  jsr input_wait_release  ; erst weiter, wenn die Taste losgelassen ist
        lda #27                 ; weißer Grund, türkiser Rahmen
        sta $900f
        cli
        lda #147                ; Steuerzeichen "Bildschirm löschen"
        jmp CHROUT              ; ausgeben und mit dessen RTS ins BASIC zurück

; Bildschirm mit Leerzeichen füllen (22 x 23 = 506 Zeichen).
clear_screen:
        ldx #253
        lda #$20
.loop:  sta SCREEN - 1,x
        sta SCREEN + 252,x
        dex
        bne .loop
        rts

; DATEN. .screencode legt die Bildschirmcodes ab. Kleinbuchstaben in der Quelle erscheinen als Großbuchstaben
; (so ist der Computer nach dem Einschalten eingestellt).
text0:   .screencode "hallo vc-20!"
text0_end:
text1:   .screencode "acht farben fuer dich"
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
text10:  .screencode "schau auf den rahmen"
text10_end:
text11:  .screencode "leertaste: tschuess"
text11_end:

; FARBTABELLE für die Streifen: .fill 256, Ausdruck, i erzeugt 256 Bytes; der Ausdruck wird für jedes i
; (die Rasterzeile) beim BUILD ausgerechnet. Das Programm selbst rechnet nichts.
bars:   .fill 256, $08 | ((i >> 2) & 7), i

; Die Eingabebibliothek steht am Ende, weil hier echter Code eingefügt wird. Sie liefert input_init,
; input_poll und input_wait_release und die Konstanten IN_UP ... IN_FIRE. Tasten: Z links, X rechts, Q hoch,
; A runter, Leertaste Feuer.
#include <vic20/input.asm>

; Prüfung beim Build: "*" ist die aktuelle Adresse. So fällt es auf, wenn das Programm zu groß wird.
.assert * <= $1e00, "Programm passt nicht in den freien Speicher"
