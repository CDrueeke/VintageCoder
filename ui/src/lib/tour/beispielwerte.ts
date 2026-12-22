// SPDX-License-Identifier: GPL-3.0-or-later
// Feste Beispielwerte für die Stationen im Bereich Debug (DESIGN.md §11.19): Die Tour startet weder Emulator noch Debugger, sie zeigt nur,
// wie die Ansicht beim Halten aussieht. Die Zeilen werden im Quelltext des Übungsprojekts gesucht, damit die Markierung in beiden Sprachen stimmt.
import { call, type BasicPos, type BasicVariable, type DebugState, type DebugVerlauf, type VerlaufZeile } from "../api";
import { attrappeAn, dbg } from "../debug.svelte";
import { t } from "../i18n.svelte";

export type Art = "asm" | "basic";
const ASM = "jumprun.asm", BAS = "basic_debug.bas";

async function zeilen(rel: string): Promise<string[]> {
  try { return (await call("file_read", { rel })).text.split(/\r\n|\n|\r/); } catch { return []; }
}
/** Zeilennummer (ab 1) der ersten passenden Zeile, sonst 1 */
const finde = (z: string[], re: RegExp, ab = 0): number => { const i = z.findIndex((x, n) => n >= ab && re.test(x)); return i < 0 ? 1 : i + 1; };

const rahmenDaten = (): Pick<DebugState, "active" | "running" | "haveRegs" | "backend" | "canPause" | "caps" | "komponente" | "sperren" | "raster" | "rasterZyklen" | "frame"> => ({
  active: true, running: false, haveRegs: true, backend: t("tour-beispielwerte"), canPause: true, caps: { registers: true, step: true, breakpoints: true, watch: true },
  komponente: { id: "vice", name: "VICE" }, sperren: {}, raster: 312, rasterZyklen: 63, frame: { can: true, seq: 1, error: null, sources: [], canText: false },
});

/** Ein gezeichnetes Beispielbild (kein Emulator): Rahmen, Himmel, Boden und ein paar Blöcke; der Strahl steht in der Mitte */
function bild(): typeof dbg.frame {
  const w = 384, h = 272; const c = document.createElement("canvas"); c.width = w; c.height = h;
  const g = c.getContext("2d");
  if (g) {
    const f = (farbe: string, x: number, y: number, bw: number, bh: number) => { g.fillStyle = farbe; g.fillRect(x, y, bw, bh); };
    f("#000000", 0, 0, w, h); f("#70a4b2", 32, 36, 320, 200); f("#588d43", 32, 204, 320, 32);   // design-ok: Bildpunkte des Beispielbilds in C64-Farben, keine Oberflächenfarben
    for (let x = 64; x < 320; x += 80) f("#9a6759", x, 164 - ((x / 80) % 3) * 24, 48, 8);   // design-ok: Bildpunkte des Beispielbilds
    f("#ffffff", 72, 60, 40, 8); f("#ffffff", 232, 76, 56, 8); f("#000000", 120, 183, 16, 21);   // design-ok: Bildpunkte des Beispielbilds
  }
  return { seq: 1, w, h, img: c.toDataURL("image/png"), strahl: { line: 150, cycle: 30, perLine: 63, lines: 312, x: 192, y: 134 } };
}

function asmStand(z: string[]): DebugState {
  const halt = finde(z, /\bjsr hero_update\b/);
  const ort = (line: number) => ({ file: ASM, line });
  const befehle: [number, number[], string, number][] = [[0x0a3c, [0x20, 0x10, 0x0b], "jsr hero_update", 0], [0x0a3f, [0x20, 0x8a, 0x0b], "jsr enemy_update", 1], [0x0a42, [0x20, 0x21, 0x0c], "jsr core_prepare_sprites", 2], [0x0a45, [0x20, 0x54, 0x09], "jsr hal_update_sprites", 3]];
  return {
    ...rahmenDaten(), ort: ort(halt), basic: null,
    regs: { pc: 0x0a3c, a: 0x03, x: 0x00, y: 0x28, sp: 0xf7, flags: 0x25, extra: [], prev: [0x0a39, 0x02, 0x00, 0x28, 0xf7, 0x27] },
    disasm: befehle.map(([addr, bytes, text, n]) => ({ addr, bytes, text, illegal: false, cycles: 6, extra: false, label: null, line: ort(halt + n), bp: n === 0 })),
    kette: [{ pc: 0x0a3c, name: "play_level", line: ort(halt), art: "pc" }, { pc: 0x0871, name: "main", line: ort(finde(z, /\bjsr play_level\b/)), art: "jsr", ret: 0x0874 }],
    stack: [0x73, 0x08], rohstack: [{ von: 0x01f8, bis: 0x01f9, bytes: [0x73, 0x08], ziel: 0x0874, name: "main", status: "jsr" }],
    points: [{ id: 1, kind: "exec", start: 0x0a3c, end: 0x0a3c, cond: null, ignore: 0, hits: 1, line: ort(halt) }, { id: 2, kind: "raster", start: 100, end: 100, cond: null, ignore: 0, hits: 0 }],
    watch: [{ expr: "cur", value: 1 }], chips: [],
    mem: { addr: 0x0400, bytes: Array.from({ length: 128 }, (_, i) => (i % 40 > 30 ? 0x66 : 0x20)), prev: [] },
    verlauf: { seq: 1, fehler: null },
  };
}

function verlauf(z: string[]): DebugVerlauf {
  const halt = finde(z, /\bjsr hero_update\b/);
  const b: [number, string, number][] = [[0x0a2c, "lda #$01", 2], [0x0a2e, "jsr hal_wait_frame", 6], [0x0b60, "lda $d012", 4], [0x0b63, "cmp #$fb", 2], [0x0b65, "bne $0b60", 3], [0x0b67, "rts", 6], [0x0a31, "jsr core_frame", 6], [0x0c02, "inc $02", 5], [0x0c04, "rts", 6], [0x0a39, "lda cur", 3]];
  let takt = -b.reduce((n, x) => n + x[2], 0);
  const eintraege: VerlaufZeile[] = b.map(([pc, text, c]) => { const e: VerlaufZeile = [pc, 0x03, 0x00, 0x28, 0xf7, 0x25, takt, text, 0, halt]; takt += c; return e; });
  const r = (name: string, start: number, aufrufe: number, takte: number, line: number) => ({ name, start, aufrufe, befehle: Math.round(takte / 3), takte, zeile: { file: ASM, line } });
  return { seq: 1, fehler: null, n: eintraege.length, puffer: 8192, pufferBekannt: true, endTakt: 1_000_000, endeGenau: true, dateien: [ASM], eintraege,
    takte: { fenster: 19656, gezaehlt: 12480, befehle: 4096, luecken: 0, zeilen: {}, routinen: [r("hal_wait_frame", 0x0b60, 2, 7240, halt), r("core_prepare_sprites", 0x0c21, 2, 2830, halt + 2), r("hero_update", 0x0b10, 2, 1490, halt), r("enemy_update", 0x0b8a, 2, 920, halt + 1)] } };
}

function basicStandBeispiel(z: string[]): DebugState {
  const pos = (nr: number, anweisung = 1): BasicPos => ({ nr, anweisung, nach_then: 0, datei: BAS, zeile: finde(z, new RegExp(`^${nr}\\s`)), spalte: null });
  const zahl = (name: string, kurz: string, wert: string, geaendert = false): BasicVariable => ({ name, kurz, art: "num", wert, dims: [], elemente: [], laenge: null, adresse: null, geaendert });
  const halt = pos(1020);
  return {
    ...rahmenDaten(), ort: { file: BAS, line: halt.zeile }, disasm: [], kette: [], stack: [], rohstack: [], watch: [], chips: [],
    regs: { pc: 0xa7ae, a: 0x3a, x: 0xf8, y: 0x00, sp: 0xf0, flags: 0x22, extra: [], prev: null },
    points: [{ id: 1, kind: "basic", start: 1020, end: 1020, cond: "r=3", ignore: 0, hits: 1, line: { file: BAS, line: halt.zeile } }],
    mem: { addr: 0x0400, bytes: Array.from({ length: 128 }, () => 0x20), prev: [] },
    basic: {
      ebene: "anweisung", rom: "bestaetigt", pos: halt, abweichung: false, beendet: false, zeilenschritt: false, punkte: [], verlauf: [pos(1000), pos(1010), halt],
      aufruf: [{ art: "gosub", pos: pos(50), variable: null, bis: null, schritt: null, wert: null }, { art: "for", pos: pos(40), variable: "r", bis: "7", schritt: "1", wert: "3" }],
      variablen: [
        { name: "p", kurz: "P", art: "num", wert: "", dims: [8], elemente: ["11", "48", "21", "58", "0", "0", "0", "0"].map((wert, i) => ({ index: [i], wert })), laenge: null, adresse: null, geaendert: true },
        zahl("summe", "SU", "80"), zahl("best", "BE", "48"), zahl("runde", "RU", "1"), zahl("r", "R", "3"),
        { name: "balken$", kurz: "BA$", art: "str", wert: "****", dims: [], elemente: [], laenge: 4, adresse: 0x9ffc, geaendert: false },
      ],
    },
  };
}

/** Die Beispielsitzung der Station anzeigen */
export async function beispielZeigen(art: Art): Promise<void> {
  if (art === "basic") { attrappeAn(basicStandBeispiel(await zeilen(BAS)), null, null); return; }
  const z = await zeilen(ASM);
  attrappeAn(asmStand(z), bild(), verlauf(z));
}
