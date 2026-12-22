#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests fuer tools/check_schreibweise.py. Nur Standardbibliothek.

Aufruf:
  python3 -m unittest tools.test_check_schreibweise
  python3 tools/test_check_schreibweise.py -v"""
import os, shutil, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import check_schreibweise as cs  # noqa: E402

WORT = "".join(["Null", "seite"])
WORT2 = "".join(["Kil", "ler"])


class ScanTests(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="vc-schreibweise-")
        self.addCleanup(shutil.rmtree, self.root, True)

    def put(self, rel, inhalt, binaer=False):
        p = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb" if binaer else "w", **({} if binaer else {"encoding": "utf-8"})) as f:
            f.write(inhalt)

    def test_treffer_in_text_gross_klein_und_zusammensetzung(self):
        self.put("a.md", "Alles gut.\n%s retten\n" % WORT)
        self.put("src/b.rs", "// %s\n" % WORT.upper())
        self.put("c.asm", "; %sn-Zelle\n" % WORT.lower())
        funde = cs.scan(self.root)
        self.assertEqual([(f[0], f[1]) for f in funde], [("a.md", 2), ("c.asm", 1), ("src/b.rs", 1)])

    def test_vc20_deutsch_vic20_englisch(self):
        self.put("crates/vc-i18n/catalog/en/x.ftl", "a = VC-20 cartridge\nb = VIC-20 cartridge\n")
        self.put("crates/vc-i18n/catalog/de/x.ftl", "a = VC-20 Modul\nb = VIC-20 Modul\n")
        self.put("crates/vc-ide/help/en/p.md", "VIC-20 ist richtig, `VC-20` im Code nicht.\n")
        self.put("crates/vc-ide/help/q.md", "# VIC-20\n")
        funde = sorted((f[0], f[1]) for f in cs.scan(self.root))
        self.assertEqual(funde, [("crates/vc-i18n/catalog/de/x.ftl", 2), ("crates/vc-i18n/catalog/en/x.ftl", 1), ("crates/vc-ide/help/q.md", 1)])

    def test_zweites_verbotenes_wort_in_text_und_dateinamen_ohne_beachtung_der_gross_klein_schreibung(self):
        self.put("a.md", "Ein %sfeature.\nsauber\n" % WORT2)
        self.put("b.rs", "// %s\n" % WORT2.upper())
        self.put("doc/%s-liste.md" % WORT2.lower(), "sauber\n")
        funde = cs.scan(self.root)
        self.assertEqual([(f[0], f[1]) for f in funde], [("a.md", 1), ("b.rs", 1), ("doc/%s-liste.md" % WORT2.lower(), 0)])

    def test_marke_im_sinn_von_label(self):
        self.put("crates/vc-ide/help/a.md", "Die Marke springt.\nViele Marken.\nNur mit der Marke **Startdiskette**.\nFehlermarken und Wortmarke sind etwas anderes.\n")
        self.put("crates/vc-ide/help/en/b.md", "Marke\n")
        self.put("examples/c64/hello/hello.asm", "; lokale Marken\n")
        self.put("examples/c64/troxx/grid.asm", "; Marke\n")
        funde = sorted((f[0], f[1]) for f in cs.scan(self.root))
        self.assertEqual(funde, [("crates/vc-ide/help/a.md", 1), ("crates/vc-ide/help/a.md", 2), ("examples/c64/hello/hello.asm", 1)])

    def test_build_statt_bau_im_deutschen_text(self):
        # verboten: „Bau“ und „bauen“ im Sinn von Build (Nomen, Zusammensetzungen, feste Wendungen)
        self.put("crates/vc-ide/help/a.md", "Der Bau läuft.\nLetzter Bau und Bauen mit F7.\nDas Bauergebnis und der Bauordner.\nEin Prüfbau.\nNoch nicht gebaut.\nErst bauen, dann starten.\nF7 baut das Projekt.\nDas gebaute Programm.\n")
        funde = cs.scan(self.root)
        self.assertEqual([(f[0], f[1]) for f in funde], [("crates/vc-ide/help/a.md", i) for i in range(1, 9)])

    def test_bau_andere_bedeutung_und_zusammensetzungen_bleiben_erlaubt(self):
        self.put("crates/vc-ide/help/b.md", "Der Projektbaum und der Baum.\nBausteine und das Bauteil.\nAufbau, Ausbau, Einbau, Umbau, Nachbau.\nEin Spielfeld bauen und Leitern bauen.\nDer Syntaxbaum.\nDas Baud-Signal.\n`bauen` als Befehlsname.\nBuild, Build-Ordner, Build-Ergebnis, Prüf-Build.\n")
        self.put("crates/vc-i18n/catalog/de/c.ftl", "bau-erst-speichern = Build: erst speichern.\ncmd-bauen-suche = bauen bau\n")
        self.put("crates/vc-i18n/catalog/en/c.ftl", "x = Der Bau\n")   # englische Texte: Regel gilt nicht
        self.put("data/cli/build.json", '{ "id": "bau", "group": "bauen" }\n')
        self.assertEqual(cs.scan(self.root), [])

    def test_tile_statt_kachel_im_deutschen_text(self):
        # verboten: „Kachel“ im Sinn von Tile (auch Zusammensetzungen am Wortanfang)
        self.put("crates/vc-ide/help/a.md", "Der Kachel-Editor.\nEin Kachelsatz mit Kacheln.\nDas Kachelraster und die Kachelkarte.\nNeue Kachel.\n")
        funde = cs.scan(self.root)
        self.assertEqual([(f[0], f[1]) for f in funde], [("crates/vc-ide/help/a.md", i) for i in range(1, 5)])

    def test_tile_regel_laesst_oberflaechen_kacheln_und_englisch_zu(self):
        self.put("crates/vc-ide/help/b.md", "Tile-Editor, Tileset, Tilemap, Tile-Raster, neue Tiles.\nDie Ersatzkachel auf der Startseite.\nalle Zeichen als Kacheln, 16 je Zeile\nDie kleine Kachel in der Übersicht.\n")
        self.put("crates/vc-i18n/catalog/en/c.ftl", "x = Kachel suchen\n")   # englische Texte: Regel gilt nicht
        self.put("crates/vc-i18n/catalog/de/d.ftl", "nav-grafik-kacheln-suche = kachel kacheln kachelsatz\nkacheln-neu = Neues Tile\n")   # Suchbegriffe und Schlüssel klein
        self.assertEqual(cs.scan(self.root), [])

    def test_map_statt_karte_im_deutschen_text(self):
        # verboten: „Karte“ im Sinn der Tile-/Screen-Map (nur die eindeutigen Wörter)
        self.put("crates/vc-ide/help/m.md", "Der Karten-Editor.\nGrafik ▸ Karten öffnet ihn.\nDie Kartenkopie.\nScreen-Banken als Karten aus Tiles.\n")
        funde = cs.scan(self.root)
        self.assertEqual([(f[0], f[1]) for f in funde], [("crates/vc-ide/help/m.md", i) for i in range(1, 5)])

    def test_map_regel_laesst_andere_karten_und_englisch_zu(self):
        self.put("crates/vc-ide/help/n.md", "Map-Editor, Grafik ▸ Maps, Map-Zeilen, eine Map aus Tiles.\nDie Karte „Editoren“ der Einstellungen und die Hover-Karte.\nDie SD-Karte, die Speicherkarte und die Belegungskarte.\nEine Weltkarte, die Levelkarte, die Karten der Startseite.\n")
        self.put("crates/vc-i18n/catalog/en/c.ftl", "x = Karten-Editor\n")   # englische Texte: Regel gilt nicht
        self.put("crates/vc-i18n/catalog/de/d.ftl", "nav-grafik-karten-suche = karte karten\nkarten-leer-titel = Map-Editor\n")   # Suchbegriffe und Schlüssel klein
        self.assertEqual(cs.scan(self.root), [])

    def test_treffer_im_dateinamen(self):
        self.put("doc/%s.md" % WORT, "sauber\n")
        self.assertEqual(cs.scan(self.root), [("doc/%s.md" % WORT, 0, "doc/%s.md" % WORT)])

    def test_binaerdateien_und_sauberer_text_ohne_fund(self):
        self.put("bild.png", WORT.encode() + b"\0", binaer=True)
        self.put("daten.dat", b"\0" + WORT.encode(), binaer=True)
        self.put("ok.md", "Zeropage-Prüfung, Zeropage retten.\n")
        self.assertEqual(cs.scan(self.root), [])

    def test_die_datei_des_scans_selbst_ist_ausgenommen(self):
        self.put("tools/check_schreibweise.py", "# %s\n" % WORT)
        self.assertEqual(cs.scan(self.root), [])

    def test_sprachabhaengige_regeln_gelten_nur_fuer_den_katalog_ihrer_sprache(self):
        zp, onion = "zero" + "page", "onion" + " skin"
        self.put("crates/vc-i18n/catalog/en/x.ftl", "a = %s und %s\n" % (zp, onion))        # englisch: beides verboten
        self.put("crates/vc-i18n/catalog/en/y.ftl", "a = zero page, Onion Skin, zero-page addressing\n")    # richtig
        self.put("crates/vc-i18n/catalog/de/z.ftl", "a = Zeropage und Onion Skin\n")                         # richtig
        self.put("crates/vc-i18n/catalog/de/w.ftl", "a = zero page\n")                                      # deutsch: englischer Ersatz verboten
        self.put("docs/frei.md", "%s\n" % zp)                                                            # andere Dateien: keine Sprachregel
        funde = sorted({(f, z) for f, z, _ in cs.scan(self.root)})
        self.assertEqual(funde, [("crates/vc-i18n/catalog/de/w.ftl", 1), ("crates/vc-i18n/catalog/en/x.ftl", 1)])

    def test_repository_ist_sauber(self):
        wurzel = os.path.dirname(HERE)
        if not os.path.exists(os.path.join(wurzel, ".git")):
            self.skipTest("kein Git-Arbeitsordner")
        self.assertEqual(cs.scan(wurzel, git=True), [], "versionierte Dateien enthalten die verbotene Schreibweise")

    def test_aufruf_liefert_rueckgabewert_1_bei_funden(self):
        self.put("x.txt", WORT + "\n")
        r = subprocess.run([sys.executable, os.path.join(HERE, "check_schreibweise.py"), self.root], capture_output=True, text=True)
        self.assertEqual(r.returncode, 1); self.assertIn("x.txt:1", r.stdout)


if __name__ == "__main__":
    unittest.main()
