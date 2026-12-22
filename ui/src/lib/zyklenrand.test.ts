// SPDX-License-Identifier: GPL-3.0-or-later
// Zyklen-Rand des Editors: aus = keine Erweiterung, an = ein Rand
import { describe, expect, it } from "vitest";
import { cycExtension } from "./cm";

describe("Zyklen-Rand", () => {
  it("ist ausgeschaltet eine leere Erweiterung", () => { expect(cycExtension(false)).toEqual([]); });
  it("ist eingeschaltet eine Erweiterung", () => { expect(cycExtension(true)).not.toEqual([]); });
});
