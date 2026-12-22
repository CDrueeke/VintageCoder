# Grundlagen der 6502-Familie

Diese Seite erklärt, was du über den Prozessor wissen musst, bevor die Befehlstabellen nützlich werden. Die Befehle selbst stehen unter [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal) und [45GS02](help:asm-op-45gs02).

## Register

| Register | Breite | Aufgabe |
|---|---|---|
| `A` (Akkumulator) | 8 Bit | Rechnen und Logik |
| `X`, `Y` | 8 Bit | Zähler und Index |
| `SP` (Stackpointer) | 8 Bit | zeigt in die Seite `$01xx` |
| `PC` (Program Counter, deutsch: Programmzähler) | 16 Bit | Adresse des nächsten Befehls |
| `P` (Status) | 8 Bit | die Flags |

## Flags

| Bit | Flag | Bedeutung |
|---|---|---|
| 7 | N (Negativ) | Bit 7 des Ergebnisses |
| 6 | V (Overflow, deutsch: Überlauf) | Overflow bei vorzeichenbehafteter Rechnung mit `adc` und `sbc`; `bit` kopiert Bit 6 des Operanden |
| 5 | – | im Register nicht benutzt, auf dem Stack immer 1 |
| 4 | B (Break) | nur in der Kopie auf dem Stack: 1 bei `brk` und `php`, 0 bei IRQ und NMI |
| 3 | D (Dezimal) | `adc` und `sbc` rechnen in BCD |
| 2 | I (Interrupt Disable, deutsch: Interruptsperre) | sperrt den IRQ (nicht den NMI) |
| 1 | Z (Null) | Ergebnis ist 0 |
| 0 | C (Carry, deutsch: Übertrag) | nimmt den Übertrag von Addition und Schieben auf; bei Subtraktion und Vergleich bedeutet 1 „kein Borgen“ |

Vor einer Addition gehört `clc`, vor einer Subtraktion `sec`. Nach `cmp` gilt: `beq` gleich, `bcc` kleiner, `bcs` größer oder gleich (vorzeichenlos).

## Speicher und Zeropage

Der Prozessor adressiert 64 KB. Zahlen mit 16 Bit liegen mit dem Low-Byte zuerst im Speicher. Drei Bereiche sind besonders:

| Bereich | Bedeutung |
|---|---|
| `$0000`–`$00FF` | **Zeropage**: kürzere und schnellere Befehle, Platz für Zeiger |
| `$0100`–`$01FF` | Stack |
| `$FFFA`–`$FFFF` | Vektoren: NMI (`$FFFA`), Reset (`$FFFC`), IRQ und `brk` (`$FFFE`) |

## Stack, Unterprogramme, Interrupts

- Der Stack wächst nach unten: `pha` schreibt nach `$0100 + SP` und vermindert danach `SP`; `pla` macht das Umgekehrte.
- `jsr` legt die Rücksprungadresse **minus 1** ab (erst High-, dann Low-Byte); `rts` holt sie und zählt 1 dazu.
- Ein Interrupt legt Program Counter und Status auf den Stack, setzt I und springt über den Vektor. `rti` stellt beides wieder her.
- `brk` verhält sich wie ein Interrupt per Befehl. Die abgelegte Rücksprungadresse liegt **zwei** Bytes hinter dem `brk`; das Byte direkt dahinter wird beim Rücksprung übersprungen.
- Beim NMOS-Prozessor bleibt D in einem Interrupt unverändert. Eine Routine, die rechnet, setzt deshalb selbst `cld`.

## Adressierungsarten

| Kürzel | Beispiel | Wo liegt der Wert? |
|---|---|---|
| imp | `inx` | kein Operand |
| acc | `asl a` | im Akkumulator |
| imm | `lda #$10` | direkt im Befehl |
| zp | `lda $fb` | Zeropage-Adresse |
| zpx, zpy | `lda $fb,x` | Zeropage-Adresse plus Register; läuft innerhalb der Zeropage um |
| abs | `lda $d020` | 16-Bit-Adresse |
| abx, aby | `lda $0400,x` | 16-Bit-Adresse plus Register |
| ind | `jmp ($0314)` | Sprungziel steht an der Adresse |
| izx | `lda ($fb,x)` | Zeiger bei `$fb + X` in der Zeropage |
| izy | `lda ($fb),y` | Zeiger bei `$fb`, dann plus Y |
| rel | `bne weiter` | Abstand von -128 bis +127 Bytes ab dem nächsten Befehl |

Ein Zeiger bei `$FF` holt sein High-Byte aus `$00`, nicht aus `$0100`.

## Zyklen

Jeder Befehl braucht eine feste Mindestzahl von Takten; die Tabellen nennen sie. Dazu kommen:

- **Seitengrenze:** Liest ein Befehl mit `abx`, `aby` oder `izy` über eine Seitengrenze, kostet das einen Takt mehr.
- **Schreiben:** `sta` mit diesen Arten braucht den Zusatztakt immer, er steckt schon in der Grundzahl.
- **Sprünge:** nicht genommen 2 Takte, genommen 3, genommen in eine andere Seite 4.
- **Lesen, Ändern, Schreiben:** `inc`, `dec`, `asl`, `lsr`, `rol` und `ror` auf Speicher schreiben auf NMOS-Prozessoren erst den alten und dann den neuen Wert. Bei Hardwareregistern wirkt deshalb jeder der beiden Schreibzugriffe.

Zyklen eines Blocks zählt VCASM mit `.cycles` (siehe [Direktiven](help:asm-directives)).

## Bekannte Eigenheiten (NMOS)

- `jmp ($xxFF)` liest das High-Byte aus `$xx00` derselben Seite statt aus der nächsten.
- Im Dezimalmodus sind nach `adc` die Flags N, V und Z nicht verlässlich; nach `sbc` stammen die Flags aus der Binärrechnung.
- Die undokumentierten Befehle gehören nicht zum zugesicherten Befehlssatz, siehe [undokumentierte Befehle](help:asm-op-illegal).

```asm
        .org $c000
zeiger = $fb
        lda #<$0400
        sta zeiger
        lda #>$0400
        sta zeiger+1
        ldy #39
        lda #$20
leeren: sta (zeiger),y     ; erste Bildschirmzeile des C64 leeren
        dey
        bpl leeren
        rts
```

## Die Varianten

| Prozessor | Rechner | Unterschied zum 6502 |
|---|---|---|
| 6510 | C64 | Ein-/Ausgabeport bei `$00` und `$01` (schaltet unter anderem die Speicherbelegung) |
| 7501 / 8501 | C16, C116, Plus/4 | Ein-/Ausgabeport mit anderer Belegung |
| 8502 | C128 | Ein-/Ausgabeport, kann mit 2 MHz laufen |
| Sally (6502C) | Atari 8-Bit | wird angehalten, solange ANTIC auf den Speicher zugreift |
| 45GS02 | MEGA65 | stark erweitert, siehe unten |

Befehle, Opcodes und Zyklen der ersten vier Varianten entsprechen dem 6502.

## Der 45GS02 des MEGA65

- Zusätzliches Indexregister `Z` und das Register `B`, das die Seite für die kurzen Adressen wählt (die Zeropage kann also verlegt werden).
- Die vier Register A, X, Y und Z bilden zusammen das 32-Bit-Register `Q`.
- Mit `[$nn],z` werden Zeiger 32 Bit breit und erreichen den gesamten Speicher.
- `($nn),z` ersetzt die indirekte Form ohne Index; bei Z = 0 wirkt sie wie `($nn)`.
- Lange Sprünge (`lbne` …), Wortbefehle und `map`/`eom` zum Einblenden von Speicher.
- Die Zyklenzahlen weichen vom 6502 ab.

Mehr dazu unter [MEGA65](help:mega65) und in den [Befehlen des 45GS02](help:asm-op-45gs02).
