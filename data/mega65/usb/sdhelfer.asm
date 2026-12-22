// ============================================================================================================
// sdhelfer.asm - Hilfsprogramm für die SD-Karte über USB (serieller Monitor)
// ============================================================================================================
// Der PC schreibt dieses Programm über den Monitor nach $1800 und startet es aus BASIC 65 mit SYS 6144. Danach legt er
// je Auftrag eine Anfrage in den Speicher (Monitor "s"), das Programm führt sie aus und antwortet im Speicher; der PC
// liest die Antwort (Monitor "M"). Mit dem Auftrag "Ende" kehrt es per RTS ins BASIC zurück. Ohne Aufträge endet es
// nach rund einer Minute von selbst. Es gibt keine Verbindung zum Netzwerkweg (ethlets), nur sd.inc wird mitbenutzt.
//
// Geschrieben wird nur, wenn die Sektornummer doppelt (einmal invertiert) passt, nicht 0 ist, im vom PC genannten
// Bereich liegt, die Prüfsumme des Puffers stimmt und die Karte im SDHC-Modus ist. Geöffnet wird nur das Schreib-Tor
// $57, nie das für Sektor 0 ($4D); der Steckplatz der Karte wird nie umgeschaltet. Es werden $1800 bis $1EFF benutzt.
// UNGEPRÜFT an einem MEGA65 (Handprüfung docs/handpruefung-mega65-d64-usb.md).
// ============================================================================================================
.target mega65
.cpu 45gs02
#include "../ethlets/sd.inc"
.const ZUSTAND  = $f8                   // Zustandsbyte der Karte
.const ZEIGER   = $f2                   // vier Byte: 32-Bit-Zeiger auf den Sektorpuffer $FFD6E00
.const NAME     = $1c00                 // Name zum Einhängen (vom PC, mit $00 abgeschlossen), zugleich Seite für den Hypervisor
.const PUFFER   = $1d00                 // 512 Byte Sektordaten
.const ORDNER_ZAHL = $1c10              // Ordnerebenen zum Einhängen (vom PC; 0: oberste Ebene)
.const ORDNER_AB   = $80                // Lage der Ordnernamen in der Namensseite ($1C80, je 16 Byte, zuletzt der Dateiname)
// Merker in der Namensseite, damit das Programm davor Platz hat
.const letzte    = $1c20
.const raster    = $1c21
.const leerlauf  = $1c22                // 2 Byte
.const pw_merker = $1c24
.const dienst    = $1c25                // Hypervisor-Dienst zum Einhängen ($40 oder $46)
.const zp_merker = $1c26                // 14 Byte

// Postfach (feste Lage, siehe vc_emu::m65usbsd)
.const KENNUNG   = $1c40                // 4 Byte "VCSD", solange das Programm läuft
.const A_SEKTOR  = $1c50                // Anfrage: Sektor (4)
.const A_GEGEN   = $1c54                // Sektor invertiert (4)
.const A_SUMME   = $1c58                // Summe und Summe der Summen über den Puffer (2)
.const A_BEFEHL  = $1c5a                // 1 lesen, 2 schreiben, 3 einhängen (8), 4 Ende, 5 füllen und schreiben, 6 einhängen (9)
.const A_FUELL   = $1c5b                // Füllbyte zu Befehl 5
.const A_FOLGE   = $1c5c                // Folgenummer 1 bis 255, zuletzt geschrieben
.const B_ERSTER  = $1c60                // erlaubter Schreibbereich (je 4 Byte)
.const B_LETZTER = $1c64
.const R_FOLGE   = $1c70                // Antwort: Folgenummer, zuletzt geschrieben
.const R_ERGEB   = $1c71                // 0 gut, 1 bis 5 wie sd.inc, 6 Hypervisor-Fehler, 7 Ordner nicht erreicht
.const R_KARTE   = $1c72                // $D680
.const R_SUMME   = $1c73                // Summen über den gelesenen Sektor (2)
.const R_GLEICH  = $1c75                // 1: alle 512 Byte sind gleich (R_WERT)
.const R_WERT    = $1c76
.const R_HYPPO   = $1c77                // Fehlercode des Hypervisors beim Einhängen

.org $1800
start:
        php
        sei
        pha
        phx
        phy
        phz
        ldx #13                         // Zeropage $F2 bis $FF sichern
sichern:
        lda $f2,x
        sta zp_merker,x
        dex
        bpl sichern
        lda #$47                        // MEGA65-Register freischalten
        sta $d02f
        lda #$53
        sta $d02f
        lda SD_PUFFERWAHL
        sta PUFFERMERKER
        sta pw_merker
        lda A_FOLGE                     // eine alte Anfrage nicht ausführen
        sta letzte
        lda #$56                        // "VCSD"
        sta KENNUNG
        lda #$43
        sta KENNUNG + 1
        lda #$53
        sta KENNUNG + 2
        lda #$44
        sta KENNUNG + 3
ruhe:
        lda #$00
        sta leerlauf
        sta leerlauf + 1
        lda $d012
        sta raster
warten:
        lda A_FOLGE
        cmp letzte
        bne auftrag
        lda $d012                       // Zeitgrenze: Rückläufe der unteren acht Rasterbits zählen
        cmp raster
        sta raster
        bcs warten
        inc leerlauf
        bne warten
        inc leerlauf + 1
        lda leerlauf + 1
        cmp #$18                        // 6144 Rückläufe, bei PAL rund eine Minute
        bcc warten
        jmp ende

auftrag:
        sta letzte
        lda #$00
        sta ERGEBNIS
        sta R_GLEICH
        sta R_HYPPO
        lda A_BEFEHL
        cmp #$01
        beq lesen
        cmp #$02
        beq zu_schreiben
        cmp #$03
        beq zu_haengen
        cmp #$04
        beq zum_ende
        cmp #$05
        beq zu_fuellen
        cmp #$06
        beq zu_haengen
        lda #$03
        sta ERGEBNIS
        jmp antworten
zu_schreiben:
        jmp schreiben
zu_haengen:
        jmp haengen
zu_fuellen:
        jmp fuellen
zum_ende:
        jsr antwort_schreiben
        jmp ende

// ------------------------------------------------------------------------------------------------ lesen
lesen:
        sektor_pruefen(A_SEKTOR, A_GEGEN, antworten)
        sd_warten(antworten)
        sdhc_pruefen(antworten)
        lda #$80
        tsb SD_PUFFERWAHL
        sd_sektor_setzen(A_SEKTOR)
        lda #$02
        sta SD_BEFEHL
        sd_anlaufen()
        sd_warten(antworten)
        lda SD_BEFEHL
        and #$60
        beq gelesen
        lda #$02
        sta ERGEBNIS
        jmp antworten
gelesen:
        jsr zeiger_setzen
        ldx #$00
        ldz #$00
hole1:
        lda [ZEIGER],z
        sta PUFFER,x
        inz
        inx
        bne hole1
        inc ZEIGER + 1
hole2:
        lda [ZEIGER],z
        sta PUFFER + 256,x
        inz
        inx
        bne hole2
        jsr summe
        lda ZAEHLER
        sta R_SUMME
        lda ZAEHLER + 1
        sta R_SUMME + 1
        jsr gleichheit
        jmp antworten

// ------------------------------------------------------------------------------------------------ schreiben
fuellen:
        ldx #$00
        lda A_FUELL
fuelle:
        sta PUFFER,x
        sta PUFFER + 256,x
        inx
        bne fuelle
schreiben:
        sektor_pruefen(A_SEKTOR, A_GEGEN, antworten)
        lda A_SEKTOR                    // Sektor 0 nie
        ora A_SEKTOR + 1
        ora A_SEKTOR + 2
        ora A_SEKTOR + 3
        beq verboten
        sec                             // sektor - erster: Carry heißt "zu klein"
        lda A_SEKTOR
        sbc B_ERSTER
        lda A_SEKTOR + 1
        sbc B_ERSTER + 1
        lda A_SEKTOR + 2
        sbc B_ERSTER + 2
        lda A_SEKTOR + 3
        sbc B_ERSTER + 3
        bcc verboten
        sec                             // letzter - sektor: Carry heißt "zu groß"
        lda B_LETZTER
        sbc A_SEKTOR
        lda B_LETZTER + 1
        sbc A_SEKTOR + 1
        lda B_LETZTER + 2
        sbc A_SEKTOR + 2
        lda B_LETZTER + 3
        sbc A_SEKTOR + 3
        bcs erlaubt
verboten:
        lda #$04
        sta ERGEBNIS
        jmp antworten
erlaubt:
        jsr summe                       // Puffer gegen die Summe des PC: fängt verlorene Zeichen der seriellen Leitung
        lda ZAEHLER
        cmp A_SUMME
        bne beschaedigt
        lda ZAEHLER + 1
        cmp A_SUMME + 1
        beq bereit
beschaedigt:
        lda #$03
        sta ERGEBNIS
        jmp antworten
bereit:
        sd_warten(antworten)
        sdhc_pruefen(antworten)
        lda #$80
        tsb SD_PUFFERWAHL
        jsr zeiger_setzen
        ldx #$00
        ldz #$00
lege1:
        lda PUFFER,x
        sta [ZEIGER],z
        inz
        inx
        bne lege1
        inc ZEIGER + 1
lege2:
        lda PUFFER + 256,x
        sta [ZEIGER],z
        inz
        inx
        bne lege2
        sd_sektor_setzen(A_SEKTOR)
        lda #$57                        // Schreib-Tor (nicht für Sektor 0), gilt etwa 1 ms
        sta SD_BEFEHL
        lda #$03
        sta SD_BEFEHL
        sd_anlaufen()
        sd_warten(antworten)
        lda SD_BEFEHL
        and #$60
        beq zu_antworten
        lda #$02
        sta ERGEBNIS
zu_antworten:
        jmp antworten

// ------------------------------------------------------------------------------------------------ einhängen
haengen:
        lda NAME
        bne hat_name
        lda #$03
        sta ERGEBNIS
        jmp antworten
hat_name:
        lda #$40                        // Dienst: Laufwerk 0 (Einheit 8)
        sta dienst
        lda A_BEFEHL
        cmp #$06
        bne dienst_gewaehlt
        lda #$46                        // Laufwerk 1 (Einheit 9)
        sta dienst
dienst_gewaehlt:
        lda #$22                        // alle Dateien schließen
        sta $d640
        clv
        jsr stamm
        bcc misslungen
        lda ORDNER_ZAHL
        beq datei                       // oberste Ebene: der Dateiname steht schon da
        sta ZAEHLER                     // Ebene für Ebene hineinwechseln; der letzte Platz ist der Dateiname
        ldx #ORDNER_AB
stufe:
        ldy #$00
ebene:
        lda NAME,x
        sta NAME,y
        inx
        iny
        cpy #$10
        bne ebene
        lda ZAEHLER
        beq datei
        jsr benennen
        bcc ordner_fehlt
        lda #$34                        // Eintrag suchen
        sta $d640
        clv
        bcc ordner_fehlt
        lda #$0c                        // hineinwechseln
        sta $d640
        clv
        bcc ordner_fehlt
        dec ZAEHLER
        jmp stufe
datei:
        jsr benennen
        bcc misslungen
        lda dienst                      // Abbild einhängen (D81 oder D64)
        sta $d640
        clv
        bcc misslungen
        jmp zurueck_in_den_stamm
ordner_fehlt:
        lda #$07
        sta ERGEBNIS
        jmp fehler_holen
misslungen:
        lda #$06
        sta ERGEBNIS
fehler_holen:
        lda #$38                        // Fehlercode des Hypervisors
        sta $d640
        clv
        sta R_HYPPO
zurueck_in_den_stamm:
        jsr stamm

antworten:
        jsr antwort_schreiben
        jmp ruhe

antwort_schreiben:
        lda ERGEBNIS
        sta R_ERGEB
        lda SD_BEFEHL
        sta R_KARTE
        lda letzte
        sta R_FOLGE                     // zuletzt: der PC liest erst dann
        rts

stamm:                                  // ins Stammverzeichnis des aktuellen Laufwerks; Carry: gelungen
        lda #$04                        // aktuelles Laufwerk nach A
        sta $d640
        clv
        tax
        lda #$3c
        sta $d640
        clv
        rts

benennen:                               // NAME abschließen und dem Hypervisor geben; Carry: gelungen
        lda #$00
        sta NAME + 15
        ldy #>NAME
        lda #$2e
        sta $d640
        clv
        rts

ende:
        lda #$00                        // Kennung löschen: das Programm läuft nicht mehr
        sta KENNUNG
        sta KENNUNG + 1
        sta KENNUNG + 2
        sta KENNUNG + 3
        lda pw_merker
        sta SD_PUFFERWAHL
        ldx #13
zurueck:
        lda zp_merker,x
        sta $f2,x
        dex
        bpl zurueck
        plz
        ply
        plx
        pla
        plp
        rts

zeiger_setzen:
        lda #$00                        // $FFD6E00
        sta ZEIGER
        lda #$6e
        sta ZEIGER + 1
        lda #$fd
        sta ZEIGER + 2
        lda #$0f
        sta ZEIGER + 3
        rts

// Summe (ZAEHLER) und Summe der Summen (ZAEHLER + 1) über den Puffer, je modulo 256
summe:
        lda #$00
        sta ZAEHLER
        sta ZAEHLER + 1
        ldx #$00
summe1:
        clc
        lda PUFFER,x
        adc ZAEHLER
        sta ZAEHLER
        clc
        adc ZAEHLER + 1
        sta ZAEHLER + 1
        inx
        bne summe1
summe2:
        clc
        lda PUFFER + 256,x
        adc ZAEHLER
        sta ZAEHLER
        clc
        adc ZAEHLER + 1
        sta ZAEHLER + 1
        inx
        bne summe2
        rts

// Sind alle 512 Byte gleich? Dann muss der PC den Puffer nicht abholen.
gleichheit:
        lda PUFFER
        sta R_WERT
        ldx #$00
vergleich:
        cmp PUFFER,x
        bne ungleich
        cmp PUFFER + 256,x
        bne ungleich
        inx
        bne vergleich
        lda #$01
        sta R_GLEICH
ungleich:
        rts

.assert * <= NAME, "Programm läuft in die Namensseite"
