#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Handbuchbilder fürs Paket: verlustfreies WebP unter data/hilfebilder/ (deutsch) und data/hilfebilder/en/ (englisch).

Quelle sind die PNG-Dateien unter docs/handbuch/bilder/ bzw. bilder/en/. Mitgeliefert wird, was Handbuch oder Hilfe tatsächlich zeigen
(`bild:<Kennung>`). index.json hält je Bild die SHA-256 der Quelle fest; daran erkennt check_bildplatzhalter.py veraltete Bilder
(dafür ist kein Bildwerkzeug nötig). Erzeugen braucht `cwebp` (libwebp). Aufruf: python3 tools/hilfebilder.py
"""
import hashlib, json, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
QUELLE = ROOT / "docs/handbuch/bilder"
ZIEL = ROOT / "data/hilfebilder"
TEXTE = ["docs/handbuch/kapitel/*.md", "docs/handbuch/en/kapitel/*.md", "docs/handbuch/GLOSSAR.md", "docs/handbuch/en/GLOSSAR.md",
         "crates/vc-ide/help/*.md", "crates/vc-ide/help/en/*.md"]
BILD = re.compile(r"\]\(bild:([a-z0-9-]+)")


def gezeigt():
    ids = set()
    for g in TEXTE:
        for f in ROOT.glob(g):
            ids.update(BILD.findall(f.read_text(encoding="utf-8")))
    return sorted(ids)


def pruefsumme(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def soll():
    """{Pfad unter data/hilfebilder ohne Endung: Quelldatei}"""
    return {pre + i: QUELLE / (pre + i + ".png") for i in gezeigt() for pre in ("", "en/")}


def funde():
    f = []
    idx = ZIEL / "index.json"
    stand = json.loads(idx.read_text(encoding="utf-8")) if idx.is_file() else {}
    s = soll()
    for k, png in sorted(s.items()):
        if not png.is_file():
            continue   # fehlende Quelle meldet check_bildplatzhalter.py selbst
        if not (ZIEL / (k + ".webp")).is_file():
            f.append(f"data/hilfebilder/{k}.webp fehlt (python3 tools/hilfebilder.py)")
        elif stand.get(k) != pruefsumme(png):
            f.append(f"data/hilfebilder/{k}.webp ist veraltet (python3 tools/hilfebilder.py)")
    for w in sorted(ZIEL.rglob("*.webp")):
        if w.relative_to(ZIEL).with_suffix("").as_posix() not in s:
            f.append(f"data/hilfebilder/{w.relative_to(ZIEL).as_posix()} wird nirgends gezeigt")
    return f


def main():
    cwebp = shutil.which("cwebp")
    if not cwebp:
        sys.exit("cwebp fehlt (libwebp installieren)")
    stand, s = {}, soll()
    (ZIEL / "en").mkdir(parents=True, exist_ok=True)
    for w in ZIEL.rglob("*.webp"):
        if w.relative_to(ZIEL).with_suffix("").as_posix() not in s:
            w.unlink()
    for k, png in sorted(s.items()):
        if not png.is_file():
            print("Quelle fehlt:", png.relative_to(ROOT)); continue
        subprocess.run([cwebp, "-quiet", "-lossless", "-z", "9", str(png), "-o", str(ZIEL / (k + ".webp"))], check=True)
        stand[k] = pruefsumme(png)
    (ZIEL / "index.json").write_text(json.dumps(stand, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    print(f"hilfebilder: {len(stand)} Bilder, {sum(w.stat().st_size for w in ZIEL.rglob('*.webp')) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
