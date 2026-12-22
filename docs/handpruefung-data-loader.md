# Handprüfung 0.5.0: DATA-Loader für BASIC (experimentell)

Stand 2026-12-19, geschrieben gegen `claude/0.5.0` (Kopf `2f88493f`). Quellen: Handbuch Kapitel 07 „BASIC“ (Abschnitt „DATA-Loader“), Hilfe „Direktiven, Dateien und Assets“ (`basic-directives`) und „Export“, `data/basic/loader/*.json`, `crates/vc-ide/tests/loader.rs` und `loader_systeme.rs`, Meldungen B197 bis B201 in `crates/vc-i18n/catalog/de/diag-basic.ftl`, Messberichte `docs/data-loader-s1.md`, `-s4.md`, `-s5.md`, Commits `ac12e1e0` (S6), `59c70f42` (S7), `f5ebed8d` (S9), `b304598b` („experimentell“), `6d422888` (PLAY-Lieder), `9f9ed9be` (S10). Noch nichts davon ist von Hand geprüft.

**Der DATA-Loader ist als experimentell gekennzeichnet** (Handbuch, Hilfe, Änderungsliste, Hinweis im Export-Dialog). Das Kennzeichen wird je Stufe nach der Prüfung entfernt: Notiere deshalb zu jeder Stufe unten, ob sie bestanden ist.

Gemessen ist laut Hilfe nur im Emulator (VICE 3.10, Xemu, atari800), **nicht an Geräten**. Das Tracker-Lied ist in VICE bis zum laufenden Rasterinterrupt geprüft, **der Klang selbst nicht**; das PLAY-Lied nur als erzeugter Text.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 7` (Prüfpunkt 7: Projekt `projekte/jumprun`, C64, öffnet `jumprun.asm`). `jumprun` hat für C64 alles, was die Stufen brauchen: Sprites (`graphics/hero_base.vcsprite`), Zeichensatz (`graphics/chars.vcchar`), Bildschirm (`graphics/title.vcscreen`), Kacheln (`graphics/hg.vctiles`), Screen-Bank (`graphics/levels.vcscreen`) und ein Tracker-Lied (`music/tune.vcsong`).
- **Was `<n>` bedeutet:** `test.sh` kennt 1 bis 9; jede Zahl ist ein Projekt mit einer beim Start geöffneten Datei oder Ansicht: 1 `randtest` (`graphics/level.vcscreen`), 2 `hello-m65` (`hello.asm`), 3 `prallball` (Ansicht Disk), 4 `muenzpfad` (`graphics/hg.vctiles`), 5 `muenzpfad` (`graphics/hero_base.vcsprite`), 6 `muenzpfad` (`muenzpfad.asm`), 7 `jumprun` (`jumprun.asm`), 8 `hello-c128` (`hello.asm`), 9 `hello-pet` (`hello.asm`).
- **Für die anderen Systeme** brauchst du **Beispielprojekte**: Startseite ▸ **Beispiel öffnen** ▸ `figur` (es gibt C64, C128, MEGA65 und Atari mit `bit_basic.bas`; `vic20` und `plus4` haben `figur` nur als Assembler). Ist ein Projekt offen, fragt ein Klick auf die Startseite „Zur Startseite wechseln?“; **Projekt schließen** schließt es.
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**; `test.sh` bricht sonst ab.
- **Stand der Handtest-App:** `start.sh` nennt „Stand 027ff236“, also 104 Commits vor `2f88493f`. Enthalten sind S1 bis S5 und S10 (`35766323`, `b298be1f`, `8a5a1961`, `4f14d37e`, `9f9ed9be`). **Nicht enthalten** sind S6 (`ac12e1e0`), S7 (`59c70f42`), S9 (`f5ebed8d`) und die Kennzeichnung „experimentell“ (`b304598b`). Baue die Handtest-App vor Teil A, F, G, H neu.
- **Emulatoren:** VICE 3.10 (`x64sc`, für C128 `x128`), Xemu für den MEGA65 (original-ROM nötig; die Open ROMs führen BASIC-65-Programme nicht aus, es erscheint nur „READY.“), atari800 für den Atari. **Nie am echten MEGA65 testen** (nur auf ausdrückliches Wort des Inhabers).
- **Atari:** braucht dein Atari-OS-ROM und das Atari-BASIC-ROM (Einstellungen ▸ ROMs). **Turbo BASIC XL** braucht deine eigene Diskette (Bereitstellen …, Banner über dem Editor); sie liegt nie im Repository.
- **Projekt ändern:** „Als Start-Programm“ ändert das Start-Programm in der Projektdatei der Kopie. Setze es nach dem Test zurück (Rechtsklick auf `jumprun.asm` im Projektbaum ▸ **Als Start-Programm**).

## Teil A: Kennzeichnung „experimentell“ und die Bedienwege

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | Hilfe **Direktiven, Dateien und Assets**, Abschnitt „DATA-Loader“ | Kasten „Experimentell: Der DATA-Loader ist neu und noch nicht an Geräten erprobt. Prüfe das Ergebnis im Emulator, bevor du dich darauf verlässt.“ | ok (Mac, 2026-12-21) |
| 2 | Handbuch Kapitel „BASIC“, Abschnitt „DATA-Loader: ohne eigene Leseschleife“ | Derselbe Kasten | ok (Mac, 2026-12-21) |
| 3 | `./test.sh 7`. Im Projektbaum **Neue Datei** `loader_test.bas`; mit Rechtsklick **Als Start-Programm** | Datei ist Start-Programm | ok (Mac, 2026-12-21) |
| 4 | In `loader_test.bas` schreiben: `GOSUB @load_hero_base`, `@w: GOTO @w`, `#include "graphics/hero_base.vcsprite" loader` | Der Editor erkennt die Zeile; kein Fehler beim Tippen. (der Name hinter `load_` ist der Name des Mediums; in der Datei `hero_base.vcsprite` heißt es `hero_base`) | ok (Mac, 2026-12-21) |
| 5 | Mit der Maus über die `#include …`-Zeile fahren | Karte **DATA-Loader**: Ziel (Adressbereiche), Schutz oder „Kein Speicherschutz nötig.“, Freier Platz für Variablen in Byte, Zuwachs im Programm in Byte, Ladezeit „etwa n s“ („(geschätzt, ohne dein Programm)“) und der Aufruf `GOSUB @load_…` | ok (Mac, 2026-12-21) |
| 6 | Im Projektbaum Rechtsklick auf `graphics/chars.vcchar` | Eintrag **Mit Loader einfügen …** (öffnet den Export-Dialog; für Sprites, Player/Missile, Zeichensätze, Bildschirme und Paletten) | ok (Mac, 2026-12-21) |
| 7 | Export-Dialog (**Cmd/Strg+Umschalt+E**) mit `chars.vcchar`: Format **BASIC DATA** | Schalter **Loader mitliefern** (wo es keinen Loader gibt: **Einleseroutine mitliefern**). Beim Einschalten erscheint der Hinweis „Der DATA-Loader ist experimentell: Prüfe das Ergebnis im Emulator, bevor du dich darauf verlässt.“ | ok (Mac, 2026-12-21) |
| 8 | Im Dialog: **Gleich aktivieren**, **Speicherplatz** Automatisch oder **Eigene Adresse** (z. B. `$3000`) | Belegung zeigt Ziel, Schutz, Zeichen, Danach frei, Programm, Ladezeit, Aufruf; „nicht nötig“ bei Schutz, wenn keiner gebraucht wird; „Geschätzt, ohne dein Programm gerechnet.“ Eine ungültige Adresse meldet „Keine gültige Adresse, z. B. $3000“ | ok (Mac, 2026-12-21) |
| 9 | **Als Include einfügen** bzw. **In Quelltext kopieren** in `loader_test.bas` | Die Zeile `#include "…" loader` bzw. der Text mit Loader steht im Quelltext | ok (Mac, 2026-12-21) |

## Teil B: C64 (BASIC V2): Stufen S1 bis S3

`./test.sh 7`. Der Loader benutzt `ZA` und `ZB`. Der Build hängt `END`, den Loader und die DATA-Zeilen ans Programmende an.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 10 | `loader_test.bas` aus Schritt 4. **F7** | Build ohne Fehler. In der Ausgabe stehen „Loader load_hero_base: …“ (Adressbereiche), „Loader braucht keinen Speicherschutz; frei: n Byte“ (Sprites brauchen keinen Schutz) und „Laden dauert etwa n s“ | ok (Mac, 2026-12-21) |
| 11 | Nach dem GOSUB eine Zeile `PRINT "LOS GEHT'S"` und `END` vor dem `#include` ergänzen (Aufbau wie im Handbuch-Beispiel) | Build fehlerfrei | ok (Mac, 2026-12-21) |
| 12 | Das Beispiel `figur` (C64) öffnen, `bit_basic.bas`: Rechtsklick ▸ **Als Start-Programm**, **F5** | VICE startet; „bit in basic“ steht oben, **Bit** (der kleine Roboter, ein Sprite) wandert von links nach rechts über den Bildschirm; eine Taste beendet das Programm | ok (Mac, 2026-12-21) |
| 13 | `bit_basic.bas` in einer Kopie: `loader` durch `loader noactivate` ersetzen, nach dem `GOSUB @load_bit` ein `GOSUB @show_bit` einfügen | Verhalten wie Schritt 12 (nur Laden und späteres Anzeigen) | ok (Mac, 2026-12-21) |
| 14 | In `jumprun`: `#include "graphics/chars.vcchar" loader`, Aufruf `GOSUB @load_chars` | Build: „Loader schützt den Speicher ($3800); frei bis dorthin: n Byte“ (C64: Zeichensatz bei `$3800`, Schutz über `POKE 56`; aus `data/basic/loader/c64.json` abgeleitet) | ok (Mac, 2026-12-21) |
| 15 | **F5** mit `GOSUB @load_chars` am Programmanfang, gefolgt von `PRINT "ABC"` | Der Text erscheint im geladenen Zeichensatz | ok (Mac, 2026-12-21) |
| 16 | `at=$3000` hinter `loader` | Build ohne Fehler; Hover zeigt das Ziel `$3000` | ok (Mac, 2026-12-21) |
| 17 | Aufruf **nicht** am Programmanfang, nachdem Zeichenketten erzeugt wurden | Das Programm kann den Zeichensatz zerstören (laut Hilfe: Loader am Programmanfang aufrufen). Beobachtung notieren | ok (Mac, 2026-12-21) |
| 18 | In `jumprun` `#include "graphics/title.vcscreen" loader` | Textbildschirm 40 × 25 wird geladen und angezeigt (Bildschirm bei `$0400`, Farb-RAM `$D800`) | ok (Mac, 2026-12-21) |
| 19 | Eine eigene Variable `ZAHL=1` im Programm | Warnung **B200** („Der Loader benutzt die Variablen ZA und ZB; „ZAHL“ ist für BASIC V2 eine davon …“) | ok (Mac, 2026-12-21) |
| 20 | Zwei Medien mit demselben Namen im Medium (zwei Dateien, deren Namen im Dateiinhalt gleich sind), beide mit `loader` | **B199** („Zwei Medien heißen …“) | ok (Mac, 2026-12-21) |
| 21 | Mehr als acht Sprite-Medien mit Loader | **B199** („Es gibt acht Hardwaresprites …“) | ok (Mac, 2026-12-21) |
| 22 | Hinter `#include` einen unbekannten Zusatz (`loader fix`) | **B197** („Zusatz hinter #include nicht verstanden: „loader fix“ …“) | ok (Mac, 2026-12-21) |
| 23 | `#include "graphics/…" loader` bei einer Datei, die kein Medium ist (z. B. `.bas`) | **B197** („„loader“ geht nur bei Medien …“) | ok (Mac, 2026-12-21) |
| 24 | Großes Medium, das neben dem Programm nicht mehr passt | **B199** mit den Zahlen („Das Programm samt DATA und Loader reicht bis $… und damit in das Ziel …“) bzw. **B195**/**B201** (wenig freier Speicher) | ok (Mac, 2026-12-21) |

## Teil C: C128, MEGA65, Plus/4, C16, VC-20: Stufe S4

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 25 | **C128:** Beispiel `figur` (C128) öffnen, `bit_basic.bas` als Start-Programm, **F5** (Startziel VICE `x128`) | Bit wandert über den Bildschirm. Schutz bei Zeichensätzen über `GRAPHIC 1`; bei Multicolor-Zeichensätzen setzt der Loader zusätzlich `POKE 216,255` | ok (Mac, VICE x128, 2026-12-21) |
| 26 | **MEGA65:** Beispiel `figur` (MEGA65) öffnen, `bit_basic.bas` als Start-Programm, **F5** mit Xemu (Original-ROM) | Bit (Sprite 0) wandert; Eine Taste beendet. Auf dem Mac stürzt Xemu bei einigen Abläufen ab (siehe „Nicht belegt“) | ok (Windows/Xemu, 2026-12-21, maschinell: Sprite 0 wandert; „Taste beendet“ nicht geprüft) |
| 27 | **MEGA65, Paletten:** `graphics/pal.vcpal` einbinden (`#include "graphics/pal.vcpal" loader`), falls eine Palette im Projekt liegt | Loader lädt die Palette; Schutz über `MEM` | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text; Schutz über MEM nicht im Text nachgesehen) |
| 28 | **Plus/4 und C16:** Neues Projekt mit Ziel Plus/4 (und C16) anlegen; Zeichensatz und Bildschirm (Profil `plus4.screen.text`, 40 × 25) im Zeichensatz-Editor bzw. Bildschirm-Editor anlegen; BASIC-Datei mit `GOSUB @load_…` und `#include … loader` für beide | Sie werden geladen und angezeigt; Schutz über `GRAPHIC 1`, mit 16 KB über die Obergrenze. Sprites gibt es dort nicht: **B198** („… lädt der Loader diese Art von Medium nicht“) | teilweise (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): Plus/4 16k/64k baut; B198 für Sprites nicht auslösbar (kein Plus/4-Sprite im Repo, mit C64-Sprite B193); C16 nur als 16k; offen |
| 29 | **VC-20 ohne Erweiterung oder mit 3 KB:** Neues Projekt VC-20, Speicherausbau „unexpanded“ oder „3k“; Zeichensatz mit 64 Zeichen und Bildschirm (22 × 23) einbinden | Zeichensatz (Codes 0 bis 63) bei `$1C00`, Schutz `$1C00`; Hinweis im Build „Zeichensatz: nur die ersten 64 Zeichen werden geladen (Codes 0 bis 63)“. Im Grundgerät passt neben dem Zeichensatz kein Bildschirm mehr | ok mit Abweichung (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): unexpanded Zeichensatz+Bildschirm B199 (936 Byte zu viel); 3k baut mit B195; Hinweis „nur die ersten 64 Zeichen“ auf der Kommandozeile nicht beobachtbar |
| 30 | **VC-20 ab 8 KB (`8k`, `16k`, `24k`, `35k`):** Zeichensatz-Loader einbinden | **Gesperrt: B198** „Auf dem VC-20 ab 8 KB ist der Loader für Zeichensätze gesperrt: Der VIC sieht nur den Grundspeicher …“ | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text) |
| 31 | **VC-20 ab 8 KB:** Textbildschirm einbinden | Geht (nur Bildschirm: Bildschirm `$1000`, Farb-RAM `$9400`) | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text) |
| 32 | **PET:** (`./test.sh 9`) eine BASIC-Datei mit `#include … loader` | Für den PET gibt es keine Medien; ein Medium eines anderen Systems meldet **B193** (passt nicht zum Zielsystem) | ok (Windows, 2026-12-21, B193; Inhaber am 2026-12-22: so in Ordnung) |

## Teil D: Atari BASIC und Turbo BASIC XL: Stufe S5

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 33 | Beispiel `figur` (Atari) öffnen, `bit_basic.bas` als Start-Programm, **F5** (atari800) | Das Programm beginnt mit `GRAPHICS 0`; „BIT IN BASIC - EINE TASTE BEENDET“; Bit (vier Player) wandert; eine Taste beendet | ok (Mac, atari800, 2026-12-22) |
| 34 | In Hover und Build: Schutz | `RAMTOP` (`POKE 106`) | ok als Text (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): `IF PEEK(106)>156 THEN POKE 106,156:GRAPHICS 0` |
| 35 | Zeichensatz (128 Zeichen) und Textbildschirm (40 × 24) einbinden | Wird geladen; der erste Aufruf kann das Bild neu öffnen (`GRAPHICS 0`); ein späteres `GRAPHICS` setzt Zeichensatz und Player zurück, danach `GOSUB @show_<name>` | ok (Mac, atari800, 2026-12-22) |
| 36 | Zwei Player/Missile-Medien mit Loader | **B199** („Der Loader setzt die vier Player nur einmal …“) | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text) |
| 37 | **Turbo BASIC XL** (nur mit deiner Diskette, Bereitstellen …): dasselbe Beispiel mit Dialekt Turbo BASIC XL | Läuft; Schutz `RAMTOP`. Turbo-BASIC-Programme lassen sich nicht debuggen | ok (Mac, atari800, 2026-12-22) |

## Teil E: Zeichensatz, Kacheln, Screen-Bänke: Stufe S6

`./test.sh 7`, C64.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 38 | `#include "graphics/levels.vcscreen" loader`, `GOSUB @load_levels` am Anfang, dann `@w: GOTO @w` | Build ohne Fehler. Hover/Build: Zeichensatz bei `$3800`, Bildschirm `$0400`, Farb-RAM `$D800`; Schutz `$3800` | ok (Mac, 2026-12-21) |
| 39 | **F5** | Der Zeichensatz aus den Kacheln wird geladen, der **erste Screen** der Bank erscheint fertig im Textbildschirm | ok (Mac, 2026-12-21) |
| 40 | Nur `#include "graphics/hg.vctiles" loader` (Kachelsatz allein) | Es wird nur der Zeichensatz geladen, kein Bildschirm | ok (Mac, 2026-12-21) |
| 41 | `levels.vcscreen` mit `loader noactivate`, danach `GOSUB @load_levels` und `GOSUB @show_levels` | Laden in Puffer (`$C000`), Anzeigen schaltet um | ok (Mac, 2026-12-21) |
| 42 | `./test.sh 6` (`muenzpfad`): `graphics/level.vcscreen` (320 × 20 Zellen, 8 Bildschirme breit) als Screen-Bank einbinden | Der Build **bricht ab**: Der Screen muss genau so breit wie der Textbildschirm des Systems und darf nicht höher sein; größere Karten scrollen als Sache deines Programms | ok (Mac, 2026-12-21) |
| 43 | VC-20 ohne Erweiterung: Tile-Bank mit mehr als 64 Zeichen | Der Build bricht ab statt zu kürzen („Der Zeichensatz der Tiles braucht … Zeichen, der Loader lädt auf diesem System höchstens 64“) | offen: kein VC-20-Kachelsatz im Repo |
| 44 | Atari: Tile-Bank (Zeichensatz absolut, Bildschirm relativ zu `SAVMSC`) | Nur Build und Plan sind geprüft; im Emulator Beobachtung notieren (siehe „Nicht belegt“) | ok (Mac, atari800, 2026-12-22) |

## Teil F: Lieder: Stufe S7

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 45 | **C64-Tracker-Lied:** `./test.sh 7`; `GOSUB @load_tune`, `@w: GOTO @w`, `#include "music/tune.vcsong" loader` | Build übersetzt die Spielroutine im Planer samt Abspielroutine für den Platz (Standard `$C000`) | ok (Mac, 2026-12-21) |
| 46 | Mit **F5** starten | `GOSUB @load_tune` lädt und startet das Lied per `SYS` als Rasterinterrupt, BASIC läuft weiter (`TI` läuft im Bildtakt). Ein Stopp-Aufruf ist nicht vorgesehen. Notiere, ob **Musik zu hören** ist (der Klang ist laut Hilfe nicht geprüft) | ok (Mac, 2026-12-21); Musik war zu hören |
| 47 | `at=$C800` ergänzen, `noactivate`, `GOSUB @show_tune` | Spielroutine ist für `$C800` neu übersetzt; Start erst mit `@show_tune` | ok (Mac, 2026-12-21) |
| 48 | Lied in BASIC auf C128 oder anderem System als C64 | **B198** („Auf … lädt der Loader diese Art von Medium nicht“) | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text) |
| 49 | Ein Lied, das sich für den Platz nicht übersetzen lässt | **B199** („Das Lied … lässt sich für den gewählten Platz nicht übersetzen: …“) | ok mit anderem Auslöser (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): at=$FFF0 gibt B199; Meldung „Lied lässt sich nicht übersetzen“ nicht gesehen |
| 50 | **MEGA65, PLAY-Lied:** Projekt `hello-m65` (`./test.sh 2`), Datei `testdata/beispiele/mega65/play_demo/music/tune_play.vcplay` aus dem Repository als `graphics/tune.vcplay` in die Projektkopie legen; `GOSUB @load_tune_play`, `GOSUB @show_tune_play`, `#include "graphics/tune.vcplay" loader noactivate` | Build erzeugt BASIC-Zeilen (`ENVELOPE`, `TEMPO`, `PLAY`) **ohne `DATA`** und ohne `RESTORE`; im Export-Dialog gibt es dafür keinen Loader (nur „Einleseroutine mitliefern“) | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): Text mit vol/tempo/envelope/play, keine DATA-Zeilen |
| 51 | Dasselbe in Xemu starten | Notiere, ob das Lied zu hören ist (nur der erzeugte Text ist geprüft) | ok (Mac, Xemu, 2026-12-22); Lied war zu hören |

## Teil G: Register-Designer, „Tabelle mit Schleife“: Stufe S9

`./test.sh 7`, C64. Bereich **Daten ▸ Register**. Das Ziel muss eine BASIC-Datei **ohne Zeilennummern** sein (Label-Schreibweise `@name`).

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 52 | **Daten ▸ Register**, Chip VIC-II. Ausgabeart **BASIC**, Variante **Tabelle mit Schleife** | Die Variante steht bei BASIC zur Wahl (zusätzlich zu Einzeln, Mit Variable, Routine mit rts, Inline-Assembler (#asm)) | ok (Mac, 2026-12-21) |
| 53 | Register `border` (`$D020`) und das benachbarte Register `$D021` setzen | Die Werte stehen als `DATA`; ein Unterprogramm `@load_<Name>` schreibt sie mit einer Schleife wie der DATA-Loader. Register mit hintereinanderliegenden Adressen bilden **einen Block** | ok (Mac, 2026-12-21) |
| 54 | `loader_test.bas` als Ziel, **In den Editor einfügen** | Code steht vor der Zeile mit der Schreibmarke; **F5** setzt die Farben | ok (Mac, 2026-12-21) |
| 55 | Register `ctrl1` (`$D011`) mit nur einem Bit, **Andere Bits erhalten** an | Das Register bleibt in dieser Variante **gesperrt** mit Grund („Die Tabelle schreibt ganze Bytes; die fremden Bits dieses Registers bleiben nur in den Varianten mit PEEK erhalten“) | ok (Mac, 2026-12-21) |
| 56 | Ziel mit **Zeilennummern** | Warnung „Die Tabelle braucht Marken (@name) und ist in Dateien mit Zeilennummern nicht möglich“ | ok (Mac, 2026-12-21) |
| 57 | Die Tabelle zurück in den Designer lesen („Register aus dem Quelltext im Designer bearbeiten“) | **Geht nicht**: die Tabelle lässt sich nicht zurück in den Designer lesen (laut Änderungsliste) | ok (Mac, 2026-12-21) |

## Teil H: Beispiele und Befehlszeile: Stufe S10

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 58 | `bit_basic.bas` in den Beispielen C64, C128, MEGA65 und Atari (Schritte 12, 25, 26, 33) | Läuft je System. Englische Beispiele (`examples/en/<system>/figur/bit_basic.bas`) bei englischer Sprache | deutsch ok: C64, C128, MEGA65, Atari (Schritte 12, 25, 26, 33); englische Beispiele nicht geprüft |
| 59 | Beispiel `figur` für VC-20 und Plus/4 | Es gibt dort **kein** `bit_basic.bas`, nur Assembler | ok (Windows, 2026-12-21, nur Build/Meldung/erzeugter Text): figur für VC-20 und Plus/4 ohne bit_basic.bas |

## Nicht belegt, bitte klären

- **Stufe S8:** Der Auftrag nennt S1–S7, S9, S10. Ich habe in Commits, Hilfe und Handbuch **keine Stufe S8** gefunden; sie steht in dieser Liste nicht.
- **Rechtsklick „Mit Loader einfügen …“:** Der Eintrag existiert (`tree-mit-loader`); welche Dateiarten ihn zeigen und was er genau öffnet (Dialog oder sofort Text), ist im Handbuch nicht beschrieben. Schritt 6 nimmt den Export-Dialog an (CHANGELOG: „der Projektbaum **Mit Lo…**“, Satz im Auszug abgeschnitten).
- **Plus/4, C16, VC-20, PET:** Es gibt in den Beispielen und Handtest-Projekten kein BASIC-Beispiel mit Loader; du legst neue Projekte an (Schritte 28 bis 32). Welche Menüpunkte genau für „Neues Projekt“ mit Speicherausbau dort stehen, ist hier nicht geprüft (Hilfe VC-20: der Ausbau steht in der Projektdatei als `"memory": "8k"` und lässt sich beim Anlegen im Dialog **Neues Projekt …** wählen).
- **Palette (Schritt 27):** In den Beispielen und Handtest-Projekten gibt es keine `.vcpal`-Datei (Handbuch Kapitel 15 erwähnt `graphics/pal.vcpal` in einem MEGA65-Projekt). Eine Palette musst du erst im Palette-Editor anlegen.
- **MEGA65 in Xemu auf dem Mac:** Laut Notizen des Inhabers stürzt der Start „F5 MEGA65“ mit dem Monitorweg ab, `-prg` läuft; im Repository ist das nicht belegt (nur „nicht unter macOS“ beim Debuggen). Wenn Schritt 26 abstürzt: Beobachtung notieren, nicht wiederholen.
- **Klang:** Tracker-Lied (Schritt 46) und PLAY-Lied (Schritt 51) sind als Hörprobe nirgends gemessen; es gibt kein Soll.
- **C64-Zeichensatz bei `$3800`:** Belegt für die Kachelbank (Test `kacheln_laden_zeichensatz_und_screen`: Zeichensatz `$3800`, Schutz `$3800`). Für einen Zeichensatz allein ist `$3800` aus `data/basic/loader/c64.json` (Liste der Zeichensatzplätze, erster Eintrag 14336) abgeleitet, nicht aus einem Test.
- **Schritt 17:** Dass ein späterer Aufruf den Zeichensatz zerstören kann, ist eine Folgerung aus „Rufe die Loader am Programmanfang auf“; kein Soll-Text.
- **Atari-Kacheln (Schritt 44):** Nur Build und Plan sind geprüft (`atari_kacheln_bauen`); im Emulator ist es nicht gemessen.
- **Messberichte:** Die Berichte `docs/data-loader-s1.md`, `-s4.md`, `-s5.md` bleiben privat und stehen nicht im öffentlichen Repository.
