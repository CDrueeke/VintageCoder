; tiles_demo_2x2_ptr.asm – Tile-Bibliothek (C64), Variante 2x2_ptr
;
; Tiles zu 2 x 2 Zeichen; Zeigerversion von screen_draw (TILE_SMC = 0: Zeropage-Zeiger, ROM-tauglich).
; Dieses Programm legt nur die Schalter der Variante fest (DEMO_SET: 3 = 3x2-Tiles, 2 = 2x2-Tiles; TILE_SMC)
; und bindet dann demo.inc ein; dort stehen Programm, Daten, Prüfroutinen und die ausführliche Beschreibung.
; Zugehörige Testdatei: tiles_demo_2x2_ptr.vctest.
; Build: `vcc build examples/c64/tiles_demo`, testen: `vcc test examples/c64/tiles_demo [--backend vice]`.
.const DEMO_SET = 2              ; 2x2-Tiles: wählt in demo.inc die Daten data_2x2.inc und expect_2x2.inc
.const TILE_SMC = 0               ; 0 = Zeigerversion in screen_draw
.include "demo.inc"
