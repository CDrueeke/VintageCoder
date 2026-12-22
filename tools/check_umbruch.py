#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Prüft den Seitenumbruch der erzeugten Bücher (nach tools/dokumentation_pdf.py).

Aufruf: python3 tools/check_umbruch.py <Buch>.pdf [weitere …]   (neben jeder PDF liegt die gleichnamige .html; braucht pdftotext)
Meldet: Überschrift ohne wenigstens zwei Zeilen Text darunter auf derselben Seite, Überschrift mit nur der Einleitung am Seitenende (Liste,
Code oder Bild folgen erst auf der nächsten Seite), über zwei Seiten getrennte Absätze und Listenpunkte, Einleitungssatz mit Doppelpunkt am
Seitenende, stehengebliebenes Markdown im Text und fast leere Seiten. Exit 1 bei Funden."""
import html.parser, os, re, subprocess, sys, unicodedata

UEBERSCHRIFT_HOEHE = 13.0   # Zeilenhöhe in Punkt: Überschriften h1 bis h3 liegen darüber, Fließtext (bis 12,1) und Tabellen darunter
KOERPER_ENDE = 782.0   # darunter steht nur noch die Fußzeile (A4, 22 mm Rand), in Punkt

def norm(s):
    return "".join(c for c in unicodedata.normalize("NFKC", s).lower() if c.isalnum())

def einleitungen(doc):
    """(Überschrift, Anfang des ersten Blocks nach der Einleitung) für alle Abschnitte „Überschrift, Absatz, Liste oder Code“."""
    doc = re.sub(r'(?s)<aside class="rand">.*?</aside>|<style>.*?</style>|data:image/[^"]+', "", doc)
    res = []
    for m in re.finditer(r"(?s)<h([234])[^>]*>((?:(?!</h\1>).)*)</h\1>(?:\s|</?div[^>]*>)*<p>(?:(?!</p>).)*</p>(?:\s|</?div[^>]*>)*(?:<h[34][^>]*>(?:(?!</h[34]>).)*</h[34]>(?:\s|</?div[^>]*>)*)?"
                         r"(?:<(?:ul|ol)[^>]*>\s*<li>(?:\s*<p>)?|<pre><code[^>]*>)([^\n<]+)", doc):
        res.append((html.unescape(re.sub(r"<[^>]+>", "", m.group(2))), html.unescape(m.group(3))))
    return res

class Bloecke(html.parser.HTMLParser):
    """Texte von Überschriften, Absätzen und Listenpunkten in Dokumentreihenfolge (ohne Titelblatt und Inhaltsverzeichnis)."""
    def __init__(self):
        super().__init__(); self.out, self.offen, self.aus = [], [], 0
    def handle_starttag(self, tag, attrs):
        klasse = dict(attrs).get("class") or ""
        if tag in ("div", "section") and (self.aus or klasse in ("cover", "toc", "doctitle")): self.aus += 1
        if tag == "style": self.aus += 1
        if not self.aus and tag in ("h1", "h2", "h3", "h4", "p", "li"): self.offen.append([tag, ""])
    def handle_endtag(self, tag):
        if tag in ("div", "section", "style") and self.aus: self.aus -= 1
        if self.offen and self.offen[-1][0] == tag:
            t, text = self.offen.pop(); self.out.append((t, text))
    def handle_data(self, d):
        if not self.aus and self.offen: self.offen[-1][1] += d

def seiten(pdf):
    """Je Seite die Textzeilen des Satzspiegels von oben nach unten."""
    x = subprocess.run(["pdftotext", "-bbox-layout", pdf, "-"], check=True, capture_output=True, text=True).stdout
    res = []
    for p in re.findall(r"<page [^>]*>(.*?)</page>", x, re.S):
        zeilen = []
        for attrs, inner in re.findall(r"<line ([^>]*)>(.*?)</line>", p, re.S):
            y = float(re.search(r'yMin="([\d.]+)"', attrs).group(1))
            x0 = float(re.search(r'xMin="([\d.]+)"', attrs).group(1))
            if y < KOERPER_ENDE:
                text = " ".join(re.findall(r"<word [^>]*>(.*?)</word>", inner, re.S))
                zeilen.append((y, x0, html.unescape(text), float(re.search(r'yMax="([\d.]+)"', attrs).group(1)) - y))
        res.append(sorted(zeilen))
    return res

def pruefen(pdf):
    b = Bloecke()
    doc = open(os.path.splitext(pdf)[0] + ".html", encoding="utf-8").read()
    b.feed(doc)
    s = seiten(pdf)
    ganz = [norm("".join(z[2] for z in zeilen)) for zeilen in s]
    kapitel = {norm(t) for tag, t in b.out if tag == "h1"}
    funde = []
    # Überschriften: der Reihe nach auf ihren Seiten suchen
    seite = 1
    for tag, text in b.out:
        if tag not in ("h1", "h2", "h3", "h4"): continue
        n = norm(text)
        for i in range(seite, len(s)):
            treffer = [k for k, z in enumerate(s[i]) if z[3] >= UEBERSCHRIFT_HOEHE and norm(z[2]) and n.startswith(norm(z[2])) and len(norm(z[2])) >= min(len(n), 12)]
            if treffer and n in ganz[i]:
                k = treffer[-1]; seite = i
                darunter = len({round(z[0] / 4) for z in s[i][k + 1:] if norm(z[2]) not in n})
                folgt_kapitel = i + 1 >= len(s) or (s[i + 1] and norm(s[i + 1][0][2]) in kapitel)
                # ein kurzer, vollständiger Abschnitt (die nächste Seite beginnt mit einer Überschrift) ist in Ordnung
                abgeschlossen = darunter >= 1 and i + 1 < len(s) and bool(s[i + 1]) and s[i + 1][0][3] >= UEBERSCHRIFT_HOEHE
                if darunter < 2 and not folgt_kapitel and not abgeschlossen: funde.append((i + 1, "Überschrift am Seitenende", text))
                break
    # Absätze und Listenpunkte, die auf zwei Seiten verteilt sind
    for tag, text in b.out:
        n = norm(text)
        if tag not in ("p", "li") or len(n) < 40 or any(n in g for g in ganz): continue
        for i in range(1, len(s) - 1):
            if n in ganz[i] + ganz[i + 1]: funde.append((i + 1, "Absatz über zwei Seiten", text[:70])); break
    # Einleitung mit Doppelpunkt als letzte Zeile einer Seite
    for i in range(1, len(s) - 1):
        if s[i] and s[i][-1][2].rstrip().endswith(":") and s[i + 1] and norm(s[i + 1][0][2]) not in kapitel:
            funde.append((i + 1, "Einleitung am Seitenende", s[i][-1][2][-70:]))
    # Überschrift und Einleitung auf einer Seite, der eigentliche Abschnitt erst auf der nächsten
    for kopf, anfang in einleitungen(doc):
        k, a = norm(kopf), norm(anfang)[:24]
        if len(a) < 8: continue
        for i in range(2, len(s) - 1):
            pos = ganz[i].rfind(k)
            if pos < 0 or len(ganz[i]) - pos - len(k) > 400: continue   # steht nicht unten auf der Seite
            if a not in ganz[i][pos:] and a in ganz[i + 1][:600]: funde.append((i + 1, "nur Überschrift und Einleitung am Seitenende", kopf))
    # Markdown, das als Text gedruckt wurde
    for i, zeilen in enumerate(s):
        for z in zeilen:
            if re.search(r"```|\]\(#|\|-{3,}\||^#{2,4} [A-ZÄÖÜ]", z[2]): funde.append((i + 1, "Markdown im Text", z[2][:70])); break
    # fast leere Seiten (Rest eines Kapitels)
    for i in range(2, len(s) - 1):
        if len({round(z[0] / 4) for z in s[i]}) <= 3 and not any(norm(z[2]) in kapitel for z in s[i]) and norm(" ".join(z[2] for z in (s[i + 1] or [(0, 0, "")])[:1])) in kapitel:
            funde.append((i + 1, "fast leere Seite", s[i][0][2][:70] if s[i] else ""))
    return len(s), sorted(funde)

if __name__ == "__main__":
    schlecht = 0
    for pdf in sys.argv[1:]:
        n, funde = pruefen(pdf)
        for seite, art, text in funde: print(f"  Seite {seite}: {art}: {text.strip()}")
        print(f"{os.path.basename(pdf)}: {n} Seiten, {len(funde)} Funde")
        schlecht += len(funde)
    sys.exit(1 if schlecht else 0)
