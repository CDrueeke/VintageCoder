# VCASM: Änderungsliste der Sprache

Die Assemblersprache VCASM hat eine eigene Versionsnummer, getrennt von der Programmversion von VintageCoder. Diese Datei ist die **verbindliche Liste aller Änderungen der Sprache**. Die Nummer vergibt der Projektinhaber beim Release; im Quelltext eines Programms steht sie nicht. Angezeigt wird sie von `vcc --version` und im Info-Bereich der Einstellungen. Die einzige Quelle im Programm ist die Konstante `VCASM_VERSION` in `crates/vc-asm/src/lib.rs`.

Was zur Sprache gehört: Schreibweisen, Direktiven, Ausdrücke, Befehle, Makros und ihr Übersetzungsverhalten. Was nicht dazugehört: Werkzeugoptionen (`vcc`), Meldungstexte, Warnungen als Diagnose, die Systembibliothek unter `data/sys/` und die Oberfläche. Diese ändern die Nummer nicht.

Arten: **Neu** (neue Schreibweise oder Fähigkeit), **Korrektur** (ein Fehlverhalten wird behoben), **Verschärfung** (bisher Hingenommenes wird abgelehnt), **Veraltet** (bleibt gültig, soll nicht mehr benutzt werden).

Die englische Fassung steht in [vcasm-aenderungen.en.md](vcasm-aenderungen.en.md).

| VCASM | Produkt | Datum | Art | Änderung | Begründung und Beleg |
|---|---|---|---|---|---|
| 1.0 | 0.3.1 | 2026-12-01 | Grundlage | Stand der Sprache in VintageCoder 0.3.1: die Grundlage der Zählung. Änderungen von 0.3.0 auf 0.3.1: Warnung W218 (große Lücke zwischen Segmenten), Warnungen W10 und W15 der BASIC-Umwandlung und `.target`/`.cpu` im Quelltext werden von `vcc asm` ausgewertet (W215, W216, W217). Die Umbenennungen der Direktiven aus 0.3.0 gelten weiter, die alten Namen bleiben als Aliase gültig. | Änderungsprotokoll 0.3.0 und 0.3.1 (`CHANGELOG.md`); Direktivenkatalog `data/asm/directives.json` |
| 1.0 | 0.4.0 | 2026-12-04 | Veraltet | `.pseudopc`, `.endpseudopc`, `.realpc`, `.rta`, `.lohifill`, `.screen`, `.null`, `.ptext`, `.shift`, `.page`, `.dbyt` und `.long` sind veraltet (Ersatz: `.relocate`, `.endrelocate`, `.retaddr`, `.lohitable`, `.screencode`, `.textnull`, `.textlen`, `.textshift`, `.align n, skip`, `.be16`, `.dword`). Sie bleiben gültig und übersetzen byte-gleich; entfallen dürfen sie frühestens mit einer neuen Major-Version. Nur auf Wunsch Warnung W222. `.db`, `.dw`, `.addr`, `.equ` und `.next` sind nicht veraltet. | Entscheidung des Projektinhabers 2026-12-01; Feld `deprecated` in `data/asm/directives.json` |

Hinweis zu 0.4.0: Die Version 0.4.0 bringt Werkzeug, Diagnose und Daten, aber keine Änderung der Sprache; sie bleibt VCASM 1.0. Das zweite `.else` und `.elseif` nach `.else` melden seit 0.4.0 die Warnung W221 (Diagnose, kein Eintrag in dieser Liste); sie werden wie bisher ignoriert. Ein späteres Sprachpaket macht daraus einen Fehler; das wird dann hier als **Verschärfung** eingetragen.

Hinweis zu 0.4.1: `.pc = …` meldet die Warnung W223 (Diagnose, kein Eintrag in dieser Liste). Die Zeile setzt wie bisher keine Adresse, die erzeugten Bytes ändern sich nicht; Abschalten mit `--no-warn W223`. Die Sprache bleibt VCASM 1.0.
