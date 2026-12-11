# VCASM: change list of the language

The assembler language VCASM has a version number of its own, separate from the VintageCoder program version. This file is the **binding list of all changes to the language**. The project owner assigns the number at release; it does not appear in the source text of a program. It is shown by `vcc --version` and in the info area of the settings. The only source in the program is the constant `VCASM_VERSION` in `crates/vc-asm/src/lib.rs`.

What belongs to the language: notations, directives, expressions, instructions, macros and how they are translated. What does not: tool options (`vcc`), message texts, warnings as diagnostics, the system library under `data/sys/` and the user interface. These do not change the number.

Kinds: **New** (new notation or capability), **Fix** (a faulty behaviour is corrected), **Tightening** (something accepted so far is rejected), **Deprecated** (stays valid, should no longer be used).

The German version is in [vcasm-aenderungen.md](vcasm-aenderungen.md).

| VCASM | Product | Date | Kind | Change | Reason and evidence |
|---|---|---|---|---|---|
| 1.0 | 0.3.1 | 2026-12-01 | Baseline | State of the language in VintageCoder 0.3.1: the baseline of the numbering. Changes from 0.3.0 to 0.3.1: warning W218 (large gap between segments), warnings W10 and W15 of the BASIC conversion, and `.target`/`.cpu` in the source are evaluated by `vcc asm` (W215, W216, W217). The directive renamings of 0.3.0 still apply; the old names remain valid as aliases. | Change log of 0.3.0 and 0.3.1 (`CHANGELOG.md`); directive catalogue `data/asm/directives.json` |
| 1.0 | 0.4.0 | 2026-12-04 | Deprecated | `.pseudopc`, `.endpseudopc`, `.realpc`, `.rta`, `.lohifill`, `.screen`, `.null`, `.ptext`, `.shift`, `.page`, `.dbyt` and `.long` are deprecated (replacement: `.relocate`, `.endrelocate`, `.retaddr`, `.lohitable`, `.screencode`, `.textnull`, `.textlen`, `.textshift`, `.align n, skip`, `.be16`, `.dword`). They stay valid and give the same bytes; they can be removed with a new major version at the earliest. Warning W222 only on request. `.db`, `.dw`, `.addr`, `.equ` and `.next` are not deprecated. | Decision of the project owner, 2026-12-01; field `deprecated` in `data/asm/directives.json` |

Note on 0.4.0: version 0.4.0 brings tools, diagnostics and data, but no change to the language; it stays VCASM 1.0. A second `.else` and `.elseif` after `.else` have been reported since 0.4.0 by the warning W221 (a diagnostic, not an entry in this list); they are ignored as before. A later language package turns this into an error; it will then be entered here as a **tightening**.
