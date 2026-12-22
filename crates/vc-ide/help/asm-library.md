# Assembler: Systembibliothek

Die Seite gehört zum [Assembler-Handbuch](help:assembler).

Eine **Systembibliothek** spart dir das Abtippen von Adressen und Routinen. Mit `#include <pfad>` bindest du fertige Konstantenlisten für das Zielsystem ein: Hardware-Register, Betriebssystem-Einsprünge, Systemvariablen und Vektoren. Die Dateien liegen unter `data/sys/`; eine gleichnamige Datei im Projekt hat Vorrang. `//` gilt wie `;` als Kommentar.

```asm
#include <c64/hardware.asm>
#include <c64/kernal.asm>

    lda #15              // auch // ist ein Kommentar
    sta VIC_BORDERCOLOR
    jsr CHROUT
```

| Datei | Inhalt |
|---|---|
| `c64/hardware.asm` | VIC-II, SID, CIA 1/2, Farb-RAM, Farbnamen `COL_*` |
| `c64/kernal.asm` | KERNAL-Sprungtabelle (`CHROUT`, `GETIN` …), Vektoren, Zeropage, RAM-Vektoren |
| `c64/basic.asm` | BASIC-Zeiger, Gleitkomma-Register, ROM-Routinen (`STROUT` …) |
| `c128/hardware.asm` `kernal.asm` | VIC-IIe, MMU, VDC (80 Spalten), KERNAL-Erweiterungen (`JSRFAR`, `INDFET` …), Makro `mmu_config` |
| `plus4/hardware.asm` `kernal.asm` | TED, ACIA, ROM-Bankwahl, Farben `TED_COL_*`, KERNAL-Sprungtabelle (auch für C16) |
| `mega65/hardware.asm` | wie C64, dazu VIC-III/IV (`VIC4_*`), DMAgic (`DMA_*`), Hypervisor/System (`M65_*`), Farbnamen 16–31 der Systempalette (`COL_*`) |
| `mega65/gs4502.asm` | Makros `mega65_enable_vic4`, `mega65_fast`, `ld32` |
| `mega65/kernal.asm` | Sprungtabelle (in allen ROM-Versionen gleich) |
| `mega65/rom_920418.asm` | Systemvariablen der geschlossenen ROM-Version 920418 |
| `mega65/rom_open.asm` | OpenROMs: nur die Sprungtabelle ist zugesichert |
| `atari8bit/antic.asm` `gtia.asm` `pokey.asm` | Chip-Register mit den Atari-Standardnamen (`DMACTL`, `COLPF0`, `AUDF1` …) |
| `atari8bit/os.asm` | PIA, Zeropage, Schattenregister (`SDMCTL`, `COLOR0` …), IOCB, `CIOV`, `SETVBV` |
| `common/types.asm` | Bitmasken `BIT0`–`BIT7`, Statusbits `P_*`, Makros `set_bits`, `ld16`, `ptr_set`, `mov16`, `mov8`/`movx8`/`movy8` (Byte kopieren), `add8`/`sub8` … |
| `common/math.asm` | 16-Bit-Makros (`add16`, `sub16`, `cmp16`, `inc16` …) und die Unterprogramme `mul16`/`div16` (mit `math_routines` einsetzen; Zeropage über `MATH_ZP` wählbar) |
| `c64/tiles.asm` (mit `common/tiles.asm`) | Tile-Bibliothek: `tiles_use`, `tile_draw`, `tile_draw_color`, `tile_fill`, `screen_select`, `screen_draw` (Makros) und mit `tiles_runtime` die Unterprogramme `tile_put`, `screen_draw_all`, `screen_draw_rows`, `screen_map_get`, `tile_prop`; dazu Hintergrund wiederherstellen und Zeilen füllen: `tile_erase` (X, Y), `tile_restore` (Makro, Rechteck aus der Map) mit `tile_restore_a`, `tile_row` (Makro) mit `tile_row_a`; mit dem Schalter `TILE_RLE` liegen die Maps lauflängenkodiert vor (Export-Option `"rle": true` der Screen-Bank) und `screen_select` entpackt sie nach `TILE_MAPRAM` (`screen_load_rle`); Tile-Größe B×H beliebig, Schalter `TILE_SMC`, `TILE_ZP`, `TILE_SCREEN`, `TILE_MAPRAM`, `TILE_RLE`. |
| `c64/scroll.asm` | Scrollbibliothek: Fenster auf eine Karte, die größer ist als der Bildschirm, siehe „Scrollende Karten“ unten |
| `atari8bit/tiles.asm`, `plus4/tiles.asm`, `vic20/tiles.asm`, `c128/tiles.asm`, `mega65/tiles.asm` | dieselbe Tile-Bibliothek (`common/tiles.asm`) für die weiteren Systeme, gleiche Befehle und Schalter; nur die Systemteile unterscheiden sich (siehe unten). |
| `c64/input.asm` `timing.asm` `random.asm` (ebenso `c128/`, `mega65/`, `plus4/`, `vic20/`, `atari8bit/`) | Eingabe (`input_poll`, `joy_read`, `fire_pressed`, `wait_fire` …), Zeit (`wait_frame`, `wait_raster`, `delay_frames`) und Zufall (`rnd8`, `rnd16`, `rnd_seed_frame`); Beispiel und Vertrag im Handbuch, Kapitel Assembler. `input_paddle` (C64, C128, MEGA65) lässt die Interrupts frei; die Tastaturabfrage des Systems kann dann gelegentlich den Wert von Port 1 liefern. Der Schalter `IN_PADDLE_SEI=1` (vor dem Einbinden, mit `vcc asm -D` oder über `"defines"` im Target) sperrt sie während der Messung: Raster-Interrupts können sich dann um bis zu 12 PAL-Zeilen verspäten, mit 8 Sprites um bis zu 16 (am C64 in VICE gemessen; C128, NTSC und MEGA65 nicht gemessen) |
| `c64/notes.inc`, `c128/notes.inc`, `mega65/notes.inc`, `plus4/notes.inc`, `vic20/notes.inc`, `atari8bit/notes.inc` | Notenkonstanten `NOTE_C0` … `NOTE_B7` und die Frequenztabelle des Klangchips (PAL/NTSC), siehe Abschnitt „Noten und Frequenztabellen“ unten |

**Tile-Bibliothek je System.** Alles Gemeinsame steht in `common/tiles.asm`; die Systemdatei legt nur `TILE_COLS`, `TILE_ROWS`, `TILE_SCREEN` und `TILE_COLORRAM` fest (alle vor dem Einbinden überschreibbar, z. B. mit `vcc asm -D TILE_SCREEN=$0800`).

| System | Bildschirm | Farbspeicher | Besonderheit |
|---|---|---|---|
| C64 | 40×25 bei `$0400` | `$D800`, 4 Bit | Bit 3 = Mehrfarbe |
| Atari 8 Bit | 40×24 bei `$4000` | keiner (`TILE_NOCOLOR`) | Farbwahl im Mehrfarbmodus 4 über Zeichenbit 7 (Zellflag `sel` im Export); der Bildschirm muss in einem 4-KB-Block liegen (prüft die Datei); `tile_draw_color` zeichnet nur das Zeichen |
| Plus/4, C16 | 40×25 bei `$0C00` | `$0800` (vor dem Bildschirm, Abstand −`$0400`) | Attribut-Byte = Helligkeit·16 + Farbton, `col` im Export ist das fertige Byte |
| VC-20 | 22×23, Grundgerät `$1E00` (ab +8 KB `$1000`) | `$9600` (ab +8 KB `$9400`), 4 Bit | Adressen aus `vic20/hardware.asm` nach Speicherausbau des Projekts; Tile-Breite 3 gibt 7 Tiles je Zeile |
| C128 | 40×25 (VIC-IIe) bei `$0400` | `$D800` | der VDC (80 Spalten) wird nicht unterstützt; `TILE_MAPRAM` darf nicht in einem ROM-Fenster liegen (`$4000`–`$BFFF` zeigt BASIC-ROM) |
| MEGA65 | 40×25 bei `$0800` | `$D800` | VIC-II-Verhalten des VIC-IV; Zyklenbudgets mit `TILE_CYC_LDA = 5` (40-MHz-Tabelle des 45GS02) |

Geprüft (`vcc test`, Emulator): C64, Plus/4, VC-20 und C128 mit VICE (Trap-Modus), Atari 8 Bit mit atari800 (Postfach-Modus); MEGA65 nur im Build und statisch geprüft (Xemu lief hier nicht an), die Zyklen kommen aus dem `.cycles`-Block. Das VC-20-Beispiel ist für das Grundgerät gebaut. Die Zeropage-Gruppe `TILE_ZP` (`$F7`–`$FE`) ist auf Plus/4, C128, VC-20 und MEGA65 noch nicht gegen die KERNAL-Belegung geprüft (die Beispiele laufen mit gesetztem I-Flag ohne KERNAL).


**Einbinden und Namen.** `#include <…>` bindet jede Datei je Namensraum nur einmal ein; Bibliotheken dürfen sich also gegenseitig einbinden. Dieselben Namen können bei verschiedenen Systemen verschiedene Adressen haben (z. B. `SPIN_SPOUT` beim C128 und beim MEGA65). Binde deshalb nur die Bibliothek deines Zielsystems ein, sonst meldet der Assembler „Symbol doppelt definiert“. Willst du mehrere Systeme in einer Datei, gib jeder einen Namensraum: `#include <c128/kernal.asm> as c128` und dann `jsr c128.SPIN_SPOUT`.

**MEGA65-ROMs.** Die Sprungtabelle (`mega65/kernal.asm`) ist in allen ROM-Versionen gleich. Variablen und interne Adressen hängen von der ROM-Version ab: binde genau eine der Dateien `mega65/rom_*.asm` ein (zwei gleichzeitig ergeben einen Fehler). Im Quelltext lässt sich die Version mit `.if MEGA65_ROM == 920418` abfragen; für die OpenROMs ist der Wert 1.

## Scrollende Karten (C64)

`#include <c64/scroll.asm>` (hinter `<c64/tiles.asm>`) zeigt ein Fenster auf eine Karte, die größer ist als der Bildschirm, und verschiebt es punktweise. Tileset, Screen-Bank und Karte sind die der Tile-Bibliothek; ein Screen darf bis zu 4096 Zeichenzellen breit oder hoch sein.

```asm
.target c64
.basicstub start

.const VIEW_COLOR = 7

#include <c64/tiles.asm>
#include <c64/scroll.asm>

start:  lda #0
        sta $d020
        sta $d021
        tiles_use zeichen, farben, merkmale, 1, 1, 2, karte_lo, karte_hi, 120, 25
        screen_select 0
        view_init 0, 0, 40, 25          ; Fenster: Bildzeile 0, Spalte 0, 40 x 25 Zeichen
        view_set 0, 0                   ; an den Anfang der Karte
schleife:
        jsr view_wait
        lda #1
        jsr scroll_x                    ; 1 Punkt nach rechts; Carry = 1: Kartenrand
        jsr view_update
        jmp schleife

zeichen:  .byte 32, 160                 ; Tile 0: leer, Tile 1: Block
farben:   .byte 7, 7
merkmale: .byte 0, 1
karte_lo: .byte <karte
karte_hi: .byte >karte
karte:    .for z = 0, z < 25, z += 1    ; 120 x 25 Tiles: drei Bildschirme breit
          .for s = 0, s < 120, s += 1
          .byte (s + z) % 9 == 0
          .endfor
          .endfor

        tiles_runtime
        scroll_runtime
```

| Aufruf | Wirkung |
|---|---|
| `view_init zeile, spalte, breite, höhe` | Fenster festlegen und den Raster-Interrupt einschalten (ein Fenster je Programm) |
| `view_set x, y` | an eine Kartenposition in Punkten springen und neu zeichnen (dauert mehrere Bilder) |
| `jsr view_wait` | auf den richtigen Moment im Bild warten |
| `jsr scroll_x`, `jsr scroll_y` | Position um A Punkte verschieben (−8 bis 8); am Kartenrand wird angehalten, Carry = 1 |
| `jsr view_update` | Fein-Register setzen und den Bildschirm nachziehen; einmal je Durchlauf, direkt nach `view_wait` und den `scroll`-Aufrufen |
| `jsr view_cell`, `jsr view_prop` | Kartenzelle, Tile und Eigenschaften unter einem Punkt des Fensters (A/X = x, Y = y) |
| `jsr view_put` | A = Tile-Nummer: das Tile an der Stelle von `view_cell` in Karte und Bild ändern |
| `view_sprite_ptr nr` | Sprite-Zeiger setzen (mit zweitem Bildschirmspeicher in beide) |
| `jsr view_off` | Interrupt abschalten, Register wiederherstellen |

Die Schalter stehen vor dem `#include`:

| Schalter | Bedeutung |
|---|---|
| `SCROLL_X` (1), `SCROLL_Y` (0) | Richtungen; nur eingeschaltete kosten Platz. Mit `SCROLL_Y` reicht das Fenster bis zur letzten Bildzeile (`zeile + höhe = 25`) |
| `SCROLL_COLOR` | `SCROLL_FEST` (Vorgabe): eine Farbe für das Fenster (`VIEW_COLOR`). `SCROLL_KACHEL`: Farbe je Tile |
| `SCROLL_BUFFER` | Adresse eines zweiten Bildschirmspeichers (1 KB, gleiche VIC-Bank, durch `$0400` teilbar): der Grobschritt wird unsichtbar vorbereitet. Mit `SCROLL_KACHEL` das Verfahren für die volle Höhe (siehe unten) |
| `VIEW_IRQ_USER` | Routine, die einmal je Bild unter dem Fenster läuft (Sprites, Musik) |
| `SCROLL_ZP` | 8 Byte Zeropage, Vorgabe `$22` |

Zu beachten:

- Zwischen `view_wait` und `view_update` darf nur wenig Rechenzeit liegen; die Spiellogik gehört hinter `view_update`.
- Alle 8 Punkte wird der Bildschirm um eine Zelle verschoben (Grobschritt). Mit `SCROLL_FEST` kostet das bei 24 Zeilen rund 13000 bis 20000 Takte, mit `SCROLL_KACHEL` ohne zweiten Bildschirm mehr als ein Bild (19656 Takte bei PAL). Ohne zweiten Bildschirm geht `SCROLL_KACHEL` deshalb waagerecht in voller Höhe, mit `SCROLL_Y` nur bis 18 Zeilen.
- Bleiben Zeilen über dem Fenster stehen (`zeile` > 0), schaltet der Interrupt die Fein-Register am oberen Fensterrand um. Mit `SCROLL_Y` liegt dort ein schwarzer Streifen von 7 Rasterzeilen.
- `view_init` schaltet den Zeitgeber der CIA 1 ab: die Tastaturabfrage des KERNAL ruht, `<c64/input.asm>` funktioniert.
- Freie Zellen (Patches) eines Screens werden nicht gezeigt.
- Mit `SCROLL_Y` und festen Zeilen: Liegen mehrere Sprites auf der Höhe der Fensteroberkante, kann dort je eine Rasterzeile am Anfang und am Ende des schwarzen Streifens stellenweise falsch erscheinen. Mit allen 8 Sprites auf einer Höhe kann bei Farbe je Tile mit zweitem Bildschirm auch die feste Zeile für ein Bild fehlen.
- Geprüft in VICE (PAL; Farbe je Tile mit zweitem Bildschirm auch NTSC). An einem echten C64 nicht geprüft.
- Mit NTSC nimm Farbe je Tile mit zweitem Bildschirm: die Verfahren ohne zweiten Bildschirm sind für PAL ausgelegt, mit NTSC kann bei ihnen vereinzelt ein Bild zerreißen.

Ein ganzes Spiel mit festem Zähler, Stegen, Leitern und Münzen ist das Beispiel `examples/c64/muenzpfad`.

### Farbe je Tile in voller Höhe

Mit `SCROLL_COLOR = SCROLL_KACHEL` **und** `SCROLL_BUFFER` geht Farbe je Tile in voller Höhe in alle Richtungen. `view_wait` baut den verdeckten Bildschirm schon in den Bildern vor dem Grobschritt auf, aus der letzten Bewegung vorhergesagt. Beim Grobschritt schaltet `view_update` um und kopiert nur noch den Farbspeicher, hinter dem Elektronenstrahl. Deine Aufrufe bleiben gleich.

```
.const SCROLL_COLOR = SCROLL_KACHEL
.const SCROLL_BUFFER = $0c00          ; dein Programm beginnt dann erst bei $1000 (* = $1000)
```

**Speicher:** Die Bibliothek braucht mit allen Richtungen rund 12 KB, nur waagerecht rund 5 KB, dazu 1 KB für den zweiten Bildschirm. Der Bildschirm darf sich nicht mit deinem Programm überschneiden; geprüft wird nur die Überschneidung mit der Bibliothek selbst.

**Rechenzeit:** Je Grobschritt rund 12000 Takte für den Aufbau (in `view_wait`) und 12000 Takte für die Farbe (in `view_update`, samt Warten). In diesen Bildern bleibt deinem Spiel weniger als die Hälfte der Zeit.

**Tempo** (gemessen mit 25 Zeilen; „flüssig“: die Karte bewegt sich in jedem Bild):

| Bewegung je Bild | PAL | NTSC |
|---|---|---|
| waagerecht oder senkrecht bis 4 Punkte | flüssig | flüssig |
| schräg bis 4 Punkte, x und y wechseln die Zelle im selben Bild | flüssig | je Grobschritt steht ein Bild |
| schräg 1 oder 2 Punkte, x und y wechseln in verschiedenen Bildern | flüssig | flüssig |
| schräg 4 Punkte, x und y wechseln in verschiedenen Bildern | etwa halbes Tempo | nicht gemessen |

Ändert sich die Bewegung anders als vorhergesagt (Sprung, Richtungswechsel), dauert dieser Grobschritt ein Bild länger. Schneller als 4 Punkte je Bild kann je Grobschritt ein Bild stehen. Das Bild zerreißt dabei nicht.

## Beispiel: Konstanten und Makros benutzen

```asm
#include <c64/hardware.asm>
#include <c64/kernal.asm>
#include <common/types.asm>

        lda #COL_RED                 ; Farbname statt Zahl
        sta VIC_BORDERCOLOR          ; Register mit Standardnamen
        ld16 $fb, $0400              ; 16-Bit-Wert nach $fb/$fc
        set_bits $d015, %00000011    ; Sprites 0 und 1 einschalten
        jsr CHROUT
;=* a9 02 8d 20 d0 a9 00 85 fb a9 04 85 fc
```

Die Chip-Register stehen außerdem ohne `#include` als `chip.register` zur Verfügung (zum Beispiel `vic2.border`), solange das Zielsystem sie kennt; bei gedrückter Alt-/Option-Taste erscheint beim Daraufzeigen die Beschreibung.

Zurück zu: [Assembler-Handbuch](help:assembler), [Makros](help:asm-macros), [Spickzettel](help:asm-index).

## Noten und Frequenztabellen

Jedes System mit Tonerzeugung hat eine Datei `notes.inc` mit benannten Notenkonstanten und der passenden Frequenztabelle des Klangchips:

```
#include <c64/notes.inc>        ; oder c128, mega65, plus4, vic20, atari8bit
```

Die Dateien werden von `tools/gen_notes.py` aus den physikalischen Formeln erzeugt (gleichstufig, A4 = 440 Hz) und nicht von Hand geändert; `python3 tools/gen_notes.py --check` prüft, ob sie noch zum Skript passen.

**Konstanten.** Der Notenwert zählt wie im Tracker: `NOTE_C0 = 1`, `NOTE_A4 = 58` (440 Hz), `NOTE_B7 = 96`. Die Namen sind englisch: `NOTE_CS4` ist Cis (C#), `NOTE_DB4` Des – derselbe Ton wie `NOTE_CS4`; `NOTE_B4` ist das deutsche H, `NOTE_BB4` das deutsche B (`NOTE_AS4`). Mit Rechnung bekommst du Intervalle: `NOTE_C4 + 7` ist die Quinte, `NOTE_C4 + 12` die nächste Oktave. Dazu `NOTE_HOLD = 0` (Note halten), `NOTE_REST = 96` (Pause), `NOTE_FIRST`, `NOTE_LAST`. Im Liedformat der Spielroutinen (`sound.asm`, `music.inc`) ist 96 die Pause: als Liednote kann man deshalb `NOTE_C0` bis `NOTE_AS7` (1..95) schreiben, `NOTE_B7` nur als Tabellenindex.

**Tabellen.** Sie sind mit dem Notenwert indiziert (Eintrag 0 = keine Note). PAL ist die Voreinstellung; `vcc asm -D NTSC=1` (oder `.const NTSC = 1` vor dem Include) wählt NTSC. `NOTES_NO_TABLE` (vorher definiert) bindet nur die Konstanten ein. Mehrfaches Einbinden ist harmlos.

| System | Tabellen | Wertebereich und Grenzen |
|---|---|---|
| C64, C128, MEGA65 | `note_sid_lo`, `note_sid_hi` | 16-Bit-Frequenzzähler `Fn = f · 2²⁴ / Takt` (PAL 985248 Hz, NTSC 1022727 Hz). `NOTE_TABLE_HIGHEST`: PAL `NOTE_AS7`, NTSC `NOTE_B7`; darüber ist der Zähler voll (65535) |
| Plus/4 | `note_ted_lo`, `note_ted_hi` | 10-Bit-Tonwert `N = 1024 − Takt/8 / f`. Unter etwa 108 Hz ist der TED am Ende: Töne unter `NOTE_TABLE_LOWEST` (A2) stehen um ganze Oktaven höher |
| VC-20 | `note_vic_sopr`, `note_vic_alto`, `note_vic_bass` | Registerwerte `$80 \| N` für `$900C`, `$900B`, `$900A`; jede Stimme etwa sieben Oktaven, Töne außerhalb sind oktaviert |
| Atari 8 Bit | `note_pokey8`, `note_pokey16_lo`, `note_pokey16_hi` | 8 Bit (64 kHz): ab `NOTE_POKEY8_LOWEST` (PAL C3, NTSC C#3), darunter `$FF`; 16 Bit (gekoppelte Kanäle): alle 96 Noten |

Beispiel, eine C-Dur-Tonleiter auf SID-Stimme 1 (C64): die Tonhöhe holen und an `$D400`/`$D401` schreiben.

```
#include <c64/notes.inc>

scale:  ldy #0
@next:  ldx major,y             ; Notenwert
        lda note_sid_lo,x
        sta $d400
        lda note_sid_hi,x
        sta $d401
        ; … Gate setzen und warten …
        iny
        cpy #8
        bne @next
        rts
major:  .byte NOTE_C4, NOTE_D4, NOTE_E4, NOTE_F4, NOTE_G4, NOTE_A4, NOTE_B4, NOTE_C5
```
