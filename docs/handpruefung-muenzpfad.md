# Handprüfung 0.5.0: Beispiel „Münzpfad“ (scrollende Karte, C64)

Stand 2026-12-21, geschrieben gegen `claude/0.5.0`. Quellen: `examples/c64/muenzpfad/README.md`, Hilfe und Handbuch zu scrollenden Karten (Map-Editor, `<c64/scroll.asm>`), `FEATURES.md` (`EX-MUENZPFAD`). Nach deinem „ok“ in Teil A bis D setze ich den Haken bei `EX-MUENZPFAD` in `FEATURES.md`.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 6` (Projekt `muenzpfad`, öffnet `muenzpfad.asm`). Für den Map-Editor `./test.sh 4` (Tiles) und `./test.sh 5` (Sprite der Figur); die Karte `graphics/level.vcscreen` öffnest du im Projektbaum.
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**; `test.sh` bricht sonst ab.
- **Emulator:** VICE `x64sc` (PAL). Der Münzpfad ist nur in VICE PAL geprüft; ein echter C64 und NTSC sind nicht Teil dieser Liste.
- **Steuerung** im Emulator: Z und X laufen, Leertaste springt, Q und A klettern die Leiter (alternativ Joystick in Port 2, wenn du ihn in VICE belegt hast).

## Teil A: Build und Start

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | `./test.sh 6`, **Build** (F7) | „Build fertig: N Bytes“, keine Fehler, keine Warnungen im Reiter Probleme | ok (Mac, 2026-12-21) |
| 2 | **Starten** (F5) | VICE öffnet sich, der Münzpfad läuft: Zähler fest oben, Figur in der Bildmitte, Karte mit Himmel, Gelände und Münzen | ok (Mac, 2026-12-21) |
| 3 | Taste X gedrückt halten | Die Figur läuft nach rechts, die Karte scrollt **gleichmäßig** ohne Ruckeln oder Flackern; der Zähler bleibt fest | ok (Mac, 2026-12-21) |
| 4 | Taste Z gedrückt halten | Die Figur läuft nach links; am linken Kartenrand scrollt nichts mehr, die Figur läuft aus der Mitte heraus | ok (Mac, 2026-12-21) |
| 5 | Bis zum rechten Ende laufen | Am Ende scrollt nichts mehr, es erscheint nichts Fremdes am Rand | ok (Mac, 2026-12-21) |

## Teil B: Spiel

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 6 | Leertaste an einer ebenen Stelle | Die Figur springt und landet wieder auf dem Boden; weder bleibt sie in der Luft hängen noch fällt sie durch | ok (Mac, 2026-12-21) |
| 7 | Auf einen Steg springen | Sie landet auf dem Steg (Tile mit `solid`) und läuft darauf weiter | ok (Mac, 2026-12-21) |
| 8 | In eine Grube laufen | Die Figur fällt hinein; das Spiel beginnt nicht fehlerhaft (Absturz, Farbmüll) weiter | ok (Mac, 2026-12-21) |
| 9 | Über eine Grube springen | Gelingt bei richtigem Absprung | ok (Mac, 2026-12-21) |
| 10 | Zu einer Leiter laufen, Q und A | Die Figur klettert hinauf und hinunter; oben und unten hört das Klettern auf | ok (Mac, 2026-12-21) |
| 11 | Eine Münze berühren | Die Münze verschwindet, der Zähler oben zählt hoch (30 Münzen insgesamt) | ok (Mac, 2026-12-21) |
| 12 | Alle 30 Münzen sammeln und die Fahne erreichen | Zielbild; Feuer (Leertaste) beginnt von vorn: Karte wieder vollständig mit allen Münzen | ok (Mac, 2026-12-21) |

## Teil C: Karte und Tiles bearbeiten (Beispiel als Arbeitskopie)

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 13 | Beispiel über **Startseite ▸ Beispiel öffnen** (Münzpfad) neu öffnen | Es öffnet sich eine **Arbeitskopie** (Meldung über die Kopie); Änderungen bleiben in der Kopie, das Original bleibt unverändert | ok (Mac, 2026-12-21) |
| 14 | `graphics/level.vcscreen` öffnen (Bereich Grafik ▸ Maps) | Der Map-Editor zeigt die Karte 320 × 20 Zellen, 8 Bildschirme breit, mit Sichtfenster; Tiles links, Ebenen rechts | ok (Mac, 2026-12-21) |
| 15 | Eine Münze an eine andere Stelle setzen, speichern, **Build** und **Starten** | Die versetzte Münze liegt im Spiel dort, die alte Stelle ist leer | ok (Mac, 2026-12-21) |
| 16 | In `graphics/hg.vctiles` bei einem Tile die Eigenschaft `solid` ändern (rechtes Seitenfeld) und neu bauen | Die Figur steht bzw. fällt an Stellen mit diesem Tile entsprechend anders | ok (Mac, 2026-12-21) |
| 17 | `TEMPO` oder `SPRUNG` in `muenzpfad.asm` ändern, bauen, starten | Die Figur läuft schneller bzw. springt höher/niedriger | ok (Mac, 2026-12-21) |

## Teil D: Beschreibung und Hilfe

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 18 | In `muenzpfad.asm` F1 auf einem Namen der Scrollbibliothek (z. B. `scroll_…`) | Die Hilfe nennt den Befehl, oder sie meldet höflich „kein Eintrag“; es gibt keinen Fehler | ok (Mac, 2026-12-21) |
| 19 | Hilfe „Scrollende Karten“ und Handbuch-Kapitel dazu ansehen | Beschreibung stimmt mit dem überein, was du eben gesehen hast (Karte, Sichtfenster, Rundumlauf, Scroll-Kasten) | ok (Mac, 2026-12-21) |
| 20 | README des Münzpfads (`README.md` im Projektbaum) lesen | Die Tabelle der Steuerung stimmt mit dem Verhalten überein | ok (Mac, 2026-12-21) |

## Ergebnis

Wenn Teil A bis D ok sind, trage ich den Haken bei `EX-MUENZPFAD` ein. Auffälligkeiten melde mir einzeln (Nummer und Beobachtung); ich lege sie nur als Issue an und analysiere nichts ohne dein Wort.
