# Wirkung der Q-Befehle: Messung am MEGA65 und in Xemu (2026-12-18)

Windows-Sitzung, MEGA65 mit ROM V920413 (per `m65 -F -r` geladen, nur Speicher gelesen) und Xemu. Basisseite $6100 (B=$61), P vorher $24, nn=$38; Q = Z:Y:X:A. Rohwerte (22 Fälle je System) liegen bei der Windows-Sitzung (`C:\Development\zyk\q-dev.txt`, `q-xemu.txt`, Programm `qtest.asm`); hier steht die Zusammenfassung. Stand: nicht unabhängig wiederholt.

## Gerät und Xemu weichen ab (5 Befehle)

| Befehl | Gerät | Xemu |
|---|---|---|
| `NEGQ` (`$42 $42 $42`) | nur A wird negiert (drei NEG auf A): Q=$00000001 → $000000FF; Q=$12345678 → $12345688; also kein Q-Befehl | echte 32-Bit-Negation ($FFFFFFFF, $EDCBA988) |
| `ADCQ $nn,x` (`$42 $42 $75 nn`) | echte 32-Bit-Addition mit dem Wert bei nn+X | nur 8-Bit-ADC, Q-Präfix ohne Wirkung |
| `ANDQ $nn,x` | 32-Bit-UND mit dem Wert bei nn+X | nur A UND Byte |
| `STQ $nn,x` | schreibt 4 Byte ab nn+X | schreibt 1 Byte |
| `LDQ $nn,x` | lädt 32 Bit ab nn+X | lädt nur A |

Die `,x`-Formen der ALU-Q-Befehle, die das MEGA65-Buch als reserviert führt, arbeiten am Gerät also wie 32-Bit-Befehle.

## Gerät und Xemu gleich

* `ADCQ zp` und `LDQ zp` (Kontrolle) rechnen 32 Bit.
* `ADCQ ($nn)` (`$42 $42 $72 nn`): Z wird **nicht** zur Zeigeradresse addiert (Z=1 und Z=0 benutzen denselben Wert W1). Es gibt keine Form „ADCQ ($nn),z“ mit eigener Wirkung; beide Schreibweisen ergeben dieselben Bytes.
* `LDQ ($nn),Z` (`$42 $42 $B2 nn`): Z **wird** addiert (Z=1 liest W2).
* Flat-Form `[$nn],z` (Präfix `$EA` vor oder nach `$42 $42`): beide Reihenfolgen wirken gleich; bei `ADCQ` wird Z nicht, bei `LDQ` addiert.

---

# Nachtrag: `BIT #imm` und `BRK` am 45GS02 (MEGA65 ROM V920413 und Xemu, 2026-12-18)

Windows-Sitzung; Rohwerte (`b-xemu.txt`, `b-dev.txt`, `brk-xemu.bin`, `brk-dev.bin`) liegen dort.

* **`BIT #imm` ($89) = `BIT zp`:** Gerät und Xemu gleich, beide ändern N, V (aus Operandbits 7/6) und Z (A AND Operand). Beispiele (P nachher mit PHP): A=$00, Operand $C0 → $F6; A=$FF, $C0 → $F4; A=$01, $01 → $34 (N und V gelöscht). Nicht wie beim 65C02, wo `BIT #imm` nur Z ändert.
* **`BRK`:** Läuft über den ROM-Stub (Vektor $0316, auf eigenen Handler gebogen). Auf dem Stack liegt PC+2 (Adresse des BRK plus 2) und das von BRK gepushte P mit Bit 4 und Bit 5 gesetzt (P vorher $24 → $34; $6B → $7B; $FF → $FF); I und D unverändert gepusht. Im Handler ist I=1. **Das D-Flag bleibt am Gerät gesetzt** (BRK löscht D nicht, wie NMOS 6502, anders als 65C02); Xemu löscht D. Einschränkung: Der ROM-Stub war nicht abgeschaltet, der Unterschied D=1 (Gerät) gegen D=0 (Xemu) liegt aber in der CPU.
