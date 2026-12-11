# Prüfliste BASIC-Wortkarten

Stand der Texte in `data/help/basic_keywords.json` (Englisch: `data/i18n/en/help/`). Hier steht, was **nicht** oder nur teilweise belegt ist, damit
Stichproben gezielt möglich sind. Alles Nichtgenannte stammt aus den Dialektdateien, dem eigenen Code und den unten genannten Beobachtungen oder ist
Grundwissen zu BASIC V2/Atari BASIC, das nicht einzeln nachgestellt wurde. Syntax jedes Beispiels prüft ein Test mit dem Übersetzer; das sagt nichts
über die Wirkung am Gerät.

## Im Emulator beobachtet (VICE `xplus4`/`x128`, `atari800`, ohne Fenster)

- BASIC 3.5: `dec`, `hex$`, `instr`, `err$`, `rclr`, `rlum`, `do`/`loop`, `trap`/`resume`, `print using`, `pudef`, `locate`/`rdot`, Grafikbefehle (`box`, `draw`, `paint`, `sshape`, `gshape`, `scale`, `char`), Diskettenbefehle (`dsave`, `dload`, `copy`, `rename`, `directory`, `scratch`, `collect`).
- BASIC 7.0: `xor`, `rwindow`, `rgr`, `pot`, `pen`, Sprites (`sprite`, `movspr`, `rsppos`, `rsprite`, `sprcolor`, `rspcolor`), `begin`/`bend`, `rreg`, `window`, `stash`/`fetch`/`swap`, `quit`/`off` (melden „unimplemented“), `bump`, `collision`, Dateibefehle (`dopen`, `append`, `dclose`, `concat`, `record`, `bsave`, `bload`, `catalog`, `dclear`).
- Turbo BASIC XL und Atari BASIC: die meisten Zusatzwörter einzeln.
- Nur „läuft ohne Fehler“, Wirkung nicht gehört: `vol`, `sound`, `play`, `tempo`, `envelope`, `filter`, `width`, `sprsav`.

## Bitte stichprobenartig prüfen

**BASIC 65 (nichts im Emulator oder am Gerät geprüft; Texte in eigenen Worten nach der Referenz):** alle Wörter, besonders `BIT`, `ECTORY`, `GENLOCK`,
`SET`, `OFF`, `FIND`/`CHANGE`, `DMODE`, `DPAT`, `SCREEN`, Reihenfolge der Werte bei `RWINDOW`, die 65er-Fassungen von `BOX`, `CIRCLE`, `PAINT`, `CHAR`.

**CBM:** `HEADER`, `BACKUP` (im Emulator nicht durchgelaufen), Direktmodusbefehle `AUTO`, `HELP`, `RENUMBER`, `KEY`, `MONITOR`, `DELETE`, `SPRDEF`, `BOOT`,
Wirkung von `FAST`/`SLOW`, Parameter der Klangbefehle, Farbquellen bei `COLOR`, Modi von `GRAPHIC`, Richtungswerte von `JOY`, `POT` (+256 bei Feuer), `PEN`, `USR`.

**Atari:** `DSOUND`, `BRUN`, `BLOAD` (Turbo); `ENTER`, `CSAVE`, `CLOAD`, `LPRINT`.

## Beim Prüfen gefundene Fehler des Übersetzers (behoben 2026-12-07)

- Atari: `com a$(5)` wurde ohne Meldung falsch tokenisiert; jetzt wie `dim`.
- Turbo BASIC XL: `trace +`, `trace -` und `trace` lassen sich bauen (`trace 1` ist wie am echten Interpreter ein Fehler).
- Turbo BASIC XL: `%put` und `%get` lassen sich bauen.
- BASIC 65: `directory` meldet nicht mehr B157 und B179 (das ROM bildet das Wort aus `DIR` und `ECTORY`).

Die Atari-Token sind mit dem echten Turbo BASIC XL 1.5 in atari800 verglichen.
