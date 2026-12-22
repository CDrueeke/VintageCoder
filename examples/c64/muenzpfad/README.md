# Münzpfad

Ein kleines Spiel für den C64 mit einer Karte, die waagerecht scrollt. Es zeigt die Scrollbibliothek `<c64/scroll.asm>` zusammen mit der Tile-Bibliothek.

Die Karte ist 160 × 10 Tiles groß, also 8 Bildschirme breit. Die Figur bleibt in der Bildmitte, oben steht fest der Zähler. Lauf von links nach rechts, spring über die Gruben, klettere die Leitern hinauf, sammle die 30 Münzen ein und erreiche die Fahne.

## Steuerung

| Joystick in Port 2 | Tastatur | Wirkung |
|---|---|---|
| links, rechts | Z, X | laufen |
| Feuer | Leertaste | springen |
| hoch, runter | Q, A | Leiter hinauf und hinunter |

Nach dem Ziel beginnt Feuer von vorn.

## Dateien

| Datei | Inhalt |
|---|---|
| `muenzpfad.asm` | das ganze Programm mit Erläuterungen |
| `graphics/level.vcscreen` | die Karte: ein Screen mit 320 × 20 Zeichenzellen |
| `graphics/hg.vctiles`, `graphics/chars.vcchar` | Tiles und Zeichensatz (wie im Beispiel `jumprun`) |
| `graphics/hero_*.vcsprite` | die Figur |
| `graphics/schrift.tbl` | Zeichentabelle für `.encoding`: Buchstaben und Ziffern des Zeichensatzes |

## Was man ausprobieren kann

- In der Karte Münzen, Stege und Leitern versetzen. Die Eigenschaften `solid` und `ladder` der Tiles bestimmen, worauf die Figur steht und wo sie klettert.
- `TEMPO` und `SPRUNG` am Anfang des Programms ändern.

Geprüft im Emulator VICE (PAL); an einem echten C64 und mit NTSC nicht geprüft.
