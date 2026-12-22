# SPDX-License-Identifier: GPL-3.0-or-later
# Hilfe: erzeugte Seiten (Emulatoren, Handbuchkopf, Befehle, Register, Nachschlagen)
help-emu-arch-64bit = 64 Bit
help-emu-portable-download = portabel ladbar: { $pakete }
help-emu-col-emulator = Emulator
help-emu-col-systems = Systeme
help-emu-col-role = Rolle
help-emu-col-portable = Portabel installierbar
help-emu-homepage = Homepage
help-emu-download-page = Download-Seite
help-emu-license = Lizenz
help-emu-role-in-vc = Rolle in VintageCoder
help-chapter-meta = Stufe: { $stufe } · Zeit: { $zeit }
help-chapter-see-also = Siehe auch im Handbuch:
help-chapter-reference = Zum Nachschlagen:
help-mn-quad = Q-Befehl der 45GS02: Präfix `NEG NEG` (`$42 $42`) vor dem Opcode von `{ $base }`; wirkt auf das 32-Bit-Register Q (A, X, Y, Z). Mit `[$nn],z` zusätzlich Präfix `$EA` (32-Bit-Zeiger).
help-mn-izz = Mit `[$nn],z` (Präfix `$EA`) wird der Zeiger 32 Bit breit.
help-mn-table-head = | Adressierung | Schreibweise | Opcode | Bytes | Zyklen | Flags |
help-mn-illegal = Einige Formen sind **undokumentiert**: VintageCoder warnt dann (W104). `illegals = allow` im `.cpu`-Kopf schaltet die Warnung ab, `illegals = deny` verbietet sie.
help-mn-cycles-flags = Zyklenangaben: `+1` bei Seitenüberschreitung, `+1/+2` bei genommenem Sprung. Flags: N=Negativ, V=Overflow, Z=Null, C=Carry.
help-see-basic = Siehe [BASIC](help:basic).
help-see-topic = Siehe [{ $title }](help:{ $rel }).
help-reg-title = Register { $name }
help-reg-line = **{ $chip }.{ $name }** – Adresse `{ $addr }`, Zugriff { $access }
help-reg-use = Im Quelltext als `chip.register` verwendbar (z. B. `lda vic2.border`).
help-none = Zu „{ $word }“ habe ich keinen Eintrag. Die Suche findet Themen, Befehle, Direktiven und Register.
help-sym-address = Adresse `{ $addr }`
help-sym-same-address = Gleiche Adresse: { $names }
help-sym-include = Einbinden: `#include <{ $file }>`
help-mn-target = Ziel
help-mn-target16 = Ziel (16 Bit)
help-opref-generated = Diese Seite wird aus den Befehlstabellen des Assemblers erzeugt. Sie zeigt damit genau das, was VCASM übersetzt.
help-opref-legend = Spalte „Zyklen“: `+1` bei Seitenüberschreitung, `+1/+2` bei genommenem Sprung (+2, wenn das Ziel in einer anderen Seite liegt), `–` ohne feste Angabe. Spalte „Flags“ nennt die betroffenen Flags: N Negativ, V Overflow, B Break, D Dezimalmodus, I Interrupt Disable, Z Null, C Carry, E Stackerweiterung (nur 45GS02).
help-opref-overview = Übersicht
help-opref-col-command = Befehl
help-opref-col-meaning = Bedeutung
help-opref-forms = Formen im Einzelnen
help-opref-see = Weitere Seiten: [6502-Familie](help:asm-op-6502), [undokumentierte Befehle](help:asm-op-illegal), [45GS02](help:asm-op-45gs02), [Opcode-Matrizen](help:asm-op-matrix) und [Assembler](help:assembler).
help-opref-6502-title = Befehle der 6502-Familie
help-opref-6502-intro = Die { $n } dokumentierten Befehle der 6502-Familie. Sie gelten für 6502, 6510 (C64), 8502 (C128), 7501/8501 (Plus/4, C16) und Sally (Atari) mit denselben Opcodes, Längen und Zyklen.
help-opref-illegal-title = Undokumentierte Befehle (6502-Familie)
help-opref-illegal-intro = Diese Befehle hat der Hersteller nicht beschrieben, die NMOS-Prozessoren führen sie trotzdem aus. Mit `illegals = allow` im `.cpu`-Kopf übersetzt VCASM sie ohne Meldung, mit `illegals = warn` und ebenso ohne `.cpu`-Kopf mit der Warnung **W104**, mit `illegals = deny` gar nicht. Die Varianten `6510`, `7501`, `8502` und `sally` kennen sie; `nmos6502` und der 45GS02 lehnen sie ab.
help-opref-stable = Verhält sich auf den üblichen Chips gleich.
help-opref-unstable = **Instabil:** Ergebnis oder Wirkung hängen vom Chip und von den Umständen ab, oder der Befehl hält den Prozessor an.
help-opref-45-title = Befehle des 45GS02 (MEGA65)
help-opref-45-intro = Alle Befehle des 45GS02. Die Zyklenangaben gelten für den MEGA65 bei 40 MHz. Sie stammen aus den Tabellen des Xemu-Projekts und sind für Sprünge, BBR/BBS und die Q-Befehle durch Messungen am MEGA65 (ROM 920413) berichtigt. Bei Sprüngen und BBR/BBS steht `a/b` für „nicht genommen/genommen“; auf dem 45GS02 kostet ein genommener Sprung immer gleich viel, die Seitengrenze spielt keine Rolle. Gleichnamige Befehle der 6502-Familie haben hier teils andere Zyklenzahlen und zusätzliche Adressierungsarten.
help-opref-45-shared = Befehle, die es auch beim 6502 gibt, zeigen hier Wirkung und Flags; Beispiele stehen bei der 6502-Familie. Wo „Zeropage“ steht, ist die Seite gemeint, die das B-Register wählt (nach dem Start Seite 0). Mit gesetztem E-Flag liegt der Stack wie beim 6502 in einer einzigen Seite, sonst ist der Stackpointer 16 Bit breit.
help-opref-q = Q-Befehle (32 Bit)
help-opref-q-intro = Q-Befehle arbeiten auf dem 32-Bit-Register Q aus A, X, Y und Z. Der Maschinencode ist der des Grundbefehls mit dem Präfix `$42 $42` davor. Mit `[$nn],z` kommt zusätzlich das Präfix `$EA` hinzu. Die Zyklenspalte nennt die am MEGA65 gemessenen Zyklen samt Präfix; für Formen, die nicht gemessen sind, steht der Wert des Grundbefehls. Bei allen Q-Befehlen außer `ldq` wird Z nicht zur Zeigeradresse addiert; `($nn)` und `($nn),z` ergeben dieselben Bytes, die Tabellen führen die Form deshalb als `($nn)`. Die Formen mit `,x` (zum Beispiel `adcq $nn,x`) führt das MEGA65 Book als reserviert; am MEGA65 arbeiten sie als 32-Bit-Befehle, Xemu führt sie dagegen wie 8-Bit-Befehle aus. Die 32-Bit-Zeigerform `[$nn],z` (Präfix `$EA`) gilt für `ldq` und die übrigen Q-Befehle ebenso, mit denselben Regeln für Z.
help-opref-matrix-title = Opcode-Matrizen und Vergleich
help-opref-matrix-intro = Zeile = oberes Nibble des Opcodes, Spalte = unteres Nibble. Das Kürzel hinter dem Befehl ist die Adressierungsart.
help-opref-matrix-6502 = Matrix der 6502-Familie
help-opref-matrix-6502-note = Mit `*` markierte Felder sind undokumentiert.
help-opref-matrix-45 = Matrix des 45GS02
help-opref-compare = Erweiterungen des 65C02 im Vergleich
help-opref-compare-intro = VCASM hat keinen eigenen 65C02-Modus. Viele Erweiterungen des 65C02 gibt es auf dem 45GS02 des MEGA65, auf den übrigen Systemen dagegen nicht.
help-opref-compare-head = | 65C02 | 6502-Familie | 45GS02 | Hinweis |
help-opref-yes = ja
help-opref-no = nein
help-opref-note-stz = Speichert auf dem 45GS02 das Register Z, nicht die feste Null. Nur bei Z = 0 gleich.
help-opref-note-izz = Auf dem 45GS02 heißt die Form `($nn),z`; bei Z = 0 wirkt sie wie `($nn)`.
help-opref-note-stp = Gibt es auf keiner der beiden CPUs.
