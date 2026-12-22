// SPDX-License-Identifier: GPL-3.0-or-later
// Ablage: Auto-Aufklappen bei Ereignissen, Merken nur der Wahl des Inhabers
import { describe, expect, it } from "vitest";
import { ed } from "./editor.svelte";
import { dockAuto, dockSetzen, lay } from "./layout.svelte";
import { ui } from "./state.svelte";

describe("Ablage", () => {
  it("öffnet bei Ereignissen von selbst, ohne die gemerkte Wahl zu ändern", () => {
    ed.dock = null; lay.dockWahl = null; lay.max = null; ui.zen = false;
    dockAuto("output", true);
    expect(ed.dock).toBe("output"); expect(lay.dockWahl).toBeNull();
  });
  it("nurWennZu lässt einen geöffneten Reiter stehen, sonst wechselt sie", () => {
    ed.dock = "search"; dockAuto("output", true); expect(ed.dock).toBe("search");
    dockAuto("problems"); expect(ed.dock).toBe("problems");
  });
  it("Zen und maximierte Bereiche bleiben unberührt", () => {
    ed.dock = null; ui.zen = true; dockAuto("problems"); expect(ed.dock).toBeNull(); ui.zen = false;
    lay.max = "panel"; dockAuto("problems"); expect(ed.dock).toBeNull(); lay.max = null;
  });
  it("manuelles Ein- und Ausklappen wird gemerkt; ein Ereignis öffnet danach wieder", () => {
    dockSetzen("problems"); expect(lay.dockWahl).toBe("problems");
    dockSetzen(null); expect(ed.dock).toBeNull(); expect(lay.dockWahl).toBeNull();
    dockAuto("problems"); expect(ed.dock).toBe("problems"); expect(lay.dockWahl).toBeNull();
  });
});
