#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Baut aus Handbuch (docs/handbuch) und IDE-Hilfe (crates/vc-ide/help) zwei Bücher als PDF und als Markdown:
das Anwenderhandbuch (die Oberfläche) und das VCASM-Entwicklerhandbuch (der Assembler).

Aufruf:  python3 tools/dokumentation_pdf.py <Repo-Ordner> <Ausgabeordner> [--lang de|en] [--buch anwender|entwickler]
         (ohne --buch: beide; --lang en: englische Kapitel aus docs/handbuch/en und crates/vc-ide/help/en, Dateinamen mit -en;
          die Bilder kommen aus docs/handbuch/bilder/en)
Braucht Python 3 mit den Modulen `markdown` und `Pillow` (pip install markdown pillow), `pdfinfo` (poppler) und einen Chromium-Browser fuer den PDF-Druck
(Standard: Microsoft Edge auf macOS; anderer Browser ueber die Umgebungsvariable VC_PDF_BROWSER).
Ergebnis: VintageCoder-Anwenderhandbuch.pdf, VintageCoder-VCASM-Entwicklerhandbuch.pdf, markdown-anwenderhandbuch/,
markdown-entwicklerhandbuch/ (plus die HTML-Zwischendateien)."""
import html, io, os, re, subprocess, sys, base64, datetime
import html.parser
import markdown

LANG, BUCH = "de", ""
_args, _it = [], iter(sys.argv[1:])
for _a in _it:
    if _a == "--lang": LANG = next(_it, "de")
    elif _a.startswith("--lang="): LANG = _a.split("=", 1)[1]
    elif _a == "--buch": BUCH = next(_it, "")
    elif _a.startswith("--buch="): BUCH = _a.split("=", 1)[1]
    else: _args.append(_a)
if LANG not in ("de", "en"): sys.exit("--lang: de oder en")
if BUCH not in ("", "anwender", "entwickler"): sys.exit("--buch: anwender oder entwickler")
if len(_args) != 2: sys.exit(__doc__)
REPO = _args[0]
OUT = _args[1]
SUF = "" if LANG == "de" else "-en"
# Texte je Sprache (Deckblatt, Kopfzeilen, Rechtstext); Deutsch ist Quelle
TXT = {
  "de": {"toc": "Inhalt", "glossary": "Glossar", "tip": "Tipp", "caution": "Achtung", "rand": ("Merke", "Kürzel", "Verweis", "Beispiel"), "date": "%d.%m.%Y",
         "hb_title": "VintageCoder – Anwenderhandbuch", "hb_sub": "Anwenderhandbuch der Entwicklungsumgebung", "hb_line": "Von der Ersteinrichtung bis zum Debugger",
         "asm_title": "VCASM – Entwicklerhandbuch", "asm_sub": "Entwicklerhandbuch zum Assembler von VintageCoder", "asm_line": "Einführung und Referenz",
         "version": "Version", "stand": "Stand", "hinweis_b": "Hinweis.",
         "hinweis": "VintageCoder enthält wahrscheinlich noch viele Fehler. Die Dokumentation kann dem Programm vorauseilen oder hinterherhinken.",
         "legal_h": "Lizenz und Haftung",
         "legal": "VintageCoder steht unter der GNU General Public License, Version 3 oder später. Was du mit VintageCoder erzeugst, gehört dir und ist frei nutzbar; die Sprache VCASM und die Dateiformate sind frei; Systemdateien, Vorlagen und Beispiele stehen unter MIT-0 (Einzelheiten: LICENSING.md). Die Software wird ohne jede Gewährleistung bereitgestellt, insbesondere ohne Haftung für Datenverlust oder Schäden an Daten und Hardware. Herkunft und Lizenzen enthaltener Fremdinhalte: THIRD-PARTY-NOTICES.md im Quelltext.",
         "intro": "Einführung", "ref": "Referenz", "asm_first": "Assembler (VCASM) für Einsteiger",
         "hb_md": "Anwenderhandbuch der Entwicklungsumgebung. Version {v}, Stand {d}. Die Software enthält wahrscheinlich noch viele Fehler.",
         "asm_md": "Entwicklerhandbuch: Einführung und Referenz des Assemblers von VintageCoder. Version {v}, Stand {d}.",
         "asm_start": "Aufbau und Adressierungsarten", "anderes_buch": " (Anwenderhandbuch)", "s": "S."},
  "en": {"toc": "Contents", "glossary": "Glossary", "tip": "Tip", "caution": "Caution", "rand": ("Remember", "Shortcut", "See also", "Example"), "date": "%Y-%m-%d",
         "hb_title": "VintageCoder - User manual", "hb_sub": "User manual of the development environment", "hb_line": "From first-run setup to the debugger",
         "asm_title": "VCASM - Developer manual", "asm_sub": "Developer manual for the VintageCoder assembler", "asm_line": "Introduction and reference",
         "version": "Version", "stand": "Date", "hinweis_b": "Note.",
         "hinweis": "VintageCoder probably still contains many errors. The documentation may be ahead of the program or behind it.",
         "legal_h": "License and liability",
         "legal": "VintageCoder is released under the GNU General Public License, version 3 or later. What you create with VintageCoder belongs to you and is free to use; the VCASM language and the file formats are free; system files, templates and examples are under MIT-0 (details: LICENSING.md). The software is provided without any warranty, in particular without liability for loss of data or damage to data and hardware. Origin and licenses of included third-party content: THIRD-PARTY-NOTICES.md in the source code. The German text is authoritative.",
         "intro": "Introduction", "ref": "Reference", "asm_first": "Assembler (VCASM) for beginners",
         "hb_md": "User manual of the development environment. Version {v}, date {d}. The software probably still contains many errors.",
         "asm_md": "Developer manual: introduction and reference of the VintageCoder assembler. Version {v}, date {d}.",
         "asm_start": "Structure and addressing modes", "anderes_buch": " (user manual)", "s": "p."},
}[LANG]
EDGE = os.environ.get("VC_PDF_BROWSER", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge")
HB = os.path.join(REPO, "docs/handbuch")
HELP = os.path.join(REPO, "crates/vc-ide/help") if LANG == "de" else os.path.join(REPO, "crates/vc-ide/help/en")
HBL = HB if LANG == "de" else os.path.join(HB, "en")  # Kapitel und Glossar der Sprache
BILDER = os.path.join(HB, "bilder") if LANG == "de" else os.path.join(HB, "bilder", "en")  # Bildschirmfotos je Sprache
VERSION = re.search(r'^version = "([^"]+)"', open(os.path.join(REPO, "Cargo.toml")).read(), re.M).group(1)
STAND = datetime.date.today().strftime(TXT["date"])

CSS = """
@page { size: A4; margin: 22mm 18mm 22mm 18mm;
  @bottom-center { content: counter(page); font: 9pt 'Helvetica Neue', Arial, sans-serif; color: #667; }
  @bottom-left { content: "__DOCTITLE__"; font: 9pt 'Helvetica Neue', Arial, sans-serif; color: #889; }
}
@page :first { @bottom-center { content: none; } @bottom-left { content: none; } margin: 0; }
html { font: 10.2pt/1.5 'Helvetica Neue', Arial, sans-serif; color: #1b2230; }
body { margin: 0; }
h1, h2, h3, h4 { font-family: 'Helvetica Neue', Arial, sans-serif; color: #0b3a66; line-height: 1.25; }
h1 { font-size: 22pt; margin: 0 0 6mm; padding-bottom: 2mm; border-bottom: 2px solid #0a63b5; }
h2 { font-size: 15pt; margin: 8mm 0 3mm; break-after: avoid; }
h3 { font-size: 12pt; margin: 6mm 0 2mm; break-after: avoid; }
h4 { font-size: 10.5pt; margin: 4mm 0 1mm; break-after: avoid; }
section.kap { break-before: page; }
p { margin: 0 0 3mm; orphans: 3; widows: 3; }
code { font: 9pt Menlo, 'SF Mono', Consolas, monospace; background: #eef2f8; padding: 0 2px; border-radius: 2px; }
pre { font: 8.4pt/1.4 Menlo, 'SF Mono', Consolas, monospace; background: #f3f5f9; border: 1px solid #d5dbe6; border-left: 3px solid #0a63b5;
  padding: 2.5mm 3mm; margin: 0 0 4mm; white-space: pre-wrap; word-break: break-word; break-inside: avoid; }
pre code { background: none; padding: 0; font: inherit; }
table { border-collapse: collapse; width: 100%; margin: 0 0 4mm; font-size: 9pt; break-inside: auto; }
th, td { border: 1px solid #ccd3e0; padding: 1.4mm 2mm; text-align: left; vertical-align: top; }
th { background: #e6eef8; color: #0b3a66; }
table.matrix { table-layout: fixed; font-size: 6.6pt; }
table.matrix th, table.matrix td { padding: 0.7mm 0.5mm; overflow-wrap: anywhere; }
table.matrix code { font-size: 6.4pt; padding: 0; }
tr { break-inside: avoid; }
blockquote { margin: 0 0 4mm; padding: 2mm 4mm; background: #eef5fd; border-left: 4px solid #0a63b5; break-inside: avoid; }
blockquote p:last-child { margin-bottom: 0; }
blockquote.tipp { background: #e8f6ee; border-color: #0b7a43; }
blockquote.achtung { background: #fdf1dc; border-color: #c07a00; }
figure { margin: 0 0 5mm; text-align: center; break-inside: avoid; }
figure img { max-width: 100%; max-height: 120mm; border: 1px solid #ccd3e0; }
figcaption { font-size: 8.8pt; color: #566074; margin-top: 1.5mm; }
a { color: #0a63b5; text-decoration: none; }
ul, ol { margin: 0 0 3mm; padding-left: 6mm; }
li { margin-bottom: 1mm; }
.cover { height: 297mm; box-sizing: border-box; padding: 55mm 25mm 25mm; background: #0d1b2e; color: #fff; break-after: page; position: relative; }
.cover .logo { height: 34mm; margin-bottom: 14mm; }
.cover h1 { color: #fff; font-size: 34pt; border: 0; margin: 0 0 4mm; }
.cover .sub { font-size: 15pt; color: #9fc4ea; margin: 0 0 18mm; }
.cover .meta { font-size: 10.5pt; color: #c8d6e8; line-height: 1.7; }
.cover .hinweis { position: absolute; left: 25mm; right: 25mm; bottom: 22mm; border: 1px solid #c07a00; background: #2a2110; color: #f5d28a; padding: 4mm 5mm; font-size: 9.5pt; }
.cover .bar { position: absolute; left: 0; right: 0; bottom: 0; height: 5mm; background: linear-gradient(90deg,#c0263f 0 20%,#e8a000 0 40%,#2ba84a 0 60%,#0a63b5 0 80%,#7b38c2 0); }
.toc h1 { border: 0; }
.toc ol { list-style: none; padding: 0; counter-reset: x; }
.toc li { margin: 0 0 0.9mm; font-size: 10pt; }
.toc li a { display: flex; align-items: baseline; }
.toc li a .punkte { flex: 1; border-bottom: 1px dotted #b8c2d4; margin: 0 2mm; }
.toc li a .seite { min-width: 7mm; text-align: right; font-variant-numeric: tabular-nums; }
.seitenzahl { color: #566074; white-space: nowrap; }

.toc .grp { margin-top: 2.6mm; font-weight: bold; color: #0b3a66; }
.legal { font-size: 9pt; color: #566074; }
/* Randnotiz: Spalte rechts neben dem Absatz, auf den sie sich bezieht; beides bleibt auf einer Seite */
.mitrand { display: grid; grid-template-columns: minmax(0, 1fr) 40mm; column-gap: 6mm; align-items: start; break-inside: avoid; }
.mitrand > div > :last-child { margin-bottom: 3mm; }
aside.rand { font-size: 8.4pt; line-height: 1.4; color: #47536a; border-top: 2px solid #0a63b5; padding-top: 1.2mm; margin: 0.6mm 0 3mm; }
aside.rand p { margin: 0; }
aside.rand strong:first-child { display: block; color: #0b3a66; }
aside.rand code { font-size: 7.4pt; overflow-wrap: anywhere; }
/* Seitenumbruch: nie im Absatz oder Listenpunkt, nie direkt nach Überschrift oder Einleitung (Prüfung: tools/check_umbruch.py) */
h1, h2, h3, h4 { break-after: avoid; break-inside: avoid; }
p, li, dt, dd { break-inside: avoid; }
p:has(+ pre), p:has(+ table), p:has(+ ul), p:has(+ ol), p:has(+ figure), p:has(+ blockquote) { break-after: avoid; }
ul:has(+ pre) > li:last-child, ol:has(+ pre) > li:last-child, ul:has(+ table) > li:last-child, ol:has(+ table) > li:last-child { break-after: avoid; }
table.kurz { break-inside: avoid; }
tbody tr:nth-child(-n+2):not(:last-child), tbody tr:nth-last-child(2) { break-after: avoid; }
thead { break-after: avoid; }
div.halt { break-inside: avoid; }
"""

LOGO = os.path.join(REPO, "installer/macos/VintageCoder-1024.png")
NAME_ANWENDER = "VintageCoder-Anwenderhandbuch" + SUF
NAME_ENTWICKLER = "VintageCoder-VCASM-Entwicklerhandbuch" + SUF


def b64(path):
    with open(path, "rb") as f:
        return "data:image/png;base64," + base64.b64encode(f.read()).decode()


# Nur für den Druck: von Dialogen und Details zeigen die Bücher den Ausschnitt (links, oben, rechts, unten in Bildpunkten), damit die Schrift
# lesbar bleibt. Die Dateien selbst bleiben unverändert. Nach einer Neuaufnahme in anderer Größe oder Lage hier nachziehen.
AUSSCHNITT = {
    "neues-projekt-dialog": (170, 190, 1430, 820), "befehlspalette": (440, 60, 1160, 760), "datei-neu-dialog": (560, 300, 1040, 640),
    "datei-umbenennen-dialog": (560, 340, 1040, 600), "basic-umwandeln-dialog": (180, 220, 1420, 710), "disk-neu": (560, 265, 1040, 655),
    "grafik-exportieren": (190, 100, 1410, 830), "feedback-dialog": (490, 215, 1110, 715), "debug-haltepunkt-gutter": (260, 780, 1000, 975),
    "bauen-knopf": (0, 0, 188, 56),
}


def bild_daten(bid):
    """Bild als Data-URL und, bei einem Ausschnitt, seine Druckbreite als style-Attribut."""
    p = os.path.join(BILDER, bid + ".png")
    if bid not in AUSSCHNITT:
        return b64(p), ""
    from PIL import Image
    l, o, r, u = AUSSCHNITT[bid]
    with Image.open(p) as im:
        if r > im.width or u > im.height:
            sys.exit(f"Ausschnitt passt nicht mehr zum Bild {bid} ({im.width}x{im.height})")
        puffer = io.BytesIO()
        im.crop((l, o, r, u)).save(puffer, "PNG")
    breite = min(174.0, (r - l) * (0.265 if bid == "bauen-knopf" else 0.2), 120.0 * (r - l) / (u - o))
    return "data:image/png;base64," + base64.b64encode(puffer.getvalue()).decode(), f' style="width:{breite:.0f}mm"'


def split_front(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    fm = {}
    for line in m.group(1).splitlines():
        if ":" in line:
            k, v = line.split(":", 1)
            fm[k.strip()] = v.strip()
    return fm, text[m.end():]


class _Oberste(html.parser.HTMLParser):
    """Grenzen der obersten Elemente eines HTML-Stücks."""
    LEER = {"img", "br", "hr", "input", "meta"}

    def __init__(self, text):
        super().__init__(convert_charrefs=False)
        self.text, self.tiefe, self.teile, self.start = text, 0, [], None
        self.zeilen = [0] + [m.end() for m in re.finditer("\n", text)]
        self.feed(text)

    def _pos(self):
        z, s = self.getpos()
        return self.zeilen[z - 1] + s

    def handle_starttag(self, tag, attrs):
        if self.tiefe == 0:
            self.start = (tag, self._pos())
        if tag not in self.LEER:
            self.tiefe += 1
        elif self.tiefe == 0:
            self.teile.append((tag, self.start[1], self._pos() + len(self.get_starttag_text())))

    def handle_startendtag(self, tag, attrs):
        if self.tiefe == 0:
            self.teile.append((tag, self._pos(), self._pos() + len(self.get_starttag_text())))

    def handle_endtag(self, tag):
        if tag in self.LEER:
            return
        self.tiefe -= 1
        if self.tiefe == 0:
            self.teile.append((self.start[0], self.start[1], self.text.index(">", self._pos()) + 1))


def zusammenhalten(body):
    """Überschrift bzw. Einleitungssatz und das Folgende in einen Kasten, der nicht umbrochen wird (nur kurze Blöcke)."""
    el = [(tag, body[a:b]) for tag, a, b in _Oberste(body).teile]
    ueber = {"h1", "h2", "h3", "h4"}

    def absatz(i):
        return i < len(el) and (el[i][0] == "p" or el[i][1].startswith('<div class="mitrand"><div><p>'))

    def klein(i):
        if i >= len(el):
            return False
        tag, t = el[i]
        if tag == "table":
            return t.count("<tr>") <= 16
        if tag in ("ul", "ol"):
            return t.count("<li>") <= 10 and len(t) < 1800
        if tag == "pre":
            return t.count("\n") <= 45
        return tag in ("figure", "blockquote") or (tag in ("p", "div") and len(t) < 900)

    def punkte_oben(t):
        """Anfänge der Punkte der obersten Ebene einer Liste."""
        tiefe, res = 0, []
        for m in re.finditer(r"<(/?)(ul|ol|li)\b[^>]*>", t):
            if m.group(2) == "li":
                if not m.group(1) and tiefe == 1:
                    res.append(m.start())
            else:
                tiefe += -1 if m.group(1) else 1
        return res

    def ab_nummer(art, t, n):
        """Öffnendes Tag für den Rest einer Liste ab ihrem n-ten Punkt (n ab 0)."""
        if art != "ol":
            return "<ul>"
        m = re.match(r'<ol[^>]*?start="(\d+)"', t)
        return '<ol start="%d">' % ((int(m.group(1)) if m else 1) + n)

    def liste_teilen(i):
        """Endet eine Liste mit einem Einleitungssatz vor Tabelle oder Code, wird ihr letzter Punkt abgetrennt, damit er mitwandert."""
        tag, t = el[i]
        if tag not in ("ul", "ol") or i + 1 >= len(el) or el[i + 1][0] not in ("table", "pre") or not t.rstrip().endswith(":</li>\n</%s>" % tag):
            return
        punkte = punkte_oben(t)
        if len(punkte) < 2:
            return
        k = punkte[-1]
        el[i:i + 1] = [(tag, t[:k] + "</%s>" % tag), (tag, "%s\n%s" % (ab_nummer(tag, t, len(punkte) - 1), t[k:]))]

    i = 0
    while i < len(el):
        liste_teilen(i)
        i += 1

    out, i = [], 0
    while i < len(el):
        tag, t = el[i]
        j = i
        if tag in ueber:
            while True:
                while j < len(el) and el[j][0] in ueber:
                    j += 1
                absaetze = 0
                while absaetze < 3 and klein(j) and absatz(j):
                    j, absaetze = j + 1, absaetze + 1
                if not (j < len(el) and el[j][0] in ueber and absaetze <= 1):
                    break
            if j < len(el) and el[j][0] in ("ul", "ol") and not klein(j) and absaetze <= 1:
                # lange Liste nach einer Überschrift: die ersten zwei Punkte abtrennen und mit ihr zusammenhalten
                art, lt = el[j]
                punkte = punkte_oben(lt)
                if len(punkte) > 3:
                    kopf = ab_nummer(art, lt, 0)[:-1] + ' style="margin-bottom:0">'
                    el[j:j + 1] = [(art, '%s\n%s</%s>' % (kopf, lt[punkte[0]:punkte[2]], art)), (art, "%s\n%s" % (ab_nummer(art, lt, 2), lt[punkte[2]:]))]
                    j += 1
            elif j < len(el) and not absatz(j) and (klein(j) or (el[j][0] == "table" and absaetze <= 1 and el[j][1].count("<tr>") <= 24)):
                j += 1
                if el[j - 1][0] == "pre" and el[j - 1][1].count("\n") <= 3 and absatz(j) and klein(j):
                    j += 1
                    if el[j - 1][1].rstrip().endswith(":</p>") and klein(j):
                        j += 1
                if el[j - 1][0] in ("ul", "ol") and klein(j) and el[j][0] in ("pre", "table"):
                    j += 1
        elif (tag == "p" and t.rstrip().endswith(":</p>") and (klein(i + 1) or (i + 1 < len(el) and el[i + 1][0] == "table" and el[i + 1][1].count("<tr>") <= 24))) or (tag in ("ul", "ol") and t.rstrip().endswith(":</li>\n</%s>" % tag) and klein(i + 1)):
            j = i + 2
        if j > i + 1:
            out.append('<div class="halt">' + "\n".join(x for _, x in el[i:j]) + "</div>")
            i = j
        else:
            out.append(t)
            i += 1
    # der letzte kurze Abschnitt eines Kapitels („Wie geht es weiter?“) nimmt das Ende des vorigen mit, sonst steht er allein auf einer Seite
    for k in range(len(out) - 1, max(len(out) - 3, 0), -1):
        if re.match(r'(<div class="halt">)?<h2', out[k]) and len("".join(out[k:])) < 900:
            vor = out[k - 1]
            punkte = punkte_oben(vor) if vor.startswith(("<ul", "<ol")) else []
            if len(punkte) > 3:
                art = vor[1:3]
                out[k - 1:k] = [vor[:punkte[-2]] + "</%s>" % art]
                out[k:] = ['<div class="halt">%s\n%s\n%s</div>' % (ab_nummer(art, vor, len(punkte) - 2), vor[punkte[-2]:], "\n".join(out[k:]))]
            elif len(vor) < 3000:
                out[k - 1:] = ['<div class="halt">' + "\n".join(out[k - 1:]) + "</div>"]
            break
    # ein kurzer Schlusssatz nimmt den Block davor mit, statt allein auf einer neuen Seite zu stehen
    if len(out) > 2 and out[-1].startswith("<p>") and len(out[-1]) < 400 and len(out[-2]) < 2500 and not out[-2].startswith("<table"):
        out[-2:] = ['<div class="halt">' + out[-2] + "\n" + out[-1] + "</div>"]
    return "\n".join(out)


def randnotizen(body):
    """Zitatblock, der mit einem Randnotiz-Kennwort beginnt, in die Randspalte neben das vorangehende Element (Absatz oder Liste) setzen."""
    kennwort = re.compile(r"<blockquote>\s*<p><strong>(?:%s):</strong>" % "|".join(map(re.escape, TXT["rand"])))
    el = [(tag, body[a:b]) for tag, a, b in _Oberste(body).teile]
    out = []
    for tag, t in el:
        if tag == "blockquote" and kennwort.match(t):
            if not out or out[-1][0] not in ("p", "ul", "ol"):
                sys.exit("Randnotiz ohne Absatz oder Liste davor: " + re.sub(r"<[^>]+>", "", t).strip()[:80])
            _, vor = out.pop()
            note = t[len("<blockquote>"):-len("</blockquote>")].strip()
            out.append(("rand", f'<div class="mitrand"><div>{vor}</div><aside class="rand">{note}</aside></div>'))
        else:
            out.append((tag, t))
    return "\n".join(t for _, t in out)


ZAUN = re.compile(r"^([ \t]*)(`{3,}|~{3,})[ \t]*([\w+-]*)[^\n]*$")
PUNKT = re.compile(r"^[ \t]*(?:[-*+]|\d+\.)[ \t]+")


def vorbereiten(md_text):
    """Quelltext so umformen, dass python-markdown ihn wie CommonMark liest. Codeblöcke werden herausgenommen und durch Marken ersetzt
    (Zusatzwörter wie ```asm fehler und eingerückte Zäune in Listen versteht fenced_code nicht). Rückgabe: Text, Codeblöcke."""
    zeilen, bloecke, aus, i = md_text.split("\n"), [], [], 0
    liste = False
    while i < len(zeilen):
        z = zeilen[i]
        m = ZAUN.match(z)
        if m:
            einzug, zaun, sprache = len(m.group(1)), m.group(2), m.group(3)
            code, i = [], i + 1
            while i < len(zeilen) and not re.match(r"^[ \t]*%s%s*[ \t]*$" % (re.escape(zaun), zaun[0]), zeilen[i]):
                code.append(zeilen[i][min(einzug, len(zeilen[i]) - len(zeilen[i].lstrip(" "))):])
                i += 1
            if i >= len(zeilen):
                sys.exit("Codezaun nicht geschlossen: " + z)
            i += 1
            tiefe = 4 * ((einzug + 3) // 4) if liste else 0
            if not tiefe:
                liste = False
            klasse = f' class="language-{sprache}"' if sprache else ""
            bloecke.append(f"<pre><code{klasse}>{html.escape(chr(10).join(code), quote=False)}\n</code></pre>")
            aus += ["", " " * tiefe + f"VCCODE{len(bloecke) - 1}VCCODE", ""]
            continue
        einzug = len(z) - len(z.lstrip(" "))
        punkt = PUNKT.match(z)
        vor = aus[-1] if aus else ""
        if punkt and einzug == 0:
            if not liste and vor.strip():
                aus.append("")  # Liste direkt nach einem Absatz
            liste = True
        elif z.strip() and einzug == 0 and not vor.strip():
            liste = False
        elif z.startswith(("|", "#")):
            liste = False
        if liste and einzug and z.strip():
            z = " " * (4 * ((einzug + 3) // 4)) + z.lstrip(" ")  # Unterlisten und Fortsetzungen brauchen vier Leerzeichen
        # zwei Kästen hintereinander nicht verschmelzen
        if z.startswith(">") and not vor.strip():
            k = len(aus) - 1
            while k >= 0 and not aus[k].strip():
                k -= 1
            if k >= 0 and aus[k].startswith(">"):
                aus += ["<!-- -->", ""]
        aus.append(z)
        i += 1
    # spitze Klammern im Fließtext (etwa <Name>) sind Text, kein HTML
    teile = re.split(r"((?<!`)(`+)(?!`)(?:(?!\n[ \t]*\n).)+?(?<!`)\2(?!`))", "\n".join(aus), flags=re.S)
    text = "".join(t if i % 3 == 1 else re.sub(r"<(?=[^\s!=<>0-9-])(?!https?:)", "&lt;", t) for i, t in enumerate(teile) if i % 3 != 2)
    return text, bloecke


def pruefe_html(md_text, body, quelle):
    """Abbruch, wenn beim Umwandeln etwas verloren ging oder Markdown stehen blieb."""
    ohne_code = re.sub(r"(?ms)^[ \t]*(```|~~~).*?^[ \t]*\1[ \t]*$", "", md_text)
    soll, ist = len(re.findall(r"(?m)^#{1,4} ", ohne_code)), len(re.findall(r"<h[1-4][ >]", body))
    if soll != ist:
        sys.exit(f"{quelle}: {soll} Überschriften in der Quelle, {ist} im HTML")
    if "&lt;figure" in body or "&lt;img" in body:
        sys.exit(f"{quelle}: Bild als Text im HTML")
    p = _Oberste(body)
    if p.tiefe:
        sys.exit(f"{quelle}: HTML nicht geschlossen")
    text = re.sub(r"(?s)<pre>.*?</pre>|<code>.*?</code>|<[^>]+>", " ", body)
    m = re.search(r"```|VCCODE|\|\s*:?---|\]\(|\*\*|(?m:^\s*##)", text)
    if m:
        sys.exit(f"{quelle}: Markdown blieb als Text stehen: {text[max(0, m.start() - 80):m.start() + 80]!r}")


def render(md_text, prefix, known, imgdir=None, quelle=""):
    """Markdown -> HTML. known: Menge der Abschnitts-IDs mit Anker; prefix kennzeichnet den Quelltyp."""
    original = md_text
    md_text, bloecke = vorbereiten(md_text)  # vor dem Einsetzen der Bilder, damit deren HTML unberührt bleibt
    # Bilder: ![alt](bild:id "Unterschrift")
    def img(m):
        alt, bid, cap = m.group(1), m.group(2), m.group(3) or alt
        p = os.path.join(BILDER, bid + ".png")
        if not os.path.exists(p):
            return ""
        daten, stil = bild_daten(bid)
        return f'\n\n<figure><img src="{daten}"{stil} alt="{html.escape(alt)}"><figcaption>{html.escape(cap)}</figcaption></figure>\n\n'
    md_text = re.sub(r'!\[([^\]]*)\]\(bild:([a-z0-9-]+)(?: "([^"]*)")?\)', img, md_text)

    # Verweise: kapitel:/help:/hilfe: -> Anker, sonst reiner Text
    def link(m):
        text, kind, target = m.group(1), m.group(2), m.group(3)
        key = f"{'k' if kind == 'kapitel' else 'h'}-{target}"
        if key in known:
            return f"[{text}](#{key})"
        if kind == "kapitel" and "k-glossar" not in known:  # Entwicklerhandbuch: das Kapitel steht im anderen Buch
            return text + TXT["anderes_buch"]
        return text
    md_text = re.sub(r'\[([^\]]+)\]\((kapitel|help|hilfe):([a-z0-9-]+)\)', link, md_text)
    if "k-glossar" in known:  # die Hilfe der IDE hat kein Glossar, deshalb steht im Quelltext kein Verweis
        md_text = re.sub(r"[Gg]lossa(?:r|ry)(?= (?:am Ende des Anwenderhandbuchs|at the end of the user manual))", r"[\g<0>](#k-glossar)", md_text)
    body = markdown.markdown(md_text, extensions=["tables", "sane_lists"])
    for nr, block in enumerate(bloecke):
        marke = f"<p>VCCODE{nr}VCCODE</p>"
        if marke not in body:
            sys.exit(f"{quelle}: Codeblock {nr + 1} ließ sich nicht einsetzen")
        body = body.replace(marke, block)
    body = body.replace("<!-- -->\n", "")
    pruefe_html(original, body, quelle)
    # sehr breite Tabellen (Opcode-Matrizen) dürfen die Seite nicht sprengen, sonst verkleinert der Browser das ganze Buch
    body = re.sub(r"<table>(?=\s*<thead>\s*<tr>(?:\s*<th[^>]*>(?:(?!</th>).)*</th>){12})", '<table class="matrix">', body, flags=re.S)
    # kurze Tabellen (bis 16 Zeilen) bleiben auf einer Seite
    body = re.sub(r"<table>(.*?)</table>", lambda m: ('<table class="kurz">' if m.group(1).count("<tr>") <= 16 else "<table>") + m.group(1) + "</table>", body, flags=re.S)
    # Hinweisarten
    body = re.sub(r'<blockquote>\s*<p><strong>(%s)' % TXT["tip"], r'<blockquote class="tipp"><p><strong>\1', body)
    body = re.sub(r'<blockquote>\s*<p><strong>(%s)' % TXT["caution"], r'<blockquote class="achtung"><p><strong>\1', body)
    return zusammenhalten(randnotizen(body))


def cover(title, sub, lines):
    meta = "<br>".join(lines)
    return f"""<div class="cover"><img class="logo" src="{b64(LOGO)}"><h1>{html.escape(title)}</h1>
<p class="sub">{html.escape(sub)}</p><p class="meta">{meta}</p>
<div class="hinweis"><b>{html.escape(TXT["hinweis_b"])}</b> {html.escape(TXT["hinweis"])}</div>
<div class="bar"></div></div>"""


def page(title, parts):
    return f"""<!doctype html><html lang="{LANG}"><head><meta charset="utf-8"><title>{html.escape(title)}</title>
<style>{CSS.replace("__DOCTITLE__", title.replace('"', "'"))}</style></head><body>{''.join(parts)}</body></html>"""


def toc(entries):
    out = ['<section class="toc"><h1>' + TXT['toc'] + '</h1><ol>']
    for kind, anchor, title in entries:
        if kind == "grp":
            out.append(f'<li class="grp">{html.escape(title)}</li>')
        else:
            out.append(f'<li><a href="#{anchor}"><span>{html.escape(title)}</span><span class="punkte"></span><span class="seite" data-anker="{anchor}"></span></a></li>')
    out.append("</ol></section>")
    return "".join(out)


def pdf(htmlfile, pdffile):
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--no-pdf-header-footer", "--no-sandbox", "--generate-pdf-document-outline",
                    f"--print-to-pdf={pdffile}", "file://" + htmlfile],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=300)


def seitenzahlen(doc, pdffile):
    """Seiten der Anker aus der ersten PDF ablesen und ins Inhaltsverzeichnis und Stichwortverzeichnis schreiben."""
    aus = subprocess.run(["pdfinfo", "-dests", pdffile], check=True, capture_output=True, text=True).stdout
    seiten = {m.group(2): m.group(1) for m in re.finditer(r'(?m)^\s*(\d+)\s+\[.*?\]\s+"([^"]+)"', aus)}

    def toc_zahl(m):
        if m.group(1) not in seiten:
            sys.exit("Keine Seite für den Anker " + m.group(1))
        return f'<span class="seite" data-anker="{m.group(1)}">{seiten[m.group(1)]}</span>'
    doc = re.sub(r'<span class="seite" data-anker="([^"]+)"></span>', toc_zahl, doc)

    def index(m):
        return re.sub(r'<a href="#([^"]+)">(.*?)</a>', lambda a: a.group(0) + (f' <span class="seitenzahl">({TXT["s"]} {seiten[a.group(1)]})</span>' if a.group(1) in seiten else ""), m.group(0), flags=re.S)
    return re.sub(r'(?s)<section class="kap" id="k-stichwoerter">.*?</section>', index, doc)


def chapters():
    res = []
    d = os.path.join(HBL, "kapitel")
    for fn in sorted(os.listdir(d)):
        if not fn.endswith(".md"):
            continue
        fm, body = split_front(open(os.path.join(d, fn), encoding="utf-8").read())
        res.append((fm.get("id", fn[:-3]), fm, body))
    return res


def numbered(body, nr):
    """Kapitelnummer vor die Hauptüberschrift."""
    return re.sub(r"(?m)^# ", f"# {nr}  ", body, count=1)


def build_ide():
    chs = chapters()
    known = {f"k-{cid}" for cid, _, _ in chs} | {"k-glossar"}
    parts = [cover("VintageCoder", TXT["hb_sub"],
                   [f"{TXT['version']} {VERSION}", f"{TXT['stand']} {STAND}", TXT["hb_line"], "https://vintagecoder.drueeke.de"])]
    entries, secs, teil = [], [], ""
    for cid, fm, body in chs:
        title = fm.get("titel") or re.search(r"^# (.+)$", body, re.M).group(1)
        nr = 1 + [c for c, _, _ in chs].index(cid)
        if fm.get("teil") and fm["teil"] != teil:
            teil = fm["teil"]
            entries.append(("grp", "", teil))
        entries.append(("kap", f"k-{cid}", f"{nr}  {title}"))
        secs.append(f'<section class="kap" id="k-{cid}">{render(numbered(body, nr), "k", known, quelle=cid)}</section>')
    gl = open(os.path.join(HBL, "GLOSSAR.md"), encoding="utf-8").read()
    fm, glbody = split_front(gl)
    entries.append(("kap", "k-glossar", TXT["glossary"]))
    secs.append(f'<section class="kap" id="k-glossar">{render(glbody, "k", known, quelle="GLOSSAR")}</section>')
    entries.append(("kap", "legal", TXT["legal_h"]))
    parts.append(toc(entries))
    parts += secs
    parts.append('<section class="kap legal" id="legal"><h2>%s</h2><p>%s</p></section>' % (html.escape(TXT["legal_h"]), html.escape(TXT["legal"])))
    return TXT["hb_title"], page(TXT["hb_title"], parts)


ASM_IDS = ["asm-conventions", "assembler", "asm-lexis", "asm-expr", "asm-directives", "asm-text", "asm-macros", "asm-library", "cartridges", "asm-media", "asm-cpu-basics", "asm-op-6502", "asm-op-illegal", "asm-op-45gs02", "asm-op-matrix", "asm-errors", "asm-cli", "asm-glossary", "asm-index"]


def asm_seite(pid):
    """Titel und Text einer Referenzseite; Verzeichnistitel und Kapitelüberschrift sind immer gleich."""
    text = open(os.path.join(HELP, pid + ".md"), encoding="utf-8").read()
    titel = re.search(r"(?m)^# (.+)$", text).group(1)
    neu = TXT["asm_start"] if pid == "assembler" else re.sub(r"^Assembler: (.)", lambda m: m.group(1).upper(), titel)
    return neu, text.replace("# " + titel, "# " + neu, 1)



def build_asm():
    chs = {cid: (fm, body) for cid, fm, body in chapters()}
    known = {"k-assembler"} | {f"h-{pid}" for pid in ASM_IDS}
    parts = [cover("VCASM", TXT["asm_sub"],
                   [f"{TXT['version']} {VERSION}", f"{TXT['stand']} {STAND}", TXT["asm_line"], "6502, 6510, 8502, 7501, Sally, 45GS02", "https://vintagecoder.drueeke.de"])]
    entries, secs = [], []
    fm, body = chs["assembler"]
    entries.append(("grp", "", TXT["intro"]))
    entries.append(("kap", "k-assembler", TXT["asm_first"]))
    secs.append(f'<section class="kap" id="k-assembler">{render(body, "k", known, quelle="assembler")}</section>')
    entries.append(("grp", "", TXT["ref"]))
    for pid in ASM_IDS:
        ptitle, text = asm_seite(pid)
        entries.append(("kap", f"h-{pid}", ptitle))
        secs.append(f'<section class="kap" id="h-{pid}">{render(text, "h", known, quelle=pid)}</section>')
    entries.append(("kap", "legal", TXT["legal_h"]))
    parts.append(toc(entries))
    parts += secs
    parts.append('<section class="kap legal" id="legal"><h2>%s</h2><p>%s</p></section>' % (html.escape(TXT["legal_h"]), html.escape(TXT["legal"])))
    return TXT["asm_title"], page(TXT["asm_title"], parts)


def md_convert(text, known, with_images):
    """Handbuch-Markdown -> Standard-Markdown mit Anker-Verweisen und relativen Bildern."""
    used = []
    text = re.sub(r"(?m)^<!-- Bild offen: [a-z0-9-]+ -->[ \t]*\n(?:[ \t]*\n)?", "", text)   # Anker für offene Bilder (siehe docs/doku-regeln-030.md): weder im PDF noch im Markdown
    def img(m):
        alt, bid, cap = m.group(1), m.group(2), m.group(3) or m.group(1)
        if not os.path.exists(os.path.join(BILDER, bid + ".png")):
            return ""
        used.append(bid)
        return f"![{cap}](bilder/{bid}.png)"
    text = re.sub(r'!\[([^\]]*)\]\(bild:([a-z0-9-]+)(?: "([^"]*)")?\)', img, text)
    def link(m):
        t, kind, target = m.group(1), m.group(2), m.group(3)
        key = f"{'k' if kind == 'kapitel' else 'h'}-{target}"
        return f"[{t}](#{key})" if key in known else t
    text = re.sub(r'\[([^\]]+)\]\((kapitel|help|hilfe):([a-z0-9-]+)\)', link, text)
    return text, used


def write_md(outdir, name, title, intro, items, known):
    """items: (anker, titel, markdown). Schreibt <name>.md und kopiert benutzte Bilder nach bilder/."""
    import shutil
    os.makedirs(os.path.join(outdir, "bilder"), exist_ok=True)
    out = [f"# {title}\n", intro + "\n", "## " + TXT["toc"] + "\n"]
    for a, t, _ in items:
        out.append(f"- [{t}](#{a})")
    out.append("")
    for a, t, body in items:
        text, used = md_convert(body, known, True)
        for bid in used:
            shutil.copy(os.path.join(BILDER, bid + ".png"), os.path.join(outdir, "bilder", bid + ".png"))
        out.append(f'\n---\n\n<a id="{a}"></a>\n\n{text.strip()}\n')
    open(os.path.join(outdir, name + ".md"), "w", encoding="utf-8").write("\n".join(out))


def md_ide(outdir):
    chs = chapters()
    known = {f"k-{cid}" for cid, _, _ in chs} | {"k-glossar"}
    items = []
    for cid, fm, body in chs:
        title = fm.get("titel") or re.search(r"^# (.+)$", body, re.M).group(1)
        nr = len(items) + 1
        items.append((f"k-{cid}", f"{nr}  {title}", numbered(body, nr)))
    _, glbody = split_front(open(os.path.join(HBL, "GLOSSAR.md"), encoding="utf-8").read())
    items.append(("k-glossar", TXT["glossary"], glbody))
    write_md(outdir, NAME_ANWENDER, TXT["hb_title"], TXT["hb_md"].format(v=VERSION, d=STAND), items, known)


def md_asm(outdir):
    chs = {cid: (fm, body) for cid, fm, body in chapters()}
    known = {"k-assembler"} | {f"h-{pid}" for pid in ASM_IDS}
    items = [("k-assembler", TXT["asm_first"], chs["assembler"][1])]
    for pid in ASM_IDS:
        items.append((f"h-{pid}", *asm_seite(pid)))
    write_md(outdir, NAME_ENTWICKLER, TXT["asm_title"], TXT["asm_md"].format(v=VERSION, d=STAND), items, known)


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    buecher = [("anwender", NAME_ANWENDER, build_ide, md_ide, "markdown-anwenderhandbuch"), ("entwickler", NAME_ENTWICKLER, build_asm, md_asm, "markdown-entwicklerhandbuch")]
    for art, name, bauen, md, ordner in buecher:
        if BUCH and art != BUCH:
            continue
        _, doc = bauen()
        h = os.path.abspath(os.path.join(OUT, name + ".html"))
        p = os.path.abspath(os.path.join(OUT, name + ".pdf"))
        open(h, "w", encoding="utf-8").write(doc)
        pdf(h, p)
        doc = seitenzahlen(doc, p)  # zweiter Durchlauf mit Seitenzahlen
        open(h, "w", encoding="utf-8").write(doc)
        pdf(h, p)
        md(os.path.join(OUT, ordner + SUF))
        print("fertig:", name)
