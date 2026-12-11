# Hugo & Gumbo (C64)

Selbstlaufende Jump-and-Run-Demo in Assembler: Titelbild, vier Bilder (Wiese, Höhle, Burg, Wolken), Finale, dann wieder von vorn.
Held (Mehrfarb-Sprite + Hires-Overlay) springt in Sinuskurven, der Gegner klettert Leitern und springt nie. SID-Musik und Klangeffekte.

- Bauen: `vcc build .` oder in der IDE F7; Start: `build/jumprun.prg` (z. B. in VICE `x64sc`).
- Assets: `graphics/*` (Zeichensatz, Kachelsatz `hg.vctiles`, Screen-Bank `levels.vcscreen` mit den vier Bildern, Titelbild, Sprites) und `music/tune.vcsong` öffnen die Editoren der IDE.
- Die Dateien erzeugt `python3 tools/gen_jumprun_c64.py` (im Repository-Wurzelverzeichnis) aus den gemeinsamen Kunstdaten `tools/jumprun_art.py`; ebenso `lib/levels.inc` (Farben, Startwerte, Wege des Autopiloten; die Kacheleigenschaften „tragend“ und „Leiter“ stehen im Kachelsatz und kommen aus dem Export `hg_props`).
- Quelltext: `jumprun.asm` (Ablauf), `hal_c64.asm` (VIC-II, SID, Interrupt), `lib/core.asm` (Spiellogik, plattformneutral).

Zufall: Gumbo startet in jedem Bild an einem von vier Punkten vor Hugo und jagt ihn; Hugo sucht den Weg an ihm vorbei und springt über ihn hinweg, zu einem zufälligen Zeitpunkt. Kommt er zu spät, erwischt ihn Gumbo und das Bild beginnt von vorn. Jeder Durchlauf ist deshalb etwas anders (`lib/core.asm`: `hero_dodge`, `catch_check`, `rnd`).
