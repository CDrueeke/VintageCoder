// SPDX-License-Identifier: GPL-3.0-or-later
// Werte an der Quelltextzeile (Konzept Debugger E1, Idee 3): was ein Befehl bewirkt hat (nach einem eigenen Schritt) und was der Befehl an der PC-Zeile tun wird (Vorschau).
// Gerechnet wird nur aus Register und Flags; Speicherwerte kennt die Oberfläche nicht, darum gibt es für Ladebefehle keine Vorschau. Reine Funktionen, ohne Zustand.
export interface Regs { pc: number; a: number; x: number; y: number; flags: number }
export interface Wert { text: string; /** springt oder springt nicht (Verzweigung) */ sprung?: boolean; /** ein Wert hat sich gegenüber vorher geändert */ geaendert: boolean }

const hx = (v: number) => `$${(v & 0xff).toString(16).toUpperCase().padStart(2, "0")}`;
const FLAG = { c: 0, z: 1, v: 6, n: 7 } as const;
const bit = (f: number, n: keyof typeof FLAG) => (f >> FLAG[n]) & 1;
/** Verzweigungsbefehl → (Flag, Wert, bei dem er springt) */
const ZWEIG: Record<string, [keyof typeof FLAG, number]> = { bcc: ["c", 0], bcs: ["c", 1], beq: ["z", 1], bne: ["z", 0], bmi: ["n", 1], bpl: ["n", 0], bvc: ["v", 0], bvs: ["v", 1] };
const A_OPS = new Set(["lda", "adc", "sbc", "and", "ora", "eor", "txa", "tya", "pla"]);
const A_SHIFT = new Set(["asl", "lsr", "rol", "ror"]);
const X_OPS = new Set(["ldx", "inx", "dex", "tax", "tsx"]);
const Y_OPS = new Set(["ldy", "iny", "dey", "tay"]);
const C_OPS = new Set(["adc", "sbc", "cmp", "cpx", "cpy", "asl", "lsr", "rol", "ror", "sec", "clc"]);
const Z_OPS = new Set(["cmp", "cpx", "cpy"]);
const STORE: Record<string, "a" | "x" | "y"> = { sta: "a", stx: "x", sty: "y" };

const befehl = (text: string): { op: string; operand: string } => { const t = text.trim(); const i = t.indexOf(" "); return { op: (i < 0 ? t : t.slice(0, i)).toLowerCase(), operand: i < 0 ? "" : t.slice(i + 1).trim().toLowerCase() }; };

/** Vorschau an der PC-Zeile: Verzweigung (Flag und Entscheidung) oder der Wert, den ein Speicherbefehl schreibt */
export function vorschau(text: string, r: Regs, texte: { springt: string; springtNicht: string }): Wert | null {
  const { op } = befehl(text);
  const z = ZWEIG[op]; if (z) { const geht = bit(r.flags, z[0]) === z[1]; return { text: `${z[0].toUpperCase()}=${bit(r.flags, z[0])} → ${geht ? texte.springt : texte.springtNicht}`, sprung: geht, geaendert: false }; }
  const st = STORE[op]; if (st) return { text: `→ ${hx(r[st])}`, geaendert: false };
  return null;
}

/** Wirkung eines selbst gegangenen Schritts: `vor` = Register vor dem Befehl, `nach` = danach. `laenge` = Bytes des Befehls (erkennt, ob eine Verzweigung genommen wurde) */
export function nachSchritt(text: string, vor: Regs, nach: Regs, laenge: number, texte: { springt: string; springtNicht: string }): Wert | null {
  const { op, operand } = befehl(text); const teile: string[] = []; let geaendert = false;
  const z = ZWEIG[op]; if (z) { const sprang = nach.pc !== ((vor.pc + laenge) & 0xffff); return { text: `${z[0].toUpperCase()}=${bit(vor.flags, z[0])} → ${sprang ? texte.springt : texte.springtNicht}`, sprung: sprang, geaendert: false }; }
  const reg = (r: "a" | "x" | "y", n: string) => { teile.push(`${n} = ${hx(nach[r])}`); if (nach[r] !== vor[r]) geaendert = true; };
  if (A_OPS.has(op) || (A_SHIFT.has(op) && operand === "a")) reg("a", "A"); else if (X_OPS.has(op)) reg("x", "X"); else if (Y_OPS.has(op)) reg("y", "Y");
  const st = STORE[op]; if (st) { teile.push(`→ ${hx(nach[st])}`); }
  if (Z_OPS.has(op)) { teile.push(`Z = ${bit(nach.flags, "z")}`); if (bit(nach.flags, "z") !== bit(vor.flags, "z")) geaendert = true; }
  if (C_OPS.has(op)) { teile.push(`C = ${bit(nach.flags, "c")}`); if (bit(nach.flags, "c") !== bit(vor.flags, "c")) geaendert = true; }
  return teile.length ? { text: teile.join(" · "), geaendert } : null;
}

export interface Zugriff { addr: number; schreibt: boolean }
const OHNE_DATEN = new Set(["jmp", "jsr", "rts", "rti", "brk", ...Object.keys(ZWEIG)]);
const SCHREIBT = new Set(["sta", "stx", "sty", "stz", "inc", "dec", "asl", "lsr", "rol", "ror"]);
/** Speicherzugriff des nächsten Befehls (Speicher folgt, Idee 8): Operand `$xx`, `$xxxx`, mit `,x` oder `,y`. Zeiger (`($zp),y`) braucht den Speicher und bleibt unberücksichtigt. */
export function wirkadresse(text: string, r: Regs & { x: number; y: number }): Zugriff | null {
  const { op, operand } = befehl(text); if (OHNE_DATEN.has(op)) return null;
  const m = /^\$([0-9a-f]{2}|[0-9a-f]{4})(?:,([xy]))?$/.exec(operand); if (!m) return null;
  let a = parseInt(m[1]!, 16); if (m[2]) a += m[2] === "x" ? r.x : r.y;
  a = m[1]!.length === 2 ? a & 0xff : a & 0xffff;
  return { addr: a, schreibt: SCHREIBT.has(op) };
}

/** Zeiger-Zugriff `($zp),y` / `($zp,x)`: die Zeropage-Adresse des Zeigers; das Ziel braucht dessen zwei Bytes (einmal lesen, nicht je Zeile) */
export function zeigerZugriff(text: string, r: { x: number; y: number }): { zp: number; add: number; schreibt: boolean } | null {
  const { op, operand } = befehl(text); if (OHNE_DATEN.has(op)) return null;
  let m = /^\(\$([0-9a-f]{2})\),y$/.exec(operand); if (m) return { zp: parseInt(m[1]!, 16), add: r.y, schreibt: SCHREIBT.has(op) };
  m = /^\(\$([0-9a-f]{2}),x\)$/.exec(operand); if (m) return { zp: (parseInt(m[1]!, 16) + r.x) & 0xff, add: 0, schreibt: SCHREIBT.has(op) };
  return null;
}
export const schreibtBefehl = (text: string): boolean => SCHREIBT.has(befehl(text).op);
