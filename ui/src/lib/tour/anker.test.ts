// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { ANKER } from "./anker";
import stationen from "./stationen.json";
import de from "../../../../crates/vc-i18n/catalog/de/tour.ftl?raw";
import en from "../../../../crates/vc-i18n/catalog/en/tour.ftl?raw";

const quellen = Object.values(import.meta.glob(["../components/*.svelte", "../../App.svelte", "../../views/*.svelte"], { query: "?raw", import: "default", eager: true })) as string[];
const bekannt = (a: string): boolean => (ANKER as readonly string[]).includes(a);

describe("Tour-Anker", () => {
  it.each(ANKER)("%s ist im Quelltext gesetzt", (a) => {
    expect(quellen.some((q) => q.includes(`data-tour="${a}"`) || q.includes(`"${a}"`))).toBe(true);
  });
  it("jedes data-tour im Quelltext steht in der Liste", () => {
    const gesetzt = quellen.flatMap((q) => [...q.matchAll(/data-tour="([a-z.]+)"/g)].map((m) => m[1]!));
    expect(gesetzt.filter((g) => !bekannt(g))).toEqual([]);
  });
});

describe("Tour-Stationen", () => {
  it("nutzen nur bekannte Anker, haben eindeutige Kennungen und eine Version", () => {
    for (const s of stationen) {
      expect(bekannt(s.anker), s.anker).toBe(true);
      if (s.ersatz) expect(bekannt(s.ersatz), s.ersatz).toBe(true);
      expect(s.version, s.id).toMatch(/^(next|\d+\.\d+\.\d+)$/);
    }
    const ids = stationen.map((s) => `${s.tour}.${s.id}`);
    expect(new Set(ids).size).toBe(ids.length);
  });
  it.each([["de", de], ["en", en]])("haben Titel, Text und Kurztext (%s)", (_, ftl) => {
    for (const s of stationen) {
      const k = `tour-${s.tour}-${s.id}`;
      expect(ftl, `${k}-titel`).toContain(`\n${k}-titel =`);
      expect(ftl, `${k}-kurz`).toContain(`\n${k}-kurz =`);
      expect(ftl.includes(`\n${k}-text =`) || ftl.includes(`\n${k}-text-alt =`), `${k}-text`).toBe(true);
      if (s.aktion) expect(ftl).toContain(`\n${k}-aktion =`);
    }
  });
});
