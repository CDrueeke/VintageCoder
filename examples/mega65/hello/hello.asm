; ============================================================================================================
; hello.asm - Hallo auf dem MEGA65: alle 256 Farben im Rahmen
; ============================================================================================================
; Das Programm begrüßt dich und lässt die 256 Farben der Palette als Streifen durch den Rahmen laufen. Nebenbei
; zeigt es zwei Besonderheiten des Prozessors 45GS02: den 32-Bit-Zeiger [zp],z und das 32-Bit-Register Q.
; Bedienung: F5 startet den Build und dann das Programm. Zurück geht es mit der Reset-Taste.
;
; DIESE DIREKTIVEN UND FUNKTIONEN VON VINTAGECODER (VCASM) KOMMEN VOR:
;   .target / .cpu      System und Prozessor        #include <...>   Datei der Systembibliothek
;   .const              benannte Konstante          .org             Ladeadresse
;   .basicstub          BASIC-Zeile mit SYS         .petscii         Text für die KERNAL-Ausgabe
;   .assert             Prüfung beim Build          vic2.border      Registername aus der Hardwaredatenbank
;   mega65_enable_vic4  Makro der Bibliothek, schaltet die Register des VIC-IV frei
; ============================================================================================================
.target mega65
.cpu 45gs02 { illegals = deny }
#include <mega65/gs4502.asm>     ; Makro mega65_enable_vic4 und die Registernamen

.const CHROUT = $ffd2            ; KERNAL: ein Zeichen ausgeben
.const RASTER = $d012            ; aktuelle Rasterzeile (untere 8 Bit)
.const POINTER = $40             ; 4 Byte in der Zeropage für den 32-Bit-Zeiger

.org $2001                       ; hier beginnt der BASIC-Speicher des BASIC 65
.basicstub start                 ; "10 SYS ...", damit RUN das Programm startet

start:
        ; Begrüßung über das Betriebssystem ausgeben: Zeichen für Zeichen, bis das Byte 0 kommt.
        ldx #0
print:  lda message,x
        beq ready
        phx                      ; X retten: CHROUT darf es verändern
        jsr CHROUT
        plx
        inx
        bne print

ready:  sei                      ; Interrupts aus, der Streifeneffekt braucht die ganze Zeit
        mega65_enable_vic4       ; VIC-IV freischalten ($47, $53 nach $D02F): jetzt zählen alle 8 Bit der Farbregister

        ; 32-BIT-ZEIGER: vier Byte in der Zeropage, niedrigstes zuerst. Damit erreicht man den ganzen Speicher, hier $0001_0000.
        lda #$00
        sta POINTER
        sta POINTER + 1
        sta POINTER + 3
        lda #$01
        sta POINTER + 2
        ldz #$00                 ; Z ist der Index zum Zeiger
        lda #$ff
        sta [POINTER],z          ; ein Byte nach $0001_0000 schreiben
        ldq POINTER              ; den Zeiger als EINEN 32-Bit-Wert in das Register Q laden
        inq                      ; um eins erhöhen
        stq POINTER              ; und zurückschreiben

        ; HAUPTSCHLEIFE: Rasterzeile = Farbnummer. So erscheinen alle 256 Farben untereinander im Rahmen.
bars:   lda RASTER
        sta vic2.border          ; $D020 mit dem Namen aus der Hardwaredatenbank
        bra bars                 ; BRA springt immer (45GS02)

; .petscii legt den Text so ab, wie CHROUT ihn erwartet. 147 = Bildschirm löschen, 13 = neue Zeile.
message:
        .byte 147, 13, 13
        .petscii "  hallo mega65!"
        .byte 13, 13
        .petscii "  256 farben tanzen fuer dich im rahmen."
        .byte 13, 13
        .petscii "  viel spass beim programmieren!"
        .byte 13, 0

.assert * < $a000, "Programm zu gross"
