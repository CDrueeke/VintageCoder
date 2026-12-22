// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import type { TreeNode } from "./api";
import { aktivStand, kannProgramm, neueProgramme, programmStand } from "./programme";

const d = (rel: string): TreeNode => ({ name: rel.split("/").pop()!, rel, kind: "file" } as TreeNode);
const ordner = (rel: string, children: TreeNode[]): TreeNode => ({ name: rel, rel, kind: "dir", children } as TreeNode);
const info = { sources: [{ file: "main.bas", kind: "basic" }, { file: "zwei.bas", kind: "basic" }], mainEffective: "main.bas" };

describe("programme", () => {
  it("Dateiendungen", () => {
    for (const f of ["a.asm", "a.S", "a.bas", "a.tur", "a.sbas", "a.lst", "sub/x.asm"]) expect(kannProgramm(f), f).toBe(true);
    for (const f of ["a.inc", "a.md", "a.prg", "build/a.asm", "p.vcprj", "a.asm.txt"]) expect(kannProgramm(f), f).toBe(false);
  });
  it("Stand einer Datei", () => {
    expect(programmStand("v2.bas", info)).toBe("new");
    expect(programmStand("zwei.bas", info)).toBe("weitere");
    expect(programmStand("main.bas", info)).toBe("start");
    expect(programmStand("lib.inc", info)).toBe("keins");
    expect(programmStand("v2.bas", null)).toBe("keins");
  });
  it("Aktivzustand der Quelldateien", () => {
    const i = { ...info, included: ["lib/a.inc", "hal.asm"] };
    expect(aktivStand("main.bas", "BAS", i)).toBe("start");
    expect(aktivStand("zwei.bas", "BAS", i)).toBe("prg");
    expect(aktivStand("lib/a.inc", "ASM", i)).toBe("inc");
    expect(aktivStand("old/test.asm", "ASM", i)).toBe("off");
    expect(aktivStand("build/x.asm", "ASM", i)).toBeNull();
    expect(aktivStand("graphics/h.vcsprite", "SPR", i)).toBeNull();
    expect(aktivStand("a.asm", "ASM", null)).toBeNull();
    expect(aktivStand("a.asm", "ASM", info)).toBe("off");
  });
  it("neue Programme in Baumreihenfolge, ohne build/ und Include-Dateien", () => {
    const baum = [d("main.bas"), d("v2.bas"), d("lib.inc"), ordner("sub", [d("sub/x.asm"), d("sub/zwei.bas")]), ordner("build", [d("build/y.asm")])];
    expect(neueProgramme(baum, info)).toEqual(["v2.bas", "sub/x.asm", "sub/zwei.bas"]);
    expect(neueProgramme(baum, null)).toEqual(["main.bas", "v2.bas", "sub/x.asm", "sub/zwei.bas"]);
  });
});
