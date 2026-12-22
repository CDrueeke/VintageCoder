// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it } from "vitest";
import { begrenzt, faktoren } from "./popuppos";

describe("popuppos", () => {
  it("bleibt an der Mausposition, wenn Platz ist", () => expect(begrenzt(400, 300, 200, 300, 1280, 800)).toEqual({ x: 400, y: 300 }));
  it("schiebt mit der echten Menügröße ins Fenster (nicht mit geschätzten 40 px je Eintrag)", () => {
    expect(begrenzt(1200, 700, 240, 420, 1280, 800)).toEqual({ x: 1036, y: 376 });
  });
  it("Zoom: Fensterpixel bleiben Fensterpixel, erst die Umrechnung teilt durch den Faktor", () => {
    const k = 1.5, p = begrenzt(600, 450, 300, 200, 1280, 800);
    expect(p.x / k).toBe(400);
  });
  it("faktoren: macOS-WebKit zeigt den Zoom an der Sonde, WebKitGTK nicht (dev#137)", () => {
    expect(faktoren(1.5, 1.5)).toEqual({ k: 1.5, rs: 1 });    // Rechtecke in Fensterpixeln
    expect(faktoren(1, 1.5)).toEqual({ k: 1.5, rs: 1.5 });    // Rechtecke in CSS-Pixeln, Sonde ohne Zoom
    expect(faktoren(1, 1)).toEqual({ k: 1, rs: 1 });
  });
});
