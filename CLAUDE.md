# Regeln für Claude in diesem Repository

## Anrede

**Jeder wird mit „du“ angesprochen**, nie mit „Sie“: in den Antworten an den Inhaber, in der Oberfläche, in Meldungen und Hilfe, im Handbuch, auf der Website,
in Änderungslisten und in öffentlichen Issues. „du“ wird klein geschrieben. Englisch bleibt beim üblichen „you“.

## Änderungen an der Oberfläche

**Vor jeder Änderung an der GUI wird [DESIGN.md](DESIGN.md) gelesen und eingehalten.** Das gilt ausnahmslos, auch für kleine Korrekturen, und auch für
Sitzungen und Unteragenten, die nur einen Teilauftrag haben.

Zur GUI gehört alles, was man sieht oder bedient: `ui/`, die Texte der Oberfläche in `crates/vc-i18n/catalog/`, Menü, Fenster und Dialoge in `crates/vc-shell`,
die Befehlstabelle `crates/vc-commands` und Mockups für neue Ansichten.

- Gelesen werden mindestens die Abschnitte 0 und 1, die betroffenen Abschnitte und die Checkliste (Abschnitt 19). Bei neuen Ansichten das ganze Dokument.
- Für neuen und geänderten Code gilt das **Soll (bestätigt)**, auch wenn der umgebende Code noch abweicht. Bestehenden Code stellt man nicht nebenbei um.
- Passt eine Aufgabe nicht zu einer Regel oder fehlt eine, wird **vorher** der Inhaber gefragt. Keine stillen Ausnahmen.
- Ändert sich eine Regel, ein Baustein oder ein Wert, wird `DESIGN.md` im selben Schritt nachgeführt. Ein **Soll (Vorschlag)** wird nur durch eine Entscheidung des Inhabers bestätigt.
- Wer eine Aufgabe an die Oberfläche weitergibt, nennt `DESIGN.md` im Auftrag.

## Änderungswünsche, Bugmeldungen und Issues

**Änderungswünsche und Bugmeldungen von Anwendern sowie Issues werden nicht automatisch analysiert oder umgesetzt. Zuerst entscheidet der Inhaber, was damit geschehen soll.**

- Das gilt auch für Sitzungen und Unteragenten, die nur einen Teilauftrag haben. Wer eine solche Meldung findet oder weitergereicht bekommt, legt sie ihm vor und wartet.
- Gearbeitet wird nur an dem, was er dafür freigegeben hat, und nur in dem Umfang (zum Beispiel nur Analyse, keine Umsetzung).

## Skills

Vor Aufgaben aus diesen Gebieten wird der passende Skill geladen (Werkzeug `Skill`), statt aus dem Gedächtnis zu arbeiten:

| Skill | Wann |
|---|---|
| `vcasm` | `.asm`-Quelltext, Assembler `vcc`, Fehler- und Warnungscodes, Beispiele und Hilfetexte zu VCASM |
| `vintage-basic` | BASIC-Code, -Beispiele und -Hilfetexte (BASIC V2, 3.5, 7.0, 65, Atari BASIC, Turbo-BASIC XL) |
| `6502` | Befehle, Opcodes, Zyklen, Flags der 6502-Familie; Disassemblieren, Fehlersuche in Maschinencode |
| `mega65` | alles zum MEGA65 (45GS02, VIC-IV, BASIC 65, Werkzeuge, Hardware) |
| `retrofs` | Disketten-, Band- und Archivformate (D64, D81, ATR, PRG, FAT, ZIP …), Disk- und Paketcode |

- Mehrere Gebiete: mehrere Skills laden. Unteragenten und beauftragte Sitzungen bekommen die Namen im Auftrag genannt.
- Die Skills sind Nachschlagewerke und liegen beim Benutzer (`~/.claude/skills`), nicht im Repository. Weicht ein Skill vom Code oder von Messungen ab, gilt der Code bzw. die Messung; die Abweichung wird gemeldet.
- Tests an einem echten MEGA65 nur auf ausdrückliches Wort des Inhabers.

## Prüfläufe (CI lokal)

**Eine volle CI wird nur ausgeführt, wenn es unbedingt erforderlich ist**: vor einem Merge nach `main`, vor einem Release und wenn der Inhaber sie verlangt.
Sonst läuft nur die gezielte CI zum geänderten Paket (zum Beispiel bei reinen Änderungen der Oberfläche: Check, Tests, Build, Ablauftests, die
betroffenen Crates und die `check_*`-Skripte). Das gilt auch für Unteragenten: Aufträge nennen den Umfang der Prüfung ausdrücklich und verlangen nicht
pauschal alle Schritte. Alle Prüfläufe laufen lokal, nicht auf GitHub.
