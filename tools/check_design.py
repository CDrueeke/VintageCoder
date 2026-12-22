#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Prüft ui/src gegen DESIGN.md (§11.11, §19, §20): keine festen Schriftgrößen, Eckenradien und Farbwerte, kein `title=`.

Erlaubt sind:
  * Zeilen mit dem Vermerk `design-ok: <Grund>` (bewusste Datenfarben, z. B. Tracker, Speicherplan, Pixelfläche);
  * Eckenradien bis 3 px (Haarlinien, Marken) und relative Schriftgrößen (em);
  * Farbwerte in Variablendefinitionen (`--name: #123456;`), vor allem in app.css;
  * `title=` an Bausteinen (Großbuchstabe: <Dialog title=…>, <Card title=…>);
  * `title=` an Dateinamen und Pfaden (DESIGN §11.11: abgeschnittene Dateinamen) mit dem Vermerk `design-ok`.
Hart verboten (Verstoß) sind in .svelte `<select`, `<input type="number">` (auch als `type={… "number" …}`), `type="checkbox"`, `type="radio"` und `type="range"`
(DESIGN §11.2 bis §11.5: Auswahl, Zahlenfeld, Ankreuzfeld, Schalter, Segment, Slider).
Einzige Ausnahme: `lib/components/Slider.svelte` darf `type="range"` enthalten (der Baustein ist der eine Ort für den Systemregler).
Ebenso verboten (DESIGN §11.4, eine Eingabeform): die Klasse `.pjin` und lokale Neudefinitionen der Eingabe, also in einem `<style>` einer .svelte-Datei eine Regel
mit `.inp` im Selektor, die height, padding, border, background, outline oder box-shadow setzt (Breite, Flex, Schrift und min/max sind erlaubt; Ausnahme mit `design-ok`
in der Regel). Die Grundform steht allein in app.css.
Ebenso verboten (DESIGN §11.6, §11.29): lokale Kastenregeln, also eine Regel in einem `<style>` oder in app.css mit Rahmen (`border: … solid|dashed`), Grund (`background`) und Ecke `--r-card`
(oder 10 bis 14 px). Kästen sind `Kasten.svelte` (Seiten, Seitenspalten, Dialoge) und `.card` (Fläche des Grundgerüsts, auch als zweite Klasse neben einer Layoutklasse); eine bewusste Form
(Kachelknopf, Beispielkarte, Projektkachel, Filterchip, Hinweisband, Überlagerung, DESIGN §11.30) trägt in der Regel den Vermerk `design-ok: <Grund>`.
Codeflächen (Grund `--codebg` mit Rahmen und Ecke `--r-card`: Quelle, Disassembler, Ablage des Debuggers) gibt es nur in `views/DebugView.svelte`, `lib/components/DebugQuelle.svelte` und
`lib/components/DebugDisasm.svelte`, mit Rahmen `1px solid var(--line)` und Ecke `--r-card` (DESIGN §11.29); anderswo ist ein Vermerk `design-ok` nötig.
Ebenso verboten (DESIGN §11.7, eine Tabellenform): die Klassen `.pjt` und `.pjscroll`, lokale Tabellenregeln, also in einem `<style>` einer .svelte-Datei eine Regel mit `table`, `th`, `td` oder `.tbl`
im Selektor, und ein `<table>` ohne Klasse `tbl`. Die Form steht allein in app.css (`.tbl`, Baustein `DataTable.svelte`); bewusste Ausnahmen (Markdown-Artikel, Feldraster eines BASIC-Feldes)
tragen in der Regel bzw. in der Zeile den Vermerk `design-ok`. Die div-Zeilen der Debug-Ablage (`role="table"`) sind keine Tabellenform und nehmen `--zeile-ablage` (22 px, DESIGN §11.29).
Abstände (DESIGN §8.1): `gap`, `row-gap`, `column-gap` und `padding` (auch `padding-left/right/top/bottom`) nehmen in px nur 0, 4, 8, 12 oder 16 (`--s-1` bis `--s-4`) oder `--gap`;
andere Werte sind ein Verstoß (überall in `ui/src`: `app.css`, `lib/components/` und `views/`). Ausnahmen: 1 bis 3 px für kleine Elemente (Marken, Chips, Zähler) in einer Regel mit einer Klasse aus KLEIN_KLASSEN (auch das Element kbd)
und jede Regel mit dem Vermerk `design-ok: <Grund>` (z. B. Platz der Fensterknöpfe). Werte mit var(), calc(), env(), %, em oder inherit werden nicht gerechnet.
Zusätzlich gibt das Skript die Zahl je Art von Systemfeld aus (alle fünf müssen 0 zeigen; DESIGN §20).
Aufruf: python3 tools/check_design.py [Ordner]   (Standard: ui/src). Rückgabe 0 = sauber, 1 = Verstöße.
"""
import re
import sys
from pathlib import Path

AUSGENOMMEN_DATEIEN: set[str] = set()
ENDUNGEN = {".svelte", ".css", ".ts"}
VERMERK = "design-ok"

RE_VAR = re.compile(r"--[\w-]+\s*:[^;{}]*;?")                      # Variablendefinition: Farbwerte darin sind die Rollen selbst
RE_FONT = re.compile(r"font-size\s*:\s*\d[\d.]*px|font-size=\"\d", re.I)       # relative Angaben (em) bleiben erlaubt
RE_RADIUS = re.compile(r"border(?:-[a-z]+)*-radius\s*:\s*[^;}\"']*?(?<![\d.])(?:[4-9]|\d{2,})(?:\.\d+)?px", re.I)   # bis 3 px (Haarlinien, Marken) erlaubt
RE_HEX = re.compile(r"(?<![\w&\"'/\-])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})\b")
RE_FUNC = re.compile(r"\b(?:rgba?|hsla?)\s*\(", re.I)
RE_NAME = re.compile(r"(?:color|background|fill|stroke|border(?:-[a-z]+)*|outline)\s*:\s*(?:white|black|red|green|blue|yellow|orange|gray|grey)\b", re.I)
RE_TITLE = re.compile(r"(?<![\w-])title=")
RE_SYSTEMFELDER = {
    "select": re.compile(r"<select\b"),
    "number": re.compile(r"""type=["']number["']|type=\{[^}]*["']number["']"""),
    "checkbox": re.compile(r"""type=["']checkbox["']"""),
    "radio": re.compile(r"""type=["']radio["']"""),
    "range": re.compile(r"""type=["']range["']"""),
}


RE_PJIN = re.compile(r"\bpjin\b")
RE_PJT = re.compile(r"\b(?:pjt|pjscroll)\b")
RE_TABELLENSEL = re.compile(r"(?<![\w.#-])(?:table|th|td)\b|\.tbl\b")
RE_TABLE_TAG = re.compile(r"<table\b[^>]*>")
RE_STYLE = re.compile(r"<style\b[^>]*>(.*?)</style>", re.S)
RE_REGEL = re.compile(r"([^{}]*)\{([^{}]*)\}")
RE_EIGENSCHAFT = re.compile(r"(?<![-\w])(?:height|padding(?:-[a-z]+)?|border(?:-[a-z]+)*|background(?:-[a-z]+)?|outline(?:-[a-z]+)*|box-shadow)\s*:")

RE_RAHMEN = re.compile(r"(?<![-\w])border\s*:[^;]*\b(?:solid|dashed)\b")
RE_GRUND = re.compile(r"(?<![-\w])background(?:-color)?\s*:")
RE_ECKE_KASTEN = re.compile(r"(?<![-\w])border-radius\s*:\s*(?:var\(--r-card\)|1[0-4]px)")
RE_CODEBG = re.compile(r"background(?:-color)?\s*:\s*var\(--codebg\)")
CODEFLAECHEN = {"views/DebugView.svelte", "lib/components/DebugQuelle.svelte", "lib/components/DebugDisasm.svelte"}

RE_ABSTAND = re.compile(r"(?<![-\w])(gap|row-gap|column-gap|padding(?:-(?:left|right|top|bottom))?)\s*:\s*([^;}]+)")
RE_PX = re.compile(r"(?<![\w.-])(-?\d+(?:\.\d+)?)px\b")
SKALA_PX = {0.0, 4.0, 8.0, 12.0, 16.0}
KLEIN_KLASSEN = {"kbd", "kbdgroup", "vc-pill", "artmarke", "tk-kapitel", "marke", "chip"}   # DESIGN §8.1: 1 bis 3 px nur für kleine Elemente
ABSTAND_NICHT_RECHNEN = re.compile(r"var\(|calc\(|env\(|%|\dem\b|inherit|\$\{")

AUSNAHMEN_FELDER = {("lib/components/Slider.svelte", "range")}
VERBOTEN = {"select": "Auswahl benutzen", "number": "Zahlenfeld benutzen", "checkbox": "Ankreuzfeld oder Switch benutzen", "radio": "Segment kind=\"radio\" benutzen", "range": "Slider benutzen"}


def zeilen_nr(text: str, pos: int) -> int:
    return text.count("\n", 0, pos) + 1


def pruefe(pfad: Path, wurzel: Path) -> list[str]:
    rel = pfad.relative_to(wurzel).as_posix()
    if rel in AUSGENOMMEN_DATEIEN:
        return []
    text = pfad.read_text(encoding="utf-8")
    zeilen = text.split("\n")
    fehler: list[str] = []
    is_ts = pfad.suffix == ".ts"

    def melde(nr: int, was: str) -> None:
        if VERMERK in zeilen[nr - 1]:
            return
        fehler.append(f"{rel}:{nr}: {was}")

    for nr, z in enumerate(zeilen, 1):
        s = RE_VAR.sub("", z)
        if pfad.suffix == ".css" and s.strip().startswith("/*"):
            continue
        if RE_FONT.search(s):
            melde(nr, "feste Schriftgröße (--fs-1 … --fs-5 benutzen)")
        if RE_RADIUS.search(s):
            melde(nr, "fester Eckenradius (--r-sm, --r-ctl, --r-card, --r-pill benutzen)")
        if RE_HEX.search(s) or RE_FUNC.search(s) or RE_NAME.search(s):
            melde(nr, "fester Farbwert (Farbrolle aus app.css benutzen)")
    if pfad.suffix == ".svelte":
        for art, hilfe in VERBOTEN.items():
            if (rel, art) in AUSNAHMEN_FELDER:
                continue
            for nr, z in enumerate(zeilen, 1):
                if RE_SYSTEMFELDER[art].search(z):
                    melde(nr, f"Systemfeld {'<select>' if art == 'select' else 'type=' + chr(34) + art + chr(34)} ist verboten ({hilfe}, DESIGN §11)")
    if pfad.suffix in (".svelte", ".css") and RE_PJIN.search(text):
        for nr, z in enumerate(zeilen, 1):
            if RE_PJIN.search(z):
                melde(nr, "Klasse pjin ist abgeschafft (.inp benutzen, DESIGN §11.4)")
    if pfad.suffix in (".svelte", ".css") and RE_PJT.search(text):
        for nr, z in enumerate(zeilen, 1):
            if RE_PJT.search(z):
                melde(nr, "Klasse pjt/pjscroll ist abgeschafft (.tbl und .tblscroll benutzen, DESIGN §11.7)")
    if pfad.suffix == ".svelte":
        for m in RE_TABLE_TAG.finditer(text):
            if not re.search(r"""class=["'][^"']*\btbl\b""", m.group(0)):
                melde(zeilen_nr(text, m.start()), "<table> ohne Klasse tbl: die eine Tabellenform benutzen (DESIGN §11.7), Ausnahme mit design-ok")
        for st in RE_STYLE.finditer(text):
            for m in RE_REGEL.finditer(st.group(1)):
                if RE_TABELLENSEL.search(m.group(1)) and VERMERK not in m.group(1) + m.group(2) and re.search(r"[\w-]+\s*:", re.sub(r"/\*.*?\*/", "", m.group(2), flags=re.S)):
                    fehler.append(f"{rel}:{zeilen_nr(text, st.start(1) + m.start(2))}: lokale Tabellenregel (table, th, td, .tbl): die Form steht in app.css, DESIGN §11.7; Ausnahme mit design-ok")
        for st in RE_STYLE.finditer(text):
            for m in RE_REGEL.finditer(st.group(1)):
                if re.search(r"\.inp\b", m.group(1)) and RE_EIGENSCHAFT.search(m.group(2)):
                    melde(zeilen_nr(text, st.start(1) + m.start(2)), "lokale Neudefinition der Eingabe (.inp: Höhe, Innenabstand, Rahmen, Grund und Fokus stehen in app.css, DESIGN §11.4)")
    if pfad.suffix in (".svelte", ".css"):
        bloecke = [(st.start(1), st.group(1)) for st in RE_STYLE.finditer(text)] if pfad.suffix == ".svelte" else [(0, text)]
        for start, css in bloecke:
            for m in RE_REGEL.finditer(css):
                kopf, rumpf = m.group(1), m.group(2)
                if VERMERK in rumpf or VERMERK in kopf:
                    continue
                nr = zeilen_nr(text, start + m.start(2))
                if not (RE_RAHMEN.search(rumpf) and RE_GRUND.search(rumpf) and RE_ECKE_KASTEN.search(rumpf)):
                    continue
                if RE_CODEBG.search(rumpf):
                    if rel not in CODEFLAECHEN:
                        fehler.append(f"{rel}:{nr}: Codefläche (--codebg mit Rahmen und Ecke) nur in den Debug-Dateien, DESIGN §11.29")
                    elif not re.search(r"border\s*:\s*1px solid var\(--line\)\s*;", rumpf) or "border-radius: var(--r-card)" not in rumpf:
                        fehler.append(f"{rel}:{nr}: Codefläche mit Rahmen 1px solid var(--line) und Ecke var(--r-card) (DESIGN §11.29)")
                    continue
                fehler.append(f"{rel}:{nr}: lokale Kastenregel (Rahmen, Grund und Ecke): Kasten.svelte oder .card benutzen, eine bewusste Form trägt design-ok (DESIGN §11.6, §11.30)")
    if pfad.suffix in (".svelte", ".css"):
        bloecke = [(st.start(1), st.group(1)) for st in RE_STYLE.finditer(text)] if pfad.suffix == ".svelte" else [(0, text)]
        for start, css in bloecke:
            for m in RE_REGEL.finditer(css):
                kopf, rumpf = m.group(1), m.group(2)
                if VERMERK in rumpf or VERMERK in kopf.split("\n")[-1]:
                    continue   # bewusste Ausnahme mit Grund (z. B. Platz der Fensterknöpfe am Mac); im Kopf zählt nur die Zeile des Selektors, ein Vermerk einer früheren Regel nicht
                klein = any(k in KLEIN_KLASSEN for k in re.findall(r"\.([\w-]+)", kopf)) or bool(re.search(r"(?<![\w.#-])kbd\b", kopf))   # auch das Element kbd
                for d in RE_ABSTAND.finditer(rumpf):
                    wert = d.group(2)
                    if ABSTAND_NICHT_RECHNEN.search(re.sub(r"var\(--(?:s-[1-4]|gap)\)", "", wert)):
                        continue
                    schlecht = [v for v in RE_PX.findall(wert) if float(v) not in SKALA_PX and not (klein and 1 <= float(v) <= 3)]
                    if not schlecht:
                        continue
                    nr = zeilen_nr(text, start + m.start(2) + d.start())
                    meldung = f"{rel}:{nr}: {d.group(1)}: {wert.strip()} liegt außerhalb der Abstandsskala 0 · 4 · 8 · 12 · 16 (--s-1 bis --s-4, --gap); 1 bis 3 px nur für Marken, Chips, Zähler (DESIGN §8.1)"
                    fehler.append(meldung)
    # title= über die ganze Datei, weil Tags über mehrere Zeilen laufen; nur in .svelte
    if not is_ts and pfad.suffix == ".svelte":
        for m in RE_TITLE.finditer(text):
            tag = text.rfind("<", 0, m.start())
            ende = text.rfind(">", 0, m.start())
            if tag < 0 or ende > tag and "{" not in text[ende:m.start()]:
                continue  # nicht im Tag
            mt = re.match(r"<([A-Za-z][\w.:]*)", text[tag:])
            if not mt or mt.group(1)[0].isupper():
                continue  # Baustein-Eigenschaft (<Dialog title=…>)
            melde(zeilen_nr(text, m.start()), "title= statt Tooltip (nur für abgeschnittene Dateinamen mit design-ok)")
    return fehler


def zaehle_systemfelder(wurzel: Path) -> dict[str, list[str]]:
    """Verbliebene Systemfelder je Art: Liste der Fundstellen `Datei:Zeile` (nur Zähler, keine Verstöße)."""
    fund: dict[str, list[str]] = {k: [] for k in RE_SYSTEMFELDER}
    for p in sorted(wurzel.rglob("*.svelte")):
        rel = p.relative_to(wurzel).as_posix()
        for nr, z in enumerate(p.read_text(encoding="utf-8").split("\n"), 1):
            for art, rx in RE_SYSTEMFELDER.items():
                if (rel, art) in AUSNAHMEN_FELDER:
                    continue
                for _ in rx.finditer(z):
                    fund[art].append(f"{rel}:{nr}")
    return fund


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("-")]
    wurzel = Path(args[0] if args else Path(__file__).resolve().parent.parent / "ui" / "src")
    alle: list[str] = []
    n = 0
    for p in sorted(wurzel.rglob("*")):
        if p.suffix in ENDUNGEN and p.is_file() and not p.name.endswith((".test.ts", ".d.ts")):
            n += 1
            alle += pruefe(p, wurzel)
    for f in alle:
        print(f)
    print(f"check_design: {n} Dateien, {len(alle)} Verstöße")
    fund = zaehle_systemfelder(wurzel)
    kurz = ", ".join(f"{art} {len(stellen)}" for art, stellen in fund.items())
    print(f"check_design: verbliebene Systemfelder (select, number, checkbox, radio, range: verboten, 0): {kurz}")
    if "-v" in sys.argv or "--felder" in sys.argv:
        for art, stellen in fund.items():
            for st in stellen:
                print(f"  {art}: {st}")
    return 1 if alle else 0


if __name__ == "__main__":
    sys.exit(main())
