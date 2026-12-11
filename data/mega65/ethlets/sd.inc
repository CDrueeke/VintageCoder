// ============================================================================================================
// sd.inc - gemeinsame Teile der SD-Karten-Ethlets (Sektor lesen und schreiben)
// ============================================================================================================
// Lage im Nutzteil (alle SD-Ethlets): Folgenummer $BE, Daten $C0 (512 Byte), Ergebnis $2C0, Zustandsbyte der Karte $2C1.
// Ergebnisse: $00 gut, $01 Karte bleibt beschäftigt, $02 Karte meldet Fehler, $03 Paket beschädigt (nichts getan),
// $04 Sektor außerhalb des freigegebenen Bereichs (nichts getan), $05 Karte nicht im SDHC-Modus (nichts getan).
// Der PC schickt das Ergebnisfeld mit $FF; ein bloßes Echo gilt also nie als Erfolg.
//
// Es wird die Karte benutzt, die der Hypervisor gewählt hat; die Ethlets schalten den Steckplatz nie um und öffnen nie das
// Schreib-Tor für Sektor 0 ($4D). Damit kann die Partitionstabelle auch bei einem Fehler nicht überschrieben werden.
// UNGEPRÜFT: noch nicht an einem MEGA65 gelaufen.
// ============================================================================================================
.const SD_BEFEHL     = $d680           // lesen: Zustand (Bit 0/1 beschäftigt, 4 SDHC, 5/6 Fehler, 7 zweite Karte)
.const SD_SEKTOR     = $d681           // Sektornummer, 4 Byte, kleine Zahl zuerst
.const SD_PUFFER     = $6e00           // Sektorpuffer $FFD6E00 (Megabyte $FF, Bank $0D)
.const SD_PUFFERWAHL = $d689           // Bit 7: Sektorpuffer der SD-Karte statt des Diskettenlaufwerks
.const ZAEHLER       = $fb             // drei Byte Zeitgrenze in der Zeropage
.const ERGEBNIS      = $fe             // Ergebnis in der Zeropage
.const PUFFERMERKER  = $fa             // Pufferwahl vor dem Ethlet; wird wiederhergestellt (das DOS rechnet mit ihr)

// Wartet, bis die Karte nicht mehr beschäftigt ist; nach etwa zwei Sekunden Ergebnis $01 und Sprung nach "ende"
.macro sd_warten(ende)
        lda #$00
        sta ZAEHLER
        sta ZAEHLER + 1
        lda #$40
        sta ZAEHLER + 2
@schleife:
        lda SD_BEFEHL
        and #$03
        beq @frei
        dec ZAEHLER
        bne @schleife
        dec ZAEHLER + 1
        bne @schleife
        dec ZAEHLER + 2
        bne @schleife
        lda #$01
        sta ERGEBNIS
        jmp ende
@frei:
.endmacro

// Zwei volle Rasterzeilen warten: der Kartenbaustein meldet "beschäftigt" erst kurz nach dem Befehl
.macro sd_anlaufen()
        ldx #$03
@zeile:
        lda $d012
@gleich:
        cmp $d012
        beq @gleich
        dex
        bne @zeile
.endmacro

// Sektornummer aus dem Paket in die Register
.macro sd_sektor_setzen(sektor)
        lda sektor
        sta SD_SEKTOR
        lda sektor + 1
        sta SD_SEKTOR + 1
        lda sektor + 2
        sta SD_SEKTOR + 2
        lda sektor + 3
        sta SD_SEKTOR + 3
.endmacro

// Prüft die doppelt (einmal invertiert) übertragene Sektornummer; bei Abweichung Ergebnis $03
.macro sektor_pruefen(sektor, gegen, ende)
        ldx #$03
@vergleich:
        lda sektor,x
        eor gegen,x
        cmp #$ff
        beq @passt
        lda #$03
        sta ERGEBNIS
        jmp ende
@passt:
        dex
        bpl @vergleich
.endmacro

// Karte muss im SDHC-Modus sein (Adressen wären sonst Byte- statt Sektornummern)
.macro sdhc_pruefen(ende)
        lda SD_BEFEHL
        and #$10
        bne @sdhc
        lda #$05
        sta ERGEBNIS
        jmp ende
@sdhc:
.endmacro
