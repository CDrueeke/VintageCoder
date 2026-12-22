// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { codeLabel, comboFromEvent, comboParts, laedtNeu, learnLayout, matchesSpec, parseSpec, winTaste } from "./keys";

const ev = (o: Partial<{ code: string; metaKey: boolean; ctrlKey: boolean; shiftKey: boolean; altKey: boolean }>) => ({ code: "KeyS", metaKey: false, ctrlKey: false, shiftKey: false, altKey: false, ...o });

describe("Kürzel", () => {
  it("zerlegt die Tabellenschreibweise", () => {
    expect(parseSpec("Cmd+Umschalt+S")).toEqual({ cmd: true, shift: true, alt: false, key: "S" });
    expect(parseSpec("")).toBeNull();
  });
  it("vergleicht nach physischer Taste, auf dem Mac mit Cmd, sonst Strg", () => {
    expect(matchesSpec(ev({ metaKey: true }), "Cmd+S", true)).toBe(true);
    expect(matchesSpec(ev({ metaKey: true, altKey: true, code: "Period" }), "Cmd+Alt+.", true)).toBe(true);   // Hilfe zum Wort am Cursor
    expect(matchesSpec(ev({ metaKey: true, code: "Period" }), "Cmd+Alt+.", true)).toBe(false);
    expect(matchesSpec(ev({ ctrlKey: true }), "Cmd+S", true)).toBe(false);
    expect(matchesSpec(ev({ ctrlKey: true }), "Cmd+S", false)).toBe(true);
    expect(matchesSpec(ev({ ctrlKey: true, shiftKey: true }), "Cmd+S", false)).toBe(false);
    expect(matchesSpec(ev({ code: "F7" }), "F7", false)).toBe(true);
    expect(matchesSpec(ev({ code: "Comma", metaKey: true }), "Cmd+Komma", true)).toBe(true);
  });
  it("Modifikatoren allein sind kein Kürzel", () => {
    expect(comboFromEvent(ev({ code: "ShiftLeft", shiftKey: true }), true)).toBeNull();
  });
  it("Beschriftung folgt dem gelernten Layout (QWERTZ: Y und Z getauscht)", () => {
    expect(codeLabel("KeyY")).toBe("Y");
    learnLayout({ code: "KeyY", key: "z" });
    expect(codeLabel("KeyY")).toBe("Z");
    learnLayout({ code: "KeyY", key: "y" });
  });
  it("Anzeige je System", () => {
    const c = { code: "KeyS", cmd: true, shift: true, alt: false };
    const n = { ctrl: "Strg", shift: "Umschalt", alt: "Alt" };
    expect(comboParts(c, n, true)).toEqual(["⇧", "⌘", "S"]);
    expect(comboParts(c, n, false)).toEqual(["Strg", "Umschalt", "S"]);
  });
});

describe("Kürzel unter Windows", () => {
  const nichts = { project: false, editor: false, turbo: false }, projekt = { ...nichts, project: true };
  it("sperrt wie das Menü und führt sonst selbst aus", () => {
    expect(winTaste({ id: "starten", needs: "project" }, projekt, false)).toBe("ausfuehren");
    expect(winTaste({ id: "starten", needs: "project" }, nichts, false)).toBe("sperren");
    expect(winTaste({ id: "speichern", needs: "editor" }, projekt, false)).toBe("sperren");
    expect(winTaste({ id: "debuggen", needs: "project" }, { ...projekt, turbo: true }, false)).toBe("sperren");
    expect(winTaste({ id: "hilfe", needs: "none" }, nichts, false)).toBe("ausfuehren");
  });
  it("lässt Zwischenablage und Rückgängig im Textfeld dem Webview", () => {
    expect(winTaste({ id: "kopieren", needs: "editor" }, projekt, false)).toBe("webview");
    expect(winTaste({ id: "rueckgaengig", needs: "editor" }, { ...projekt, editor: true }, true)).toBe("webview");
    expect(winTaste({ id: "rueckgaengig", needs: "editor" }, { ...projekt, editor: true }, false)).toBe("ausfuehren");
  });
  it("erkennt die Tasten, die neu laden würden", () => {
    expect(laedtNeu({ code: "F5", ctrlKey: false, altKey: false })).toBe(true);
    expect(laedtNeu({ code: "KeyR", ctrlKey: true, altKey: false })).toBe(true);
    expect(laedtNeu({ code: "F5", ctrlKey: false, altKey: true })).toBe(false);
    expect(laedtNeu({ code: "KeyR", ctrlKey: false, altKey: false })).toBe(false);
  });
});
