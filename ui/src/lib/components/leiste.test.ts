// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { weichen, weichenStufen } from "./leiste";

const a = [{ id: "speichern" }, { id: "stift", rang: 90 }, { id: "links", rang: 20 }, { id: "rechts", rang: 20 }, { id: "leeren", rang: 10 }];
const bis = (n: number) => (weg: ReadonlySet<string>) => a.length - weg.size <= n;

describe("Überlauf der Leisten", () => {
  it("passt alles, weicht nichts", () => expect([...weichen(a, bis(5))]).toEqual([]));
  it("niedrigster Rang zuerst", () => expect([...weichen(a, bis(4))]).toEqual(["leeren"]));
  it("gleicher Rang weicht gemeinsam", () => expect([...weichen(a, bis(3))]).toEqual(["leeren", "links", "rechts"]));
  it("Aktionen ohne Rang bleiben immer", () => expect(weichen(a, () => false).has("speichern")).toBe(false));
});

describe("Weichen beschrifteter Knöpfe", () => {
  const l = [
    { id: "weiter", icon: "play", text: "Weiter", taste: "Alt+F5", kuerzel: true, textRang: 9 },
    { id: "pause", icon: "pause", text: "Anhalten", taste: "Alt+F6", kuerzel: true, textRang: 2 },
    { id: "ende", icon: "stop", text: "Beenden", taste: "Umschalt+F5", kuerzel: true, textRang: 1 },
    { id: "code", text: "Code", rang: 2 },
    { id: "bild", text: "Bild", rang: 3 },
  ];
  const nie = (): boolean => false;
    it("passt alles: nichts weicht", () => { const w = weichenStufen(l, () => true); expect([w.ohneKuerzel, w.ohneText.size, w.weg.size]).toEqual([false, 0, 0]); });
  it("zuerst das Kürzel, dann der Text mit dem niedrigsten textRang, dann das Menü", () => {
    expect(weichenStufen(l, (w) => w.ohneKuerzel).ohneText.size).toBe(0);
    const t1 = weichenStufen(l, (w) => w.ohneKuerzel && w.ohneText.has("ende")); expect([...t1.ohneText]).toEqual(["ende"]); expect(t1.weg.size).toBe(0);
    const t2 = weichenStufen(l, (w) => w.ohneText.has("pause")); expect([...t2.ohneText]).toEqual(["ende", "pause"]);
    const t3 = weichenStufen(l, (w) => w.weg.has("code")); expect([...t3.ohneText].sort()).toEqual(["ende", "pause", "weiter"]); expect([...t3.weg]).toEqual(["code"]);
  });
  it("Weiter behält den Text am längsten, vor dem Menü weicht aber auch er", () => {
    const w = weichenStufen(l, nie); expect(w.ohneText.has("weiter")).toBe(true); expect([...w.weg].sort()).toEqual(["bild", "code"]);
  });
  it("ohne Kürzel in den Aktionen gibt es diesen Schritt nicht", () => {
    expect(weichenStufen([{ id: "a", icon: "x", text: "A", textRang: 1 }], nie).ohneKuerzel).toBe(false);
  });
});
