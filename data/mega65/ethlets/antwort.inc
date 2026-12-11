// ============================================================================================================
// antwort.inc - gemeinsamer Baustein der Ethlets: das empfangene Paket als Echo an den Absender zurückschicken
// ============================================================================================================
// Ein Ethlet ist ein kleines Programm im Nutzteil eines UDP-Pakets an Port 4510. ETHLOAD.M65 (liegt auf der SD-Karte
// des MEGA65) führt es aus, wenn das erste Byte $A9 ist (LDA #...), und erwartet am Ende RTS. Das Paket steht dabei im
// Empfangspuffer der Ethernet-Hardware bei $6800: zwei Byte Rahmenlänge, dann der Rahmen (14 Byte Ethernet, 40 Byte
// IPv6, 8 Byte UDP, Nutzteil ab $6840). Der Sendepuffer liegt an derselben CPU-Adresse, hat aber keine Längenbytes.
//
// Verkettete Aufträge: Vor JEDEM Folgeauftrag liest der DMA-Baustein erneut eine Optionsliste; ohne neue Optionen ist das
// ein einzelnes $00 (gs4510.vhdl). Fehlt es, verrutscht die Liste und der Rechner stürzt ab (am Gerät gesehen, 2026-12-07).
//
// Das Echo entsteht ohne Rechnen allein durch DMA-Aufträge: den ganzen Rahmen in den Sendepuffer kopieren, dann
// Ziel- und Absender-MAC, die beiden IPv6-Adressen und die beiden UDP-Ports vertauschen. Beim reinen Echo bleibt die
// UDP-Prüfsumme gültig, weil nur vertauscht wird; wer den Nutzteil ändert, muss sie neu rechnen (udpsumme.inc).
// Der Rahmen ist immer 62 + 1280 = 1342 ($053E) Byte lang.
//
// Noch nicht am Gerät bestätigt: Adressen und Reihenfolge stammen aus der öffentlich beschriebenen Hardware.
// ============================================================================================================
.const RAHMEN_LAENGE = $053e           // 62 Byte Köpfe + 1280 Byte Nutzteil
.const EMPF_RAHMEN   = $e802           // Empfangspuffer ab Rahmenanfang ($FFDE800 + 2 Längenbyte)
.const SENDEPUFFER   = $e800           // Sendepuffer ($FFDE800)
.const EIGENE_MAC    = $36e9           // $FFD36E9: MAC des Geräts (im I/O-Bereich der Hardware)

// antwort_vorbereiten() legt das Echo im Sendepuffer an (ändert A), antwort_los() sendet es. Dazwischen kann ein Ethlet
// Teile des Nutzteils im Sendepuffer überschreiben: Schreibzugriffe der CPU auf $6800 landen im Sendepuffer (ohne die zwei
// Längenbytes), also liegt die Antwort zum Nutzteil-Feld "marke" bei marke - 2.
.macro antwort_vorbereiten()
        // Ethernet-Puffer und MEGA65-Register sichtbar machen (wie ETHLOAD selbst)
        lda #$47
        sta $d02f
        lda #$53
        sta $d02f
wartesenden:
        lda $d6e1                      // Bit 4: Sender frei
        and #$10
        beq wartesenden
        // DMA-Aufträge: Quelle und Ziel liegen im Megabyte $FF; 12-Byte-Auftragsliste
        sta $d707
        .byte $80, $ff                 // Quelle: Megabyte $FF
        .byte $81, $ff                 // Ziel: Megabyte $FF
        .byte $0b                      // 12-Byte-Liste
        .byte $00                      // Ende der Optionen
        // 1) ganzer Rahmen in den Sendepuffer
        .byte $04                      // Kopieren, weiter mit dem nächsten Auftrag
        .word RAHMEN_LAENGE
        .word EMPF_RAHMEN
        .byte $8d
        .word SENDEPUFFER
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 2: keine neuen
        // 2) Ziel-MAC = Absender-MAC des empfangenen Rahmens (Rahmenbyte 6..11)
        .byte $04
        .word 6
        .word EMPF_RAHMEN + 6
        .byte $8d
        .word SENDEPUFFER
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 3: keine neuen
        // 3) Absender-MAC = eigene MAC
        .byte $04
        .word 6
        .word EIGENE_MAC
        .byte $0d
        .word SENDEPUFFER + 6
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 4: keine neuen
        // 4) IPv6-Zieladresse (Rahmenbyte 38..53) = empfangene Absenderadresse (22..37)
        .byte $04
        .word 16
        .word EMPF_RAHMEN + 22
        .byte $8d
        .word SENDEPUFFER + 38
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 5: keine neuen
        // 5) IPv6-Absenderadresse (22..37) = empfangene Zieladresse (38..53)
        .byte $04
        .word 16
        .word EMPF_RAHMEN + 38
        .byte $8d
        .word SENDEPUFFER + 22
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 6: keine neuen
        // 6) UDP-Zielport (56..57) = empfangener Quellport (54..55)
        .byte $04
        .word 2
        .word EMPF_RAHMEN + 54
        .byte $8d
        .word SENDEPUFFER + 56
        .byte $8d
        .byte $00
        .word $0000
        .byte $00                      // Optionen des Auftrags 7: keine neuen
        // 7) UDP-Quellport (54..55) = empfangener Zielport (56..57); letzter Auftrag
        .byte $00
        .word 2
        .word EMPF_RAHMEN + 56
        .byte $8d
        .word SENDEPUFFER + 54
        .byte $8d
        .byte $00
        .word $0000
.endmacro

.macro antwort_los()
        // senden: Länge eintragen, dann Befehl 1
        lda #<RAHMEN_LAENGE
        sta $d6e2
        lda #>RAHMEN_LAENGE
        sta $d6e3
        lda #$01
        sta $d6e4
.endmacro

.macro antwort_senden()
        antwort_vorbereiten()
        antwort_los()
.endmacro
