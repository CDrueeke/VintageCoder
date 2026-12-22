#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Die kodierten Blöcke von `ui/src/lib/ecke.ts` und `ecke.test.ts` bearbeiten.

Aufruf: python3 tools/ecke.py aus   schreibt tools/ecke.klar.json (nicht einchecken, steht in .gitignore)
        python3 tools/ecke.py ein   kodiert die bearbeitete Datei zurück in den Quelltext
Kodierung: JSON (UTF-8), mit einem festen Schlüssel verknüpft (XOR), Base64. Kein Schutz, nur damit man es nicht beim Lesen oder Suchen sieht.
"""
import base64, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KLAR = ROOT / "tools/ecke.klar.json"
SCHLUESSEL = b"vc-6510-raster"
TEILE = {"inhalt": ("ui/src/lib/ecke.ts", "BLOCK"), "pruefung": ("ui/src/lib/ecke.test.ts", "PRUEF")}


def xor(b: bytes) -> bytes:
    return bytes(x ^ SCHLUESSEL[i % len(SCHLUESSEL)] for i, x in enumerate(b))


def muster(name: str) -> re.Pattern:
    return re.compile(r"(const %s = `)([^`]*)(`;)" % name)


def lesen(datei: str, name: str):
    m = muster(name).search((ROOT / datei).read_text(encoding="utf-8"))
    if not m:
        sys.exit(f"{datei}: Block {name} nicht gefunden")
    roh = "".join(m.group(2).split())
    return json.loads(xor(base64.b64decode(roh)).decode("utf-8")) if roh else {}


def schreiben(datei: str, name: str, wert) -> None:
    roh = base64.b64encode(xor(json.dumps(wert, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))).decode("ascii")
    block = "\n" + "\n".join(roh[i:i + 160] for i in range(0, len(roh), 160)) + "\n"
    pfad = ROOT / datei
    text = pfad.read_text(encoding="utf-8")
    neu, n = muster(name).subn(lambda m: m.group(1) + block + m.group(3), text)
    if n != 1:
        sys.exit(f"{datei}: Block {name} nicht gefunden")
    with open(pfad, "w", encoding="utf-8", newline="\n") as f:
        f.write(neu)


def main() -> int:
    befehl = sys.argv[1:2]
    if befehl == ["aus"]:
        KLAR.write_text(json.dumps({k: lesen(*v) for k, v in TEILE.items()}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print(f"geschrieben: {KLAR.relative_to(ROOT)}")
    elif befehl == ["ein"]:
        daten = json.loads(KLAR.read_text(encoding="utf-8"))
        for k, v in TEILE.items():
            schreiben(*v, daten[k])
        print("Blöcke erneuert")
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
