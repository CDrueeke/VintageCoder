// ============================================================================================================
// udpsumme.inc - UDP-Prüfsumme der Antwort für Ethlets, die ihren Nutzteil ändern
// ============================================================================================================
// Die Ethernet-Hardware des MEGA65 rechnet nur die Prüfsumme des Rahmens (CRC), nicht die von UDP; unter IPv6 verwirft der
// PC ein Paket mit falscher UDP-Prüfsumme. Gerechnet wird aus der Prüfsumme der Anfrage (RFC 1624): für jedes geänderte
// Wort wird das alte abgezogen und das neue dazugezählt. Das Vertauschen von Adressen und Ports ändert die Summe nicht.
//
// Das Carry (C) läuft von Wort zu Wort weiter: zwischen udp_beginnen() und udp_schreiben() darf C nicht verändert
// werden (kein CMP, ADC/SBC nur hier). Worte liegen in Netzreihenfolge: gerade Stelle = oberes Byte.
// ============================================================================================================
.const UDP_SUMME     = $f6              // zwei Byte: unteres, oberes
.const EMPF_UDPSUMME = $6800 + 2 + 60   // Prüfsumme der Anfrage im Empfangspuffer
.const SEND_UDPSUMME = $6800 + 60       // Prüfsumme der Antwort im Sendepuffer (siehe antwort.inc)

.macro udp_beginnen()
        lda EMPF_UDPSUMME + 1
        eor #$ff
        sta UDP_SUMME
        lda EMPF_UDPSUMME
        eor #$ff
        sta UDP_SUMME + 1
        clc
.endmacro

// "alt": Adresse des Worts im Empfangspuffer; "neu_oben"/"neu_unten": woher die beiden neuen Bytes kommen
.macro udp_wort_ersetzen(alt, neu_oben, neu_unten)
        lda alt + 1
        eor #$ff
        adc UDP_SUMME
        sta UDP_SUMME
        lda alt
        eor #$ff
        adc UDP_SUMME + 1
        sta UDP_SUMME + 1
        lda neu_unten
        adc UDP_SUMME
        sta UDP_SUMME
        lda neu_oben
        adc UDP_SUMME + 1
        sta UDP_SUMME + 1
.endmacro

// 256 Byte ersetzen: alte ab "alt" im Empfangspuffer, neue über den 32-Bit-Zeiger "zeiger"; X und Z müssen 0 sein
// (und sind es danach wieder)
.macro udp_seite_ersetzen(alt, zeiger)
@wort:
        lda alt + 1,x
        eor #$ff
        adc UDP_SUMME
        sta UDP_SUMME
        lda alt,x
        eor #$ff
        adc UDP_SUMME + 1
        sta UDP_SUMME + 1
        inz
        lda [zeiger],z
        adc UDP_SUMME
        sta UDP_SUMME
        dez
        lda [zeiger],z
        adc UDP_SUMME + 1
        sta UDP_SUMME + 1
        inz
        inz
        inx
        inx
        bne @wort
.endmacro

// Letztes Carry einrechnen und die Prüfsumme in den Sendepuffer schreiben (0 wird als $FFFF gesendet)
.macro udp_schreiben()
        bcc @ohne
        inc UDP_SUMME
        bne @ohne
        inc UDP_SUMME + 1
        bne @ohne
        inc UDP_SUMME
@ohne:
        lda UDP_SUMME
        and UDP_SUMME + 1
        cmp #$ff
        bne @schreiben
        lda #$00
        sta UDP_SUMME
        sta UDP_SUMME + 1
@schreiben:
        lda UDP_SUMME + 1
        eor #$ff
        sta SEND_UDPSUMME
        lda UDP_SUMME
        eor #$ff
        sta SEND_UDPSUMME + 1
.endmacro
