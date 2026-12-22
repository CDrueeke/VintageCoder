// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { farbenLesen, GRUND, ROLLEN, VORGABE } from "./syntaxfarben.svelte";

/** Wert von `--tok-<rolle>` im n-ten Block (0 Dunkel, 1 Hell, 2 Hell im prefers-color-scheme) */
const wert = (rolle: string, n: number): string | undefined => [...css.matchAll(new RegExp(`--tok-${rolle}: (#[0-9a-fA-F]{6})`, "g"))][n]?.[1];

const css = ((globalThis as unknown as { process: { getBuiltinModule: (n: string) => { readFileSync(p: URL, e: string): string } } }).process.getBuiltinModule("node:fs")).readFileSync(new URL("../app.css", import.meta.url), "utf8");

describe("Syntaxfarben", () => {
  it("die Vorgaben stimmen mit app.css überein (Dunkel, Hell, Hell im Systemblock)", () => {
    for (const r of ROLLEN) {
      expect(wert(r, 0), `dunkel ${r}`).toBe(VORGABE.dark[r]); expect(wert(r, 1), `hell ${r}`).toBe(VORGABE.light[r]); expect(wert(r, 2), `hell-system ${r}`).toBe(VORGABE.light[r]);
    }
  });
  it("der Editorgrund stimmt mit --codebg überein", () => {
    const m = [...css.matchAll(/--codebg: (#[0-9a-fA-F]{6})/g)].map((x) => x[1]); expect(m[0]).toBe(GRUND.dark); expect(m[2]).toBe(GRUND.light);
  });
  it("liest nur gültige Rollen und Farben", () => {
    const f = farbenLesen({ dark: { comment: "#ABC", todo: "kaputt", bogus: "#fff" }, hell: { comment: "#fff" }, light: { string: "1f7a3b" } });
    expect(f).toEqual({ dark: { comment: "#aabbcc" }, light: { string: "#1f7a3b" } });
    expect(farbenLesen(null)).toEqual({ dark: {}, light: {} }); expect(farbenLesen("x")).toEqual({ dark: {}, light: {} });
  });
});
