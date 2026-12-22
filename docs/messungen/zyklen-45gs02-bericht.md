# Zyklenmessung 45GS02 — Xemu und echtes MEGA65 (USB)

Stand: 2026-12-18, Windows-Session. Auftrag der Hauptsession (Freigabe des Inhabers nur fuer diese Messung).

## Messaufbau

- Programm `C:\Development\zyk\zyk.prg` (VCASM, `vcc asm --target mega65`, vcc 0.3.1), erzeugt von `gen.py` aus `data/cpus/45gs02.cpu.json` (Stand e410407b) mit `harness.asm.in`.
- Je Fall: 512 gleiche Befehle (Stapelbefehle 100, Schleifen 512 Durchlaeufe a 256) werden zur Laufzeit in einen Puffer kopiert, mit `jmp ret` abgeschlossen und 64-mal ausgefuehrt. Zeit = CIA1-Timer A (Takt phi2), Leerlauf-Fall (0 Befehle) abgezogen. 3 Wiederholungen je Fall.
- Kalibrierung Ticks -> CPU-Zyklen: 50 Bilder (PAL, `$D7FA`-Bildzaehler) = 981225 Ticks am Geraet (981164 in Xemu), ein Bild = 810000 CPU-Zyklen bei 40,5 MHz -> 41,27 Zyklen je Tick.
- Basisseite ueber B-Register ($6100), IRQ aus, Stapelzeiger je Block gesichert.
- Ergebnisse nur gelesen (Serieller Monitor / Xemu-TCP-Monitor), keine Dateien am Geraet geschrieben.
- Xemu: `C:\Program Files\Xemu\xmega65.exe` (Datei vom 2026-11-04), ROM wie installiert (BASIC 65 V920413 18-DEC-2026). Geraet: ROM V920413, Modell-ID $06, VFAST ($D054=$60, 40,5 MHz). Core-Version nicht ausgelesen.
- Wiederholbarkeit: zweiter vollstaendiger Lauf am Geraet, kein Fall weicht um mehr als 0,1 Zyklen ab. Streuung innerhalb eines Falls meist <= 0,05.
- Am Geraet nur: `m65 -l COM5 -F -r <prg>` (Reset durch m65, Programm laden und starten) und Speicher lesen. Keine SD-Schreibzugriffe, kein Flashen, keine Einstellungs-/ROM-Aenderung. Kein Hang, kein Reset-Loop.

## Ergebnis je Gruppe (Grundbefehle: 256 Zeilen, davon 13 nicht gemessen)

| Gruppe | stimmt | weicht ab | Bemerkung |
|---|---|---|---|
| ALU je Adressierungsart | 69 | 0 | |
| Laden/Speichern | 44 | 0 | |
| Lesen-Aendern-Schreiben (inkl. RMB/SMB, TSB/TRB, ASR) | 57 | 0 | |
| Stapel (PHA/PHX/PHY/PHZ/PHP/PLx) | 12 | 0 | PHW nicht gesondert ausgewiesen, siehe Tabelle |
| Register/Flags/Transfer | 23 | 1 | CLD am Geraet 4 statt 1 |
| Aufrufe (JSR/BSR+RTS+BRA Summe, JMP) | 4 | 0 | Summe 14 = 5+5+4 |
| Spruenge, nicht genommen | alle | 0 | |
| Spruenge, genommen | BRA, LBRA | 32 | siehe unten |
| Q-Befehle, Flat | - | - | 51 Faelle gemessen, in der JSON-Tabelle keine eigene Zeile |

## Abweichungen und Befunde

1. **Genommene Bxx (BPL/BMI/BVC/BVS/BCC/BCS/BNE/BEQ):** Tabelle 2 Zyklen mit Flag `b`. Gemessen **4** (Xemu 4, Geraet 4), vorwaerts mit Offset 0 und rueckwaerts in der DEX/BNE-Schleife (1+4=5). Tabelle (+1 genommen) ergaebe 3. **BRA** Tabelle 4, gemessen 4: stimmt. (B3: BRA und Bxx genommen kosten gleich, 4.)
2. **Genommene LBxx** (lange Spruenge, ausser LBRA): Tabelle 4 (ohne Zusatz), gemessen **5**, nicht genommen 4. LBRA Tabelle 5, gemessen 5.
3. **Genommene BBR0-7/BBS0-7:** Tabelle 5 (ohne Zusatz), gemessen **6**, nicht genommen 5.
4. **Seitengrenze bei genommenem Sprung:** Xemu +1 Zyklus (DEX/BNE 6 statt 5, BRA 8 statt 7), **am Geraet kein Aufschlag** (4,98 und 6,99). Abweichung Xemu <-> Geraet; die JSON-Tabelle hat dafuer kein Flag fuer Spruenge ausser `b`.
5. **CLD ($D8):** Tabelle 1, Xemu 1, **Geraet 3,97 (~4)**, in zwei Laeufen identisch. SED/SEI/CLC/SEC am Geraet 1. Nur am Geraet gemessen, Ursache unbekannt (echter Unterschied oder Eigenheit der Messung bei P=$24 — nicht weiter untersucht).
6. **Flat-Befehle `EA` + [zp],Z:** Geraet LDA 10, STA 9, ADC 10, CMP 10. Xemu: LDA 13, ADC 14 (!), STA 9, CMP 10. Xemu weicht fuer LDA/ADC vom Geraet ab (Geraet einheitlich).
7. **Q-Befehle (B7):** Q-Tabelle nennt die Basisbefehle, Messung (inkl. Praefix `42 42`):

| Befehl | Zyklen Geraet | Xemu |
|---|---|---|
| LDQ zp / abs / (zp),Z / [zp],Z | 10 / 11 / 13 / 16 | 10 / 11 / 13 / 16 |
| STQ zp / abs / (zp),Z / [zp],Z | 9 / 10 / 12 / 15 | 9 / 10 / 12 / 15 |
| ADCQ, SBCQ, ANDQ, ORQ, EORQ, CPQ, BITQ zp | 11 | 11 |
| dto. abs | 12 | 12 |
| ASLQ/LSRQ/ROLQ/RORQ Q (Akku) | 4 | 4 |
| ASLQ/LSRQ/ROLQ/RORQ zp / abs | 17 / 18 | 17 / 18 |
| ASRQ Q / zp | 4 / 17 | 4 / 17 |
| INQ/DEQ Q | 4 | 4 |
| INQ/DEQ zp / abs | 17 / 18 | 17 / 18 |
| NEGQ | 3 | 3 |

   Geraet und Xemu stimmen bei allen Q-Befehlen ueberein; das Buch nennt z. B. 8 (nicht verglichen — kein Zahlenvergleich mit dem Buch im Auftrag).
8. **B8 (Basisseite):** Mit B=$61 liegt die Basisseite bei $6100: die Programmvariablen der Basisseite landeten in einem frueheren Lauf dort (in Xemu am Speicherauszug beobachtet), die Messungen liefen am Geraet und in Xemu gleich. Am Geraet nicht gesondert nachgeprueft.
9. **NEG:** $42 allein 1 Zyklus (Summe NEG+CLC = 2).

## Nicht gemessen (13)

BRK, CLE, SEE, RTI, CLI, MAP, RTS (einzeln; nur als Summe mit JSR/BSR), RTS #imm, JSR (ind), JSR (ind,X), JMP (ind), JMP (ind,X), STA (d,SP),Y. Begruendung: stoeren den Ablauf oder sind nicht ohne Systemzustand wiederholbar.

## Dateien (C:\Development\zyk)

`zyk.asm/.prg`, `gen.py`, `harness.asm.in`, `cal.asm/.prg`, `cases.json`, `dev-res.bin`, `dev-res2.bin`, `xemu-res.bin`, `auswert.py`, `auswertung.json`, Volltabelle unten.

## Volltabelle (Zyklen je Befehl; Tab = Zyklen der JSON-Tabelle)

| # | Fall | Opcode | Tab | Xemu | Geraet |
|---|---|---|---|---|---|
| 4 | ORA izx | $01 | 7.00 | 6.98 | 7.02 |
| 5 | TSB zp | $04 | 6.00 | 6.01 | 6.02 |
| 6 | ORA zp | $05 | 4.00 | 4.01 | 4.00 |
| 7 | ASL zp | $06 | 6.00 | 6.01 | 6.01 |
| 8 | RMB0 zp | $07 | 6.00 | 6.01 | 6.01 |
| 9 | PHP imp | $08 | 3.00 | 2.98 | 3.01 |
| 10 | ORA imm | $09 | 2.00 | 2.01 | 1.99 |
| 11 | ASL acc | $0A | 1.00 | 1.00 | 1.00 |
| 12 | TSY imp | $0B | 1.00 | 1.00 | 1.00 |
| 13 | TSB abs | $0C | 7.00 | 7.00 | 7.01 |
| 14 | ORA abs | $0D | 5.00 | 5.02 | 5.00 |
| 15 | ASL abs | $0E | 7.00 | 7.00 | 7.01 |
| 16 | BBR0 zpr genommen | $0F | 5.00 | 6.01 | 6.02 |
| 17 | BBR0 zpr nicht genommen | $0F | 5.00 | 4.99 | 5.02 |
| 18 | BPL rel genommen | $10 | 2.00 | 4.01 | 4.00 |
| 19 | BPL rel nicht genommen | $10 | 2.00 | 2.01 | 2.01 |
| 20 | ORA izy | $11 | 7.00 | 7.00 | 7.01 |
| 21 | ORA izz | $12 | 7.00 | 6.98 | 7.02 |
| 22 | LBPL rl genommen | $13 | 4.00 | 5.02 | 5.02 |
| 23 | LBPL rl nicht genommen | $13 | 4.00 | 4.01 | 4.00 |
| 24 | TRB zp | $14 | 6.00 | 5.99 | 6.01 |
| 25 | ORA zpx | $15 | 4.00 | 4.00 | 4.01 |
| 26 | ASL zpx | $16 | 6.00 | 6.01 | 6.01 |
| 27 | RMB1 zp | $17 | 6.00 | 6.01 | 6.01 |
| 28 | CLC imp | $18 | 1.00 | 1.00 | 1.00 |
| 29 | ORA aby | $19 | 5.00 | 5.00 | 5.00 |
| 30 | INC imp | $1A | 1.00 | 1.00 | 1.00 |
| 31 | INZ imp | $1B | 1.00 | 0.99 | 1.00 |
| 32 | TRB abs | $1C | 7.00 | 7.00 | 7.01 |
| 33 | ORA abx | $1D | 5.00 | 5.02 | 5.00 |
| 34 | ASL abx | $1E | 7.00 | 7.00 | 7.01 |
| 35 | BBR1 zpr genommen | $1F | 5.00 | 6.01 | 6.02 |
| 36 | BBR1 zpr nicht genommen | $1F | 5.00 | 5.02 | 5.02 |
| 37 | JSR abs + RTS + BRA +2 (Summe) | $20 | 5.00 | 14.00 | 13.99 |
| 38 | AND izx | $21 | 7.00 | 6.98 | 7.02 |
| 39 | BIT zp | $24 | 4.00 | 4.01 | 4.01 |
| 40 | AND zp | $25 | 4.00 | 4.03 | 4.00 |
| 41 | ROL zp | $26 | 6.00 | 5.99 | 6.02 |
| 42 | RMB2 zp | $27 | 6.00 | 6.00 | 6.02 |
| 43 | PLP imp | $28 | 4.00 | 3.99 | 4.01 |
| 44 | AND imm | $29 | 2.00 | 2.01 | 2.01 |
| 45 | ROL acc | $2A | 1.00 | 1.00 | 1.00 |
| 46 | TYS imp | $2B | 1.00 | 1.00 | 1.00 |
| 47 | BIT abs | $2C | 5.00 | 5.02 | 5.00 |
| 48 | AND abs | $2D | 5.00 | 4.98 | 5.02 |
| 49 | ROL abs | $2E | 7.00 | 6.96 | 7.01 |
| 50 | BBR2 zpr genommen | $2F | 5.00 | 6.01 | 6.01 |
| 51 | BBR2 zpr nicht genommen | $2F | 5.00 | 4.98 | 5.00 |
| 52 | BMI rel genommen | $30 | 2.00 | 3.99 | 4.01 |
| 53 | BMI rel nicht genommen | $30 | 2.00 | 1.99 | 2.01 |
| 54 | AND izy | $31 | 7.00 | 6.98 | 7.01 |
| 55 | AND izz | $32 | 7.00 | 6.98 | 7.01 |
| 56 | LBMI rl genommen | $33 | 4.00 | 5.00 | 5.00 |
| 57 | LBMI rl nicht genommen | $33 | 4.00 | 3.99 | 4.01 |
| 58 | BIT zpx | $34 | 4.00 | 4.00 | 4.01 |
| 59 | AND zpx | $35 | 4.00 | 4.03 | 4.01 |
| 60 | ROL zpx | $36 | 6.00 | 6.01 | 6.01 |
| 61 | RMB3 zp | $37 | 6.00 | 6.01 | 6.01 |
| 62 | SEC imp | $38 | 1.00 | 1.00 | 0.99 |
| 63 | AND aby | $39 | 5.00 | 5.00 | 5.02 |
| 64 | DEC imp | $3A | 1.00 | 1.00 | 1.00 |
| 65 | DEZ imp | $3B | 1.00 | 1.00 | 1.00 |
| 66 | BIT abx | $3C | 5.00 | 4.98 | 5.02 |
| 67 | AND abx | $3D | 5.00 | 5.02 | 5.00 |
| 68 | ROL abx | $3E | 7.00 | 7.00 | 7.01 |
| 69 | BBR3 zpr genommen | $3F | 5.00 | 6.01 | 6.02 |
| 70 | BBR3 zpr nicht genommen | $3F | 5.00 | 5.02 | 5.02 |
| 71 | EOR izx | $41 | 7.00 | 6.99 | 7.01 |
| 72 | NEG + CLC (Summe) | $42 | 1.00 | 2.01 | 2.01 |
| 73 | ASR imp | $43 | 1.00 | 1.00 | 0.99 |
| 74 | ASR zp | $44 | 6.00 | 6.01 | 6.01 |
| 75 | EOR zp | $45 | 4.00 | 4.03 | 4.01 |
| 76 | LSR zp | $46 | 6.00 | 5.98 | 6.02 |
| 77 | RMB4 zp | $47 | 6.00 | 5.99 | 6.02 |
| 78 | PHA imp | $48 | 3.00 | 2.97 | 2.95 |
| 79 | EOR imm | $49 | 2.00 | 2.01 | 2.01 |
| 80 | LSR acc | $4A | 1.00 | 1.00 | 1.00 |
| 81 | TAZ imp | $4B | 1.00 | 1.00 | 0.99 |
| 82 | JMP abs | $4C | 5.00 | 5.02 | 5.02 |
| 83 | EOR abs | $4D | 5.00 | 5.00 | 5.00 |
| 84 | LSR abs | $4E | 7.00 | 7.00 | 7.02 |
| 85 | BBR4 zpr genommen | $4F | 5.00 | 6.01 | 6.01 |
| 86 | BBR4 zpr nicht genommen | $4F | 5.00 | 4.98 | 5.02 |
| 87 | BVC rel genommen | $50 | 2.00 | 4.00 | 4.00 |
| 88 | BVC rel nicht genommen | $50 | 2.00 | 2.01 | 2.01 |
| 89 | EOR izy | $51 | 7.00 | 7.00 | 7.01 |
| 90 | EOR izz | $52 | 7.00 | 6.98 | 7.02 |
| 91 | LBVC rl genommen | $53 | 4.00 | 5.02 | 5.00 |
| 92 | LBVC rl nicht genommen | $53 | 4.00 | 4.00 | 4.01 |
| 93 | ASR zpx | $54 | 6.00 | 6.01 | 6.01 |
| 94 | EOR zpx | $55 | 4.00 | 4.00 | 4.01 |
| 95 | LSR zpx | $56 | 6.00 | 6.01 | 6.01 |
| 96 | RMB5 zp | $57 | 6.00 | 6.01 | 6.01 |
| 97 | EOR aby | $59 | 5.00 | 5.02 | 5.00 |
| 98 | PHY imp | $5A | 3.00 | 2.97 | 3.01 |
| 99 | TAB imp | $5B | 1.00 | 1.00 | 1.00 |
| 100 | EOR abx | $5D | 5.00 | 5.00 | 5.00 |
| 101 | LSR abx | $5E | 7.00 | 7.00 | 7.01 |
| 102 | BBR5 zpr genommen | $5F | 5.00 | 6.01 | 6.02 |
| 103 | BBR5 zpr nicht genommen | $5F | 5.00 | 5.02 | 5.02 |
| 104 | ADC izx | $61 | 7.00 | 6.98 | 7.02 |
| 105 | BSR + RTS + BRA +2 (Summe) | $63 | 5.00 | 14.02 | 14.02 |
| 106 | STZ zp | $64 | 3.00 | 3.00 | 3.01 |
| 107 | ADC zp | $65 | 4.00 | 3.99 | 4.00 |
| 108 | ROR zp | $66 | 6.00 | 6.01 | 6.01 |
| 109 | RMB6 zp | $67 | 6.00 | 6.01 | 6.01 |
| 110 | PLA imp | $68 | 4.00 | 3.99 | 4.02 |
| 111 | ADC imm | $69 | 2.00 | 2.01 | 2.01 |
| 112 | ROR acc | $6A | 1.00 | 1.00 | 1.00 |
| 113 | TZA imp | $6B | 1.00 | 1.00 | 1.00 |
| 114 | ADC abs | $6D | 5.00 | 5.00 | 5.02 |
| 115 | ROR abs | $6E | 7.00 | 7.00 | 7.02 |
| 116 | BBR6 zpr genommen | $6F | 5.00 | 5.99 | 6.01 |
| 117 | BBR6 zpr nicht genommen | $6F | 5.00 | 5.02 | 5.00 |
| 118 | BVS rel genommen | $70 | 2.00 | 4.03 | 4.01 |
| 119 | BVS rel nicht genommen | $70 | 2.00 | 2.01 | 2.01 |
| 120 | ADC izy | $71 | 7.00 | 6.98 | 7.01 |
| 121 | ADC izz | $72 | 7.00 | 6.98 | 7.01 |
| 122 | LBVS rl genommen | $73 | 4.00 | 4.98 | 5.00 |
| 123 | LBVS rl nicht genommen | $73 | 4.00 | 4.03 | 4.01 |
| 124 | STZ zpx | $74 | 3.00 | 3.01 | 3.00 |
| 125 | ADC zpx | $75 | 4.00 | 3.99 | 4.01 |
| 126 | ROR zpx | $76 | 6.00 | 5.99 | 6.01 |
| 127 | RMB7 zp | $77 | 6.00 | 6.01 | 6.01 |
| 128 | SEI imp | $78 | 1.00 | 1.00 | 1.00 |
| 129 | ADC aby | $79 | 5.00 | 4.98 | 5.00 |
| 130 | PLY imp | $7A | 4.00 | 3.92 | 4.02 |
| 131 | TBA imp | $7B | 1.00 | 1.00 | 0.99 |
| 132 | ADC abx | $7D | 5.00 | 4.98 | 5.00 |
| 133 | ROR abx | $7E | 7.00 | 6.98 | 7.01 |
| 134 | BBR7 zpr genommen | $7F | 5.00 | 6.01 | 6.01 |
| 135 | BBR7 zpr nicht genommen | $7F | 5.00 | 5.00 | 5.00 |
| 136 | BRA rel genommen | $80 | 4.00 | 4.00 | 4.01 |
| 137 | STA izx | $81 | 6.00 | 6.01 | 6.01 |
| 138 | LBRA rl genommen | $83 | 5.00 | 4.99 | 5.00 |
| 139 | STY zp | $84 | 3.00 | 3.01 | 3.00 |
| 140 | STA zp | $85 | 3.00 | 3.00 | 3.00 |
| 141 | STX zp | $86 | 3.00 | 3.01 | 3.01 |
| 142 | SMB0 zp | $87 | 6.00 | 6.01 | 6.01 |
| 143 | DEY imp | $88 | 1.00 | 1.00 | 0.99 |
| 144 | BIT imm | $89 | 2.00 | 2.01 | 2.01 |
| 145 | TXA imp | $8A | 1.00 | 1.00 | 1.00 |
| 146 | STY abx | $8B | 4.00 | 3.99 | 4.00 |
| 147 | STY abs | $8C | 4.00 | 4.03 | 4.00 |
| 148 | STA abs | $8D | 4.00 | 4.01 | 4.01 |
| 149 | STX abs | $8E | 4.00 | 3.99 | 4.00 |
| 150 | BBS0 zpr nicht genommen | $8F | 5.00 | 5.00 | 5.02 |
| 151 | BBS0 zpr genommen | $8F | 5.00 | 6.01 | 6.02 |
| 152 | BCC rel genommen | $90 | 2.00 | 4.03 | 4.01 |
| 153 | BCC rel nicht genommen | $90 | 2.00 | 2.01 | 1.99 |
| 154 | STA izy | $91 | 6.00 | 6.01 | 6.01 |
| 155 | STA izz | $92 | 6.00 | 6.01 | 6.01 |
| 156 | LBCC rl genommen | $93 | 4.00 | 4.98 | 5.00 |
| 157 | LBCC rl nicht genommen | $93 | 4.00 | 4.01 | 4.01 |
| 158 | STY zpx | $94 | 3.00 | 3.01 | 3.00 |
| 159 | STA zpx | $95 | 3.00 | 3.01 | 3.01 |
| 160 | STX zpy | $96 | 3.00 | 3.00 | 3.01 |
| 161 | SMB1 zp | $97 | 6.00 | 6.01 | 6.01 |
| 162 | TYA imp | $98 | 1.00 | 1.00 | 1.00 |
| 163 | STA aby | $99 | 4.00 | 4.00 | 4.01 |
| 164 | TXS imp | $9A | 1.00 | 1.00 | 1.00 |
| 165 | STX aby | $9B | 4.00 | 4.03 | 4.00 |
| 166 | STZ abs | $9C | 4.00 | 3.99 | 4.01 |
| 167 | STA abx | $9D | 4.00 | 4.00 | 4.00 |
| 168 | STZ abx | $9E | 4.00 | 4.03 | 4.00 |
| 169 | BBS1 zpr nicht genommen | $9F | 5.00 | 4.99 | 5.00 |
| 170 | BBS1 zpr genommen | $9F | 5.00 | 6.01 | 6.01 |
| 171 | LDY imm | $A0 | 2.00 | 2.01 | 2.01 |
| 172 | LDA izx | $A1 | 7.00 | 6.99 | 7.01 |
| 173 | LDX imm | $A2 | 2.00 | 2.01 | 2.01 |
| 174 | LDZ imm | $A3 | 2.00 | 2.01 | 2.01 |
| 175 | LDY zp | $A4 | 4.00 | 3.99 | 4.01 |
| 176 | LDA zp | $A5 | 4.00 | 4.00 | 4.01 |
| 177 | LDX zp | $A6 | 4.00 | 4.03 | 4.01 |
| 178 | SMB2 zp | $A7 | 6.00 | 5.99 | 6.01 |
| 179 | TAY imp | $A8 | 1.00 | 1.00 | 1.00 |
| 180 | LDA imm | $A9 | 2.00 | 2.01 | 1.99 |
| 181 | TAX imp | $AA | 1.00 | 1.00 | 1.00 |
| 182 | LDZ abs | $AB | 5.00 | 5.02 | 5.02 |
| 183 | LDY abs | $AC | 5.00 | 4.99 | 5.00 |
| 184 | LDA abs | $AD | 5.00 | 4.99 | 5.00 |
| 185 | LDX abs | $AE | 5.00 | 5.02 | 5.00 |
| 186 | BBS2 zpr nicht genommen | $AF | 5.00 | 4.99 | 5.02 |
| 187 | BBS2 zpr genommen | $AF | 5.00 | 6.01 | 6.02 |
| 188 | BCS rel genommen | $B0 | 2.00 | 4.00 | 4.01 |
| 189 | BCS rel nicht genommen | $B0 | 2.00 | 2.01 | 1.99 |
| 190 | LDA izy | $B1 | 7.00 | 6.99 | 7.02 |
| 191 | LDA izz | $B2 | 7.00 | 6.98 | 7.01 |
| 192 | LBCS rl genommen | $B3 | 4.00 | 5.02 | 5.00 |
| 193 | LBCS rl nicht genommen | $B3 | 4.00 | 4.00 | 4.00 |
| 194 | LDY zpx | $B4 | 4.00 | 4.01 | 4.01 |
| 195 | LDA zpx | $B5 | 4.00 | 4.03 | 4.00 |
| 196 | LDX zpy | $B6 | 4.00 | 3.99 | 4.00 |
| 197 | SMB3 zp | $B7 | 6.00 | 6.01 | 6.01 |
| 198 | CLV imp | $B8 | 1.00 | 1.00 | 1.00 |
| 199 | LDA aby | $B9 | 5.00 | 5.00 | 5.00 |
| 200 | TSX imp | $BA | 1.00 | 1.00 | 1.00 |
| 201 | LDZ abx | $BB | 5.00 | 4.98 | 5.02 |
| 202 | LDY abx | $BC | 5.00 | 5.02 | 5.00 |
| 203 | LDA abx | $BD | 5.00 | 5.00 | 5.00 |
| 204 | LDX aby | $BE | 5.00 | 4.98 | 5.00 |
| 205 | BBS3 zpr nicht genommen | $BF | 5.00 | 5.02 | 5.02 |
| 206 | BBS3 zpr genommen | $BF | 5.00 | 6.01 | 6.01 |
| 207 | CPY imm | $C0 | 2.00 | 2.01 | 1.99 |
| 208 | CMP izx | $C1 | 7.00 | 7.00 | 7.01 |
| 209 | CPZ imm | $C2 | 2.00 | 2.01 | 2.01 |
| 210 | DEW zp | $C3 | 8.00 | 8.00 | 8.01 |
| 211 | CPY zp | $C4 | 4.00 | 4.03 | 4.01 |
| 212 | CMP zp | $C5 | 4.00 | 4.01 | 4.00 |
| 213 | DEC zp | $C6 | 6.00 | 6.01 | 6.01 |
| 214 | SMB4 zp | $C7 | 6.00 | 5.99 | 6.01 |
| 215 | INY imp | $C8 | 1.00 | 1.00 | 1.00 |
| 216 | CMP imm | $C9 | 2.00 | 1.99 | 1.99 |
| 217 | DEX imp | $CA | 1.00 | 1.00 | 1.00 |
| 218 | ASW abs | $CB | 9.00 | 9.02 | 9.02 |
| 219 | CPY abs | $CC | 5.00 | 4.98 | 5.02 |
| 220 | CMP abs | $CD | 5.00 | 5.00 | 5.00 |
| 221 | DEC abs | $CE | 7.00 | 7.00 | 7.01 |
| 222 | BBS4 zpr nicht genommen | $CF | 5.00 | 5.02 | 5.02 |
| 223 | BBS4 zpr genommen | $CF | 5.00 | 6.01 | 6.01 |
| 224 | BNE rel genommen | $D0 | 2.00 | 4.03 | 4.00 |
| 225 | BNE rel nicht genommen | $D0 | 2.00 | 1.99 | 2.01 |
| 226 | CMP izy | $D1 | 7.00 | 6.99 | 7.01 |
| 227 | CMP izz | $D2 | 7.00 | 6.99 | 7.01 |
| 228 | LBNE rl genommen | $D3 | 4.00 | 4.98 | 5.02 |
| 229 | LBNE rl nicht genommen | $D3 | 4.00 | 4.03 | 4.00 |
| 230 | CPZ zp | $D4 | 4.00 | 4.03 | 4.01 |
| 231 | CMP zpx | $D5 | 4.00 | 3.99 | 4.00 |
| 232 | DEC zpx | $D6 | 6.00 | 6.01 | 6.01 |
| 233 | SMB5 zp | $D7 | 6.00 | 6.01 | 6.01 |
| 234 | CLD imp | $D8 | 1.00 | 1.00 | 3.97 |
| 235 | CMP aby | $D9 | 5.00 | 4.99 | 5.01 |
| 236 | PHX imp | $DA | 3.00 | 2.98 | 3.01 |
| 237 | PHZ imp | $DB | 3.00 | 3.11 | 3.01 |
| 238 | CPZ abs | $DC | 5.00 | 5.00 | 5.02 |
| 239 | CMP abx | $DD | 5.00 | 4.98 | 5.02 |
| 240 | DEC abx | $DE | 7.00 | 6.96 | 7.01 |
| 241 | BBS5 zpr nicht genommen | $DF | 5.00 | 4.98 | 5.02 |
| 242 | BBS5 zpr genommen | $DF | 5.00 | 5.99 | 6.01 |
| 243 | CPX imm | $E0 | 2.00 | 2.01 | 2.01 |
| 244 | SBC izx | $E1 | 7.00 | 6.98 | 7.01 |
| 245 | LDA isy | $E2 | 8.00 | 7.98 | 8.03 |
| 246 | INW zp | $E3 | 8.00 | 8.00 | 8.00 |
| 247 | CPX zp | $E4 | 4.00 | 4.03 | 4.01 |
| 248 | SBC zp | $E5 | 4.00 | 3.99 | 4.00 |
| 249 | INC zp | $E6 | 6.00 | 6.01 | 6.02 |
| 250 | SMB6 zp | $E7 | 6.00 | 6.01 | 6.02 |
| 251 | INX imp | $E8 | 1.00 | 1.00 | 1.00 |
| 252 | SBC imm | $E9 | 2.00 | 2.01 | 2.01 |
| 253 | EOM imp | $EA | 1.00 | 0.99 | 1.00 |
| 254 | ROW abs | $EB | 9.00 | 9.02 | 9.00 |
| 255 | CPX abs | $EC | 5.00 | 5.01 | 5.00 |
| 256 | SBC abs | $ED | 5.00 | 4.98 | 5.02 |
| 257 | INC abs | $EE | 7.00 | 6.96 | 7.01 |
| 258 | BBS6 zpr nicht genommen | $EF | 5.00 | 4.98 | 5.00 |
| 259 | BBS6 zpr genommen | $EF | 5.00 | 6.01 | 6.01 |
| 260 | BEQ rel genommen | $F0 | 2.00 | 3.99 | 4.01 |
| 261 | BEQ rel nicht genommen | $F0 | 2.00 | 2.01 | 1.99 |
| 262 | SBC izy | $F1 | 7.00 | 6.99 | 7.01 |
| 263 | SBC izz | $F2 | 7.00 | 6.99 | 7.01 |
| 264 | LBEQ rl genommen | $F3 | 4.00 | 4.99 | 5.00 |
| 265 | LBEQ rl nicht genommen | $F3 | 4.00 | 3.99 | 4.00 |
| 266 | PHW imw | $F4 | 6.00 | 6.02 | 6.03 |
| 267 | SBC zpx | $F5 | 4.00 | 4.03 | 4.00 |
| 268 | INC zpx | $F6 | 6.00 | 6.01 | 6.01 |
| 269 | SMB7 zp | $F7 | 6.00 | 6.01 | 6.01 |
| 270 | SED imp | $F8 | 1.00 | 1.00 | 1.00 |
| 271 | SBC aby | $F9 | 5.00 | 4.99 | 5.00 |
| 272 | PLX imp | $FA | 4.00 | 3.99 | 4.02 |
| 273 | PLZ imp | $FB | 4.00 | 3.99 | 3.95 |
| 274 | PHW abs | $FC | 9.00 | 8.93 | 9.03 |
| 275 | SBC abx | $FD | 5.00 | 4.99 | 5.00 |
| 276 | INC abx | $FE | 7.00 | 6.98 | 7.01 |
| 277 | BBS7 zpr nicht genommen | $FF | 5.00 | 4.99 | 5.00 |
| 278 | BBS7 zpr genommen | $FF | 5.00 | 6.01 | 6.01 |
| 279 | Schleife DEX/BNE, Ziel in gleicher Seite (Offset $80) |  | - | 5.02 | 5.01 |
| 280 | Schleife DEX/BNE, Ziel ueber Seitengrenze (Offset $FE) |  | - | 6.00 | 4.98 |
| 281 | Schleife DEX/BEQ/BRA, gleiche Seite (Offset $80) |  | - | 7.00 | 7.02 |
| 282 | Schleife DEX/BEQ/BRA, BRA ueber Seitengrenze (Offset $FE) |  | - | 8.00 | 6.99 |
| 283 | LDQ zp |  | - | 9.97 | 10.02 |
| 284 | LDQ abs |  | - | 11.00 | 11.01 |
| 285 | LDQ (zp),Z |  | - | 12.98 | 13.03 |
| 286 | LDQ [zp],Z |  | - | 16.02 | 16.03 |
| 287 | STQ zp |  | - | 9.02 | 9.00 |
| 288 | STQ abs |  | - | 10.00 | 10.02 |
| 289 | STQ (zp),Z |  | - | 12.02 | 12.03 |
| 290 | STQ [zp],Z |  | - | 14.92 | 15.04 |
| 291 | ADCQ zp |  | - | 11.00 | 11.01 |
| 292 | ADCQ abs |  | - | 12.02 | 12.01 |
| 293 | SBCQ zp |  | - | 11.00 | 11.02 |
| 294 | SBCQ abs |  | - | 12.02 | 12.03 |
| 295 | ANDQ zp |  | - | 11.00 | 11.02 |
| 296 | ANDQ abs |  | - | 12.02 | 12.01 |
| 297 | ORQ zp |  | - | 11.00 | 11.02 |
| 298 | ORQ abs |  | - | 12.02 | 12.03 |
| 299 | EORQ zp |  | - | 11.00 | 11.02 |
| 300 | EORQ abs |  | - | 12.02 | 12.03 |
| 301 | CPQ zp |  | - | 11.00 | 11.01 |
| 302 | CPQ abs |  | - | 12.02 | 12.01 |
| 303 | BITQ zp |  | - | 11.00 | 11.02 |
| 304 | BITQ abs |  | - | 12.02 | 12.04 |
| 305 | ASLQ Q |  | - | 4.03 | 4.00 |
| 306 | ASLQ zp |  | - | 16.88 | 17.03 |
| 307 | ASLQ abs |  | - | 18.02 | 18.02 |
| 308 | LSRQ Q |  | - | 4.03 | 4.01 |
| 309 | LSRQ zp |  | - | 16.86 | 17.03 |
| 310 | LSRQ abs |  | - | 18.02 | 18.02 |
| 311 | ROLQ Q |  | - | 4.03 | 4.00 |
| 312 | ROLQ zp |  | - | 16.86 | 17.03 |
| 313 | ROLQ abs |  | - | 18.02 | 18.02 |
| 314 | RORQ Q |  | - | 4.00 | 4.01 |
| 315 | RORQ zp |  | - | 16.88 | 17.02 |
| 316 | RORQ abs |  | - | 18.02 | 18.04 |
| 317 | ASRQ Q |  | - | 3.99 | 4.00 |
| 318 | ASRQ zp |  | - | 16.89 | 17.01 |
| 319 | INQ Q |  | - | 4.03 | 4.01 |
| 320 | DEQ Q |  | - | 3.99 | 4.00 |
| 321 | NEGQ Q |  | - | 3.00 | 3.00 |
| 322 | INQ zp |  | - | 16.90 | 17.04 |
| 323 | DEQ zp |  | - | 16.88 | 17.02 |
| 324 | INQ abs |  | - | 18.01 | 18.03 |
| 325 | DEQ abs |  | - | 18.01 | 18.02 |
| 326 | LDA [zp],Z (Flat) |  | - | 12.99 | 10.02 |
| 327 | STA [zp],Z (Flat) |  | - | 8.99 | 9.00 |
| 328 | ADC [zp],Z (Flat) |  | - | 13.97 | 10.02 |
| 329 | CMP [zp],Z (Flat) |  | - | 10.01 | 10.01 |
| 330 | LDA (zp),Z (zum Vergleich mit Flat) | $B2 | 7.00 | 6.99 | 7.01 |