#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Messkorrekturen für data/cpus/45gs02.cpu.json (gemessen am 2026-12-18 an einem MEGA65, ROM 920413, Modell $06, 40,5 MHz,
und in Xemu; Verfahren: CIA1-Timer, 512 gleiche Befehle, 64 Läufe; Bericht in der Entwicklerdokumentation).

Wird von gen_cpu_mega65.py nach dem Einlesen der Xemu-Tabellen angewendet und kann die fertige JSON-Datei nachbessern:
  python3 tools/cpu45_messung.py data/cpus/45gs02.cpu.json

Was geändert wird:
  - Bxx (genommen): Gerät und Xemu 4 statt 3; die Seitengrenze kostet am Gerät nichts (Xemu +1). Flag `T`: fest +2.
  - BRA: immer genommen, 4 Zyklen; kein Sprungflag.
  - LBxx außer LBRA, BBR/BBS (genommen): je +1 (Flag `t`).
  - Q-Befehle: eigene Zyklen (inklusive Präfix), Abschnitt `quadCycles`.
Nicht geändert (offen): CLD (Gerät 4, Xemu 1; Ursache unklar)."""
import json, sys

BXX = {"BPL", "BMI", "BVC", "BVS", "BCC", "BCS", "BNE", "BEQ"}

# Q-Befehle: Form -> Zyklen inklusive Präfix $42 $42 (Gerät und Xemu gleich); flat = [zp],Z mit Präfix $EA
def _q(acc=None, zp=None, abs_=None, izz=None, flat=None):
    return {k: v for k, v in (("acc", acc), ("zp", zp), ("abs", abs_), ("izz", izz), ("flat", flat)) if v is not None}
QUAD_CYCLES = {
    "LDQ": _q(zp=10, abs_=11, izz=13, flat=16), "STQ": _q(zp=9, abs_=10, izz=12, flat=15),
    "ADCQ": _q(zp=11, abs_=12), "SBCQ": _q(zp=11, abs_=12), "ANDQ": _q(zp=11, abs_=12), "ORQ": _q(zp=11, abs_=12),
    "EORQ": _q(zp=11, abs_=12), "CPQ": _q(zp=11, abs_=12), "BITQ": _q(zp=11, abs_=12),
    "ASLQ": _q(acc=4, zp=17, abs_=18), "LSRQ": _q(acc=4, zp=17, abs_=18), "ROLQ": _q(acc=4, zp=17, abs_=18), "RORQ": _q(acc=4, zp=17, abs_=18),
    "ASRQ": _q(acc=4, zp=17), "INQ": _q(acc=4, zp=17, abs_=18), "DEQ": _q(acc=4, zp=17, abs_=18), "NEGQ": _q(acc=3),
}

def korrigiere(rows):
    for r in rows:
        mn, mode = r[0], r[1]
        if mode == "rel" and mn in BXX: r[5] = "T"
        elif mode == "rel" and mn == "BRA": r[5] = ""
        elif mode == "rl" and mn.startswith("L") and mn != "LBRA": r[5] = "t"
        elif mode == "zpr": r[5] = "t"
    return rows

if __name__ == "__main__":
    pfad = sys.argv[1]
    d = json.load(open(pfad, encoding="utf-8"))
    korrigiere(d["ops"]); d["quadCycles"] = QUAD_CYCLES
    kopf = {k: v for k, v in d.items() if k != "ops"}
    text = json.dumps(kopf, indent=2, ensure_ascii=False)[:-2] + ',\n  "ops": [\n' + ",\n".join("    " + json.dumps(r, ensure_ascii=False) for r in d["ops"]) + "\n  ]\n}\n"
    open(pfad, "w", encoding="utf-8").write(text)
