# Fachprüfung der Befehlsreferenz (T10 des Entwicklerhandbuchs)

Stand: 2026-12-18 · Basis `f7ab3090` (merge-050) · geprüft: `crates/vc-ide/help/asm-op-{6502,illegal,45gs02,matrix}.md` und `help/en/…` (je 4 Seiten, Deutsch und Englisch zeilengleich), erzeugt aus `data/cpus/{nmos6502,45gs02}.cpu.json` und den Kurztexten in `crates/vc-i18n/catalog/{de,en}/lsp.ftl`.

Die Seiten bestehen aus erzeugten Tabellen (Adressierung, Schreibweise, Opcode, Bytes, Zyklen, Flags) mit einem Kurztext je Befehl. Sie enthalten **keine** Fließtexte zu Besonderheiten der einzelnen Befehle (BCD, `JMP ($xxFF)`, Break-Flag, Read-Modify-Write). Diese Hinweise stehen nur in `asm-cpu-basics.md` (außerhalb des Prüfumfangs, siehe B12).

## 1. Ergebnis in Zahlen

| Prüfpunkt | Umfang | stimmt | weicht ab | nicht prüfbar |
|---|---|---|---|---|
| NMOS: Mnemonic, Modus, Länge je Opcode gegen VICE-Disassembler | 256 Opcodes | 256 | 0 | 0 |
| NMOS: Bytes, Grundzyklen, Zusatzzyklen (Seitenüberschreitung, Sprung genommen, Sprung über Seite) gegen VICE x64sc 3.10 (Einzelschritt, Stoppuhr) | 244 Opcodes, 324 Messwerte | 324 | 0 | 12 JAM (Prozessor hält an) |
| NMOS: Bytes und Zyklen gegen unabhängiges Regelmodell (Befehlsklasse × Adressierung) | 256 Zeilen | 244 | 0 | 12 (JAM, nicht modelliert; Länge 1 stimmt) |
| NMOS: betroffene Flags gegen VICE (je Opcode 80 Eingaben A/Speicher/Flags; Flagbits, die sich je ändern) | 229 Opcodes | 227 | 0 | 2 (SEI, CLD: Messaufbau konnte I/D nicht ändern), dazu PLP, RTI, BRK, JSR, JMP, RTS, 9 Sprünge und 12 JAM nicht gemessen |
| NMOS: Flags gegen Regelmodell (alle Mnemonics der 6502-Familie) | 256 Zeilen | 244 | 0 | 12 (JAM, ohne Flags) |
| NMOS: Verhalten stabiler undokumentierter Befehle gegen VICE (ANC, ALR, ARR, AXS, LAX, SAX, DCP: Ergebnis und Flags) | 7 Befehle | 7 | 0 | – |
| NMOS: instabile Befehle (XAA, LXA, SHA, SHX, SHY, TAS, JAM) Verhalten | 7 + JAM | – | – | bewusst nicht gemessen |
| 45GS02: Mnemonic, Opcode, Bytes gegen Skill `mega65` (`opcodes-45gs02.md`) | 256 Opcodes | 256 | 0 | 0 |
| 45GS02: Flags gegen Skill | 256 Zeilen | 253 | 2 (PLP, RTI, B1) | 1 (BRK, B2) |
| 45GS02: Zyklen (40 MHz, aus Xemu) absolut | 256 Zeilen | – | – | 256 (kein Xemu, kein Gerät; Buchwerte gelten für anderen Takt) |
| 45GS02: Zyklen, innere Stimmigkeit (ALU-, RMW-, Lade-/Speichergruppen untereinander) | 256 Zeilen | 256 | 0 | – |
| Schreibweise je Tabellenzeile mit `vcc` übersetzt: Opcode (mit Präfix) gehört zu einer Zeile mit dieser Schreibweise, Länge stimmt | 590 Zeilen (NMOS 6502+illegal und 45GS02, Deutsch) | 590 (davon 35 Zeilen mit Schreibweise, die auch eine andere Zeile trägt; der Assembler wählt die erste, siehe B9) | 0 | 0 |
| Schreibweise-Prüfung `tools/check_schreibweise.py` | alle | 0 Funde | – | – |
| Gleichlauf Deutsch/Englisch (Zeilenzahl, Tabellen, Erzeugungstest) | 4 Seiten | 4 | 0 | 0 |

Die Tabellen sind je Opcode geprüft (512 Zeilen: 256 NMOS, 256 45GS02). Abweichende und offene Punkte stehen unten einzeln (B1 bis B14).

## 2. Befunde (weicht ab oder offen)

Nichts davon wurde in den Seiten geändert: Daten (`data/cpus`), Kurztexte (`vc-lsp`/`lsp.ftl`) und Hinweise liegen außerhalb des freigegebenen Umfangs oder sind nicht eindeutig belegt.

| Nr. | Ort | Befund | Beleg | Einordnung |
|---|---|---|---|---|
| B1 | 45GS02 `PLP`, `RTI` (`help/asm-op-45gs02.md:884`, `:1012`; Daten `data/cpus/45gs02.cpu.json:93`, `:117`; Erzeuger `tools/gen_cpu_mega65.py:31`) | Flags `NVBDIZC`. Das MEGA65-Buch nennt `NZICDV`; „PLP and RTI do not restore the E flag; neither sets B/E“. B ist dort **kein** gesetztes Flag. Die NMOS-Seite zeigt zu Recht `NVDIZC` (`asm-op-6502.md`). | Skill `mega65`: `opcodes-45gs02.md` (Abschnitt „Hot spots and traps“) | weicht ab (Buchangabe; am Gerät ungeprüft) |
| B2 | 45GS02 `BRK` (`asm-op-45gs02.md:410`) | Tabelle `BI`, Buch führt keine Flags. Auf NMOS gemessen: `BRK` legt PC+2 und P mit B=1, Bit 5=1 ab und setzt I (VICE: Stack `$34 $02 $20`, Vektor `$FF48`). Für 45GS02 ist `BI` plausibel, aber nicht belegt. | VICE 3.10 Monitor (NMOS); Skill `mega65` | offen |
| B3 | 45GS02 `BRA` (`asm-op-45gs02.md:402`): `4+1/+2` | `BRA` springt immer; Xemu-Grundwert 4, die Spalte hängt trotzdem die Sprung-Zuschläge `+1/+2` an. Die übrigen kurzen Verzweigungen haben Grundwert 2 (nicht genommen). Außerdem nennt der Skill: „at 40 MHz page-cross and branch-taken penalties do not apply“. Die Legende (`help-opref-legend`) gilt für beide Seiten gleich. Ob `+1/+2` bei 40 MHz stimmt, ist ohne Xemu oder Gerät nicht entscheidbar. | `data/cpus/45gs02.cpu.json:181`; Skill `mega65`: `opcodes-45gs02.md` („How to read the tables“) | nicht prüfbar, Hinweis |
| B4 | 45GS02 Q-Befehle, Schreibweise `($nn),z` (`asm-op-45gs02.md:1310` u. a.) | Das Buch kennt `ADCQ ($nn)`, `ANDQ ($nn)` usw. **ohne** Z; nur `LDQ ($nn),Z` addiert Z („For all Q forms except LDQ the Z register is NOT added to the pointer“). Die Seite nennt für alle Q-Befehle „Indirekt, Z-nachindiziert (izz)“. `vcc` übersetzt `adcq ($12)` und `adcq ($12),z` zu denselben Bytes `42 42 72 12`. Die Seite führt die Form ohne `,z` nicht auf. | Skill `mega65`: `opcodes-45gs02.md` (Q-Tabellen, Absatz zu Q); `vcc asm` mit `--target mega65` | weicht ab (Buch, am Gerät ungeprüft) |
| B5 | 45GS02 Q-Befehle: Formen der Seite weichen vom Buch ab | Die Seite leitet die Q-Formen aus allen Grundformen mit `zp`, `zpx`, `abs`, `abx`, `izz` ab. Das Buch kennt für `ADCQ`, `ANDQ`, `CMPQ`, `EORQ`, `ORQ`, `SBCQ`, `LDQ`, `STQ`, `BITQ` nur `zp`, `abs` und die Zeigerform; `,x`-Formen dieser Gruppe stehen dort nicht (absolute,X/Y-Formen der ALU-Gruppe gelten als „reserved/UNDEFINED“, RESQ/RSVQ), z. B. `adcq $nn,x` (`$42 $42 $75`). `BITQ` hat im Buch nur `zp` und `abs`. Der Assembler übersetzt sie trotzdem. Die 32-Bit-Zeigerformen `[$nn],z` (Präfix `$EA`) fehlen in den Tabellen, obwohl der Einleitungstext sie nennt (`asm-op-45gs02.md:1300`). | Skill `mega65`: `opcodes-45gs02.md` („Reserved Q opcodes“, Q-Tabellen); `crates/vc-ide/src/help.rs:404` (`q_mode`) | weicht ab (Buch), Seite zeigt mehr und weniger als das Buch |
| B6 | 45GS02 `NEGQ` (`asm-op-45gs02.md:1437`) | Steht in Seite und Daten (`quadOps`), im Buch und in der Quick Reference nicht (Skill: „unverified; do not rely on it“). `vcc` übersetzt `negq` zu `42 42 42`. | Skill `mega65` (Q-Abschnitt); `data/cpus/45gs02.cpu.json:50` | offen |
| B7 | 45GS02 Q-Spalte „Zyklen“ | Die Seite nennt den Wert des Grundbefehls (z. B. `ADCQ $nn` = 4); das Buch nennt für Q-Formen deutlich mehr (`ADCQ $nn` 8 r, `ASLQ $nn` 12 dmr). Die Seite sagt das ausdrücklich in der Einleitung („Die Zyklenspalte nennt den Wert des Grundbefehls“), die Spalte unterschätzt die Laufzeit der Q-Befehle trotzdem erheblich. | Skill `mega65`: `opcodes-45gs02.md` (Q-Tabellen, Buchwerte bei anderem Takt); Seite `help-opref-q-intro` | Hinweis (Text stimmt, Aussagekraft gering) |
| B8 | 45GS02 „Zeropage“ in den Tabellen (z. B. `lda $nn` „Zeropage (zp)“, `DEW`/`INW` „in der Zeropage“) | Auf dem 45GS02 ist es die Basepage: B-Register als High-Byte (`TAB`, `TBA` stehen auf der Seite). Die Seite sagt nirgends, dass `$nn` mit B als High-Byte gebildet wird (B ist nach Reset 0). | Skill `mega65`: `cpu-45gs02.md`, `opcodes-45gs02.md` („base-page = zero page with the B register as high byte“) | Lücke im Text |
| B9 | NMOS-Seite „undokumentiert“ | 35 Zeilen haben dieselbe Schreibweise wie eine andere Zeile: `jam` (12 Opcodes), `nop` (27 Opcodes in 6 Schreibweisen), `anc #$nn` ($0B und $2B), `sbc #$nn` ($EB wie $E9). Der Assembler wählt die erste Zeile (`jam` → $02, `nop` → $EA, `anc` → $0B, `sbc` → $E9); die Seite sagt das nicht. Zusätzlich fehlt am `sbc`- und `nop`-Eintrag der Kurztext-Hinweis „undokumentiert“. | `vcc asm` (Prüfskript); `asm-op-illegal.md` (`### NOP`, `### SBC`) | Lücke im Text |
| B10 | NMOS `JAM` als „Instabil“ (`asm-op-illegal.md:117`) | Der Standardtext „Instabil: Ergebnis oder Wirkung hängen vom Chip ab, oder der Befehl hält den Prozessor an“ passt zu `JAM`, ist aber ungenau: `JAM` verhält sich auf allen NMOS-Chips gleich (Halt bis Reset). Zyklen `–`, Flags `–` stimmen. | VICE: führt `JAM` aus (Disassembler nennt `JAM`) | Hinweis, nicht gemessen |
| B11 | Kurztexte der undokumentierten Befehle (`lsp.ftl`: `lsp-mnemonic-xaa`, `-tas`) | `XAA`: „X nach A, AND Operand“ lässt die A-Konstante („magic“) weg, die Wirkung ist chipabhängig; `TAS`: „A AND X nach SP“ nennt nicht, dass auch `A AND X AND (H+1)` in den Speicher geschrieben wird. Die Seiten bezeichnen beide als instabil. Verhalten bewusst nicht gemessen. | `crates/vc-i18n/catalog/{de,en}/lsp.ftl`; Skill `6502`: `undokumentiert.md` (gleicher Text, aus denselben Tabellen erzeugt, also kein unabhängiger Beleg) | offen (Text knapp, nicht falsch) |
| B12 | `asm-cpu-basics.md:80` (außerhalb des Umfangs) | „Im Dezimalmodus sind nach `adc` und `sbc` die Flags N, V und Z nicht verlässlich“. Gemessen (VICE): `adc` im Dezimalmodus: N, Z aus dem Binärergebnis (`$99+$01` = `$00`, aber N=1, Z=0), `sbc`: Flags wie im Binärmodus (`$00-$01` = `$99`, N=1, Z=0, C=0). Die Aussage ist für `adc` richtig, für `sbc` zu weit gefasst. Diese Seite gehört einer anderen Prüfung. | VICE 3.10 (Messprogramm, Ergebnis in `$C800 ff.`) | Hinweis |
| B13 | 45GS02 `BIT #$nn` (`asm-op-45gs02.md:370`) | Flags `NVZ`. Beim 65C02 betrifft `BIT #imm` nur Z. Für den 45GS02 nennt der Skill ebenfalls `[NVZ]` für alle BIT-Formen (Buchtabelle). Ob `BIT #imm` am Gerät N und V ändert, ist offen. | Skill `mega65` (`opcodes-45gs02.md`); Wissen zum 65C02 | nicht prüfbar |
| B14 | `CPU nmos6502` als Wahl für `vcc --cpu` | Die Referenz nennt die Befehle der „6502-Familie“. `vcc asm --cpu nmos6502 --illegals allow` weist undokumentierte Befehle mit E201 ab; sie gehen nur mit `6510`, `7501`, `8502`, `sally` (Merkmal `illegal.*` in `data/cpus/6510.cpu.json` usw.). Kein Fehler der Seite, aber der Hinweis „mit `illegals = allow`“ setzt eine Variante voraus. | `data/cpus/6510.cpu.json`, `crates/vc-ide/help/asm-op-illegal.md:3` | Hinweis |

## 3. Messungen im Einzelnen

Alle Messungen mit VICE 3.10 `x64sc` (`/Applications/vice-arm64-gtk3-3.10/bin`), ferngesteuert über den Textmonitor, Bildschirm aus (`$D011=$0B`), Einzelschritt (`z`) und Stoppuhr (`r`); Messprogramme im Arbeitsverzeichnis der Sitzung, nicht im Repository.

* **Zyklen**: je Opcode ohne JAM ein Lauf im Normalfall, bei `abx`/`aby`/`izy` zusätzlich ein Lauf mit Seitenüberschreitung (Zuschlag nur bei Lese-/`p`-Befehlen), bei Verzweigungen nicht genommen, genommen, genommen über Seitengrenze (2/3/4). 324 Werte, 0 Abweichungen von der Tabelle (inklusive der instabilen Befehle; deren Ergebnisse wurden nicht gelesen).
* **Flags**: 229 Opcodes, je 80 Eingaben (A = 0, 7F, 80, FF; Speicher = 0, 1, 7F, 80, FF; vier Flagstände); verglichen wurde die Menge der sich je ändernden Flagbits mit der Spalte „Flags“. SEI und CLD zeigten in der Messung keine Änderung, weil die Eingaben I=1 und D=0 hatten (Messaufbau, nicht Seite).
* **Verhalten**: `JMP ($02FF)` springt nach `$C100` (High-Byte aus `$0200`, nicht `$0300`); BCD `$19+$28=$47`, `$00-$01` (C=1) = `$99`, `$99+$01` = `$00` mit N=1, Z=0, C=1; `PHP` legt B und Bit 5 ab (`$34`/`$3C`); `ANC #$80` (A=$FF) → A=$80, N=1, C=1; `ALR #$03` → A=$01, C=1; `ARR #$7F` (C=1) → A=$BF, C=0, V=1; `AXS #$04` (A=$F0, X=$3C) → X=$2C, C=1; `LAX`, `SAX`, `DCP` wie beschrieben; `BRK` legt PC+2 (`$2002`) und `P|$30` ab. Alles deckt sich mit den Angaben in `asm-cpu-basics.md` und den Kurztexten.
* **Disassembler-Abgleich**: Mnemonic, Operand und Länge aller 256 NMOS-Opcodes; Namensunterschiede von VICE (`NOOP` für NOP, `USBC` für SBC $EB, `ISB`, `ASR`, `SBX`, `AHX`, `ANE`) sind gleiche Befehle mit anderem Namen.

## 4. Nicht prüfbar (und warum)

* 45GS02-Zyklen absolut (40 MHz): Quelle sind die Tabellen des Xemu-Projekts; weder Xemu noch ein MEGA65 stehen zur Verfügung, das Buch nennt Werte für andere Takte mit Tippfehlern (laut Skill: BBR0 „0“, SBC `($nn,X)`/`($nn),Y` „3“, SBC `[$nn],Z` „0“, ORA `($nn,X)` „6“ gegenüber AND/EOR „5“). Intern sind die Tabellenwerte widerspruchsfrei (ALU, RMW, Laden/Speichern je Adressierung gleich).
* 45GS02-Flags und -Verhalten (BRK, PLP/RTI, BIT #, Q-Formen, MAP/EOM-Wirkung, Basepage mit B): nur gegen den Skill (Buch); kein Gerät, kein Xemu.
* Instabile undokumentierte Befehle (XAA, LXA, SHA, SHX, SHY, TAS) und JAM: nur beschrieben, nicht gemessen (Auftrag).
* RMW-Doppelschreiben und Blindzugriffe: von den Seiten nicht behauptet; nicht gemessen.
* Atari (Sally), PET, VIC-20, Plus/4: gleiche Tabelle; Zyklen von Systemen mit Grafik-DMA weichen von den Befehlszyklen ab (Atari ANTIC, VIC-II Badlines). Nur C64 (VICE) gemessen, mit ausgeschaltetem Bildschirm.

## 5. Änderungen in diesem Schritt

* Neuer Test `jede_schreibweise_der_referenz_uebersetzt_zum_opcode_der_zeile` in `crates/vc-ide/tests/befehlsreferenz.rs`: übersetzt jede Schreibweise aller drei Tabellenseiten mit dem Assembler (590 Zeilen) und prüft Opcode (mit Präfix) und Länge gegen die Zeile.
* Die Seiten selbst blieben unverändert: kein Befund war durch Daten, Messung oder Skill eindeutig und in beiden Sprachen gleich korrigierbar. B1, B4 bis B6 und B8 betreffen Daten oder Text außerhalb dieser Seiten und brauchen eine Entscheidung des Inhabers.

## Nachtrag 2026-12-18: Messung am MEGA65 und in Xemu

Bericht und Rohdaten: [messungen/zyklen-45gs02-bericht.md](messungen/zyklen-45gs02-bericht.md), [messungen/zyklen-45gs02.csv](messungen/zyklen-45gs02.csv) (MEGA65, ROM 920413, Modell $06, 40,5 MHz; Xemu; CIA1-Timer, 512 gleiche Befehle, 64 Läufe).

* **B3** (BRA/Bxx): erledigt. Genommenes Bxx kostet 4, BRA 4, nicht genommenes Bxx 2. Die Seitengrenze kostet am Gerät nichts (Xemu +1).
* **B7** (Q-Zyklen): erledigt. Die Q-Formen haben eigene Werte inklusive Präfix (`quadCycles` in `45gs02.cpu.json`); nicht gemessene Formen zeigen weiter den Wert des Grundbefehls.
* **Neu berichtigt:** genommene LBxx 5 (nicht genommen 4), genommene BBR/BBS 6 (nicht genommen 5), Flags `t` (+1) und `T` (+2) in den Tabellenzeilen.
* **Offen:** CLD (Gerät 4, Xemu 1, Ursache unklar, Tabelle unverändert); 13 nicht gemessene Befehle (BRK, CLE, SEE, RTI, CLI, MAP, RTS, RTS #imm, JSR/JMP indirekt, STA (d,SP),Y); Flat-Form `[zp],Z` für LDA/ADC (Gerät 10, Xemu 13/14, nicht in der Tabelle).
