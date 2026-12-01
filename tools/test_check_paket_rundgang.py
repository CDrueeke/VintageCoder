# SPDX-License-Identifier: GPL-3.0-or-later
import os, tempfile, unittest
from tools import check_paket_rundgang as c

class RundgangTests(unittest.TestCase):
    def test_fehlende_und_vorhandene_dateien(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "vcc-test"))
            open(os.path.join(d, "vcc-test", "da.command"), "w").close()
            open(os.path.join(d, "RUNDGANG-0.3.1.md"), "w").write("`vcc-test/da.command`, `vcc-test/fehlt.asm`, `start-x.command`, `vcc disk list`, `build/p.prg`\n")
            f = c.pruefen(d)
            self.assertEqual(sorted(t for _, t in f), ["start-x.command", "vcc-test/fehlt.asm"])

    def test_echter_rundgang_nennt_nur_bekannte_namen(self):
        root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        text = open(os.path.join(root, "docs", "rundgang-0.3.1.md"), encoding="utf-8").read()
        namen = set(c.genannt(text))
        self.assertIn("vcc-test/w10-pruefen.command", namen)
        self.assertIn("vcc-test/w3-w15-pruefen.command", namen)
        self.assertNotIn("start.command", namen)
        for n in namen:
            if n.startswith("vcc-test/") and n != "vcc-test/vcc":
                self.assertTrue(os.path.exists(os.path.join(root, "tools", "paket-vorlagen", n)), n)

if __name__ == "__main__": unittest.main()
