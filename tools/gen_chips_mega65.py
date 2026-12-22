#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Erzeugt data/chips/{vic4,dmagic,mega65}.chip.json aus der I/O-Karte des MEGA65-Kerns (MEGA65/mega65-core, iomap.txt, GPLv3).
Zeilenformat der Quelle: `<Modus C64|C65|GS> <$Adresse[.Bit]> <CHIP:NAME[@ALIAS]> <Beschreibung>`; nur ganze Register mit symbolischem Namen.
Aufruf: gen_chips.py <iomap.txt> <ausgabeverzeichnis>"""
import argparse, json, os, re, sys
_ap = argparse.ArgumentParser(
    description="""Erzeugt data/chips/{vic4,dmagic,mega65}.chip.json aus der I/O-Karte des MEGA65-Kerns (iomap.txt aus MEGA65/mega65-core, GPLv3).

Liest die Datei IOMAP (Zeilenformat: `<Modus C64|C65|GS> <$Adresse[.Bit]> <CHIP:NAME[@ALIAS]> <Beschreibung>`; nur ganze Register mit symbolischem Namen)
und schreibt in den Ordner AUSGABEVERZEICHNIS die drei Dateien vic4.chip.json, dmagic.chip.json und mega65.chip.json (UTF-8, vorhandene werden überschrieben).
Das Ausgabeverzeichnis muss existieren. Der Arbeitsordner ist egal, wenn die Pfade passend angegeben werden.""",
    epilog="""Beispiele:
  python3 tools/gen_chips_mega65.py ../mega65-core/iomap.txt data/chips
  python3 tools/gen_chips_mega65.py /pfad/zu/iomap.txt /tmp/chips""",
    formatter_class=argparse.RawDescriptionHelpFormatter)
_ap.add_argument("iomap", metavar="IOMAP", help="iomap.txt des MEGA65-Kerns (wird nur gelesen)")
_ap.add_argument("ausgabe", metavar="AUSGABEVERZEICHNIS", help="Ordner für vic4/dmagic/mega65.chip.json (muss existieren), z. B. data/chips")
_args = _ap.parse_args()
src, outdir = open(_args.iomap, encoding="utf-8", errors="replace").read(), _args.ausgabe
GROUPS = {   # Chip-ID → (Anzeigename, Fenster, {Quellchip: Priorität})
    "vic4": ("VIC-IV (MEGA65, mit VIC-III-Registern)", ("$D02F", "$D07F"), {"VIC-IV": 0, "VIC-III": 1}),
    "dmagic": ("DMAgic (F018B) / Enhanced DMA", ("$D700", "$D70F"), {"DMA": 0}),
    "mega65": ("MEGA65-Systemregister (Hypervisor, SD-Karte, F011-Floppy)", ("$D640", "$D6FF"), {"HCPU": 0, "CPU": 1, "SD": 2, "F011": 3, "SDFDC": 4}),
}
regs = {k: {} for k in GROUPS}
# deutsche Erklärungen statt des englischen Quelltexts, wo dieser fehlt oder in die Irre führt
DOC_OVERRIDES = {
    ("vic4", "key"): "Schlüsselregister (nur schreibbar): erst $47, dann $53 schreiben schaltet die erweiterten VIC-IV-Register frei (vorher wirkungslos); Makro mega65_enable_vic4",
    ("mega65", "autotune"): "Automatische Spursuche beim Lesen und Schreiben von Sektoren: Bit 7 = 0 schaltet sie ein (Voreinstellung); laut Dokumentation, nicht am Gerät geprüft",
}
for n in range(4):   # zweite Namen derselben Register: der SD-Karten-Sektor, an dem das Abbild beginnt, keine Sektornummer im Abbild
    for name, other, drive in ((f"diskaddr{n}", f"d0startsec{n}", 0), (f"disk2addr{n}", f"d1startsec{n}", 1)):
        DOC_OVERRIDES[("mega65", name)] = f"Wie {other.upper()}: SD-Karten-Sektor, an dem das Abbild von Laufwerk {drive} beginnt (Bits {8 * n}-{8 * n + 7}); keine Sektornummer im Abbild"
# die Quelle kennt keine Zugriffsart (Standard: rw)
ACCESS = {("vic4", "key"): "w", ("vic4", "xposlsb"): "r", ("vic4", "fnrasterlsb"): "r", ("mega65", "fillval"): "w"}
# $D640-$D67F sind für normale Programme kein Speicher, sondern lösen beim Schreiben den Hypervisor aus
HYPERVISOR = (0xD640, 0xD67F)
WARNUNG = " · Achtung: Schreiben aus einem normalen Programm löst einen Hypervisor-Aufruf aus"

def beschreibung(cid, name, addr, doc):
    doc = DOC_OVERRIDES.get((cid, name), doc.replace("\\$", "$"))
    if HYPERVISOR[0] <= addr <= HYPERVISOR[1] and not doc.endswith(WARNUNG): doc += WARNUNG
    return doc

for line in src.splitlines():
    m = re.match(r"^(C64|C65|GS)\s+\$([0-9A-Fa-f]{3,4})\s+([A-Z0-9-]+):([A-Z0-9_]+)(?:@\S+)?(?:\s+(.*))?$", line)
    if not m: continue
    mode, addr, chip, name, doc = m.group(1), int(m.group(2), 16), m.group(3), m.group(4), (m.group(5) or "").strip()
    if name in ("VIC-IV", "VIC-III", "VIC-II") or chip == "SUMMARY" or doc.startswith("@"): continue
    for cid, (_, (lo, hi), srcs) in GROUPS.items():
        if chip in srcs and int(lo[1:], 16) <= addr <= int(hi[1:], 16):
            key = name.lower()
            old = regs[cid].get(key)
            if old is None or srcs[chip] < old[2]: regs[cid][key] = (addr, doc[:150], srcs[chip])
for cid, (title, (lo, hi), _) in GROUPS.items():
    items = sorted(((a, n, beschreibung(cid, n, a, d)) for n, (a, d, _) in regs[cid].items()), key=lambda x: (x[0], x[1]))
    doc = {"$schema": "https://vintagecoder.dev/schema/chip-1.json", "id": cid, "name": title, "window": {"space": "cpu16", "start": lo, "end": hi}, "regs": []}
    text = json.dumps({k: v for k, v in doc.items() if k != "regs"}, indent=2, ensure_ascii=False)[:-2] + ',\n  "_comment": "Quelle: MEGA65/mega65-core iomap.txt; erzeugt von tools/gen_chips_mega65.py",\n  "regs": [\n'
    text += ",\n".join("    " + json.dumps({"name": n, "addr": "$%04X" % a, "access": ACCESS.get((cid, n), "rw"), "doc": d}, ensure_ascii=False) for a, n, d in items) + "\n  ]\n}\n"
    if os.path.exists(f"{outdir}/{cid}.chip.json") and "chip-2" in open(f"{outdir}/{cid}.chip.json", encoding="utf-8").read(400):
        print(cid, "übersprungen (von Hand gepflegt, chip-2)"); continue
    open(f"{outdir}/{cid}.chip.json", "w", encoding="utf-8").write(text)
    print(cid, len(items), "Register")
