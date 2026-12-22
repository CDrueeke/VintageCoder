# Assembler: Mediendateien einbinden

Sprites, Zeichensätze, Bildschirme, Tiles, Paletten und Songs zeichnest und komponierst du in den Editoren. Im Quelltext bindest du die Datei direkt ein. Beim Build wandelt der Assembler sie in Daten und Konstanten um; einen Export brauchst du dafür nicht.

```asm projekt=examples/c64/figur
        .byte bit_count, bit_sprite     ; Anzahl der Bilder, Farbe
.include "graphics/bit.vcsprite"
;=* 04 0e
```

## Welche Dateien

| Endung | Inhalt | Ergebnis (mit dem Namen `n`) |
|---|---|---|
| `.vcchar` | Zeichensatz | `n:` Daten, `n_len`, Farben `n_fg`, `n_bg`, `n_mc1`, `n_mc2` |
| `.vcsprite` | Sprites | `n:` Daten, `n_len`, `n_count`, Farbe `n_sprite`, bei Multicolor Farben `n_mc1`, `n_mc2` und `n_multicolor_mask` |
| `.vcpmg` | Player/Missile-Grafik (Atari) | `n:` Daten (`n_len` 1024), `n_p0` … `n_p3`, `n_sizep0` … `n_sizep3`, `n_prior` |
| `.vcscreen` | Bildschirm | `n_chars:`, `n_attrs:`, `n_len`, `n_border`, `n_bg`, `n_fg`, `n_width`, `n_height` |
| `.vctiles` | Tiles | `n_c0` … `n_c3`, `n_col`, `n_props`, `n_chars` mit `_len`, `n_tw`, `n_th`, `n_count`, `n_glyphs` |
| `.vcpal` | Palette (MEGA65) | `n_red`, `n_green`, `n_blue` (je 256 Byte mit `_len`) |
| `.vcsong` | Song (SID, POKEY u. a.) | Tabellen und Kennwerte mit dem Präfix `n_` (beim POKEY-Song für RMT das Modul `n_rmt:`) |

Der Name `n` ist der **Name in der Mediendatei**, nicht der Dateiname; ein `-` wird zu `_`. Einen Bildschirm mit mehreren Levels (Screen-Bank) erkennst du an den Tabellen `n_map0` …, `n_screens_lo`/`_hi` und `n_count`.

Weitere Konstanten hängen vom Inhalt ab. Sprites mit gemischten Modi bringen die Tabelle `n_modes:` mit. Zu jeder Animation gibt es `n_anim_<name>_ptr:`, `_delay:`, `_len` und `_mode` (0 wiederholt, 1 einmal).

**Die genauen Namen** siehst du in der Datei, die der Assembler erzeugt, unter `build/.media-cache/`. Sie liegt im Projektordner (dem nächsten Ordner mit Projektdatei), ist gefahrlos zu löschen und wird nur neu erzeugt, wenn sich der Inhalt der Mediendatei ändert.

## Sprites anzeigen

Die Daten stehen dort, wo du die Datei einbindest. Auf dem C64 muss ein Sprite auf einer 64-Byte-Grenze beginnen, und in den Sprite-Zeiger gehört die Blocknummer, also Adresse geteilt durch 64. `n_sprite`, `n_mc1` und `n_mc2` sind die Farben aus dem Editor, keine Blocknummern.

```asm projekt=examples/c64/figur
*= $0800
        lda #bit / 64       ; Blocknummer
        sta $07f8           ; Sprite-Zeiger 0
        lda #bit_sprite     ; Farbe
        sta $d027
        rts

*= $0c00                    ; durch 64 teilbar
.include "graphics/bit.vcsprite"
;=* a9 30 8d f8 07 a9 0e 8d 27 d0 60
```

## Eigener Name und mehrfaches Einbinden

`.include "datei" as name` legt alles in den Scope `name`:

```asm projekt=examples/c64/figur
        .byte held.bit_count
.include "graphics/bit.vcsprite" as held
;=* 04
```

Bindest du dieselbe Datei zweimal ohne eigenen Namen ein, sind die Labels doppelt (**E204**); die Meldung zeigt auf die `.include`-Zeile, die sie doppelt holt. Mit `#include` statt `.include` wird sie je Scope nur einmal eingebunden.

## Was geprüft wird

- Gehört das Medium zum falschen System, meldet der Assembler **E219**. Ein C64-Medium geht auch für C128 und MEGA65.
- Fehlt die Datei, meldet er **E212**.

```asm fehler projekt=examples/c64/figur
.target atari8
.include "graphics/bit.vcsprite"
```

```text
error[E219]: Medium graphics/bit.vcsprite ist für c64, das Ziel des Builds ist atari8
```

- `.vcplay` (PLAY-Songs des MEGA65) kann der Assembler nicht einbinden; er meldet **E219**. Sie werden als BASIC-Programm exportiert.
- Ein alter Include aus `build/export/` ergibt die Warnung **W208**.

## Export statt Include

Willst du Format, Name oder Ladeadresse selbst wählen, exportiere die Datei: im Editor mit **Exportieren …** oder auf der Kommandozeile im Projektordner mit `vcc media export datei --format asm|inc|bin|prg|data` (siehe [Export](help:export)).

Siehe auch: [Direktiven](help:asm-directives) (`.include`, `.incbin`), [Segmente und Bänke](help:cartridges).
