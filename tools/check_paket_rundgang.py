#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Prüft ein gebautes Testpaket: jede im Rundgang genannte Datei des Pakets muss im Paket liegen.
Aufruf: python3 tools/check_paket_rundgang.py <Paketordner>   (Exit 1 bei fehlenden Dateien)

Geprüft werden Namen in `Rückwärts-Hochkommas` aus RUNDGANG*.md, LIESMICH.md und ZUSATZLISTE.md, die zum Paket gehören: Startskripte
(`start-….command`, `_start.sh`), die Rundgang- und Zusatzdateien, Pfade unter `vcc-test/`, `zusatz/`, `beispiele/` und `bilder-…/`.
Alles andere (Befehle, Pfade im Projekt, Menüwege) bleibt unberücksichtigt."""
import os, re, sys

TOP = re.compile(r"^(start[-\w]*\.command|_start\.sh|RUNDGANG[\w.-]*\.md|LIESMICH\.md|ZUSATZLISTE\.md|paket_pruefen\.sh|check_app_start\.py)$")
DIRS = ("vcc-test/", "zusatz/", "beispiele/", "bilder-")

def genannt(text):
    for m in re.finditer(r"`([^`\n]+)`", text):
        t = m.group(1).strip()
        if " " in t or "*" in t or "…" in t or "<" in t: continue
        t = t.rstrip(",.;:")
        if TOP.match(t) or t.startswith(DIRS): yield t

def pruefen(paket):
    fehlt = []
    for name in sorted(os.listdir(paket)):
        if not re.match(r"^(RUNDGANG[\w.-]*\.md|LIESMICH\.md|ZUSATZLISTE\.md)$", name): continue
        with open(os.path.join(paket, name), encoding="utf-8") as f: text = f.read()
        for t in sorted(set(genannt(text))):
            if not os.path.exists(os.path.join(paket, t)): fehlt.append((name, t))
    return fehlt

if __name__ == "__main__":
    if len(sys.argv) != 2 or not os.path.isdir(sys.argv[1]):
        print(__doc__); sys.exit(2)
    f = pruefen(sys.argv[1])
    for name, t in f: print(f"FEHLER: {name} nennt `{t}`, die Datei fehlt im Paket")
    print(f"check_paket_rundgang: {len(f)} fehlende Dateien" if f else "check_paket_rundgang: ok, alle genannten Paketdateien sind vorhanden")
    sys.exit(1 if f else 0)
