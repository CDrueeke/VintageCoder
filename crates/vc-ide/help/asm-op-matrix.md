# Opcode-Matrizen und Vergleich

Zeile = oberes Nibble des Opcodes, Spalte = unteres Nibble. Das Kürzel hinter dem Befehl ist die Adressierungsart.

Diese Seite wird aus den Befehlstabellen des Assemblers erzeugt. Sie zeigt damit genau das, was VCASM übersetzt.

Weitere Seiten: [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [Opcode-Matrizen](help:asm-op-matrix) und [Assembler](help:assembler).

## Matrix der 6502-Familie

Mit `*` markierte Felder sind undokumentiert.

|  | x0 | x1 | x2 | x3 | x4 | x5 | x6 | x7 | x8 | x9 | xA | xB | xC | xD | xE | xF |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **0x** | BRK imp | ORA izx | JAM imp* | SLO izx* | NOP zp* | ORA zp | ASL zp | SLO zp* | PHP imp | ORA imm | ASL acc | ANC imm* | NOP abs* | ORA abs | ASL abs | SLO abs* |
| **1x** | BPL rel | ORA izy | JAM imp* | SLO izy* | NOP zpx* | ORA zpx | ASL zpx | SLO zpx* | CLC imp | ORA aby | NOP imp* | SLO aby* | NOP abx* | ORA abx | ASL abx | SLO abx* |
| **2x** | JSR abs | AND izx | JAM imp* | RLA izx* | BIT zp | AND zp | ROL zp | RLA zp* | PLP imp | AND imm | ROL acc | ANC imm* | BIT abs | AND abs | ROL abs | RLA abs* |
| **3x** | BMI rel | AND izy | JAM imp* | RLA izy* | NOP zpx* | AND zpx | ROL zpx | RLA zpx* | SEC imp | AND aby | NOP imp* | RLA aby* | NOP abx* | AND abx | ROL abx | RLA abx* |
| **4x** | RTI imp | EOR izx | JAM imp* | SRE izx* | NOP zp* | EOR zp | LSR zp | SRE zp* | PHA imp | EOR imm | LSR acc | ALR imm* | JMP abs | EOR abs | LSR abs | SRE abs* |
| **5x** | BVC rel | EOR izy | JAM imp* | SRE izy* | NOP zpx* | EOR zpx | LSR zpx | SRE zpx* | CLI imp | EOR aby | NOP imp* | SRE aby* | NOP abx* | EOR abx | LSR abx | SRE abx* |
| **6x** | RTS imp | ADC izx | JAM imp* | RRA izx* | NOP zp* | ADC zp | ROR zp | RRA zp* | PLA imp | ADC imm | ROR acc | ARR imm* | JMP ind | ADC abs | ROR abs | RRA abs* |
| **7x** | BVS rel | ADC izy | JAM imp* | RRA izy* | NOP zpx* | ADC zpx | ROR zpx | RRA zpx* | SEI imp | ADC aby | NOP imp* | RRA aby* | NOP abx* | ADC abx | ROR abx | RRA abx* |
| **8x** | NOP imm* | STA izx | NOP imm* | SAX izx* | STY zp | STA zp | STX zp | SAX zp* | DEY imp | NOP imm* | TXA imp | XAA imm* | STY abs | STA abs | STX abs | SAX abs* |
| **9x** | BCC rel | STA izy | JAM imp* | SHA izy* | STY zpx | STA zpx | STX zpy | SAX zpy* | TYA imp | STA aby | TXS imp | TAS aby* | SHY abx* | STA abx | SHX aby* | SHA aby* |
| **Ax** | LDY imm | LDA izx | LDX imm | LAX izx* | LDY zp | LDA zp | LDX zp | LAX zp* | TAY imp | LDA imm | TAX imp | LXA imm* | LDY abs | LDA abs | LDX abs | LAX abs* |
| **Bx** | BCS rel | LDA izy | JAM imp* | LAX izy* | LDY zpx | LDA zpx | LDX zpy | LAX zpy* | CLV imp | LDA aby | TSX imp | LAS aby* | LDY abx | LDA abx | LDX aby | LAX aby* |
| **Cx** | CPY imm | CMP izx | NOP imm* | DCP izx* | CPY zp | CMP zp | DEC zp | DCP zp* | INY imp | CMP imm | DEX imp | AXS imm* | CPY abs | CMP abs | DEC abs | DCP abs* |
| **Dx** | BNE rel | CMP izy | JAM imp* | DCP izy* | NOP zpx* | CMP zpx | DEC zpx | DCP zpx* | CLD imp | CMP aby | NOP imp* | DCP aby* | NOP abx* | CMP abx | DEC abx | DCP abx* |
| **Ex** | CPX imm | SBC izx | NOP imm* | ISC izx* | CPX zp | SBC zp | INC zp | ISC zp* | INX imp | SBC imm | NOP imp | SBC imm* | CPX abs | SBC abs | INC abs | ISC abs* |
| **Fx** | BEQ rel | SBC izy | JAM imp* | ISC izy* | NOP zpx* | SBC zpx | INC zpx | ISC zpx* | SED imp | SBC aby | NOP imp* | ISC aby* | NOP abx* | SBC abx | INC abx | ISC abx* |

## Matrix des 45GS02

|  | x0 | x1 | x2 | x3 | x4 | x5 | x6 | x7 | x8 | x9 | xA | xB | xC | xD | xE | xF |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **0x** | BRK imp | ORA izx | CLE imp | SEE imp | TSB zp | ORA zp | ASL zp | RMB0 zp | PHP imp | ORA imm | ASL acc | TSY imp | TSB abs | ORA abs | ASL abs | BBR0 zpr |
| **1x** | BPL rel | ORA izy | ORA izz | LBPL rl | TRB zp | ORA zpx | ASL zpx | RMB1 zp | CLC imp | ORA aby | INC imp | INZ imp | TRB abs | ORA abx | ASL abx | BBR1 zpr |
| **2x** | JSR abs | AND izx | JSR ind | JSR iax | BIT zp | AND zp | ROL zp | RMB2 zp | PLP imp | AND imm | ROL acc | TYS imp | BIT abs | AND abs | ROL abs | BBR2 zpr |
| **3x** | BMI rel | AND izy | AND izz | LBMI rl | BIT zpx | AND zpx | ROL zpx | RMB3 zp | SEC imp | AND aby | DEC imp | DEZ imp | BIT abx | AND abx | ROL abx | BBR3 zpr |
| **4x** | RTI imp | EOR izx | NEG imp | ASR imp | ASR zp | EOR zp | LSR zp | RMB4 zp | PHA imp | EOR imm | LSR acc | TAZ imp | JMP abs | EOR abs | LSR abs | BBR4 zpr |
| **5x** | BVC rel | EOR izy | EOR izz | LBVC rl | ASR zpx | EOR zpx | LSR zpx | RMB5 zp | CLI imp | EOR aby | PHY imp | TAB imp | MAP imp | EOR abx | LSR abx | BBR5 zpr |
| **6x** | RTS imp | ADC izx | RTS imm | BSR rl | STZ zp | ADC zp | ROR zp | RMB6 zp | PLA imp | ADC imm | ROR acc | TZA imp | JMP ind | ADC abs | ROR abs | BBR6 zpr |
| **7x** | BVS rel | ADC izy | ADC izz | LBVS rl | STZ zpx | ADC zpx | ROR zpx | RMB7 zp | SEI imp | ADC aby | PLY imp | TBA imp | JMP iax | ADC abx | ROR abx | BBR7 zpr |
| **8x** | BRA rel | STA izx | STA isy | LBRA rl | STY zp | STA zp | STX zp | SMB0 zp | DEY imp | BIT imm | TXA imp | STY abx | STY abs | STA abs | STX abs | BBS0 zpr |
| **9x** | BCC rel | STA izy | STA izz | LBCC rl | STY zpx | STA zpx | STX zpy | SMB1 zp | TYA imp | STA aby | TXS imp | STX aby | STZ abs | STA abx | STZ abx | BBS1 zpr |
| **Ax** | LDY imm | LDA izx | LDX imm | LDZ imm | LDY zp | LDA zp | LDX zp | SMB2 zp | TAY imp | LDA imm | TAX imp | LDZ abs | LDY abs | LDA abs | LDX abs | BBS2 zpr |
| **Bx** | BCS rel | LDA izy | LDA izz | LBCS rl | LDY zpx | LDA zpx | LDX zpy | SMB3 zp | CLV imp | LDA aby | TSX imp | LDZ abx | LDY abx | LDA abx | LDX aby | BBS3 zpr |
| **Cx** | CPY imm | CMP izx | CPZ imm | DEW zp | CPY zp | CMP zp | DEC zp | SMB4 zp | INY imp | CMP imm | DEX imp | ASW abs | CPY abs | CMP abs | DEC abs | BBS4 zpr |
| **Dx** | BNE rel | CMP izy | CMP izz | LBNE rl | CPZ zp | CMP zpx | DEC zpx | SMB5 zp | CLD imp | CMP aby | PHX imp | PHZ imp | CPZ abs | CMP abx | DEC abx | BBS5 zpr |
| **Ex** | CPX imm | SBC izx | LDA isy | INW zp | CPX zp | SBC zp | INC zp | SMB6 zp | INX imp | SBC imm | EOM imp | ROW abs | CPX abs | SBC abs | INC abs | BBS6 zpr |
| **Fx** | BEQ rel | SBC izy | SBC izz | LBEQ rl | PHW imw | SBC zpx | INC zpx | SMB7 zp | SED imp | SBC aby | PLX imp | PLZ imp | PHW abs | SBC abx | INC abx | BBS7 zpr |

## Erweiterungen des 65C02 im Vergleich

VCASM hat keinen eigenen 65C02-Modus. Viele Erweiterungen des 65C02 gibt es auf dem 45GS02 des MEGA65, auf den übrigen Systemen dagegen nicht.

| 65C02 | 6502-Familie | 45GS02 | Hinweis |
|---|---|---|---|
| `BRA` | nein | ja |  |
| `PHX, PHY, PLX, PLY` | nein | ja |  |
| `STZ` | nein | ja | Speichert auf dem 45GS02 das Register Z, nicht die feste Null. Nur bei Z = 0 gleich. |
| `TRB, TSB` | nein | ja |  |
| `BBR0–BBR7, BBS0–BBS7` | nein | ja |  |
| `RMB0–RMB7, SMB0–SMB7` | nein | ja |  |
| `($nn)` | nein | ja | Auf dem 45GS02 heißt die Form `($nn),z`; bei Z = 0 wirkt sie wie `($nn)`. |
| `STP`, `WAI` | nein | nein | Gibt es auf keiner der beiden CPUs. |
