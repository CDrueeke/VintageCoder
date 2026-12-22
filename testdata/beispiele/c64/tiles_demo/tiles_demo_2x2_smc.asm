; tiles_demo_2x2_smc.asm – Tile-Bibliothek (C64), Variante 2x2_smc
;
; Tiles zu 2 x 2 Zeichen; selbstverändernde Version von screen_draw (TILE_SMC = 1: der Code ändert sich selbst, schneller, nur im RAM lauffähig).
; Dieses Programm legt nur die Schalter der Variante fest (DEMO_SET: 3 = 3x2-Tiles, 2 = 2x2-Tiles; TILE_SMC)
; und bindet dann demo.inc ein; dort stehen Programm, Daten, Prüfroutinen und die ausführliche Beschreibung.
; Zugehörige Testdatei: tiles_demo_2x2_smc.vctest.
; Build: `vcc build examples/c64/tiles_demo`, testen: `vcc test examples/c64/tiles_demo [--backend vice]`.
.const DEMO_SET = 2              ; 2x2-Tiles: wählt in demo.inc die Daten data_2x2.inc und expect_2x2.inc
.const TILE_SMC = 1               ; 1 = selbstverändernder Code in screen_draw
.include "demo.inc"
